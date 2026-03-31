# gtlx - 跨平台开发环境安装器

一个用 Rust 编写的跨平台开发环境管理工具，支持 Linux、macOS 和 Windows。

## 功能特性

- **跨平台支持**: Linux (Debian/Ubuntu/Arch/Fedora/openSUSE/Alpine)、macOS、Windows
- **包管理器抽象**: apt、dnf、yum、pacman、zypper、apk、brew、choco
- **多语言支持**: Rust、Go、Node.js、Python、Java、Android SDK
- **交互式菜单**: 简单易用的 TUI 界面
- **插件架构**: 易于扩展新工具

## 安装

### 从源码编译

```bash
# 克隆仓库
git clone https://gitea.com/gtlx/gtlx-sh.git
cd gtlx-sh/gtlx

# 编译
cargo build --release

# 安装到系统
sudo cp target/release/gtlx /usr/local/bin/
```

### 预编译二进制

从 [Release 页面](https://gitea.com/gtlx/gtlx-sh/releases) 下载对应平台的二进制文件。

### 快速运行（不安装）

```bash
cd gtlx-sh/gtlx

# 编译（如未编译）
cargo build --release

# 运行
./target/release/gtlx --help

# 或使用调试版本
./target/debug/gtlx --help
```

## 使用方法

### 命令行

```bash
# 查看帮助
gtlx --help

# 检测系统发行版
gtlx detect

# 检查网络连接
gtlx network

# 列出所有可用工具及安装状态
gtlx list

# 验证已安装工具
gtlx verify

# 安装指定工具
gtlx install rust
gtlx install go
gtlx install gradle
gtlx install nodejs
gtlx install python
gtlx install java
gtlx install android-sdk

# 安装指定版本
gtlx install go --version 1.24.0

# 强制重新安装
gtlx install rust --force

# 卸载工具
gtlx uninstall rust
gtlx uninstall go

# 查看工具安装状态
gtlx status rust
```

### 交互式菜单

```bash
gtlx menu
```

## 支持的工具

| 工具 | 安装方式 | 默认版本 |
|------|----------|----------|
| Rust | rustup | stable |
| Go | 二进制 | 最新稳定版 |
| Gradle | 官方二进制 | 最新稳定版 |
| Node.js | nvm | LTS |
| Python | pyenv | 3.13.x |
| Java | apt (OpenJDK) | 21 |
| Android SDK | cmdline-tools | 最新 |

## 配置

配置文件位于: `~/.config/gtlx/config.toml`

```toml
[global]
auto_update = true
timeout = 30

[tools.rust]
enabled = true
install_method = "rustup"

[tools.go]
enabled = true
install_method = "binary"
```

## 架构设计

```
┌─────────────────────────────────────┐
│           CLI 层 (clap)             │  ← 命令行解析
├─────────────────────────────────────┤
│         发行版检测层                │  ← 检测 OS/发行版
├─────────────────────────────────────┤
│       包管理器抽象层                │  ← 统一包管理接口
├─────────────────────────────────────┤
│         安装策略层                  │  ← 各种安装方法
├─────────────────────────────────────┤
│         插件系统                    │  ← 每个工具一个插件
└─────────────────────────────────────┘
```

### 核心模块

- `cli/`: 命令行接口
- `distro/`: 操作系统和发行版检测
- `packagemanager/`: 包管理器抽象
- `installer/`: 工具安装器插件
- `config/`: 配置管理
- `utils/`: 工具函数

## 开发

### 添加新工具

1. 在 `installer/` 目录创建新文件，如 `docker.rs`
2. 实现 `Installer` trait
3. 在 `installer/mod.rs` 的 `get_all_installers()` 中注册

```rust
pub struct DockerInstaller;

impl Installer for DockerInstaller {
    fn name(&self) -> &str { "docker" }
    
    fn check_installed(&self) -> Option<String> {
        // 检测是否已安装
    }
    
    fn install(&self, options: InstallOptions) -> Result<()> {
        // 安装逻辑
    }
    
    fn uninstall(&self) -> Result<()> {
        // 卸载逻辑
    }
    
    fn verify(&self) -> Result<bool> {
        // 验证安装
    }
}
```

### 运行测试

```bash
cargo test
```

### 代码检查

```bash
cargo clippy
cargo fmt
```

## 常见问题

### Q: 提示找不到 pkg-config
A: 安装开发包:
- Debian/Ubuntu: `sudo apt install pkg-config libssl-dev`
- Fedora: `sudo dnf install pkgconf-pcre-devel openssl-devel`
- macOS: `brew install pkg-config`

### Q: 网络下载失败
A: 工具会自动尝试多个镜像源，如仍有问题可手动设置代理。

### Q: 权限不足
A: 部分安装操作需要 sudo 权限，脚本会提示输入密码。

## 许可证

MIT License
