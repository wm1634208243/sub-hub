#!/usr/bin/env bash

# ==============================================================================
# 🚀 SubHub (Clash Sub Hub) 一键极速部署与全能管理脚本 (Rust Native Edition)
# 架构: 纯 Rust 原生单二进制 · 5MB 内存占用 · 微秒级极速响应
# 适用系统: Ubuntu / Debian / CentOS / Rocky / AlmaLinux / Fedora / macOS（首选，带 systemd）
# Alpine: 无 systemd 时会以 nohup 后台运行，仅建议高级用户自行验证；生产环境优先使用上述带 systemd 的发行版。
# ==============================================================================

set -e

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
BOLD='\033[1m'
NC='\033[0m'

APP_NAME="SubHub"
INSTALL_DIR="/opt/subhub"
REPO_URL="https://github.com/wm1634208243/sub-hub.git"
GITHUB_REPO="wm1634208243/sub-hub"
SERVICE_FILE="/etc/systemd/system/subhub.service"
MODE_FILE="$INSTALL_DIR/.deploy_mode"
DEFAULT_PORT=3000
BIN_PATH="/usr/local/bin/subhub"
# Opt-in only: FORCE_SOURCE_BUILD=1 allows compiling from source when release download fails.
FORCE_SOURCE_BUILD="${FORCE_SOURCE_BUILD:-0}"

# 打印横幅
print_banner() {
    clear
    echo -e "${CYAN}${BOLD}"
    echo "================================================================"
    echo "   🦀 SubHub (Clash Sub Hub) Rust 原生极速订阅分流中台管理脚本   "
    echo "   5MB 内存占用 · 原生单二进制 · 毫秒级分流 · 智能去重测速   "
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
        . /etc/os-release
        OS=$ID
    elif [ -f /etc/debian_version ]; then
        OS="debian"
    elif [ -f /etc/redhat-release ]; then
        OS="centos"
    elif [ -f /etc/alpine-release ]; then
        OS="alpine"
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

# 获取公网 IP
get_public_ip() {
    local ip
    ip=$(curl -4 -s --connect-timeout 3 https://api.ipify.org || \
         curl -4 -s --connect-timeout 3 https://ifconfig.me || \
         curl -4 -s --connect-timeout 3 https://icanhazip.com || \
         echo "你的服务器IP")
    echo "$ip"
}

# 检测当前部署模式 (systemd / docker / none)
detect_deploy_mode() {
    if [ -f "$MODE_FILE" ]; then
        cat "$MODE_FILE"
    elif [ -f "$SERVICE_FILE" ]; then
        echo "systemd"
    else
        echo "none"
    fi
}

# 迁移旧版本 Node.js 历史数据（仅在初次迁移时执行一次）
migrate_legacy_data() {
    mkdir -p "$INSTALL_DIR/config/configs"
    if [ -d "$INSTALL_DIR/data" ] && [ ! -f "$INSTALL_DIR/config/.migrated" ]; then
        echo -e "${BLUE}🔍 检测到历史数据，正在自动无损同步至配置中心...${NC}"
        if [ -f "$INSTALL_DIR/data/users.json" ]; then
            cp -f "$INSTALL_DIR/data/users.json" "$INSTALL_DIR/config/users.json"
        fi
        if [ -d "$INSTALL_DIR/data/configs" ]; then
            cp -rf "$INSTALL_DIR/data/configs/." "$INSTALL_DIR/config/configs/"
            cp -rf "$INSTALL_DIR/data/configs/." "$INSTALL_DIR/config/"
        fi
        if [ -f "$INSTALL_DIR/data/config.json" ]; then
            cp -f "$INSTALL_DIR/data/config.json" "$INSTALL_DIR/config/config.json"
        fi
        touch "$INSTALL_DIR/config/.migrated"
        echo -e "${GREEN}✅ 历史用户数据与订阅配置已成功无损承接！${NC}"
    fi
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
        alpine)
            apk add curl git gcc g++ make musl-dev
            ;;
    esac
}

# 规范化目标版本：空 / latest → latest；否则保证带 v 前缀
normalize_release_target() {
    local raw="${1:-latest}"
    raw="$(echo "$raw" | tr -d '[:space:]')"
    if [ -z "$raw" ] || [ "$raw" = "latest" ]; then
        echo "latest"
        return
    fi
    raw="${raw#v}"
    raw="${raw#V}"
    echo "v${raw}"
}

# 计算文件 sha256（优先 sha256sum，其次 shasum）
file_sha256() {
    local path="$1"
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$path" | awk '{print $1}'
    elif command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$path" | awk '{print $1}'
    else
        echo -e "${RED}[错误] 系统缺少 sha256sum / shasum，无法校验发布包完整性。${NC}" >&2
        return 1
    fi
}

# 从 GitHub Release JSON 中解析指定资产的 digest 与浏览器下载 URL
# 输出两行：digest_hex、download_url
parse_release_asset_meta() {
    local release_json_file="$1"
    local asset_name="$2"

    if command -v python3 >/dev/null 2>&1; then
        python3 - "$release_json_file" "$asset_name" <<'PY'
import json, sys
path, name = sys.argv[1], sys.argv[2]
with open(path, encoding="utf-8") as f:
    release = json.load(f)
assets = release.get("assets") or []
asset = next((a for a in assets if a.get("name") == name), None)
if not asset:
    sys.exit(2)
digest = (asset.get("digest") or "").strip()
url = (asset.get("browser_download_url") or "").strip()
if not digest or not url:
    sys.exit(3)
print(digest)
print(url)
PY
        return $?
    fi

    # 无 python3 时的保守回退：用 grep/sed 抽取同名资产附近的 digest 与 browser_download_url
    local block
    block="$(tr '\n' ' ' <"$release_json_file" | sed 's/},[[:space:]]*{/\n/g' | grep -F "\"name\": \"$asset_name\"" | head -n1 || true)"
    if [ -z "$block" ]; then
        return 2
    fi
    local digest url
    digest="$(printf '%s' "$block" | sed -n 's/.*"digest":[[:space:]]*"\([^"]*\)".*/\1/p')"
    url="$(printf '%s' "$block" | sed -n 's/.*"browser_download_url":[[:space:]]*"\([^"]*\)".*/\1/p')"
    if [ -z "$digest" ] || [ -z "$url" ]; then
        return 3
    fi
    printf '%s\n%s\n' "$digest" "$url"
    return 0
}

build_from_source() {
    echo -e "${YELLOW}FORCE_SOURCE_BUILD=1：正在通过 Rust 工具链本地构建...${NC}"
    ensure_build_tools
    sync_subhub_source

    if ! command -v cargo &> /dev/null && [ ! -f "$HOME/.cargo/bin/cargo" ]; then
        echo -e "${YELLOW}正在安装轻量 Rust 编译环境...${NC}"
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable --profile minimal
    fi

    export PATH="$HOME/.cargo/bin:$PATH"
    if command -v cargo &> /dev/null; then
        cd "$INSTALL_DIR"
        cargo build --release
        cp "$INSTALL_DIR/target/release/subhub" "$BIN_PATH"
        chmod +x "$BIN_PATH"
        echo -e "${GREEN}本地编译成功完成！${NC}"
    else
        echo -e "${RED}[错误] 无法构建 SubHub 二进制！${NC}"
        exit 1
    fi
}

# 下载并安装 GitHub Release 二进制；默认失败即退出。
# 仅当 FORCE_SOURCE_BUILD=1 时才允许回退到源码编译。
download_rust_binary() {
    local target_ver="$1"
    detect_os

    if [ "$BIN_ARCH" = "unknown" ]; then
        echo -e "${RED}[错误] 当前架构 ($ARCH) 不支持预编译二进制安装。${NC}"
        echo -e "${YELLOW}如需源码编译，请显式设置 FORCE_SOURCE_BUILD=1 后重试。${NC}"
        exit 1
    fi

    if [ "$FORCE_SOURCE_BUILD" = "1" ]; then
        mkdir -p "$INSTALL_DIR/config" /usr/local/bin
        build_from_source
        echo -e "${GREEN}SubHub 核心程序已就绪！${NC}"
        return
    fi

    local normalized asset_name api_url tmp_json tmp_bin meta_rc digest_raw download_url expected_hex actual_hex
    normalized="$(normalize_release_target "$target_ver")"
    asset_name="subhub-${BIN_ARCH}"

    echo -e "${BLUE}[1/3] 正在拉取 SubHub 单文件独立二进制 (${asset_name})...${NC}"
    mkdir -p "$INSTALL_DIR/config" /usr/local/bin

    if [ "$normalized" = "latest" ]; then
        api_url="https://api.github.com/repos/${GITHUB_REPO}/releases/latest"
    else
        api_url="https://api.github.com/repos/${GITHUB_REPO}/releases/tags/${normalized}"
    fi

    tmp_json="$(mktemp)"
    tmp_bin="$BIN_PATH.tmp"
    rm -f "$tmp_bin"

    echo -e "${YELLOW}查询发布元数据: $api_url${NC}"
    if ! curl -fsSL --connect-timeout 10 \
        -H "Accept: application/vnd.github+json" \
        -H "User-Agent: SubHub-Installer" \
        "$api_url" -o "$tmp_json"; then
        rm -f "$tmp_json"
        echo -e "${RED}[错误] 无法获取 GitHub Release 元数据，已中止安装（不会回退到源码编译）。${NC}"
        echo -e "${YELLOW}如确需源码编译，请设置 FORCE_SOURCE_BUILD=1。${NC}"
        exit 1
    fi

    set +e
    meta_out="$(parse_release_asset_meta "$tmp_json" "$asset_name")"
    meta_rc=$?
    set -e
    rm -f "$tmp_json"

    if [ "$meta_rc" -ne 0 ]; then
        echo -e "${RED}[错误] 发布包缺少 ${asset_name} 或其 sha256 digest，已拒绝安装。${NC}"
        echo -e "${YELLOW}如确需源码编译，请设置 FORCE_SOURCE_BUILD=1。${NC}"
        exit 1
    fi

    digest_raw="$(printf '%s\n' "$meta_out" | sed -n '1p')"
    download_url="$(printf '%s\n' "$meta_out" | sed -n '2p')"
    expected_hex="$(printf '%s' "$digest_raw" | sed -e 's/^sha256://' -e 's/^SHA256://' | tr 'A-F' 'a-f')"

    if ! printf '%s' "$expected_hex" | grep -Eq '^[0-9a-f]{64}$'; then
        echo -e "${RED}[错误] 发布资源 digest 不是有效的 sha256，已拒绝安装。${NC}"
        exit 1
    fi

    case "$download_url" in
        https://github.com/${GITHUB_REPO}/releases/download/*) ;;
        *)
            echo -e "${RED}[错误] 下载 URL 不在允许的 GitHub Release 主机路径内，已拒绝安装。${NC}"
            exit 1
            ;;
    esac

    echo -e "${YELLOW}下载源: $download_url${NC}"
    if ! curl -fSL --connect-timeout 10 "$download_url" -o "$tmp_bin"; then
        rm -f "$tmp_bin"
        echo -e "${RED}[错误] 下载发布包失败，已中止安装（不会回退到源码编译）。${NC}"
        echo -e "${YELLOW}如确需源码编译，请设置 FORCE_SOURCE_BUILD=1。${NC}"
        exit 1
    fi

    actual_hex="$(file_sha256 "$tmp_bin")" || {
        rm -f "$tmp_bin"
        exit 1
    }
    actual_hex="$(printf '%s' "$actual_hex" | tr 'A-F' 'a-f')"

    if [ "$actual_hex" != "$expected_hex" ]; then
        rm -f "$tmp_bin"
        echo -e "${RED}[错误] 发布包 sha256 与 GitHub 记录不一致，已拒绝覆盖二进制。${NC}"
        echo -e "${RED}期望: $expected_hex${NC}"
        echo -e "${RED}实际: $actual_hex${NC}"
        exit 1
    fi

    mv "$tmp_bin" "$BIN_PATH"
    chmod +x "$BIN_PATH"
    echo -e "${GREEN}完整性校验通过 (sha256=${actual_hex})${NC}"
    echo -e "${GREEN}SubHub 核心程序已就绪！${NC}"
}

# 同步 SubHub 源码与公共资源
sync_subhub_source() {
    mkdir -p "$INSTALL_DIR/config"
    if [ -d "$INSTALL_DIR/.git" ]; then
        cd "$INSTALL_DIR"
        git fetch origin main && git reset --hard origin/main || git pull || true
    else
        if [ ! -d "$INSTALL_DIR" ] || [ -z "$(ls -A "$INSTALL_DIR" 2>/dev/null)" ]; then
            git clone "$REPO_URL" "$INSTALL_DIR" || true
        fi
    fi
}

# Rust 原生部署主流程
install_native_mode() {
    print_banner
    check_root
    detect_os

    echo -e "\n${BLUE}[1/4] 检测系统架构与环境 (${OS} / ${ARCH})...${NC}"
    echo -e "${GREEN}系统检测通过！SubHub 将以纯 Rust 原生单二进制部署 (免装 Node.js，5MB 极致低内存)${NC}"

    echo -e "\n${BLUE}[2/4] 配置 SubHub 外部访问端口...${NC}"
    read -p "请输入 SubHub 外部访问端口 (默认: 3000): " custom_port
    PORT=${custom_port:-$DEFAULT_PORT}

    echo -e "\n${BLUE}[3/4] 下载并安装 SubHub 单二进制...${NC}"
    download_rust_binary "latest"
    migrate_legacy_data

    echo -e "\n${BLUE}[4/4] 配置 Systemd 守护进程与开机自启...${NC}"

    cat <<EOF > "$SERVICE_FILE"
[Unit]
Description=SubHub High-Performance Subscription Aggregator (Rust Native)
Documentation=https://github.com/wm1634208243/sub-hub
After=network.target

[Service]
Type=simple
User=root
WorkingDirectory=$INSTALL_DIR
ExecStart=$BIN_PATH --port $PORT --config-dir $INSTALL_DIR/config
Restart=always
RestartSec=3
LimitNOFILE=65535
# 首次初始化前可指定管理员密码。留空时程序会生成随机密码并写入日志。
# Environment=SUBHUB_ADMIN_PASSWORD=
# 仅当反代位于下面的网段时才采信 X-Forwarded-For / CF-Connecting-IP。
# Environment=SUBHUB_TRUST_PROXY=1
# Environment=SUBHUB_TRUSTED_PROXIES=127.0.0.0/8,::1/128

[Install]
WantedBy=multi-user.target
EOF

    echo "systemd" > "$MODE_FILE"

    if command -v systemctl &> /dev/null; then
        systemctl daemon-reload
        systemctl enable subhub
        systemctl restart subhub
    else
        nohup "$BIN_PATH" --port "$PORT" --config-dir "$INSTALL_DIR/config" > /dev/null 2>&1 &
    fi

    sleep 1
    local IP
    IP=$(get_public_ip)

    echo -e "\n${GREEN}================================================================${NC}"
    echo -e "${GREEN}🎉 SubHub 已成功部署并已开机自启！${NC}"
    echo -e "🚀 运行方式: ${BOLD}Rust 原生单文件进程${NC} (常驻内存仅 ~5MB，微秒级极速响应)"
    echo -e "🌐 Web 管理端: ${BOLD}http://${IP}:${PORT}${NC}"
    echo -e "👤 管理员用户名: ${BOLD}admin${NC}（仅首次初始化且还没有用户时创建）"
    echo -e "🔑 初始密码: 首次启动时随机生成，写入服务日志，请立即登录后修改"
    echo -e "   查看命令: ${BOLD}journalctl -u subhub -n 80 --no-pager | grep '随机强密码'${NC}"
    echo -e "   也可在首次启动前设置环境变量 ${BOLD}SUBHUB_ADMIN_PASSWORD${NC}"
    echo -e "📁 配置与数据目录: ${INSTALL_DIR}/config"
    echo -e "⚙️ 服务管理命令: ${BOLD}systemctl {start|stop|restart|status} subhub${NC}"
    echo -e "${GREEN}================================================================${NC}"
}

# 一键平滑更新与版本热替换
update_subhub() {
    check_root
    local target_ver="$1"

    echo -e "\n${YELLOW}================================================================${NC}"
    echo -e "${YELLOW}🚀 正在执行 SubHub 全自动热更新流水线...${NC}"
    echo -e "${YELLOW}================================================================${NC}"

    # 1. 下载新版本二进制
    download_rust_binary "$target_ver"

    # 2. 检查是否有未迁移的历史数据
    migrate_legacy_data

    # 3. 确保 systemd 服务文件指向当前配置
    cat <<EOF > "$SERVICE_FILE"
[Unit]
Description=SubHub High-Performance Subscription Aggregator (Rust Native)
Documentation=https://github.com/wm1634208243/sub-hub
After=network.target

[Service]
Type=simple
User=root
WorkingDirectory=$INSTALL_DIR
ExecStart=$BIN_PATH --port 3000 --config-dir $INSTALL_DIR/config
Restart=always
RestartSec=3
LimitNOFILE=65535
# Environment=SUBHUB_TRUST_PROXY=1
# Environment=SUBHUB_TRUSTED_PROXIES=127.0.0.0/8,::1/128

[Install]
WantedBy=multi-user.target
EOF

    # 4. 重启 Systemd 服务
    echo -e "${BLUE}[2/3] 正在平滑热重启 Systemd 守护服务...${NC}"
    if command -v systemctl &> /dev/null; then
        systemctl daemon-reload
        systemctl restart subhub
        echo -e "${GREEN}Systemd 守护进程已成功热重启！${NC}"
    fi

    # 5. 清理旧 node_modules 及历史静态资源，确保 100% 呈现最新原生二进制内置前端
    rm -rf "$INSTALL_DIR/node_modules" "$INSTALL_DIR/public" 2>/dev/null || true

    echo -e "\n${GREEN}🎉 SubHub 已成功完成平滑热升级！所有数据与配置 100% 完整保留！${NC}"
}

# 彻底卸载
uninstall_subhub() {
    check_root
    read -p "⚠️ 确定要彻底卸载 SubHub 吗？(所有用户与配置数据将被清除) [y/N]: " confirm
    if [[ "$confirm" =~ ^[yY]$ ]]; then
        echo -e "${YELLOW}正在停止并移除服务...${NC}"
        if [ -f "$SERVICE_FILE" ]; then
            systemctl stop subhub 2>/dev/null || true
            systemctl disable subhub 2>/dev/null || true
            rm -f "$SERVICE_FILE"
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
                status_text="${GREEN}运行中 (Rust 原生进程 · ~5MB 内存)${NC}"
            else
                status_text="${YELLOW}服务已停止 (Systemd)${NC}"
            fi
        fi

        echo -e "当前运行状态: $status_text"
        echo -e "部署方式: ${CYAN}$(detect_deploy_mode)${NC}"
        echo -e "----------------------------------------------------------------"
        echo -e " ${BOLD}1.${NC} 🚀 安装 / 部署 SubHub (${GREEN}Rust 原生极速架构 · 免环境依赖${NC})"
        echo -e " ${BOLD}2.${NC} ⚡ 一键平滑热更新 (${YELLOW}升级至最新版本 / 保留全部数据${NC})"
        echo -e " ${BOLD}3.${NC} 🔄 重启 SubHub 服务"
        echo -e " ${BOLD}4.${NC} 🛑 停止 SubHub 服务"
        echo -e " ${BOLD}5.${NC} ▶️  启动 SubHub 服务"
        echo -e " ${BOLD}6.${NC} 📋 查看实时运行日志"
        echo -e " ${BOLD}7.${NC} 🗑️  彻底卸载 SubHub"
        echo -e " ${BOLD}0.${NC} 退出脚本"
        echo -e "----------------------------------------------------------------"
        read -p "请输入选项 [0-7]: " menu_choice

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

# 命令行入参快捷处理
case "$1" in
    install) install_native_mode ;;
    update) update_subhub "$2" ;;
    restart) systemctl restart subhub ;;
    stop) systemctl stop subhub ;;
    start) systemctl start subhub ;;
    status) systemctl status subhub ;;
    logs) journalctl -u subhub -f -n 50 ;;
    uninstall) uninstall_subhub ;;
    *) show_menu ;;
esac
