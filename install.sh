#!/usr/bin/env bash

# ==============================================================================
# SubHub (Clash Sub Hub) 安装与管理脚本 (Rust Native Edition)
# 架构: Rust 单二进制，systemd 单实例部署
# 适用系统: 使用 systemd 的 Ubuntu / Debian / CentOS / Rocky / AlmaLinux / Fedora
# ==============================================================================

set -euo pipefail

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
BOLD='\033[1m'
NC='\033[0m'

INSTALL_DIR="/opt/subhub"
REPO_URL="https://github.com/wm1634208243/sub-hub.git"
SERVICE_FILE="/etc/systemd/system/subhub.service"
ENV_FILE="/etc/subhub.env"
MODE_FILE="$INSTALL_DIR/.deploy_mode"
DEFAULT_PORT=3000
BIN_PATH="/usr/local/bin/subhub"

# 打印横幅
print_banner() {
    clear 2>/dev/null || true
    echo -e "${CYAN}${BOLD}"
    echo "================================================================"
    echo "      SubHub (Clash Sub Hub) Rust 服务安装与管理脚本       "
    echo "      单二进制 · 单实例 JSON 存储 · systemd 守护运行       "
    echo "================================================================"
    echo -e "${NC}"
}

# 检查 root 权限
check_root() {
    if [ "$(id -u)" != "0" ]; then
        echo -e "${RED}[错误] 请使用 root 权限或 sudo 运行此脚本！${NC}"
        exit 1
    fi
}

# 检测系统包管理器与架构
detect_os() {
    if [ -f /etc/os-release ]; then
        # Runtime distribution metadata is supplied by the target host.
        # shellcheck disable=SC1091
        . /etc/os-release
        OS=$ID
    elif [ -f /etc/debian_version ]; then
        OS="debian"
    elif [ -f /etc/redhat-release ]; then
        OS="centos"
    else
        OS="unknown"
    fi

    ARCH=$(uname -m)
    case "$ARCH" in
        x86_64|amd64)
            BIN_ARCH="linux-amd64"
            ;;
        aarch64|arm64)
            BIN_ARCH="linux-arm64"
            ;;
        *)
            BIN_ARCH="unknown"
            ;;
    esac
}

validate_native_platform() {
    local os_name="$1"
    local binary_arch="$2"
    case "$os_name" in
        ubuntu|debian|raspbian|centos|rhel|rocky|almalinux|fedora) ;;
        alpine)
            echo -e "${RED}[错误] Alpine 不提供原生 OpenRC 安装，请使用 Docker 部署。${NC}" >&2
            return 1
            ;;
        *)
            echo -e "${RED}[错误] 当前发行版不在原生安装支持范围内，请使用 Docker 部署。${NC}" >&2
            return 1
            ;;
    esac
    if [ "$binary_arch" = "unknown" ]; then
        echo -e "${RED}[错误] 原生安装只支持 x86_64/amd64 与 aarch64/arm64。${NC}" >&2
        return 1
    fi
}

valid_sha256() {
    [[ "$1" =~ ^[0-9a-fA-F]{64}$ ]]
}

# 确保 VPS 具备基础构建环境
ensure_build_tools() {
    detect_os
    case "$OS" in
        ubuntu|debian|raspbian)
            apt-get update -y && apt-get install -y curl git build-essential gcc
            ;;
        centos|rhel|rocky|almalinux|fedora)
            yum install -y curl git gcc gcc-c++ make
            ;;
        *) return 1 ;;
    esac
}

# 下载并安装最新 Rust 原生二进制 (含自动编译兜底机制)
download_rust_binary() {
    local target_ver="$1"
    detect_os
    validate_native_platform "$OS" "$BIN_ARCH" || return 1

    if [ -n "$target_ver" ] && [ "$target_ver" != "latest" ] \
        && [[ ! "$target_ver" =~ ^v?[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
        echo -e "${RED}[错误] 版本号必须是 vX.Y.Z 或 X.Y.Z${NC}"
        return 1
    fi

    echo -e "${BLUE}[1/3] 正在拉取 SubHub 单文件独立二进制 (${BIN_ARCH})...${NC}"
    mkdir -p "$INSTALL_DIR/config" /usr/local/bin

    local release_tag="latest"
    local download_url="https://github.com/wm1634208243/sub-hub/releases/latest/download/subhub-${BIN_ARCH}"
    if [ -n "$target_ver" ] && [ "$target_ver" != "latest" ]; then
        release_tag="v${target_ver#v}"
        download_url="https://github.com/wm1634208243/sub-hub/releases/download/${release_tag}/subhub-${BIN_ARCH}"
    fi

    echo -e "${YELLOW}下载源: $download_url${NC}"
    local download_success=0
    if curl -fSL --connect-timeout 10 "$download_url" -o "$BIN_PATH.tmp" 2>/dev/null \
        && curl -fSL --connect-timeout 10 "${download_url}.sha256" -o "$BIN_PATH.sha256" 2>/dev/null; then
        local expected_hash actual_hash
        expected_hash=$(awk '{print $1}' "$BIN_PATH.sha256")
        if command -v sha256sum >/dev/null 2>&1; then
            actual_hash=$(sha256sum "$BIN_PATH.tmp" | awk '{print $1}')
        else
            actual_hash=$(shasum -a 256 "$BIN_PATH.tmp" | awk '{print $1}')
        fi
        if valid_sha256 "$expected_hash" && [ "$actual_hash" = "$expected_hash" ]; then
            chmod 0755 "$BIN_PATH.tmp"
            mv "$BIN_PATH.tmp" "$BIN_PATH"
            download_success=1
        else
            echo -e "${RED}[错误] 发布包 SHA-256 校验失败，拒绝安装。${NC}"
        fi
    fi
    rm -f "$BIN_PATH.tmp" "$BIN_PATH.sha256"

    if [ "$download_success" -eq 0 ]; then
        echo -e "${YELLOW}正在通过 Rust 工具链从源码构建（耗时取决于服务器性能）...${NC}"
        ensure_build_tools

        if ! command -v cargo &> /dev/null && [ ! -f "$HOME/.cargo/bin/cargo" ]; then
            echo -e "${YELLOW}正在安装轻量 Rust 编译环境...${NC}"
            curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable --profile minimal
        fi

        export PATH="$HOME/.cargo/bin:$PATH"
        if command -v cargo &> /dev/null; then
            local build_root build_source
            build_root=$(mktemp -d)
            build_source="$build_root/source"
            if [ "$release_tag" = "latest" ]; then
                local latest_release_url
                latest_release_url=$(curl -fsSL -o /dev/null -w '%{url_effective}' \
                    https://github.com/wm1634208243/sub-hub/releases/latest) || true
                release_tag="${latest_release_url##*/}"
                if [[ ! "$release_tag" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
                    rm -rf "$build_root"
                    echo -e "${RED}[错误] 无法确定最新稳定版标签，拒绝从开发分支构建。${NC}"
                    return 1
                fi
            fi
            local clone_args=(--depth 1 --branch "$release_tag")
            if ! git clone "${clone_args[@]}" "$REPO_URL" "$build_source"; then
                rm -rf "$build_root"
                echo -e "${RED}[错误] 无法拉取 SubHub 源码！${NC}"
                return 1
            fi
            if ! cargo build --release --locked --manifest-path "$build_source/Cargo.toml"; then
                rm -rf "$build_root"
                echo -e "${RED}[错误] SubHub 源码编译失败！${NC}"
                return 1
            fi
            install -m 0755 "$build_source/target/release/subhub" "$BIN_PATH.tmp"
            mv "$BIN_PATH.tmp" "$BIN_PATH"
            rm -rf "$build_root"
            echo -e "${GREEN}本地编译成功完成！${NC}"
        else
            echo -e "${RED}[错误] 无法获取或构建 SubHub 二进制！${NC}"
            exit 1
        fi
    fi

    echo -e "${GREEN}SubHub 核心程序已就绪！${NC}"
}

ensure_service_user() {
    if id -u subhub >/dev/null 2>&1; then
        return
    fi
    if command -v useradd >/dev/null 2>&1; then
        useradd --system --home-dir "$INSTALL_DIR" --shell /usr/sbin/nologin subhub
    elif command -v adduser >/dev/null 2>&1; then
        adduser -S -D -H -h "$INSTALL_DIR" subhub
    else
        echo -e "${RED}[错误] 系统缺少 useradd/adduser，无法创建低权限服务账号。${NC}"
        return 1
    fi
}

# Rust 原生部署主流程
install_native_mode() {
    print_banner
    check_root
    if ! command -v systemctl >/dev/null 2>&1; then
        echo -e "${RED}[错误] 原生安装仅支持 systemd；当前系统请使用 Docker 部署。${NC}"
        return 1
    fi
    detect_os
    validate_native_platform "$OS" "$BIN_ARCH" || return 1

    echo -e "\n${BLUE}[1/4] 检测系统架构与环境 (${OS} / ${ARCH})...${NC}"
    echo -e "${GREEN}系统检测通过，SubHub 将以低权限账号和 Rust 单二进制部署。${NC}"

    echo -e "\n${BLUE}[2/4] 配置 SubHub 外部访问端口...${NC}"
    read -r -p "请输入 SubHub 外部访问端口 (默认: 3000): " custom_port
    PORT=${custom_port:-$DEFAULT_PORT}
    if [[ ! "$PORT" =~ ^[0-9]+$ ]] || [ "$PORT" -lt 1 ] || [ "$PORT" -gt 65535 ]; then
        echo -e "${RED}[错误] 端口必须是 1 到 65535 之间的整数。${NC}"
        return 1
    fi
    ADMIN_PASSWORD=$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n')

    echo -e "\n${BLUE}[3/4] 下载并安装 SubHub 单二进制...${NC}"
    download_rust_binary "latest"

    echo -e "\n${BLUE}[4/4] 配置 Systemd 守护进程与开机自启...${NC}"

    ensure_service_user
    install -d -m 0700 -o subhub -g subhub "$INSTALL_DIR/config"
    chown -R subhub:subhub "$INSTALL_DIR/config"
    chmod -R go-rwx "$INSTALL_DIR/config"
    umask 077
    cat <<EOF > "$ENV_FILE"
SUBHUB_ADMIN_PASSWORD=$ADMIN_PASSWORD
SUBHUB_ALLOW_REGISTRATION=false
EOF

    cat <<EOF > "$SERVICE_FILE"
[Unit]
Description=SubHub High-Performance Subscription Aggregator (Rust Native)
Documentation=https://github.com/wm1634208243/sub-hub
After=network.target

[Service]
Type=simple
User=subhub
Group=subhub
WorkingDirectory=$INSTALL_DIR
EnvironmentFile=$ENV_FILE
ExecStart=$BIN_PATH --host 127.0.0.1 --port $PORT --trust-proxy --config-dir $INSTALL_DIR/config
UMask=0077
Restart=always
RestartSec=3
LimitNOFILE=65535
NoNewPrivileges=true
PrivateTmp=true
PrivateDevices=true
ProtectHome=true
ProtectSystem=strict
ReadWritePaths=$INSTALL_DIR/config
RestrictSUIDSGID=true

[Install]
WantedBy=multi-user.target
EOF

    echo "systemd" > "$MODE_FILE"

    if command -v systemctl &> /dev/null; then
        systemctl daemon-reload
        systemctl enable subhub
        if ! systemctl restart subhub \
            || ! systemctl is-active --quiet subhub \
            || ! sleep 2 \
            || ! systemctl is-active --quiet subhub; then
            echo -e "${RED}[错误] SubHub 服务启动失败，请运行 journalctl -u subhub 查看原因。${NC}"
            return 1
        fi
    else
        echo -e "${RED}[错误] 当前系统没有 systemd，请使用 Docker 部署。${NC}"
        return 1
    fi

    echo -e "\n${GREEN}================================================================${NC}"
    echo -e "${GREEN}🎉 SubHub 已成功部署并已开机自启！${NC}"
    echo -e "运行方式: ${BOLD}Rust 单二进制进程${NC}"
    echo -e "本机管理端: ${BOLD}http://127.0.0.1:${PORT}${NC}"
    echo -e "公网访问: 请配置 Caddy/Nginx HTTPS 反向代理到上述地址"
    echo -e "👤 默认初始账号: ${BOLD}admin${NC}"
    echo -e "🔑 首次安装初始密码: ${BOLD}${ADMIN_PASSWORD}${NC} (仅新建数据目录时生效，请立即修改)"
    echo -e "📁 配置与数据目录: ${INSTALL_DIR}/config"
    echo -e "⚙️ 服务管理命令: ${BOLD}systemctl {start|stop|restart|status} subhub${NC}"
    echo -e "${GREEN}================================================================${NC}"
}

# 安全更新：二进制原子替换，启动失败时自动回滚
update_subhub() {
    check_root
    local target_ver="${1:-latest}"

    if ! command -v systemctl >/dev/null 2>&1 || [ ! -f "$SERVICE_FILE" ]; then
        echo -e "${RED}[错误] 未检测到 Systemd 部署，请先完成原生安装。${NC}"
        return 1
    fi
    if [ ! -x "$BIN_PATH" ]; then
        echo -e "${RED}[错误] 当前 SubHub 二进制不存在或不可执行，无法执行安全更新。${NC}"
        return 1
    fi

    local rollback_path="$BIN_PATH.rollback"
    install -m 0755 "$BIN_PATH" "$rollback_path"

    echo -e "\n${YELLOW}================================================================${NC}"
    echo -e "${YELLOW}🚀 正在执行 SubHub 安全更新...${NC}"
    echo -e "${YELLOW}================================================================${NC}"

    if ! download_rust_binary "$target_ver"; then
        rm -f "$rollback_path"
        echo -e "${RED}[错误] 新版本获取失败，当前运行版本未变更。${NC}"
        return 1
    fi

    echo -e "${BLUE}[2/3] 正在重启并验证 Systemd 服务...${NC}"
    systemctl daemon-reload
    if systemctl restart subhub \
        && systemctl is-active --quiet subhub \
        && sleep 2 \
        && systemctl is-active --quiet subhub; then
        rm -f "$rollback_path"
        echo -e "${GREEN}Systemd 服务已使用新版本正常启动。${NC}"
    else
        echo -e "${RED}[错误] 新版本启动失败，正在恢复上一版本...${NC}"
        mv "$rollback_path" "$BIN_PATH"
        if systemctl restart subhub \
            && systemctl is-active --quiet subhub \
            && sleep 2 \
            && systemctl is-active --quiet subhub; then
            echo -e "${YELLOW}已恢复上一版本，服务现已重新运行。${NC}"
        else
            echo -e "${RED}[严重] 已恢复上一版本二进制，但服务仍未启动；请立即检查 journalctl -u subhub。${NC}"
        fi
        return 1
    fi

    echo -e "\n${GREEN}SubHub 已完成升级；配置必须符合当前 schemaVersion，不执行旧数据迁移。${NC}"
}

# 彻底卸载
uninstall_subhub() {
    check_root
    read -r -p "⚠️ 确定要彻底卸载 SubHub 吗？(所有用户与配置数据将被清除) [y/N]: " confirm
    if [[ "$confirm" =~ ^[yY]$ ]]; then
        echo -e "${YELLOW}正在停止并移除服务...${NC}"
        if [ -f "$SERVICE_FILE" ]; then
            systemctl stop subhub 2>/dev/null || true
            systemctl disable subhub 2>/dev/null || true
            rm -f "$SERVICE_FILE"
            rm -f "$ENV_FILE"
            systemctl daemon-reload 2>/dev/null || true
        fi
        rm -f "$BIN_PATH"
        rm -rf "$INSTALL_DIR"
        echo -e "${GREEN}SubHub 已彻底卸载并清理完成。${NC}"
    fi
}

# 交互式主菜单
show_menu() {
    while true; do
        print_banner
        local status_text="${RED}未安装${NC}"

        if [ -f "$SERVICE_FILE" ]; then
            if systemctl is-active --quiet subhub 2>/dev/null; then
                status_text="${GREEN}运行中 (Rust 原生进程)${NC}"
            else
                status_text="${YELLOW}服务已停止 (Systemd)${NC}"
            fi
        fi

        echo -e "当前运行状态: $status_text"
        echo -e "----------------------------------------------------------------"
        echo -e " ${BOLD}1.${NC} 🚀 安装 / 部署 SubHub (${GREEN}Rust 单二进制${NC})"
        echo -e " ${BOLD}2.${NC} ⚡ 安全更新 (${YELLOW}原子替换 / 启动失败自动回滚${NC})"
        echo -e " ${BOLD}3.${NC} 🔄 重启 SubHub 服务"
        echo -e " ${BOLD}4.${NC} 🛑 停止 SubHub 服务"
        echo -e " ${BOLD}5.${NC} ▶️  启动 SubHub 服务"
        echo -e " ${BOLD}6.${NC} 📋 查看实时运行日志"
        echo -e " ${BOLD}7.${NC} 🗑️  彻底卸载 SubHub"
        echo -e " ${BOLD}0.${NC} 退出脚本"
        echo -e "----------------------------------------------------------------"
        read -r -p "请输入选项 [0-7]: " menu_choice

        case "$menu_choice" in
            1) install_native_mode ;;
            2) update_subhub ;;
            3) systemctl restart subhub && echo -e "${GREEN}服务已重启！${NC}" ;;
            4) systemctl stop subhub && echo -e "${YELLOW}服务已停止！${NC}" ;;
            5) systemctl start subhub && echo -e "${GREEN}服务已启动！${NC}" ;;
            6) journalctl -u subhub -f -n 50 ;;
            7) uninstall_subhub ;;
            0) exit 0 ;;
            *) echo -e "${RED}无效选项，请重新输入！${NC}" ;;
        esac
        echo -e "\n按任意键返回主菜单..."
        read -n 1 -s -r
    done
}

main() {
    case "${1:-}" in
        install) install_native_mode ;;
        update) update_subhub "${2:-latest}" ;;
        restart) systemctl restart subhub ;;
        stop) systemctl stop subhub ;;
        start) systemctl start subhub ;;
        status) systemctl status subhub ;;
        logs) journalctl -u subhub -f -n 50 ;;
        uninstall) uninstall_subhub ;;
        *) show_menu ;;
    esac
}

if [[ "${BASH_SOURCE[0]}" == "$0" ]]; then
    main "$@"
fi
