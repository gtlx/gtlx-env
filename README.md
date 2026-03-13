# gtlx-sh

编程环境一键安装脚本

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
bash install-debian.sh
```

### 功能菜单

1. Rust (含 Android SDK/NDK/Java JDK)
2. Go
3. Node.js
4. Python
5. 全部安装
6. 验证所有安装
7. 自动修复缺失项
8. 导出环境清单
9. 清理缓存
10. 完整重装（慎用）
0. 退出

### Rust 安装子菜单

1. 仅安装 Rust
2. Rust + Android SDK
3. Rust + Android SDK + NDK
4. Rust + Android SDK + NDK + Java JDK
0. 返回上级菜单
