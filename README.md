# gtlx-sh

编程环境一键安装脚本

## 版本说明

| 文件 | 说明 |
|------|------|
| `install-debian.sh` | 原版基础功能 |
| `install-debian-pro.sh` | **专业版** - 新增网络检测和一键换源功能 |

## 安装方式

| 语言 | 安装方式 |
|------|----------|
| Rust | 官方脚本 [rustup](https://sh.rustup.rs) |
| Go | 官方二进制包 (dl.google.com) |
| Node.js | [nvm](https://github.com/nvm-sh/nvm) (Node Version Manager) |
| Python | [pyenv](https://github.com/pyenv/pyenv) |
| Android SDK | Android SDK Command Line Tools |
| Android NDK | Android SDK Command Line Tools |
| Java JDK | [Eclipse Temurin](https://adoptium.net/temurin/releases/) |

## 使用方法

```bash
bash install-debian-pro.sh
```

### 网络检测优化

- 超时时间：3秒（避免长时间等待）
- 输出格式：一行显示所有检测结果（●绿色=成功，○红色=失败）
- 镜像源检测：外网不通时自动检测国内镜像站

### 功能菜单

1. Rust (rustup)
2. Go
3. Node.js
4. Python
5. 安卓开发环境 (Java + SDK + NDK)
6. 全部安装
7. 验证所有安装
8. 自动修复缺失项
9. 清理缓存
10. 完整重装（慎用）
11. 检测网络环境
12. 导出环境清单
13. 一键换源
0. 退出

### 专业版额外功能（install-debian-pro.sh）

- **网络检测**：自动检测能否访问外网，换源后自动识别国内镜像站
- **一键换源**：支持 APT/Go/NPM/pip/Cargo 换源
- **自动换源提醒**：安装前检测网络，网络不通时提示换源

### 一键换源子菜单

1. APT 换源（阿里云）
2. APT 换源（清华源）
3. Go 换源（goproxy.cn）
4. NPM 换源（淘宝）
5. pip 换源（清华）
6. Cargo 换源（USTC）
7. 全部换源
0. 返回

### Rust 安装子菜单

1. 仅安装 Rust (rustup)
2. 仅安装 cargo-apk
0. 返回上级菜单

### 安卓开发环境子菜单

1. Java JDK
2. Android SDK
3. Android NDK
4. 全部安装 (Java + SDK + NDK)
0. 返回上级菜单
