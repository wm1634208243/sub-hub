#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -ne 1 ]; then
    echo "Usage: SUBHUB_BACKUP_ADMIN_PASSWORD=... $0 SNAPSHOT.json" >&2
    exit 2
fi

for command_name in curl jq; do
    if ! command -v "$command_name" >/dev/null 2>&1; then
        echo "Required command is missing: $command_name" >&2
        exit 1
    fi
done

SUBHUB_URL="${SUBHUB_URL:-http://127.0.0.1:3000}"
SUBHUB_BACKUP_USER="${SUBHUB_BACKUP_USER:-admin}"
: "${SUBHUB_BACKUP_ADMIN_PASSWORD:?SUBHUB_BACKUP_ADMIN_PASSWORD is required}"
SNAPSHOT="$1"

if [ ! -f "$SNAPSHOT" ]; then
    echo "Snapshot does not exist: $SNAPSHOT" >&2
    exit 1
fi
jq -e '.schemaVersion == 1 and (.users | type == "array" and length > 0) and (.configs | type == "object")' \
    "$SNAPSHOT" >/dev/null

umask 077
WORK_DIR=$(mktemp -d "${TMPDIR:-/tmp}/subhub-restore.XXXXXX")
trap 'rm -rf -- "$WORK_DIR"' EXIT
COOKIE_JAR="$WORK_DIR/cookies"

LOGIN_PAYLOAD=$(jq -nc \
    --arg username "$SUBHUB_BACKUP_USER" \
    --arg password "$SUBHUB_BACKUP_ADMIN_PASSWORD" \
    '{username: $username, password: $password}')
curl --fail-with-body --silent --show-error \
    --cookie-jar "$COOKIE_JAR" \
    --header 'Content-Type: application/json' \
    --data "$LOGIN_PAYLOAD" \
    "$SUBHUB_URL/api/login" >/dev/null

curl --fail-with-body --silent --show-error \
    --cookie "$COOKIE_JAR" \
    --header 'Content-Type: application/json' \
    --data-binary "@$SNAPSHOT" \
    "$SUBHUB_URL/api/admin/backup/restore" \
    | jq -e '.success == true' >/dev/null

echo "Snapshot restored. Verify login and subscription generation before accepting traffic."
