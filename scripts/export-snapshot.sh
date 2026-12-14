#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -ne 1 ]; then
    echo "Usage: SUBHUB_BACKUP_ADMIN_PASSWORD=... $0 OUTPUT.json" >&2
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

OUTPUT_FILE="$1"
OUTPUT_DIR=$(dirname -- "$OUTPUT_FILE")
CHECKSUM_FILE="${OUTPUT_FILE}.sha256"
if [ ! -d "$OUTPUT_DIR" ]; then
    echo "Output directory does not exist: $OUTPUT_DIR" >&2
    exit 1
fi
if [ -e "$OUTPUT_FILE" ] || [ -e "$CHECKSUM_FILE" ]; then
    echo "Refusing to overwrite an existing snapshot or checksum" >&2
    exit 1
fi

umask 077
WORK_DIR=$(mktemp -d "${TMPDIR:-/tmp}/subhub-export.XXXXXX")
trap 'rm -rf -- "$WORK_DIR"' EXIT
SNAPSHOT="$WORK_DIR/snapshot.json"

LOGIN_PAYLOAD=$(jq -nc \
    --arg username "$SUBHUB_BACKUP_USER" \
    --arg password "$SUBHUB_BACKUP_ADMIN_PASSWORD" \
    '{username: $username, password: $password}')
LOGIN_RESPONSE=$(curl --fail-with-body --silent --show-error \
    --header 'Content-Type: application/json' \
    --data "$LOGIN_PAYLOAD" \
    "$SUBHUB_URL/api/login")
TOKEN=$(printf '%s' "$LOGIN_RESPONSE" | jq -er '.token')

curl --fail-with-body --silent --show-error \
    --header "Authorization: Bearer $TOKEN" \
    --output "$SNAPSHOT" \
    "$SUBHUB_URL/api/admin/backup/export"

jq -e '
    .schemaVersion == 1
    and (.version | type == "string" and length > 0)
    and (.users | type == "array" and length > 0)
    and (.configs | type == "object")
    and (.usersCount == (.users | length))
' "$SNAPSHOT" >/dev/null

mv -- "$SNAPSHOT" "$OUTPUT_FILE"
if command -v sha256sum >/dev/null 2>&1; then
    (cd "$OUTPUT_DIR" && sha256sum "$(basename -- "$OUTPUT_FILE")") > "$CHECKSUM_FILE"
else
    (cd "$OUTPUT_DIR" && shasum -a 256 "$(basename -- "$OUTPUT_FILE")") > "$CHECKSUM_FILE"
fi
chmod 0600 "$OUTPUT_FILE" "$CHECKSUM_FILE"

curl --silent --show-error \
    --request POST \
    --header "Authorization: Bearer $TOKEN" \
    "$SUBHUB_URL/api/logout" >/dev/null || true
echo "Snapshot exported and verified: $OUTPUT_FILE"