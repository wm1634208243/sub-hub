#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -ne 1 ]; then
    echo "Usage: SUBHUB_RESTORE_ADMIN_PASSWORD=... $0 SNAPSHOT.json" >&2
    exit 2
fi

for command_name in curl jq; do
    if ! command -v "$command_name" >/dev/null 2>&1; then
        echo "Required command is missing: $command_name" >&2
        exit 1
    fi
done

SUBHUB_URL="${SUBHUB_URL:-http://127.0.0.1:3000}"
SUBHUB_RESTORE_USER="${SUBHUB_RESTORE_USER:-admin}"
: "${SUBHUB_RESTORE_ADMIN_PASSWORD:?SUBHUB_RESTORE_ADMIN_PASSWORD is required}"

SNAPSHOT_FILE="$1"
if [ ! -f "$SNAPSHOT_FILE" ]; then
    echo "Snapshot file not found: $SNAPSHOT_FILE" >&2
    exit 1
fi

jq -e '
    .schemaVersion == 1
    and (.users | type == "array" and length > 0)
    and (.configs | type == "object")
' "$SNAPSHOT_FILE" >/dev/null

LOGIN_PAYLOAD=$(jq -nc \
    --arg username "$SUBHUB_RESTORE_USER" \
    --arg password "$SUBHUB_RESTORE_ADMIN_PASSWORD" \
    '{username: $username, password: $password}')
LOGIN_RESPONSE=$(curl --fail-with-body --silent --show-error \
    --header 'Content-Type: application/json' \
    --data "$LOGIN_PAYLOAD" \
    "$SUBHUB_URL/api/login")
TOKEN=$(printf '%s' "$LOGIN_RESPONSE" | jq -er '.token')

BODY=$(jq -c '.' "$SNAPSHOT_FILE")
curl --fail-with-body --silent --show-error \
    --header "Authorization: Bearer $TOKEN" \
    --header 'Content-Type: application/json' \
    --data "$BODY" \
    "$SUBHUB_URL/api/admin/backup/restore" >/dev/null

curl --silent --show-error \
    --request POST \
    --header "Authorization: Bearer $TOKEN" \
    "$SUBHUB_URL/api/logout" >/dev/null || true
echo "Snapshot restored from: $SNAPSHOT_FILE"