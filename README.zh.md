# Clouck 浮动时钟

在全屏工作时看一眼时间。使用 Rust 和 Slint 构建。 [English](README.md)

![时钟](docs/clock.png)

拖动时钟移动位置，拖动右下角调整大小。右键打开设置，点击 **Quit** 退出。

<img src="docs/settings.png" width="368" alt="带实时预览的时钟设置">

- 选择预设配色，也可以输入六位十六进制颜色值，如 `#F7F6EF`。
- 调整时区、字号、背景透明度和置顶选项。点击 **Apply** 保存，直接关闭设置窗口放弃修改。
- 点击 **Reset → Restore** 恢复默认设置和窗口位置。

## 构建

安装 rustup。项目通过 rust-toolchain.toml 指定 Rust 1.100.1。Windows 需要 MSVC 工具链及 Visual Studio C++ 构建工具。Linux 依赖见 [CI 配置](.github/workflows/ci.yml)。

```sh
cargo run --release --locked
cargo test --locked
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
```

程序使用 Winit 和 FemtoVG，需要支持 OpenGL 的桌面环境。置顶和窗口定位受窗口管理器限制，尤其在 Wayland 下。无法保证覆盖独占全屏应用。

## 配置

兼容旧版 ClouckConfig XML。背景色按 #AARRGGBB 存储。窗口大小使用逻辑像素，位置使用物理像素，迁移后如缩放比例改变可能需要重新拖动定位。

| 平台 | 配置文件 |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Clouck\Clouck\config.xml` |
| macOS | `~/Library/Preferences/Clouck/Clouck/config.xml` |
| Linux | `$XDG_CONFIG_HOME/Clouck/Clouck/config.xml`，默认位于 `~/.config/Clouck/Clouck/config.xml` |

推送以 v 开头的标签后，CI 在三平台检查通过时自动发布。macOS 包采用临时签名。

Clouck 源码采用 [MIT 许可证](LICENSE)。第三方依赖适用各自的许可证。可在 **About** 查看 [Slint](https://slint.dev/) 信息。
