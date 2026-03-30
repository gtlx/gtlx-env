#!/bin/bash

# ===============================================
#   一键开发环境管理器（终极版）
#   支持：Rust、Go、Node.js、Python、Java JDK、Android NDK
#   功能：安装、验证、修复、导出、清理、重装
#   作者：AI助手
#   用途：个人开发 / 团队部署 / CI/CD 初始化
#   使用：bash install-debian-pro.sh
# ===============================================

set -euo pipefail  # 严格模式

# 加载已有环境变量
if [[ -f "$HOME/.bashrc" ]]; then
    source "$HOME/.bashrc" 2>/dev/null || true
fi

# 补充常见路径
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$HOME/.nvm/versions/node/v20.19.0/bin:/usr/local/go/bin:$PATH"

# 常量定义
NDK_VERSION="25.2.9519653"
ANDROID_SDK_URL="https://dl.google.com/android/repository/commandlinetools-linux-11076708_latest.zip"
ANDROID_SDK_ROOT="$HOME/android-sdk"
NDK_CLANG_NAME="aarch64-linux-android24-clang"

get_ndk_path() {
    echo "$ANDROID_SDK_ROOT/ndk/${NDK_VERSION}/toolchains/llvm/prebuilt/linux-x86_64/bin/${NDK_CLANG_NAME}"
}

get_ndk_dir() {
    echo "$ANDROID_SDK_ROOT/ndk/${NDK_VERSION}"
}

get_android_home() {
    echo "$ANDROID_SDK_ROOT"
}

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
PURPLE='\033[0;35m'
NC='\033[0m' # No Color

# 日志函数
log() { echo -e "${BLUE}[*]${NC} $1"; }
success() { echo -e "${GREEN}[✓]${NC} $1"; }
warning() { echo -e "${YELLOW}[!]${NC} $1"; }
error() { echo -e "${RED}[✗]${NC} $1"; exit 1; }

# 检测系统
detect_os() {
    if [[ -f /etc/os-release ]]; then
        . /etc/os-release
        if [[ "$ID" != "debian" && "$ID" != "ubuntu" ]]; then
            error "本脚本仅支持 Debian/Ubuntu 系统。当前系统：$ID"
        fi
        success "检测到系统：$NAME ($VERSION)"
    else
        error "无法识别系统版本。"
    fi
}

# 检查并安装系统依赖
check_system_deps() {
    log "检查系统依赖：unzip, curl, wget, bash..."
    DEPS=("unzip" "curl" "wget" "bash")
    MISSING=()
    for dep in "${DEPS[@]}"; do
        if ! command -v "$dep" &> /dev/null; then
            MISSING+=("$dep")
        fi
    done
    if [[ ${#MISSING[@]} -gt 0 ]]; then
        log "缺少依赖: ${MISSING[*]}"
        sudo apt update && sudo apt install -y "${MISSING[@]}"
        success "系统依赖安装完成"
    else
        success "所有系统依赖已安装"
    fi
}

# 进度动画
show_spinner() {
    local pid=$1
    local delay=0.1
    local spinstr='|/-\'
    while kill -0 "$pid" 2>/dev/null; do
        local temp=${spinstr#?}
        printf "\r[%c] " "$spinstr"
        local spinstr=$temp
        sleep $delay
    done
    printf "\r[✓] "
}

# 检测网络环境
check_network() {
    log "正在检测网络环境..."
    
    local test_urls=(
        "https://www.google.com:443"
        "https://github.com:443"
        "https://dl.google.com:443"
    )
    
    local mirror_urls=(
        "https://mirrors.ustc.edu.cn:443"
        "https://mirrors.aliyun.com:443"
        "https://npmmirror.com:443"
    )
    
    local accessible=0
    local mirror_accessible=0
    
    printf "  ["
    for url in "${test_urls[@]}"; do
        if curl --silent --connect-timeout 3 --head "$url" > /dev/null 2>&1; then
            printf "${GREEN}●${NC}"
            ((accessible++)) || true
        else
            printf "${RED}○${NC}"
        fi
    done
    printf "]"
    echo
    
    if [[ $accessible -ge 1 ]]; then
        success "网络环境正常（可访问国际网络）"
        return 0
    fi
    
    printf "  镜像源 ["
    for url in "${mirror_urls[@]}"; do
        if curl --silent --connect-timeout 3 --head "$url" > /dev/null 2>&1; then
            printf "${GREEN}●${NC}"
            ((mirror_accessible++)) || true
        else
            printf "${RED}○${NC}"
        fi
    done
    printf "]"
    echo
    
    if [[ $mirror_accessible -ge 1 ]]; then
        success "网络环境正常（可访问镜像源）"
        return 0
    else
        warning "网络环境较差或无法访问外网"
        return 2
    fi
}

# 一键换源
change_sources() {
    echo
    echo -e "${PURPLE}=============================${NC}"
    echo -e "${PURPLE}  一键换源${NC}"
    echo -e "${PURPLE}=============================${NC}"
    echo "  1) APT 换源（阿里云）"
    echo "  2) APT 换源（清华源）"
    echo "  3) Go 换源（goproxy.cn）"
    echo "  4) NPM 换源（淘宝）"
    echo "  5) pip 换源（清华）"
    echo "  6) Cargo 换源（USTC）"
    echo "  7) Gradle 换源（阿里云）"
    echo "  8) 全部换源"
    echo "  0) 返回"
    echo
    read -p "请选择: " -r source_choice
    echo

    case $source_choice in
        1) change_apt_aliyun ;;
        2) change_apt_tsinghua ;;
        3) change_go_source ;;
        4) change_npm_source ;;
        5) change_pip_source ;;
        6) change_cargo_source ;;
        7) change_gradle_source ;;
        8) change_apt_aliyun && change_go_source && change_npm_source && change_pip_source && change_cargo_source && change_gradle_source ;;
        0) return ;;
        *) error "无效选择" ;;
    esac
}

change_apt_aliyun() {
    log "正在更换 APT 源为阿里云..."
    local version_id=$(grep VERSION_ID /etc/os-release | cut -d= -f2 | tr -d '"')
    sudo cp /etc/apt/sources.list /etc/apt/sources.list.bak
    sudo tee /etc/apt/sources.list > /dev/null << EOF
deb https://mirrors.aliyun.com/debian/ ${version_id} main contrib non-free non-free-firmware
deb-src https://mirrors.aliyun.com/debian/ ${version_id} main contrib non-free non-free-firmware
deb https://mirrors.aliyun.com/debian-security/ ${version_id}-security main contrib non-free non-free-firmware
deb-src https://mirrors.aliyun.com/debian-security/ ${version_id}-security main contrib non-free non-free-firmware
deb https://mirrors.aliyun.com/debian/ ${version_id}-updates main contrib non-free non-free-firmware
deb-src https://mirrors.aliyun.com/debian/ ${version_id}-updates main contrib non-free non-free-firmware
deb https://mirrors.aliyun.com/debian/ ${version_id}-backports main contrib non-free non-free-firmware
deb-src https://mirrors.aliyun.com/debian/ ${version_id}-backports main contrib non-free non-free-firmware
EOF
    sudo apt update -qq
    success "APT 源已更换为阿里云"
}

change_apt_tsinghua() {
    log "正在更换 APT 源为清华源..."
    local version_id=$(grep VERSION_ID /etc/os-release | cut -d= -f2 | tr -d '"')
    sudo cp /etc/apt/sources.list /etc/apt/sources.list.bak
    sudo tee /etc/apt/sources.list > /dev/null << EOF
deb https://mirrors.tuna.tsinghua.edu.cn/debian/ ${version_id} main contrib non-free non-free-firmware
deb-src https://mirrors.tuna.tsinghua.edu.cn/debian/ ${version_id} main contrib non-free non-free-firmware
deb https://mirrors.tuna.tsinghua.edu.cn/debian-security/ ${version_id}-security main contrib non-free non-free-firmware
deb-src https://mirrors.tuna.tsinghua.edu.cn/debian-security/ ${version_id}-security main contrib non-free non-free-firmware
deb https://mirrors.tuna.tsinghua.edu.cn/debian/ ${version_id}-updates main contrib non-free non-free-firmware
deb-src https://mirrors.tuna.tsinghua.edu.cn/debian/ ${version_id}-updates main contrib non-free non-free-firmware
deb https://mirrors.tuna.tsinghua.edu.cn/debian/ ${version_id}-backports main contrib non-free non-free-firmware
deb-src https://mirrors.tuna.tsinghua.edu.cn/debian/ ${version_id}-backports main contrib non-free non-free-firmware
EOF
    sudo apt update -qq
    success "APT 源已更换为清华源"
}

change_go_source() {
    log "正在更换 Go 模块源..."
    export GOPROXY="https://goproxy.cn,direct"
    echo 'export GOPROXY="https://goproxy.cn,direct"' >> ~/.bashrc
    success "Go 模块源已更换为 goproxy.cn"
}

change_npm_source() {
    log "正在更换 NPM 源..."
    if command -v npm &> /dev/null; then
        npm config set registry https://registry.npmmirror.com
        success "NPM 源已更换为淘宝镜像"
    else
        warning "NPM 未安装，跳过"
    fi
}

change_pip_source() {
    log "正在更换 pip 源..."
    mkdir -p ~/.pip
    cat > ~/.pip/pip.conf << 'EOF'
[global]
index-url = https://pypi.tuna.tsinghua.edu.cn/simple
trusted-host = pypi.tuna.tsinghua.edu.cn
EOF
    success "pip 源已更换为清华镜像"
}

change_cargo_source() {
    log "正在更换 Cargo 源..."
    mkdir -p ~/.cargo
    cat > ~/.cargo/config.toml << 'EOF'
[source.crates-io]
replace-with = "ustc"

[source.ustc]
registry = "sparse+https://mirrors.ustc.edu.cn/crates.io-index/"
EOF
    success "Cargo 源已更换为 USTC 镜像"
}

change_gradle_source() {
    log "正在配置 Gradle 依赖镜像..."
    mkdir -p ~/.gradle
    cat > ~/.gradle/init.gradle << 'EOF'
settingsEvaluated { settings ->
    settings.pluginManagement {
        repositories {
            maven { url 'https://maven.aliyun.com/repository/public' }
            maven { url 'https://maven.aliyun.com/repository/google' }
            maven { url 'https://maven.aliyun.com/repository/central' }
            maven { url 'https://maven.aliyun.com/repository/gradle-plugin' }
            maven { url 'https://maven.aliyun.com/repository/jcenter' }
            maven { url 'https://maven.aliyun.com/repository/google' }
            maven { url 'https://maven.aliyun.com/repository/central' }
            gradlePluginPortal()
            google()
            mavenCentral()
        }
    }
    settings.buildscript {
        repositories {
            maven { url 'https://maven.aliyun.com/repository/public' }
            maven { url 'https://maven.aliyun.com/repository/google' }
            maven { url 'https://maven.aliyun.com/repository/central' }
            maven { url 'https://maven.aliyun.com/repository/gradle-plugin' }
            google()
            mavenCentral()
        }
    }
}

allprojects {
    repositories {
        maven { url 'https://maven.aliyun.com/repository/public' }
        maven { url 'https://maven.aliyun.com/repository/google' }
        maven { url 'https://maven.aliyun.com/repository/central' }
        maven { url 'https://maven.aliyun.com/repository/jcenter' }
        maven { url 'https://maven.aliyun.com/repository/gradle-plugin' }
        google()
        mavenCentral()
        jcenter()
    }
}
EOF
    success "Gradle 依赖镜像已配置（阿里云）"
}

check_source_rust() {
    if [[ -f "$HOME/.cargo/config.toml" ]] || [[ -f "$HOME/.cargo/config" ]]; then
        return 0
    fi
    if [[ -d "$HOME/.cargo" ]]; then
        local config=$(cat ~/.cargo/config.toml ~/.cargo/config 2>/dev/null)
        if [[ "$config" == *"ustc"* || "$config" == *"mirrors.ustc"* || "$config" == *"china"* ]]; then
            return 0
        fi
    fi
    return 1
}

check_source_go() {
    if grep -q "GOPROXY" ~/.bashrc ~/.profile ~/.zshrc 2>/dev/null; then
        return 0
    fi
    if [[ -n "$GOPROXY" ]]; then
        return 0
    fi
    if [[ -f "$HOME/.config/go/env" ]]; then
        return 0
    fi
    return 1
}

check_source_npm() {
    if command -v npm &> /dev/null; then
        local registry=$(npm config get registry 2>/dev/null)
        if [[ "$registry" == *"npmmirror.com"* || "$registry" == *"taobao"* || "$registry" == *"ustc"* ]]; then
            return 0
        fi
    fi
    return 1
}

check_source_pip() {
    if [[ -f "$HOME/.pip/pip.conf" ]] || [[ -f "$HOME/.config/pip/pip.conf" ]]; then
        return 0
    fi
    if pip config list 2>/dev/null | grep -q "global"; then
        return 0
    fi
    return 1
}

prompt_change_source() {
    local source_type=$1
    local source_name=$2
    local change_func=$3
    
    echo
    warning "检测到 ${source_name} 源可能未配置"
    read -p "是否现在换源？(y/n): " -r confirm
    if [[ "$confirm" =~ ^[Yy]$ ]]; then
        eval "$change_func"
        success "${source_name} 换源完成"
    fi
}

check_and_change_source() {
    local choice=$1
    
    case $choice in
        1)
            if ! check_source_rust; then
                prompt_change_source "rust" "Cargo" "change_cargo_source"
            fi
            ;;
        2)
            if ! check_source_go; then
                prompt_change_source "go" "Go" "change_go_source"
            fi
            ;;
        3)
            if ! check_source_npm; then
                prompt_change_source "npm" "NPM" "change_npm_source"
            fi
            ;;
        4)
            if ! check_source_pip; then
                prompt_change_source "pip" "pip" "change_pip_source"
            fi
            ;;
    esac
}

# 检查语言环境（返回 0=已安装，1=未安装）
check_language() {
    local lang=$1
    local cmd=$2
    local version_cmd=$3
    if command -v "$cmd" &> /dev/null; then
        local version=$($version_cmd 2>&1 | head -n1)
        echo -e "${GREEN}  ✔ ${lang}${NC}: $version"
        return 0
    else
        echo -e "${RED}  ✘ ${lang}${NC}: 未安装"
        return 1
    fi
}

# 验证所有安装（独立函数）
verify_install() {
    log "正在验证所有开发环境..."
    echo
    echo -e "${PURPLE}===================================${NC}"
    echo -e "${PURPLE}✅ 当前开发环境安装状态${NC}"
    echo -e "${PURPLE}===================================${NC}"

    local installed=0
    local total=8  # Rust, Go, Node.js, Python, NDK, cargo-apk, Java JDK, Gradle

    # 1. Rust
    if command -v rustup &> /dev/null; then
        local rustc_version=$(rustc --version 2>&1 | head -n1)
        echo -e "${GREEN}  ✔ Rust${NC}: 已安装 ($rustc_version)"
        ((installed++)) || true
    elif command -v rustc &> /dev/null; then
        local rustc_version=$(rustc --version 2>&1 | head -n1)
        echo -e "${YELLOW}  ⚠ Rust${NC}: 已安装 ($rustc_version, 无rustup)"
    else
        echo -e "${RED}  ✘ Rust${NC}: 未安装"
    fi

    # 3. Go
    if command -v go &> /dev/null; then
        local go_version=$(go version 2>&1 | head -n1)
        echo -e "${GREEN}  ✔ Go${NC}: 已安装 ($go_version)"
        ((installed++)) || true
    else
        echo -e "${RED}  ✘ Go${NC}: 未安装"
    fi

    # 4. Node.js
    if command -v node &> /dev/null; then
        local node_version=$(node --version 2>&1)
        echo -e "${GREEN}  ✔ Node.js${NC}: 已安装 ($node_version)"
        ((installed++)) || true
    else
        echo -e "${RED}  ✘ Node.js${NC}: 未安装"
    fi

    # 5. Python
    if command -v python3 &> /dev/null; then
        local python_version=$(python3 --version 2>&1)
        echo -e "${GREEN}  ✔ Python${NC}: 已安装 ($python_version)"
        ((installed++)) || true
    else
        echo -e "${RED}  ✘ Python${NC}: 未安装"
    fi

    # 6. Android NDK
    local ndk_path=$(get_ndk_path)
    if [[ -x "$ndk_path" ]]; then
        echo -e "${GREEN}  ✔ Android NDK${NC}: 已安装"
        ((installed++)) || true
    else
        echo -e "${RED}  ✘ Android NDK${NC}: 未安装"
    fi

    # 7. cargo-apk（依赖 rustup）
    if command -v rustup &> /dev/null; then
        if command -v cargo-apk &> /dev/null; then
            echo -e "${GREEN}  ✔ cargo-apk${NC}: 已安装"
            ((installed++)) || true
        else
            echo -e "${RED}  ✘ cargo-apk${NC}: 未安装"
        fi
    else
        echo -e "${YELLOW}  ⚠ cargo-apk${NC}: 未检测到 rustup"
    fi

    # 8. Java JDK
    if command -v java &> /dev/null; then
        local java_version=$(java --version 2>&1 | head -n1)
        echo -e "${GREEN}  ✔ Java JDK${NC}: 已安装 ($java_version)"
        ((installed++)) || true
    else
        echo -e "${RED}  ✘ Java JDK${NC}: 未安装"
    fi

    # 9. Gradle
    if command -v gradle &> /dev/null; then
        local gradle_version=$(gradle --version 2>&1 | grep -i "^Gradle" | awk '{print $2}')
        echo -e "${GREEN}  ✔ Gradle${NC}: 已安装 ($gradle_version)"
        ((installed++)) || true
    else
        echo -e "${RED}  ✘ Gradle${NC}: 未安装"
    fi

    echo -e "${PURPLE}===================================${NC}"
    echo -e "${BLUE}📁 本地安装目录汇总${NC}"
    echo -e "${PURPLE}===================================${NC}"
    echo -e "  Rust/Cargo:    ${YELLOW}$HOME/.cargo${NC}"
    echo -e "  Go:            ${YELLOW}/usr/local/go${NC}"
    echo -e "  Node.js (nvm): ${YELLOW}$HOME/.nvm${NC}"
    echo -e "  Python (pyenv):${YELLOW}$HOME/.pyenv${NC}"
    echo -e "  Android SDK:   ${YELLOW}$HOME/android-sdk${NC}"
    echo -e "  Java JDK:      ${YELLOW}/usr/lib/jvm${NC}"
    echo -e "  Gradle:        ${YELLOW}/opt/gradle${NC}"
    echo
    echo -e "${PURPLE}===================================${NC}"
    echo -e "${BLUE}🔧 环境变量检查${NC}"
    echo -e "${PURPLE}===================================${NC}"

    local env_missing=""
    
    if grep -q "export ANDROID_HOME=" ~/.bashrc 2>/dev/null; then
        local cfg_val=$(grep "export ANDROID_HOME=" ~/.bashrc | head -1 | sed 's/.*="\?\([^"]*\)"\?/\1/')
        if [[ -n "${ANDROID_HOME:-}" ]]; then
            echo -e "  ANDROID_HOME:   ${GREEN}已配置且生效${NC} (${YELLOW}${ANDROID_HOME}${NC})"
        else
            echo -e "  ANDROID_HOME:   ${YELLOW}已配置${NC} (配置值: ${cfg_val}, 需重新登录生效)"
        fi
    else
        echo -e "  ANDROID_HOME:   ${RED}未配置${NC}"
        env_missing="ANDROID_HOME "
    fi

    if grep -q "export ANDROID_NDK_HOME=" ~/.bashrc 2>/dev/null; then
        local cfg_val=$(grep "export ANDROID_NDK_HOME=" ~/.bashrc | head -1 | sed 's/.*="\?\([^"]*\)"\?/\1/')
        if [[ -n "${ANDROID_NDK_HOME:-}" ]]; then
            echo -e "  ANDROID_NDK_HOME: ${GREEN}已配置且生效${NC} (${YELLOW}${ANDROID_NDK_HOME}${NC})"
        else
            echo -e "  ANDROID_NDK_HOME: ${YELLOW}已配置${NC} (配置值: ${cfg_val}, 需重新登录生效)"
        fi
    else
        echo -e "  ANDROID_NDK_HOME: ${RED}未配置${NC}"
        env_missing="${env_missing}ANDROID_NDK_HOME "
    fi

    if grep -q "export GOROOT=" ~/.bashrc 2>/dev/null; then
        if [[ -n "${GOROOT:-}" ]]; then
            echo -e "  GOROOT:         ${GREEN}已配置且生效${NC} (${YELLOW}${GOROOT}${NC})"
        else
            local cfg_val=$(grep "export GOROOT=" ~/.bashrc | head -1 | sed 's/.*="\?\([^"]*\)"\?/\1/')
            echo -e "  GOROOT:         ${YELLOW}已配置${NC} (配置值: ${cfg_val}, 需重新登录生效)"
        fi
    else
        echo -e "  GOROOT:         ${RED}未配置${NC}"
        env_missing="${env_missing}GOROOT "
    fi

    if grep -q "export NVM_DIR=" ~/.bashrc 2>/dev/null; then
        if [[ -n "${NVM_DIR:-}" ]]; then
            echo -e "  NVM_DIR:        ${GREEN}已配置且生效${NC} (${YELLOW}${NVM_DIR}${NC})"
        else
            local cfg_val=$(grep "export NVM_DIR=" ~/.bashrc | head -1 | sed 's/.*="\?\([^"]*\)"\?/\1/')
            echo -e "  NVM_DIR:        ${YELLOW}已配置${NC} (配置值: ${cfg_val}, 需重新登录生效)"
        fi
    else
        echo -e "  NVM_DIR:        ${RED}未配置${NC}"
        env_missing="${env_missing}NVM_DIR "
    fi

    if grep -q "export PYENV_ROOT=" ~/.bashrc 2>/dev/null; then
        if [[ -n "${PYENV_ROOT:-}" ]]; then
            echo -e "  PYENV_ROOT:     ${GREEN}已配置且生效${NC} (${YELLOW}${PYENV_ROOT}${NC})"
        else
            local cfg_val=$(grep "export PYENV_ROOT=" ~/.bashrc | head -1 | sed 's/.*="\?\([^"]*\)"\?/\1/')
            echo -e "  PYENV_ROOT:     ${YELLOW}已配置${NC} (配置值: ${cfg_val}, 需重新登录生效)"
        fi
    else
        echo -e "  PYENV_ROOT:     ${RED}未配置${NC}"
        env_missing="${env_missing}PYENV_ROOT "
    fi

    if grep -q "export JAVA_HOME=" ~/.bashrc 2>/dev/null; then
        if [[ -n "${JAVA_HOME:-}" ]]; then
            echo -e "  JAVA_HOME:      ${GREEN}已配置且生效${NC} (${YELLOW}${JAVA_HOME}${NC})"
        else
            local cfg_val=$(grep "export JAVA_HOME=" ~/.bashrc | head -1 | sed 's/.*="\?\([^"]*\)"\?/\1/')
            echo -e "  JAVA_HOME:      ${YELLOW}已配置${NC} (配置值: ${cfg_val}, 需重新登录生效)"
        fi
    else
        echo -e "  JAVA_HOME:      ${RED}未配置${NC}"
        env_missing="${env_missing}JAVA_HOME "
    fi

    if grep -q "\.cargo/env" ~/.bashrc 2>/dev/null; then
        echo -e "  Cargo (source): ${GREEN}已配置${NC}"
    else
        echo -e "  Cargo (source): ${RED}未配置${NC}"
        env_missing="${env_missing}Cargo "
    fi

    if [[ -n "$env_missing" ]]; then
        echo
        warning "缺少环境变量: $env_missing"
        log "请运行选项7自动修复"
    fi

    echo -e "${PURPLE}===================================${NC}"
    echo -e "${BLUE}总计：${installed}/${total} 项已安装${NC}"
    echo

    if [[ $installed -eq $total ]]; then
        echo -e "${GREEN}🎉 恭喜！你的开发环境已完美配置！${NC}"
    elif [[ $installed -ge 5 ]]; then
        echo -e "${YELLOW}✨ 你已安装了大部分工具，只需补全缺失项即可！${NC}"
    elif [[ $installed -eq 2 ]] && [[ -f "$HOME/.cargo/env" ]]; then
        echo -e "${YELLOW}💡 你可能只安装了 rustc，建议运行 'curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y' 安装 rustup 以获得完整功能。${NC}"
    fi
}

# 自动修复缺失项
repair_missing() {
    echo
    echo -e "${PURPLE}=============================${NC}"
    echo -e "${PURPLE}  自动修复选项${NC}"
    echo -e "${PURPLE}=============================${NC}"
    echo "  1) 修复缺失组件"
    echo "  2) 修复环境变量"
    echo "  3) 全部修复"
    echo "  0) 返回"
    echo
    read -p "请选择: " -r repair_choice
    echo

    case $repair_choice in
        1) repair_components ;;
        2) repair_env_vars ;;
        3) repair_components && repair_env_vars ;;
        0) return ;;
        *) error "无效选择" ;;
    esac
}

repair_components() {
    log "正在检测开发组件..."
    echo

    local repairs_made=0
    local missing_list=()

    echo -e "${PURPLE}===================================${NC}"
    echo -e "${PURPLE}🔍 组件检测结果${NC}"
    echo -e "${PURPLE}===================================${NC}"

    # Rust
    if command -v rustc &> /dev/null; then
        echo -e "  Rust:        ${GREEN}已安装${NC} ($(rustc --version 2>&1 | head -n1))"
    else
        echo -e "  Rust:        ${RED}未安装${NC}"
        missing_list+=("rust")
    fi

    # Go
    if command -v go &> /dev/null; then
        echo -e "  Go:          ${GREEN}已安装${NC} ($(go version 2>&1 | head -n1))"
    else
        echo -e "  Go:          ${RED}未安装${NC}"
        missing_list+=("go")
    fi

    # Node.js
    if command -v node &> /dev/null; then
        echo -e "  Node.js:     ${GREEN}已安装${NC} ($(node --version))"
    else
        echo -e "  Node.js:     ${RED}未安装${NC}"
        missing_list+=("node")
    fi

    # Python
    if command -v python3 &> /dev/null; then
        echo -e "  Python:      ${GREEN}已安装${NC} ($(python3 --version 2>&1))"
    else
        echo -e "  Python:      ${RED}未安装${NC}"
        missing_list+=("python")
    fi

    # Java JDK
    if command -v java &> /dev/null; then
        echo -e "  Java JDK:    ${GREEN}已安装${NC} ($(java --version 2>&1 | head -n1))"
    else
        echo -e "  Java JDK:    ${RED}未安装${NC}"
        missing_list+=("java")
    fi

    # Android NDK
    local ndk_path=$(get_ndk_path)
    if [[ -x "$ndk_path" ]]; then
        echo -e "  Android NDK: ${GREEN}已安装${NC} (v${NDK_VERSION})"
    else
        echo -e "  Android NDK: ${RED}未安装${NC}"
        missing_list+=("ndk")
    fi

    # cargo-apk
    if command -v cargo-apk &> /dev/null; then
        echo -e "  cargo-apk:   ${GREEN}已安装${NC}"
    else
        if command -v rustc &> /dev/null; then
            echo -e "  cargo-apk:   ${YELLOW}未安装${NC}"
            missing_list+=("cargo-apk")
        else
            echo -e "  cargo-apk:   ${GRAY}跳过(Rust未安装)${NC}"
        fi
    fi

    echo -e "${PURPLE}===================================${NC}"
    echo

    if [[ ${#missing_list[@]} -eq 0 ]]; then
        success "所有组件都已安装！"
        return
    fi

    echo "缺失组件: ${missing_list[*]}"
    echo
    read -p "是否自动安装缺失组件？(y/n): " -r confirm
    
    if [[ ! "$confirm" =~ ^[Yy]$ ]]; then
        warning "已取消"
        return
    fi

    echo
    for component in "${missing_list[@]}"; do
        case $component in
            rust)
                log "安装 Rust..."
                install_rust_only
                ((repairs_made++)) || true
                ;;
            go)
                log "安装 Go..."
                install_go
                ((repairs_made++)) || true
                ;;
            node)
                log "安装 Node.js..."
                install_nodejs
                ((repairs_made++)) || true
                ;;
            python)
                log "安装 Python..."
                install_python
                ((repairs_made++)) || true
                ;;
            java)
                log "安装 Java JDK..."
                install_java
                ((repairs_made++)) || true
                ;;
            ndk)
                log "安装 Android NDK..."
                if ! command -v java &> /dev/null; then
                    warning "NDK 需要 Java JDK，先安装 Java..."
                    install_java
                fi
                install_ndk_with_java
                ((repairs_made++)) || true
                ;;
            cargo-apk)
                log "安装 cargo-apk..."
                if ! command -v cc &> /dev/null; then
                    log "安装 Rust 编译依赖 (build-essential)..."
                    sudo apt update && sudo apt install -y build-essential
                fi
                cargo install cargo-apk
                ((repairs_made++)) || true
                ;;
        esac
    done

    echo
    success "修复完成！共修复 $repairs_made 项组件"
    echo
    verify_install
}

repair_env_vars() {
    echo
    echo -e "${PURPLE}===================================${NC}"
    echo -e "${PURPLE}🔧 环境变量修复${NC}"
    echo -e "${PURPLE}===================================${NC}"

    local env_fixed=0
    local to_fix=()

    check_and_add_var() {
        local var_name="$1"
        local check_cmd="$2"
        local add_cmd="$3"
        
        if ! grep -qE "export ${var_name}=" ~/.bashrc 2>/dev/null && eval "$check_cmd"; then
            to_fix+=("$var_name|$add_cmd")
        fi
    }

    check_and_add_var "ANDROID_HOME" "[[ -d \"\$HOME/android-sdk\" ]]" 'echo "export ANDROID_HOME=\"\$HOME/android-sdk\"" >> ~/.bashrc'
    check_and_add_var "ANDROID_NDK_HOME" "[[ -d \"\$HOME/android-sdk/ndk/${NDK_VERSION}\" ]]" "echo \"export ANDROID_NDK_HOME=\\\"\\\$HOME/android-sdk/ndk/${NDK_VERSION}\\\"\" >> ~/.bashrc"
    check_and_add_var "GOROOT" "command -v go &> /dev/null" 'echo "export GOROOT=\"/usr/local/go\"" >> ~/.bashrc && echo "export PATH=\"\$GOROOT/bin:\$PATH\"" >> ~/.bashrc'
    check_and_add_var "NVM_DIR" "[[ -d \"\$HOME/.nvm\" ]]" 'echo "export NVM_DIR=\"\$HOME/.nvm\"" >> ~/.bashrc && echo "[ -s \"\$NVM_DIR/nvm.sh\" ] && . \"\$NVM_DIR/nvm.sh\"" >> ~/.bashrc'
    check_and_add_var "PYENV_ROOT" "[[ -d \"\$HOME/.pyenv\" ]]" 'echo "export PYENV_ROOT=\"\$HOME/.pyenv\"" >> ~/.bashrc && echo "command -v pyenv >/dev/null || export PATH=\"\$PYENV_ROOT/bin:\$PATH\"" >> ~/.bashrc && echo "eval \"\$(pyenv init -)\"" >> ~/.bashrc'
    check_and_add_var "JAVA_HOME" "command -v java &> /dev/null" "echo \"export JAVA_HOME=\\\"/usr/lib/jvm/java-21-openjdk-amd64\\\"\" >> ~/.bashrc && echo \"export PATH=\\\"\$JAVA_HOME/bin:\$PATH\\\"\" >> ~/.bashrc"
    check_and_add_var "CARGO_HOME" "[[ -f \"\$HOME/.cargo/env\" ]]" 'echo "source \"\$HOME/.cargo/env\"" >> ~/.bashrc'

    if [[ ${#to_fix[@]} -eq 0 ]]; then
        echo "  所有环境变量已在 ~/.bashrc 中配置"
        echo "  如需生效，请运行: source ~/.bashrc"
        echo "  或重新打开终端"
        return
    fi

    echo "  缺失的环境变量: ${#to_fix[@]} 项"
    for item in "${to_fix[@]}"; do
        local var_name="${item%%|*}"
        echo -e "    - ${YELLOW}${var_name}${NC}"
    done
    echo
    read -p "  是否添加这些环境变量？(y/n): " -r confirm
    
    if [[ ! "$confirm" =~ ^[Yy]$ ]]; then
        warning "已取消"
        return
    fi

    echo
    for item in "${to_fix[@]}"; do
        local var_name="${item%%|*}"
        local add_cmd="${item#*|}"
        eval "$add_cmd"
        success "${var_name} 已添加 ✓"
        ((env_fixed++)) || true
    done

    echo
    success "已修复 $env_fixed 项环境变量"
    echo "  注意: 运行 'source ~/.bashrc' 或重新打开终端使变量生效"
    echo
    verify_install
}

# 导出环境清单（生成 env-report.txt）
export_env_report() {
    local report_file="$HOME/env-report.txt"
    log "正在生成环境清单：$report_file"

    {
        echo "==================================="
        echo "开发环境清单 - 生成时间: $(date '+%Y-%m-%d %H:%M:%S')"
        echo "系统: $(cat /etc/os-release | grep PRETTY_NAME | cut -d= -f2 | tr -d \")"
        echo "==================================="
        echo
        echo "✅ 已安装组件："
        echo

        # Rust
        if command -v rustc &> /dev/null; then
            echo "Rust: $(rustc --version 2>&1)"
        else
            echo "Rust: 未安装"
        fi

        # Go
        if command -v go &> /dev/null; then
            echo "Go: $(go version 2>&1)"
        else
            echo "Go: 未安装"
        fi

        # Node.js
        if command -v node &> /dev/null; then
            echo "Node.js: $(node --version 2>&1)"
        else
            echo "Node.js: 未安装"
        fi

        # Python
        if command -v python3 &> /dev/null; then
            echo "Python: $(python3 --version 2>&1)"
        else
            echo "Python: 未安装"
        fi

        # Android NDK
        if command -v rustup &> /dev/null; then
            local ndk_path=$(get_ndk_path)
            if [[ -x "$ndk_path" ]]; then
                echo "Android NDK: 已安装 (v${NDK_VERSION})"
            else
                echo "Android NDK: 未安装"
            fi
        else
            echo "Android NDK: 未检测到 Rust"
        fi

        # cargo-apk
        if command -v cargo-apk &> /dev/null; then
            echo "cargo-apk: 已安装"
        else
            echo "cargo-apk: 未安装"
        fi

        echo
        echo "📁 环境路径："
        echo "ANDROID_HOME: $HOME/android-sdk"
        echo "GOROOT: $(command -v go 2>/dev/null | sed 's|/bin/go||')"
        echo "NVM_DIR: $HOME/.nvm"
        echo "PYENV_ROOT: $HOME/.pyenv"
        echo "CARGO_HOME: $HOME/.cargo"

        echo
        echo "⚠ 注意：此文件不包含敏感信息，可安全分享。"
        echo "==================================="
    } > "$report_file"

    success "环境清单已导出至：$report_file"
    echo
    cat "$report_file" | head -n 15  # 显示前15行预览
}

# 清理缓存（删除临时文件、Cargo/Go 缓存）
cleanup_cache() {
    log "正在清理缓存文件..."

    local freed=0

    # 1. 删除 /tmp 下的安装包（只删除当前用户的文件）
    if [[ -d /tmp ]]; then
        local zip_files=$(find /tmp -user "$USER" -name "*.zip" 2>/dev/null | wc -l)
        if [[ $zip_files -gt 0 ]]; then
            log "删除临时 ZIP 文件..."
            find /tmp -user "$USER" -name "*.zip" -delete 2>/dev/null || true
            freed=$((freed + zip_files))
        fi
    fi

    # 2. 清理 Cargo 缓存（保留 ~/.cargo/registry/index）
    if [[ -d "$HOME/.cargo/registry" ]]; then
        log "清理 Cargo 缓存（保留索引）..."
        rm -rf "$HOME/.cargo/registry/src" 2>/dev/null || true
        rm -rf "$HOME/.cargo/registry/cache" 2>/dev/null || true
        freed=$((freed + 1))
    fi

    # 3. 清理 Go 缓存
    if [[ -d "$HOME/.cache/go-build" ]]; then
        log "清理 Go 构建缓存..."
        rm -rf "$HOME/.cache/go-build" 2>/dev/null || true
        freed=$((freed + 1))
    fi

    # 4. 清理 npm 缓存
    if command -v npm &> /dev/null; then
        log "清理 npm 缓存..."
        npm cache clean --force > /dev/null 2>&1
        freed=$((freed + 1))
    fi

    # 5. 清理 Python pip 缓存
    if command -v pip3 &> /dev/null; then
        log "清理 pip 缓存..."
        pip3 cache purge > /dev/null 2>&1
        freed=$((freed + 1))
    fi

    success "缓存清理完成！共释放 $freed 项缓存数据。"
    echo

    # 检查磁盘空间
    df -h ~ | tail -n1 | awk '{print "🚀 磁盘使用：" $5 " 已用，" $4 " 可用"}'
}

# 完整重装（慎用）：清除所有并重装
full_reinstall() {
    echo
    echo -e "${RED}⚠⚠⚠ 严重警告：此操作将删除所有开发环境并重装！⚠⚠⚠${NC}"
    echo -e "${RED}此操作不可逆！包括：Rust、Go、Node.js、Python、NDK、cargo-apk、缓存和环境变量配置。${NC}"
    echo
    read -p "你确定要继续吗？输入 'YES' 确认，否则取消：" -r confirm
    echo

    if [[ "$confirm" != "YES" ]]; then
        warning "已取消完整重装。"
        return
    fi

    log "正在执行完整重装... 请勿中断。"

    # 1. 删除所有安装目录
    rm -rf "$HOME/.cargo"
    rm -rf "$HOME/.nvm"
    rm -rf "$HOME/.pyenv"
    rm -rf "$HOME/android-sdk"
    rm -rf "$HOME/.cache/go-build"
    rm -rf "$HOME/go"
    rm -rf "$HOME/.local/bin/go" 2>/dev/null || true

    # 2. 清空 .bashrc 中的环境变量（仅删除本脚本添加的行）
    sed -i '/# ========== 一键开发环境 ==========/,/# ========== 结束 ==========/d' ~/.bashrc
    echo '# ========== 一键开发环境 ==========' >> ~/.bashrc
    echo '# 由 install-debian.sh 自动生成' >> ~/.bashrc
    echo '# ========== 结束 ==========' >> ~/.bashrc

    # 3. 重新安装所有组件
    log "正在重新安装全部组件..."
    install_rust
    install_go
    install_nodejs
    install_python

    # 4. 重新写入环境变量（防止残留）
    write_env_vars

    # 5. 重新加载环境
    source "$HOME/.bashrc"

    success "✅ 完整重装完成！你的环境已全新初始化。"
    echo
    verify_install
}

# 写入环境变量到 ~/.bashrc（统一处理）
write_env_vars() {
    local android_home=$(get_android_home)
    local ndk_home=$(get_ndk_dir)

    log "正在写入环境变量到 ~/.bashrc..."

    # 标记区段，便于管理
    sed -i '/# ========== 一键开发环境 ==========/,/# ========== 结束 ==========/d' ~/.bashrc

    cat >> ~/.bashrc << EOF

# ========== 一键开发环境 ==========
# 由 install-debian.sh 自动生成

# Android SDK
export ANDROID_HOME="$android_home"
export ANDROID_NDK_HOME="$ndk_home"
export PATH="$ANDROID_HOME/cmdline-tools/latest/bin:$PATH"
export PATH="$ANDROID_HOME/platform-tools:$PATH"
export PATH="$ANDROID_NDK_HOME:$PATH"

# Rust
source "$HOME/.cargo/env"

# Go
export GOROOT="/usr/local/go"
export PATH="$GOROOT/bin:$PATH"

# Node.js
export NVM_DIR="$([ -z "${XDG_CONFIG_HOME-}" ] && printf %s "${HOME}/.nvm" || printf %s "${XDG_CONFIG_HOME}/nvm")"
[ -s "$NVM_DIR/nvm.sh" ] && \. "$NVM_DIR/nvm.sh"

# Python
export PYENV_ROOT="$HOME/.pyenv"
command -v pyenv >/dev/null || export PATH="$PYENV_ROOT/bin:$PATH"
eval "$(pyenv init -)"

# ========== 结束 ==========
EOF

    success "环境变量已写入 ~/.bashrc"
}

install_rust_only() {
    log "正在检查 Rust / rustup..."

    if command -v rustup &> /dev/null; then
        local rustup_version=$(rustup --version | head -n1)
        local toolchain=$(rustc --version 2>&1)
        success "rustup 已安装：$rustup_version"
        success "当前工具链：$toolchain"
    else
        log "rustup 未安装，正在安装..."
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
        if [[ -f "$HOME/.cargo/env" ]]; then
            source "$HOME/.cargo/env"
        fi
        success "rustup 安装完成"
    fi

    if ! command -v rustc &> /dev/null; then
        error "Rust 安装失败：未找到 rustc 命令"
    fi
    
    success "Rust 安装完成"
}

install_rust_menu() {
    if command -v rustup &> /dev/null; then
        local rust_ver=$(rustc --version 2>&1)
        echo "当前已安装 Rust: $rust_ver"
        read -p "是否重新安装？(y/n): " -r confirm
        if [[ ! "$confirm" =~ ^[Yy]$ ]]; then
            if command -v cargo-apk &> /dev/null; then
                success "cargo-apk 已安装"
            else
                read -p "是否安装 cargo-apk？(y/n): " -r confirm2
                if [[ "$confirm2" =~ ^[Yy]$ ]]; then
                    install_cargo_apk
                fi
            fi
            return
        fi
        log "正在卸载现有 Rust..."
        rustup self uninstall -y 2>/dev/null || true
    fi

    echo
    echo -e "${PURPLE}=============================${NC}"
    echo -e "${PURPLE}  Rust 安装选项${NC}"
    echo -e "${PURPLE}=============================${NC}"
    echo "  1) 仅安装 Rust (rustup)"
    echo "  2) 仅安装 cargo-apk"
    echo "  0) 返回上级菜单"
    echo
    read -p "请选择: " -r rust_choice
    echo

    case $rust_choice in
        1) install_rust_only ;;
        2)
            if ! command -v cargo &> /dev/null; then
                error "Rust/Cargo 未安装，请先选择选项1安装 Rust"
            fi
            install_cargo_apk
            ;;
        0) return ;;
        *) error "无效选择" ;;
    esac
}

install_cargo_apk() {
    log "正在安装 cargo-apk..."
    if ! command -v rustup &> /dev/null; then
        log "Rust 未安装，先安装 Rust..."
        install_rust_only
    fi
    if ! command -v cc &> /dev/null; then
        log "安装编译依赖..."
        sudo apt update && sudo apt install -y build-essential
    fi
    
    local cargo_home="${CARGO_HOME:-$HOME/.cargo}"
    if [[ -f "$cargo_home/config" ]] && grep -q "git://" "$cargo_home/config"; then
        log "检测到旧的 Cargo 配置，尝试修复..."
        rm -f "$cargo_home/config"
    fi
    
    if [[ -f "$cargo_home/config.toml" ]] && grep -q "replace-with" "$cargo_home/config.toml"; then
        log "检测到 Cargo 镜像配置，临时切换默认源..."
        CARGO_NET_GIT_FETCH_WITH_CLI=true cargo install cargo-apk --registry crates-io || \
        cargo install cargo-apk
    else
        cargo install cargo-apk
    fi
    success "cargo-apk 安装完成"
}

install_ndk_with_java() {
    local ndk_path=$(get_ndk_path)
    
    if [[ -x "$ndk_path" ]]; then
        success "Android NDK 已存在: $ndk_path"
        read -p "是否重新安装？(y/n): " -r confirm
        if [[ ! "$confirm" =~ ^[Yy]$ ]]; then
            return
        fi
        log "正在卸载现有 NDK..."
        rm -rf "$ndk_path"
    fi
    
    if ! command -v java &> /dev/null; then
        log "正在安装 Java JDK (NDK 需要)..."
        install_java
    fi
    
    ensure_android_sdk
    export PATH="$ANDROID_SDK_ROOT/cmdline-tools/latest/bin:$PATH"
    export JAVA_HOME=$(java -XshowSettings:properties -version 2>&1 | grep "java.home" | awk '{print $3}')
    log "正在安装 Android NDK ${NDK_VERSION}..."
    log "JAVA_HOME: $JAVA_HOME"
    
    local ndk_log="/tmp/ndk_install.log"
    "$ANDROID_SDK_ROOT/cmdline-tools/latest/bin/sdkmanager" "ndk;${NDK_VERSION}" 2>&1 | tee "$ndk_log"
    
    if [[ -x "$ndk_path" ]]; then
        success "Android NDK 安装成功"
    else
        error "NDK 安装失败，请查看日志: $ndk_log"
    fi
    
    if command -v rustup &> /dev/null && ! rustup target list | grep -q "aarch64-linux-android"; then
        log "添加 Android Rust 目标：aarch64-linux-android"
        rustup target add aarch64-linux-android
        success "Rust Android 目标已添加"
    fi
}

# 安装 Java JDK
install_java() {
    local JAVA_MAJOR_CHECK=""
    if command -v java &> /dev/null; then
        local java_version=$(java --version 2>&1 | head -n1)
        echo "当前已安装 Java: $java_version"
        JAVA_MAJOR_CHECK=$(echo "$java_version" | grep -oP '"\K[0-9]+' | head -1)
    fi

    echo
    echo -e "${PURPLE}=============================${NC}"
    echo -e "${PURPLE}  Java JDK 安装选项${NC}"
    echo -e "${PURPLE}=============================${NC}"
    echo "  1) 安装 LTS 版 (Java 21) - apt"
    echo "  2) 安装 Java 17 (LTS) - apt"
    echo "  3) 从源码安装指定版本 (较慢)"
    echo "  0) 返回上级菜单"
    echo
    read -p "请选择: " -r java_choice
    echo

    local JAVA_MAJOR=""
    case $java_choice in
        1) JAVA_MAJOR="21" ;;
        2) JAVA_MAJOR="17" ;;
        3) 
            read -p "请输入主版本号 (如 21, 17): " -r JAVA_MAJOR
            ;;
        0) return ;;
        *) error "无效选择" ;;
    esac

    if [[ -z "$JAVA_MAJOR" ]]; then
        error "版本号不能为空"
    fi

    if command -v java &> /dev/null; then
        local java_version=$(java --version 2>&1 | head -n1)
        if [[ "$java_version" == *"${JAVA_MAJOR}"* ]]; then
            success "Java JDK ${JAVA_MAJOR} 已安装: $java_version"
            local java_home=$(java -XshowSettings:properties -version 2>&1 | grep "java.home" | awk '{print $3}')
            export JAVA_HOME="$java_home"
            export PATH="$JAVA_HOME/bin:$PATH"
            return
        fi
        echo "当前版本与目标版本不同，需要重新安装"
        read -p "是否卸载现有 Java 并重新安装？(y/n): " -r confirm
        if [[ "$confirm" =~ ^[Yy]$ ]]; then
            log "正在卸载现有 Java..."
            sudo apt remove -y openjdk-* 2>/dev/null || true
            sudo rm -rf /usr/local/java 2>/dev/null || true
        else
            return
        fi
    fi

    if [[ "$java_choice" == "1" || "$java_choice" == "2" ]]; then
        log "正在通过 apt 安装 Java JDK ${JAVA_MAJOR}..."
        sudo apt update
        sudo apt install -y "openjdk-${JAVA_MAJOR}-jdk" || error "apt 安装失败"
        
        export JAVA_HOME="/usr/lib/jvm/java-${JAVA_MAJOR}-openjdk-amd64"
        if ! grep -q "export JAVA_HOME" ~/.bashrc 2>/dev/null; then
            echo "export JAVA_HOME=$JAVA_HOME" >> ~/.bashrc
            echo 'export PATH=$JAVA_HOME/bin:$PATH' >> ~/.bashrc
        fi
        export PATH="$JAVA_HOME/bin:$PATH"
        
        success "Java JDK ${JAVA_MAJOR} 安装完成：$(java --version 2>&1 | head -n1)"
    else
        install_java_from_source "$JAVA_MAJOR"
    fi
}

install_java_from_source() {
    local JAVA_MAJOR="$1"
    local JAVA_BUILD="11"
    local ARCH="x64"
    local OS="linux"
    
    if [[ "$JAVA_MAJOR" == "21" ]]; then
        JAVA_BUILD="11"
    elif [[ "$JAVA_MAJOR" == "17" ]]; then
        JAVA_BUILD="9"
    fi

    log "正在安装 Java JDK ${JAVA_MAJOR} (从源码编译版)..."

    local JAVA_TAR="OpenJDK${JAVA_MAJOR}U-jdk_${ARCH}_${OS}_hotspot_${JAVA_MAJOR}.0.${JAVA_BUILD}.tar.gz"
    local JAVA_URL="https://github.com/adoptium/temurin${JAVA_MAJOR}-binaries/releases/download/jdk-${JAVA_MAJOR}.0.${JAVA_BUILD}%2B${JAVA_BUILD}/${JAVA_TAR}"

    cd /tmp
    log "下载 ${JAVA_TAR} (可能需要几分钟)..."
    curl -# -L -O "$JAVA_URL" || error "Java JDK ${JAVA_MAJOR} 下载失败，请检查网络或版本号"

    sudo mkdir -p /usr/local/java
    sudo tar -xzf "$JAVA_TAR" -C /usr/local/java
    local JAVA_DIR=$(ls -d /usr/local/java/jdk-* | head -1)
    sudo update-alternatives --install /usr/bin/java java "$JAVA_DIR/bin/java" 1
    sudo update-alternatives --install /usr/bin/javac javac "$JAVA_DIR/bin/javac" 1

    if ! grep -q "export JAVA_HOME" ~/.bashrc 2>/dev/null; then
        echo "export JAVA_HOME=$JAVA_DIR" >> ~/.bashrc
        echo 'export PATH=$JAVA_HOME/bin:$PATH' >> ~/.bashrc
    fi

    export JAVA_HOME="$JAVA_DIR"
    export PATH="$JAVA_HOME/bin:$PATH"

    rm -f "$JAVA_TAR"
    success "Java JDK ${JAVA_MAJOR} 安装完成：$(java --version 2>&1 | head -n1)"
}

# 安装 Android SDK（共享函数）
ensure_android_sdk() {
    if [[ -f "$ANDROID_SDK_ROOT/cmdline-tools/latest/bin/sdkmanager" ]]; then
        return 0
    fi
    
    mkdir -p "$ANDROID_SDK_ROOT"
    cd "$ANDROID_SDK_ROOT"
    log "下载 Android Command Line Tools..."
    curl -# -O "$ANDROID_SDK_URL"
    unzip -o commandlinetools-linux-11076708_latest.zip
    rm -rf cmdline-tools.old
    mv cmdline-tools cmdline-tools.old
    mkdir -p cmdline-tools/latest
    mv cmdline-tools.old/bin cmdline-tools.old/lib cmdline-tools.old/source.properties cmdline-tools.old/NOTICE.txt cmdline-tools/latest/ 2>/dev/null || true
    rm -rf cmdline-tools.old
    rm -f commandlinetools-linux-11076708_latest.zip
    export PATH="$ANDROID_SDK_ROOT/cmdline-tools/latest/bin:$PATH"
    yes | "$ANDROID_SDK_ROOT/cmdline-tools/latest/bin/sdkmanager" --licenses > /dev/null 2>&1 || true
    "$ANDROID_SDK_ROOT/cmdline-tools/latest/bin/sdkmanager" "platform-tools" "platforms;android-34" "build-tools;34.0.0" > /dev/null 2>&1 || true
}

# 安卓开发环境（Java + SDK + NDK + Gradle）
install_android_dev_env() {
    echo
    echo -e "${PURPLE}=============================${NC}"
    echo -e "${PURPLE}  安卓开发环境安装${NC}"
    echo -e "${PURPLE}=============================${NC}"
    echo "  1) Java JDK"
    echo "  2) Android SDK"
    echo "  3) Android NDK"
    echo "  4) Gradle"
    echo "  5) 全部安装 (Java + SDK + NDK + Gradle)"
    echo "  0) 返回"
    echo
    read -p "请选择: " -r android_choice
    echo

    case $android_choice in
        1) install_java ;;
        2) install_android_sdk_only ;;
        3) 
            if ! command -v java &> /dev/null; then
                warning "NDK 需要 Java JDK，先安装 Java..."
                install_java
            fi
            install_ndk_with_java
            ;;
        4) install_gradle ;;
        5)
            log "正在安装安卓完整开发环境..."
            install_java
            install_android_sdk_only
            install_ndk_with_java
            install_gradle
            success "安卓开发环境全部安装完成！"
            ;;
        0) return ;;
        *) error "无效选择" ;;
    esac
}

# 安装 Gradle
install_gradle() {
    local current_gradle=""
    if command -v gradle &> /dev/null; then
        current_gradle=$(gradle --version 2>&1 | grep -i "^Gradle" | awk '{print $2}')
        echo "当前已安装 Gradle: $current_gradle"
        read -p "是否重新安装？(y/n): " -r confirm
        if [[ ! "$confirm" =~ ^[Yy]$ ]]; then
            return
        fi
        uninstall_gradle
    fi

    echo
    echo -e "${PURPLE}=============================${NC}"
    echo -e "${PURPLE}  Gradle 安装选项${NC}"
    echo -e "${PURPLE}=============================${NC}"
    echo "  1) 官方源下载 (services.gradle.org)"
    echo "  2) SDK Manager 安装 (推荐)"
    echo "  0) 返回上级菜单"
    echo
    read -p "请选择: " -r gradle_choice
    echo

    case $gradle_choice in
        1) install_gradle_official ;;
        2) install_gradle_sdkmanager ;;
        0) return ;;
        *) error "无效选择" ;;
    esac
}

uninstall_gradle() {
    log "正在卸载现有 Gradle..."
    sudo rm -f /usr/local/bin/gradle
    sudo rm -f /usr/bin/gradle
    sudo rm -rf /opt/gradle-* 2>/dev/null || true
    success "Gradle 已卸载"
}

install_gradle_official() {
    log "正在检测网络环境..."
    if ! curl -sI --connect-timeout 5 "https://services.gradle.org" > /dev/null 2>&1; then
        warning "无法访问 Gradle 官方源，可能下载缓慢"
    fi

    log "正在安装 Gradle..."
    local GRADLE_VERSION="8.7"
    local ARCHIVE_NAME="gradle-${GRADLE_VERSION}-bin.zip"
    local GRADLE_URL="https://services.gradle.org/distributions/${ARCHIVE_NAME}"

    cd /tmp
    log "下载 Gradle ${GRADLE_VERSION} (约 100MB，可能需要几分钟)..."
    curl -# -L --connect-timeout 30 --retry 3 -o "$ARCHIVE_NAME" "$GRADLE_URL" || error "Gradle 下载失败，请检查网络"
    
    sudo unzip -o "$ARCHIVE_NAME" -d /opt/
    sudo ln -sf "/opt/gradle-${GRADLE_VERSION}/bin/gradle" /usr/local/bin/gradle
    
    rm -f "$ARCHIVE_NAME"
    success "Gradle ${GRADLE_VERSION} 安装完成"
}

install_gradle_sdkmanager() {
    log "通过 SDK Manager 安装 Gradle..."
    
    ensure_android_sdk
    
    local sdkmanager="$ANDROID_SDK_ROOT/cmdline-tools/latest/bin/sdkmanager"
    
    log "安装 Gradle 插件..."
    "$sdkmanager" "gradle" > /dev/null 2>&1 || true
    
    local gradle_path="$ANDROID_SDK_ROOT/cmdline-tools/latest/bin/gradle"
    if [[ -f "$gradle_path" ]]; then
        sudo ln -sf "$gradle_path" /usr/local/bin/gradle
        success "Gradle 通过 SDK Manager 安装完成"
    else
        warning "SDK Manager 安装 Gradle 失败，尝试官方源..."
        install_gradle_official
    fi
}

install_android_sdk_ndk_full() {
    log "正在安装安卓完整开发环境..."
    
    if ! command -v java &> /dev/null; then
        log "正在安装 Java JDK..."
        install_java
    else
        success "Java JDK 已安装: $(java --version 2>&1 | head -n1)"
    fi
    
    if [[ -f "$ANDROID_SDK_ROOT/cmdline-tools/latest/bin/sdkmanager" ]]; then
        success "Android SDK 已存在"
    else
        log "正在安装 Android SDK..."
        ensure_android_sdk
        success "Android SDK 安装完成"
    fi
    
    install_ndk_with_java
    
    write_android_env_vars
    success "安卓开发环境安装完成！"
}

write_android_env_vars() {
    log "正在写入安卓环境变量..."
    
    local android_home=$(get_android_home)
    local ndk_home=$(get_ndk_dir)

    if ! grep -q "export ANDROID_HOME=" ~/.bashrc 2>/dev/null; then
        echo "export ANDROID_HOME=\"$android_home\"" >> ~/.bashrc
        echo "export ANDROID_NDK_HOME=\"$ndk_home\"" >> ~/.bashrc
        echo 'export PATH="$ANDROID_HOME/cmdline-tools/latest/bin:$PATH"' >> ~/.bashrc
        echo 'export PATH="$ANDROID_HOME/platform-tools:$PATH"' >> ~/.bashrc
        echo 'export PATH="$ANDROID_NDK_HOME:$PATH"' >> ~/.bashrc
    fi
    
    if command -v java &> /dev/null && ! grep -q "export JAVA_HOME=" ~/.bashrc 2>/dev/null; then
        local java_home=$(java -XshowSettings:properties -version 2>&1 | grep "java.home" | awk '{print $3}')
        echo "export JAVA_HOME=\"$java_home\"" >> ~/.bashrc
        echo 'export PATH="$JAVA_HOME/bin:$PATH"' >> ~/.bashrc
    fi
    
    success "安卓环境变量已写入 ~/.bashrc"
}

ensure_android_build_tools() {
    local sdkmanager="$ANDROID_SDK_ROOT/cmdline-tools/latest/bin/sdkmanager"
    [[ ! -f "$sdkmanager" ]] && return 1
    
    local build_tools_version
    build_tools_version=$("$sdkmanager" --list 2>/dev/null | grep "build-tools;" | head -1 | sed 's/.*build-tools;//' | awk '{print $1}')
    [[ -z "$build_tools_version" ]] && build_tools_version="34.0.0"
    
    if [[ -d "$ANDROID_SDK_ROOT/build-tools/$build_tools_version" ]]; then
        success "Build Tools ${build_tools_version} 已安装"
        return 0
    fi
    
    log "正在安装 Build Tools ${build_tools_version}..."
    "$sdkmanager" "build-tools;${build_tools_version}" > /dev/null 2>&1 || true
    
    if [[ -d "$ANDROID_SDK_ROOT/build-tools/$build_tools_version" ]]; then
        success "Build Tools ${build_tools_version} 安装完成"
    else
        warning "Build Tools 安装失败"
    fi
}

install_android_sdk_only() {
    if [[ -f "$ANDROID_SDK_ROOT/cmdline-tools/latest/bin/sdkmanager" ]]; then
        success "Android SDK 已存在"
        echo "  安装目录: ${YELLOW}$ANDROID_SDK_ROOT${NC}"
        read -p "是否重新安装？(y/n): " -r confirm
        if [[ ! "$confirm" =~ ^[Yy]$ ]]; then
            ensure_android_build_tools
            return
        fi
        log "正在卸载现有 Android SDK..."
        rm -rf "$ANDROID_SDK_ROOT"
    fi
    
    log "正在安装 Android SDK..."
    ensure_android_sdk
    success "Android SDK 安装完成"
    echo "  安装目录: ${YELLOW}$ANDROID_SDK_ROOT${NC}"
    
    ensure_android_build_tools
}

install_android_sdk_ndk_only() {
    install_android_sdk_only
    install_ndk_with_java
    echo "  安装目录: ${YELLOW}$(get_ndk_dir)${NC}"
}

get_latest_go_version() {
    local latest
    latest=$(curl -s --max-time 5 https://go.dev/VERSION?m=text 2>/dev/null | head -n1) || true
    echo "${latest:-go1.25.5}" | sed 's/go//'
}

get_latest_java_version() {
    echo "21"
}

# 安装 Go
install_go() {
    local current_go=""
    if command -v go &> /dev/null; then
        current_go=$(go version 2>&1 | grep -oP 'go\K[0-9.]+')
        echo "当前已安装 Go: $current_go"
        read -p "是否重新安装？(y/n): " -r confirm
        if [[ ! "$confirm" =~ ^[Yy]$ ]]; then
            return
        fi
        log "正在卸载现有 Go..."
        sudo rm -rf /usr/local/go
        sudo rm -f /usr/local/bin/go /usr/local/bin/gofmt
    fi

    echo
    echo -e "${PURPLE}=============================${NC}"
    echo -e "${PURPLE}  Go 安装选项${NC}"
    echo -e "${PURPLE}=============================${NC}"
    local latest_version=$(get_latest_go_version)
    echo "  1) 安装最新稳定版 (${latest_version})"
    echo "  2) 安装指定版本"
    echo "  0) 返回上级菜单"
    echo
    read -p "请选择: " -r go_choice
    echo

    local GO_VERSION=""
    case $go_choice in
        1) GO_VERSION="$latest_version" ;;
        2)
            read -p "请输入版本号 (如 1.24.4): " -r GO_VERSION
            ;;
        0) return ;;
        *) error "无效选择" ;;
    esac

    if [[ -z "$GO_VERSION" ]]; then
        error "版本号不能为空"
    fi

    log "正在安装 Go ${GO_VERSION}..."

    ARCH="amd64"
    OS="linux"
    GO_TAR="go${GO_VERSION}.${OS}-${ARCH}.tar.gz"
    GO_URL="https://dl.google.com/go/$GO_TAR"

    cd /tmp
    curl -# -O "$GO_URL" || error "Go ${GO_VERSION} 下载失败，请检查版本号"
    sudo rm -rf /usr/local/go
    sudo tar -C /usr/local -xzf "$GO_TAR"
    rm -f "$GO_TAR"

    success "Go ${GO_VERSION} 安装完成"
}

# 安装 Node.js (使用 nvm)
install_nodejs() {
    local current_node=""
    if command -v node &> /dev/null; then
        current_node=$(node --version)
        echo "当前已安装 Node.js: $current_node"
        read -p "是否重新安装？(y/n): " -r confirm
        if [[ ! "$confirm" =~ ^[Yy]$ ]]; then
            return
        fi
    fi

    log "正在安装 Node.js (通过 nvm)..."

    if ! command -v nvm &> /dev/null; then
        curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.39.7/install.sh | bash
    fi

    export NVM_DIR="$HOME/.nvm"
    [ -s "$NVM_DIR/nvm.sh" ] && \. "$NVM_DIR/nvm.sh"

    nvm install --lts
    nvm use --lts
    success "Node.js (LTS) 安装完成"
}

# 安装 Python (使用 pyenv)
install_python() {
    if command -v python3 &> /dev/null; then
        local ver=$(python3 --version 2>&1)
        echo "当前已安装 Python: $ver"
        read -p "是否重新安装？(y/n): " -r confirm
        if [[ ! "$confirm" =~ ^[Yy]$ ]]; then
            return
        fi
    fi

    echo
    echo -e "${PURPLE}=============================${NC}"
    echo -e "${PURPLE}  Python 安装选项${NC}"
    echo -e "${PURPLE}=============================${NC}"
    echo "  1) 安装最新稳定版 (3.14.x)"
    echo "  2) 安装 LTS 版 (3.13.x)"
    echo "  3) 安装指定版本"
    echo "  0) 返回上级菜单"
    echo
    read -p "请选择: " -r py_choice
    echo

    local PYTHON_VERSION=""
    case $py_choice in
        1) PYTHON_VERSION="3.14.3" ;;
        2) PYTHON_VERSION="3.13.5" ;;
        3)
            read -p "请输入版本号 (如 3.12.0): " -r PYTHON_VERSION
            ;;
        0) return ;;
        *) error "无效选择" ;;
    esac

    if [[ -z "$PYTHON_VERSION" ]]; then
        error "版本号不能为空"
    fi

    log "正在安装 Python $PYTHON_VERSION (通过 pyenv)..."

    sudo apt install -y make build-essential libssl-dev zlib1g-dev \
        libbz2-dev libreadline-dev libsqlite3-dev libffi-dev liblzma-dev

    if ! command -v pyenv &> /dev/null; then
        curl https://pyenv.run | bash
    fi

    if ! grep -q 'export PYENV_ROOT' ~/.bashrc 2>/dev/null; then
        echo 'export PYENV_ROOT="$HOME/.pyenv"' >> ~/.bashrc
        echo 'command -v pyenv >/dev/null || export PATH="$PYENV_ROOT/bin:$PATH"' >> ~/.bashrc
        echo 'eval "$(pyenv init -)"' >> ~/.bashrc
    fi

    export PYENV_ROOT="$HOME/.pyenv"
    export PATH="$PYENV_ROOT/bin:$PATH"
    eval "$(pyenv init -)" 2>/dev/null || true

    log "正在安装 Python $PYTHON_VERSION (可能需要几分钟)..."
    pyenv install "$PYTHON_VERSION" || error "Python $PYTHON_VERSION 安装失败"
    pyenv global "$PYTHON_VERSION"
    success "Python $PYTHON_VERSION 安装完成"
}

# 主菜单
show_menu() {
    echo
    echo -e "${PURPLE}=============================${NC}"
    echo -e "${PURPLE}  一键开发环境管理器（终极版）${NC}"
    echo -e "${PURPLE}=============================${NC}"
    echo "  1) Rust (rustup)"
    echo "  2) Go"
    echo "  3) Node.js"
    echo "  4) Python"
    echo "  5) 安卓开发环境 (Java + SDK + NDK)"
    echo "  6) 全部安装"
    echo "  7) 验证所有安装"
    echo "  8) 自动修复缺失项"
    echo "  9) 清理缓存"
    echo " 10) 完整重装（慎用）"
    echo " 11) 检测网络环境"
    echo " 12) 导出环境清单"
    echo " 13) 一键换源"
    echo "  0) 退出"
    echo
    read -p "请选择要执行的操作（可多选，如：1 2 3）: " -r choices
    echo
    CHOICES=($choices)
}

# 主程序入口
main() {
    detect_os
    check_system_deps

    while true; do
        show_menu
        local has_action=false
        local need_network_check=false
        
        for choice in "${CHOICES[@]}"; do
            has_action=true
            if [[ "$choice" =~ ^[1-5]$ ]]; then
                need_network_check=true
            fi
        done
        
        # 如果需要安装，先检测网络
        if [[ "$need_network_check" == true ]]; then
            if ! check_network > /dev/null 2>&1; then
                echo
                warning "网络环境无法正常访问外网"
                read -p "是否进行一键换源？(y/n): " -r confirm
                if [[ "$confirm" =~ ^[Yy]$ ]]; then
                    for choice in "${CHOICES[@]}"; do
                        check_and_change_source "$choice"
                    done
                    echo
                    success "换源完成，继续安装..."
                fi
            fi
        fi
        
        for choice in "${CHOICES[@]}"; do
            case $choice in
                1)
                    check_and_change_source "1"
                    install_rust_menu ;;
                2)
                    check_and_change_source "2"
                    install_go ;;
                3)
                    check_and_change_source "3"
                    install_nodejs ;;
                4)
                    check_and_change_source "4"
                    install_python ;;
                5) install_android_dev_env ;;
                6) 
                    check_and_change_source "1"
                    check_and_change_source "2"
                    check_and_change_source "3"
                    check_and_change_source "4"
                    install_rust_only
                    install_cargo_apk
                    GO_VERSION=$(get_latest_go_version)
                    log "正在安装 Go ${GO_VERSION}..."
                    if command -v go &> /dev/null; then
                        success "Go 已存在，跳过安装"
                    else
                        ARCH="amd64" OS="linux" GO_TAR="go${GO_VERSION}.${OS}-${ARCH}.tar.gz"
                        cd /tmp && curl -# -O "https://dl.google.com/go/$GO_TAR" || error "Go 下载失败"
                        sudo rm -rf /usr/local/go && sudo tar -C /usr/local -xzf "$GO_TAR" && rm -f "$GO_TAR"
                        success "Go ${GO_VERSION} 安装完成"
                    fi
                    install_nodejs
                    PYTHON_VERSION="3.14.3"
                    log "正在安装 Python $PYTHON_VERSION (通过 pyenv)..."
                    sudo apt install -y make build-essential libssl-dev zlib1g-dev libbz2-dev libreadline-dev libsqlite3-dev libffi-dev liblzma-dev 2>/dev/null || true
                    if ! command -v pyenv &> /dev/null; then
                        curl https://pyenv.run | bash
                    fi
                    export PYENV_ROOT="$HOME/.pyenv" && export PATH="$PYENV_ROOT/bin:$PATH" && eval "$(pyenv init -)" 2>/dev/null || true
                    pyenv install "$PYTHON_VERSION" 2>/dev/null || success "Python $PYTHON_VERSION 已存在"
                    pyenv global "$PYTHON_VERSION" 2>/dev/null || true
                    success "Python $PYTHON_VERSION 安装完成"
                    ;;
                7) verify_install ;;
                8) repair_missing ;;
                9) cleanup_cache ;;
                10) full_reinstall ;;
                11) check_network || true ;;
                12) export_env_report ;;
                13) change_sources ;;
                0) echo "再见！"; exit 0 ;;
                *) warning "无效选择：$choice" ;;
            esac
        done

        if [[ "$has_action" == false ]]; then
            warning "未选择任何操作，重新显示菜单..."
            sleep 1
        else
            echo -e "${YELLOW}按回车键继续...${NC}"
            read -r
        fi
    done
}

# 启动主程序
main "$@"
