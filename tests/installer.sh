#!/usr/bin/env bash
set -euo pipefail

# shellcheck source=../install.sh
# shellcheck disable=SC1091
source ./install.sh

file_hash() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | awk '{print $1}'
    else
        shasum -a 256 "$1" | awk '{print $1}'
    fi
}

valid_sha256 "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
if valid_sha256 "not-a-real-checksum-value-000000000000000000000000000000000000000"; then
    echo "Invalid checksum was accepted" >&2
    exit 1
fi

validate_native_platform ubuntu linux-amd64
validate_native_platform rocky linux-arm64
if validate_native_platform alpine linux-amd64 2>/dev/null; then
    echo "Alpine native installation was accepted" >&2
    exit 1
fi
if validate_native_platform ubuntu unknown 2>/dev/null; then
    echo "Unsupported architecture was accepted" >&2
    exit 1
fi

if [ -n "${SUBHUB_EXPECT_NATIVE_OS:-}" ]; then
    detect_os
    if [ "$OS" != "$SUBHUB_EXPECT_NATIVE_OS" ]; then
        echo "Expected OS $SUBHUB_EXPECT_NATIVE_OS, detected $OS" >&2
        exit 1
    fi
    validate_native_platform "$OS" "$BIN_ARCH"
fi

TEST_ROOT=$(mktemp -d "${TMPDIR:-/tmp}/subhub-installer-test.XXXXXX")
trap 'rm -rf -- "$TEST_ROOT"' EXIT
INSTALL_DIR="$TEST_ROOT/install"
BIN_PATH="$TEST_ROOT/subhub"
SERVICE_FILE="$TEST_ROOT/subhub.service"
mkdir -p "$INSTALL_DIR"
touch "$SERVICE_FILE"
TRUE_BINARY=$(type -P true)
FALSE_BINARY=$(type -P false)
install -m 0755 "$TRUE_BINARY" "$BIN_PATH"
ORIGINAL_HASH=$(file_hash "$BIN_PATH")

check_root() { :; }
# Called indirectly by update_subhub from the sourced installer.
# shellcheck disable=SC2329
systemctl() { return 0; }
# shellcheck disable=SC2329
download_rust_binary() { return 1; }
update_subhub latest >/dev/null 2>&1 || true
AFTER_FAILED_DOWNLOAD_HASH=$(file_hash "$BIN_PATH")
if [ "$ORIGINAL_HASH" != "$AFTER_FAILED_DOWNLOAD_HASH" ]; then
    echo "Failed download changed the installed binary" >&2
    exit 1
fi

SYSTEMCTL_RESTARTS=0
# shellcheck disable=SC2329
download_rust_binary() {
    install -m 0755 "$FALSE_BINARY" "$BIN_PATH"
}
# shellcheck disable=SC2329
systemctl() {
    case "$1" in
        daemon-reload) return 0 ;;
        restart)
            SYSTEMCTL_RESTARTS=$((SYSTEMCTL_RESTARTS + 1))
            return 0
            ;;
        is-active)
            [ "$SYSTEMCTL_RESTARTS" -ge 2 ]
            ;;
        *) return 0 ;;
    esac
}
# shellcheck disable=SC2329
sleep() { :; }
update_subhub latest >/dev/null 2>&1 || true
AFTER_ROLLBACK_HASH=$(file_hash "$BIN_PATH")
if [ "$ORIGINAL_HASH" != "$AFTER_ROLLBACK_HASH" ]; then
    echo "Startup failure did not restore the previous binary" >&2
    exit 1
fi

INSTALL_DIR="$TEST_ROOT/fresh-install"
BIN_PATH="$TEST_ROOT/fresh-subhub"
SERVICE_FILE="$TEST_ROOT/fresh-subhub.service"
ENV_FILE="$TEST_ROOT/fresh-subhub.env"
MODE_FILE="$INSTALL_DIR/.deploy_mode"
SYSTEMCTL_CALLS="$TEST_ROOT/systemctl-calls"
print_banner() { :; }
detect_os() {
    # install_native_mode reads these globals from the sourced script.
    # shellcheck disable=SC2034
    OS=ubuntu ARCH=x86_64 BIN_ARCH=linux-amd64
}
# shellcheck disable=SC2329
download_rust_binary() {
    command install -m 0755 "$TRUE_BINARY" "$BIN_PATH"
}
ensure_service_user() { :; }
chown() { :; }
install() {
    if [ "${1:-}" = '-d' ]; then
        local target="${*: -1}"
        mkdir -p "$target"
        chmod 0700 "$target"
    else
        command install "$@"
    fi
}
# shellcheck disable=SC2329
systemctl() {
    printf '%s\n' "$*" >> "$SYSTEMCTL_CALLS"
    return 0
}
# shellcheck disable=SC2329
sleep() { :; }

install_native_mode <<<'32165' >/dev/null
test -x "$BIN_PATH"
test -f "$SERVICE_FILE"
test -f "$ENV_FILE"
test -f "$MODE_FILE"
test "$(grep -c '^\[Install\]$' "$SERVICE_FILE")" -eq 1
grep -F "ExecStart=$BIN_PATH --host 127.0.0.1 --port 32165 --trust-proxy --config-dir $INSTALL_DIR/config" \
    "$SERVICE_FILE" >/dev/null
main status >/dev/null
grep -F 'status subhub' "$SYSTEMCTL_CALLS" >/dev/null

uninstall_subhub <<<'y' >/dev/null
test ! -e "$BIN_PATH"
test ! -e "$SERVICE_FILE"
test ! -e "$ENV_FILE"
test ! -e "$INSTALL_DIR"
