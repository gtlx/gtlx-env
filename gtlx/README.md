# gtlx - 跨平台开发环境安装器

一个用 Rust 编写的跨平台开发环境管理工具，支持 Linux、macOS 和 Windows。

## 功能特性

- **跨平台支持**: Linux (Debian/Ubuntu/Arch/Fedora/openSUSE/Alpine)、macOS、Windows
- **包管理器抽象**: apt、dnf、yum、pacman、zypper、apk、brew、choco
- **多语言支持**: Rust、Go、Node.js、Python、Java、Android SDK、Gradle
- **交互式菜单**: 简单易用的 TUI 界面
- **版本管理**: 支持 rustup/nvm/pyenv 版本切换
- **换源功能**: 支持国内镜像加速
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

### 快速开始

```bash
# 克隆仓库
git clone https://gitea.com/gtlx/gtlx-sh.git
cd gtlx-sh

# 方式一：直接运行（无需安装）
./gtlx/target/release/gtlx --help

# 方式二：安装到系统（推荐）
sudo cp ./gtlx/target/release/gtlx /usr/local/bin/gtlx
gtlx --help

# 方式三：从源码构建（如未 release 二进制）
cd gtlx
cargo build --release
./target/release/gtlx --help
```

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

# 验证已安装工具（显示版本、路径、环境变量状态）
gtlx verify

# 安装指定工具
gtlx install rust
gtlx install go
gtlx install gradle
gtlx install nodejs
gtlx install python
gtlx install java
gtlx install android-sdk
gtlx install docker
gtlx install flutter

# 安装指定版本
gtlx install go --version 1.24.0
gtlx install java 21

# 强制重新安装
gtlx install rust --force

# 卸载工具
gtlx uninstall rust
gtlx uninstall go

# 查看工具安装状态
gtlx status rust

# 版本管理
gtlx version list rust    # 查看已安装版本
gtlx version switch rust  # 切换版本

# 换源命令
gtlx mirror list          # 查看当前镜像
gtlx mirror china        # 切换到国内镜像
gtlx mirror reset        # 重置为官方源
gtlx mirror set rust <url>  # 设置指定工具的镜像

# 语言切换
gtlx lang en             # 切换到英文
gtlx lang zh             # 切换到中文
```

### 交互式菜单

```bash
gtlx menu
```

交互式菜单支持：
- 安装/卸载工具（含 Android SDK/NDK 子菜单）
- 基础软件安装 (unzip, curl, git 等)
- 版本选择（含返回选项）
- 换源设置
- 语言切换
- 验证安装状态

### 验证功能说明

`gtlx verify` 命令会检查每个已安装工具并显示：
- 版本号
- 安装路径
- 环境变量配置状态

示例输出：
```
  [✓] rust: rustc 1.94.1 (Path: /home/gtlx/.rustup/toolchains/stable-x86_64-unknown-linux-gnu)
      ✓ ENV OK
  [✓] go: go version go1.25.5 linux/amd64 (Path: /usr/local/go)
      ✓ ENV OK
  [✓] nodejs: v20.19.2 (Path: $HOME/.nvm)
      ✓ ENV OK
  [ ] java: 未安装
  [✓] android-sdk: Android SDK at /home/gtlx/android-sdk (Path: /home/gtlx/android-sdk)
      ✓ ENV OK
```

### 环境要求

- Linux (Debian/Ubuntu/Arch/Fedora/openSUSE/Alpine 测试通过)
- macOS / Windows (部分功能)
- 需要 root 权限安装工具 (`sudo`)
- 需要网络连接下载安装包
- 建议安装 `pkg-config` 和 `libssl-dev`（部分工具依赖）

## 支持的工具

| 工具 | 安装方式 | 默认版本 | 版本管理器 |
|------|----------|----------|------------|
| Rust | rustup | stable | rustup |
| Go | 二进制 | 最新稳定版 | 无 |
| Gradle | 官方二进制 | 最新稳定版 | 无 |
| Node.js | nvm | LTS | nvm |
| Python | pyenv + pacman/apt/dnf/yum/zypper/apk | 3.13.x | pyenv |
| Java | pacman/apt/dnf/yum/zypper/apk (OpenJDK) | 21 | update-alternatives |
| Android SDK | cmdline-tools | 最新 | sdkmanager |
| Android NDK | 官方压缩包 | r25b | 无 |
| Docker | 官方脚本 (卸载: pacman/apt/dnf/yum/zypper/apk) | latest | 无 |
| Flutter | git clone | stable | git |
| Essentials | pacman/apt/dnf/yum/zypper/apk | - | 无 |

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
├─────────────────────────────────────┤
│       版本管理器层                  │  ← 切换不同版本
├─────────────────────────────────────┤
│         国际化层                    │  ← 中英文支持
└─────────────────────────────────────┘
```

### 核心模块

```
gtlx/
├── src/
│   ├── main.rs              # 入口点
│   ├── cli/                 # 命令行接口
│   │   └── mod.rs           # 命令定义和交互菜单
│   ├── distro/              # 操作系统和发行版检测
│   │   └── mod.rs
│   ├── packagemanager/      # 包管理器抽象
│   │   └── mod.rs
│   ├── installer/           # 工具安装器插件
│   │   ├── mod.rs           # Installer trait 定义
│   │   ├── rust.rs
│   │   ├── go.rs
│   │   ├── gradle.rs
│   │   ├── nodejs.rs
│   │   ├── python.rs
│   │   ├── java.rs
│   │   └── android.rs
│   ├── version_manager/    # 版本管理器
│   │   └── mod.rs           # rustup/nvm/pyenv 集成
│   ├── config/              # 配置管理
│   │   └── mod.rs
│   ├── i18n/                # 国际化
│   │   └── mod.rs           # 中英文翻译
│   └── utils/               # 工具函数
│       ├── error.rs
│       ├── logging.rs
│       └── network.rs
├── Cargo.toml               # 项目配置
└── README.md                # 本文档
```

### 模块说明

| 模块 | 职责 |
|------|------|
| `cli` | 解析命令行参数，交互式菜单 |
| `distro` | 检测 Linux 发行版 (Debian/Ubuntu/Arch 等) |
| `packagemanager` | 抽象 apt/dnf/yum/pacman 等包管理器 |
| `installer` | 各开发工具的安装逻辑 |
| `version_manager` | 版本切换 (rustup/nvm/pyenv) |
| `config` | 配置文件读写、镜像配置 |
| `i18n` | 中文/英文语言切换 |
| `utils` | 网络检测、日志、错误处理 |

## 换源功能

国内用户可使用镜像加速下载：

| 工具 | 官方源 | 国内镜像 |
|------|--------|----------|
| Rust | crates.io | mirrors.tuna.tsinghua.edu.cn |
| Node.js | registry.npmjs.org | registry.npmmirror.com |
| Python | pypi.org | pypi.tuna.tsinghua.edu.cn |
| Go | go.dev | goproxy.cn |
| Maven | repo.maven.apache.org | maven.aliyun.com |

### 使用方式

```bash
# 交互式菜单
gtlx menu  # 选择"换源设置"

# 命令行
gtlx mirror list    # 查看当前镜像
gtlx mirror china   # 切换到国内镜像
gtlx mirror reset   # 重置为官方源
gtlx mirror set rust <镜像URL>  # 设置指定工具的镜像
```

配置文件: `~/.config/gtlx/config.toml`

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

### Q: 开发过程中遇到了哪些 Rust 编译问题？
A: 本次重构遇到了以下几类问题，记录在此供参考：

1. **`format!` 宏的花括号陷阱**
   - 在 `format!` 字符串中，`{}/temp` 会被解析为 `{}` + `/temp`
   - 导致占位符数量多于实际参数，编译失败
   - 解决：路径中的花括号提前拼成变量再传入

2. **`str` vs `&str` 类型比较**
   - `*name` 解引用后是 `str`，而 `"android-ndk"` 是 `&str`
   - 不能直接比较，需要写成 `name == "android-ndk"`
   - 或 `"android-ndk" == *name`

3. **未使用变量被视为编译错误**
   - `let version = ...` 但后面未使用 → 编译失败
   - 解决：加下划线前缀 `let _version = ...`

4. **文件替换导致语法损坏**
   - 用 Python 脚本批量替换函数时，花括号匹配计算出错
   - 导致 `unclosed delimiter` 错误
   - 解决：`git checkout -- file` 恢复后重试

5. **Rust 编译反馈慢**
   - 每次修改后 `cargo build` 约需 50 秒
   - 调试周期长，需要耐心

## 许可证

MIT License
