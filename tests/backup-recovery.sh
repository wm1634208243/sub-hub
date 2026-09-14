#!/usr/bin/env bash
set -euo pipefail

for command_name in curl jq; do
    if ! command -v "$command_name" >/dev/null 2>&1; then
        echo "Required command is missing: $command_name" >&2
        exit 1
    fi
done

TEST_ROOT=$(mktemp -d "${TMPDIR:-/tmp}/subhub-recovery-test.XXXXXX")
SOURCE_DIR="$TEST_ROOT/source-data"
TARGET_DIR="$TEST_ROOT/target-data"
ARCHIVE_DIR="$TEST_ROOT/offsite"
BINARY="${SUBHUB_TEST_BINARY:-target/debug/subhub}"
SOURCE_PORT="${SUBHUB_RECOVERY_SOURCE_PORT:-32163}"
TARGET_PORT="${SUBHUB_RECOVERY_TARGET_PORT:-32164}"
SOURCE_PASSWORD='source-recovery-password'
TARGET_PASSWORD='temporary-target-password'
SOURCE_PID=''
TARGET_PID=''
mkdir -p "$SOURCE_DIR" "$TARGET_DIR" "$ARCHIVE_DIR"

stop_process() {
    local process_id="$1"
    [ -n "$process_id" ] || return 0
    if kill -0 "$process_id" 2>/dev/null; then
        kill -TERM "$process_id"
        wait "$process_id" || true
    fi
}

cleanup() {
    stop_process "$SOURCE_PID"
    stop_process "$TARGET_PID"
    case "$TEST_ROOT" in
        "${TMPDIR:-/tmp}"/subhub-recovery-test.*) rm -rf -- "$TEST_ROOT" ;;
        *) echo "Refusing to remove unexpected test path: $TEST_ROOT" >&2 ;;
    esac
}
trap cleanup EXIT

start_server() {
    local data_dir="$1"
    local port="$2"
    local password="$3"
    local log_file="$4"
    SUBHUB_ADMIN_PASSWORD="$password" SUBHUB_ALLOW_REGISTRATION=false \
        "$BINARY" --host 127.0.0.1 --port "$port" --config-dir "$data_dir" \
        >"$log_file" 2>&1 &
    LAST_SERVER_PID=$!
}

wait_ready() {
    local port="$1"
    local log_file="$2"
    local attempt
    for attempt in $(seq 1 100); do
        if curl --fail --silent "http://127.0.0.1:${port}/readyz" >/dev/null; then
            return 0
        fi
        if [ "$attempt" -eq 100 ]; then
            cat "$log_file" >&2
            return 1
        fi
        sleep 0.1
    done
}

login() {
    local port="$1"
    local password="$2"
    local cookie_jar="$3"
    jq -nc --arg password "$password" '{username:"admin", password:$password}' \
        | curl --fail-with-body --silent --show-error \
            --cookie-jar "$cookie_jar" \
            --header 'Content-Type: application/json' \
            --data-binary @- \
            "http://127.0.0.1:${port}/api/login" >/dev/null
}

start_server "$SOURCE_DIR" "$SOURCE_PORT" "$SOURCE_PASSWORD" "$TEST_ROOT/source.log"
SOURCE_PID="$LAST_SERVER_PID"
wait_ready "$SOURCE_PORT" "$TEST_ROOT/source.log"
login "$SOURCE_PORT" "$SOURCE_PASSWORD" "$TEST_ROOT/source.cookies"

curl --fail --silent --show-error \
    --cookie "$TEST_ROOT/source.cookies" \
    "http://127.0.0.1:${SOURCE_PORT}/api/config" >"$TEST_ROOT/source-config.json"
jq '.subscriptions = [{
    id: "recovery-node",
    name: "Recovery Node",
    url: "ss://YWVzLTI1Ni1nY206c2VjcmV0@1.1.1.1:8388#Recovery-Node",
    prefix: null,
    defaultRegion: null,
    customExpire: null,
    enabled: true,
    autoRefreshInterval: 0,
    status: null,
    error: null,
    nodesCount: null,
    sourceType: null,
    userInfo: null,
    updatedAt: null
}]' "$TEST_ROOT/source-config.json" >"$TEST_ROOT/updated-config.json"
curl --fail-with-body --silent --show-error \
    --cookie "$TEST_ROOT/source.cookies" \
    --header 'Content-Type: application/json' \
    --data-binary "@$TEST_ROOT/updated-config.json" \
    "http://127.0.0.1:${SOURCE_PORT}/api/config" >/dev/null

SUBHUB_URL="http://127.0.0.1:${SOURCE_PORT}" \
SUBHUB_BACKUP_ADMIN_PASSWORD="$SOURCE_PASSWORD" \
    ./scripts/export-snapshot.sh "$ARCHIVE_DIR/subhub.json" >/dev/null
if command -v sha256sum >/dev/null 2>&1; then
    (cd "$ARCHIVE_DIR" && sha256sum --check subhub.json.sha256) >/dev/null
else
    (cd "$ARCHIVE_DIR" && shasum -a 256 --check subhub.json.sha256) >/dev/null
fi
if stat -c '%a' "$ARCHIVE_DIR/subhub.json" >/dev/null 2>&1; then
    [ "$(stat -c '%a' "$ARCHIVE_DIR/subhub.json")" = '600' ]
else
    [ "$(stat -f '%Lp' "$ARCHIVE_DIR/subhub.json")" = '600' ]
fi

stop_process "$SOURCE_PID"
SOURCE_PID=''
case "$SOURCE_DIR" in
    "$TEST_ROOT"/*) rm -rf -- "$SOURCE_DIR" ;;
    *) echo "Refusing to remove unexpected source path: $SOURCE_DIR" >&2; exit 1 ;;
esac

start_server "$TARGET_DIR" "$TARGET_PORT" "$TARGET_PASSWORD" "$TEST_ROOT/target.log"
TARGET_PID="$LAST_SERVER_PID"
wait_ready "$TARGET_PORT" "$TEST_ROOT/target.log"
SUBHUB_URL="http://127.0.0.1:${TARGET_PORT}" \
SUBHUB_BACKUP_ADMIN_PASSWORD="$TARGET_PASSWORD" \
    ./scripts/restore-snapshot.sh "$ARCHIVE_DIR/subhub.json" >/dev/null

login "$TARGET_PORT" "$SOURCE_PASSWORD" "$TEST_ROOT/restored.cookies"
curl --fail --silent --show-error \
    --cookie "$TEST_ROOT/restored.cookies" \
    "http://127.0.0.1:${TARGET_PORT}/api/config" >"$TEST_ROOT/restored-config.json"
RESTORED_TOKEN=$(jq -er '.subscriptionToken' "$TEST_ROOT/restored-config.json")
curl --fail --silent --show-error \
    --get --data-urlencode "token=$RESTORED_TOKEN" \
    "http://127.0.0.1:${TARGET_PORT}/api/clash.yaml" \
    | grep -F 'Recovery-Node' >/dev/null
curl --fail --silent --show-error \
    --get --data-urlencode "token=$RESTORED_TOKEN" \
    "http://127.0.0.1:${TARGET_PORT}/api/sing-box.json" \
    | jq -e '.outbounds | any(.tag | contains("Recovery-Node"))' >/dev/null
curl --fail --silent --show-error \
    --cookie "$TEST_ROOT/restored.cookies" \
    "http://127.0.0.1:${TARGET_PORT}/api/admin/audit-log?action=backup.restore_upload&limit=10" \
    | jq -e '.events | any(.result == "success" and .status == 200)' >/dev/null

echo "Backup recovery drill passed"
