# Clouck 浮动时钟

[![Windows](https://github.com/MetalSO/clouck/actions/workflows/windows.yml/badge.svg?branch=main)](https://github.com/MetalSO/clouck/actions/workflows/windows.yml)
[![Linux](https://github.com/MetalSO/clouck/actions/workflows/linux.yml/badge.svg?branch=main)](https://github.com/MetalSO/clouck/actions/workflows/linux.yml)
[![macOS](https://github.com/MetalSO/clouck/actions/workflows/macos.yml/badge.svg?branch=main)](https://github.com/MetalSO/clouck/actions/workflows/macos.yml)

[English](README.md) · [版本发布](https://github.com/MetalSO/clouck/releases) · [构建指南](#从源码构建)

Clouck 是用 Rust 和 Slint 构建的桌面浮动时钟。全屏写代码时，不用切出编辑器就能看到时间。

![Clouck](docs/clock.png)

## 功能与操作

- **移动与缩放**　拖动时钟移动位置，拖动右下角调整大小。
- **外观**　右键打开设置，预览五套配色，或输入 `#RRGGBB` 自定义文字和背景颜色。字号和背景透明度可单独调整。
- **时区与置顶**　选择本地时间或 IANA 时区，勾选 **Always on top** 保持置顶。
- **保存与重置**　点击 **Apply** 保存，直接关闭设置窗口放弃修改。**Reset → Restore** 同时重置外观、时区和窗口位置。

<details>
<summary>查看设置界面</summary>

<img src="docs/settings.png" width="368" alt="时钟设置与实时预览">

</details>

## 从源码构建

### 1. 选择源码版本

构建已发布的 **v2.0.0**，在终端执行以下命令。要跟进 **main** 分支的最新改动，去掉 `--branch v2.0.0`。已有源码可直接进入仓库根目录。

```sh
git clone --branch v2.0.0 https://github.com/MetalSO/clouck.git
cd clouck
```

### 2. 准备构建环境

各平台都使用 [rustup](https://rustup.rs/)。[工具链文件](rust-toolchain.toml)指定 Rust **1.100.1**，[Cargo.lock](Cargo.lock) 锁定 Slint **1.19.1**。Cargo 会自动获取 Slint 依赖。

| 平台 | 构建要求 |
| --- | --- |
| Windows | 使用 MSVC 工具链。Visual Studio Build Tools 需勾选“使用 C++ 的桌面开发”，包含 Windows SDK。 |
| macOS | 需要 Xcode 命令行工具，可运行 `xcode-select --install`。 |
| Linux | 需要 C/C++ 编译器、pkg-config 和图形库。Ubuntu / Debian 可执行下方命令。 |

```sh
sudo apt update
sudo apt install build-essential pkg-config libxkbcommon-dev libwayland-dev libfontconfig1-dev libgl1-mesa-dev
```

### 3. 编译与运行

三平台使用相同的 Cargo 命令。按需要选择一条命令，`cargo run` 会先编译再启动时钟。

| 构建模式 | 仅编译 | 编译并运行 |
| --- | --- | --- |
| 开发版（Dev） | `cargo build --locked` | `cargo run --locked` |
| 发布版（Release） | `cargo build --release --locked` | `cargo run --release --locked` |

| 平台 | 开发版输出 | 发布版输出 |
| --- | --- | --- |
| Windows | `target\debug\clouck.exe` | `target\release\clouck.exe` |
| macOS / Linux | `target/debug/clouck` | `target/release/clouck` |

本地编译只生成可执行文件。[GitHub Actions](.github/workflows/build.yml) 另行打包 Windows ZIP、macOS 应用包（`Clouck.app`）和 Linux tar.gz。

> 运行需要支持 OpenGL 的桌面环境。Wayland 下的置顶和定位取决于合成器，独占全屏应用可能遮挡时钟。

## 发布与补发

推送版本标签（如 `v2.0.1`）后，GitHub Actions 创建 Release。各平台独立上传压缩包和同名 `.sha256` 校验文件，单个平台失败不影响其他平台。

补发某个平台时，打开 [Actions → Release](https://github.com/MetalSO/clouck/actions/workflows/release.yml)，点击 **Run workflow**。

1. 保持工作流分支为 `main`，填写已有标签（如 `v2.0.0`）。源码取自该标签。
2. 选择平台。macOS 默认构建 **Universal** 通用包，也可指定 Apple Silicon 或 Intel。
3. 勾选 **Attach missing assets** 补传缺失附件。默认只生成构建产物，已有附件不会被覆盖。

## 配置文件

设置自动保存到 `config.xml`，兼容旧版 `ClouckConfig` 格式。

| 平台 | 默认路径 |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Clouck\Clouck\config.xml` |
| macOS | `~/Library/Preferences/Clouck/Clouck/config.xml` |
| Linux | `~/.config/Clouck/Clouck/config.xml` |

Linux 若设置了 `XDG_CONFIG_HOME`，该目录会替代 `~/.config`。

## 开发检查

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

## 许可

Clouck 源码采用 [MIT 许可证](LICENSE)。第三方依赖适用各自的许可证。可在 **About** 查看 [Slint](https://slint.dev/) 信息。
