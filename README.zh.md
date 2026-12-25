# Clouck 浮动时钟

[![Release](https://github.com/MetalSO/clouck/actions/workflows/release.yml/badge.svg?branch=main&event=push)](https://github.com/MetalSO/clouck/actions/workflows/release.yml)
[![GitHub Release](https://img.shields.io/github/v/release/MetalSO/clouck)](https://github.com/MetalSO/clouck/releases/latest)

[English](README.md) · [下载发布版](https://github.com/MetalSO/clouck/releases/latest) · [从源码构建](#从源码构建)

Clouck 是一款用 Rust 和 Slint 编写的桌面浮动时钟。它显示时、分、秒，可固定在其他窗口上方，也可以显示另一个时区的时间。

![深色背景的 Clouck 浮动时钟](docs/clock.png)

## 快速开始

从[发布页](https://github.com/MetalSO/clouck/releases)下载与系统对应的压缩包并解压。Windows 运行 `clouck.exe`，macOS 打开 `Clouck.app`，Linux 运行 `./clouck`。

从 **v2.0.2** 起，设置窗默认居中，可双击右键退出，按 Esc 关闭设置。旧版 v2.0.0 可在设置中点击 **Quit** 退出。

| 操作 | 方法 |
| --- | --- |
| 移动或调整大小 | 拖动时钟移动，拖动右下角调整大小。下次启动会恢复位置和尺寸。 |
| 打开设置 | 右键单击时钟，稍候片刻。设置窗会居中盖住时钟，靠近屏幕边缘时自动向内调整。 |
| 保存或放弃修改 | 点击 **Apply** 保存。按 **Esc** 或关闭设置窗可放弃本次修改。 |
| 恢复默认值 | 点击 **Reset → Restore**，同时重置外观、时区和窗口位置。 |
| 退出时钟 | 在时钟上连续按两次鼠标右键，或在设置中点击 **Quit**。 |

设置窗会实时预览效果。可以从五套配色中选择，或输入 `#RRGGBB` 自定义文字和背景颜色。字号和背景透明度可以单独调整。**Time zone** 可选本地时间或 IANA 时区，**Always on top** 控制置顶。

<details>
<summary>查看设置界面</summary>

<img src="docs/settings.png" width="368" alt="时钟设置与实时预览">

</details>

## 从源码构建

### 1. 获取源码

以下命令获取最新的 `main` 分支。已有源码可直接进入仓库根目录。要复现特定版本，可在 `git clone` 后加上对应标签，例如 `--branch v2.0.0`。

```sh
git clone https://github.com/MetalSO/clouck.git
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

## 配置文件

移动和缩放会自动保存，其他设置点击 **Apply** 后写入 `config.xml`。兼容旧版 `ClouckConfig` 格式。若 XML 损坏，程序会在同一目录备份为 `config.invalid.xml`，然后使用默认值。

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

## 发布与补发

推送到 `main` 即可触发发布，无需手动打标签。Windows、Linux 和 macOS 通用包全部构建成功并通过 SHA-256 校验后，工作流会为该提交创建标签和 Release，附上三个压缩包及各自的校验文件。拉取请求只运行检查和构建。

版本号以 `Cargo.toml` 的包版本为起点，补丁号加上此后主线的提交数。例如，设置为 `2.1.0` 的提交对应 `v2.1.0`，下一个主线提交对应 `v2.1.1`。切换版本系列时同步更新 `Cargo.toml` 和 `Cargo.lock`。同一提交重跑不会覆盖已发布的版本。

构建失败时可重跑失败的任务。若已有更新的推送，旧构建会跳过发布，因此版本号可能不连续。也可以直接推送独立的版本标签触发发布。

补发某个平台时，打开 [Actions → Release](https://github.com/MetalSO/clouck/actions/workflows/release.yml)，点击 **Run workflow**。

1. 保持工作流分支为 `main`，填写已有标签（如 `v2.0.0`）。源码取自该标签。
2. 选择平台。macOS 默认构建 **Universal** 通用包，也可指定 Apple Silicon 或 Intel。
3. 勾选 **Attach missing assets** 补传缺失附件。默认只生成构建产物，已有附件不会被覆盖。

## 许可

Clouck 源码采用 [MIT 许可证](LICENSE)。第三方依赖适用各自的许可证。可在 **About** 查看 [Slint](https://slint.dev/) 信息。
