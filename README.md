# Clouck

A small floating clock for full-screen work, built with Rust and Slint. [中文](README.zh.md)

![Clouck](docs/clock.png)

Drag to move. Drag the lower-right corner to resize. Right-click to open preferences or quit.

Choose a palette or enter custom #RRGGBB colors. Preview changes to background opacity, font size and time zone before selecting **Apply**. Close the panel to discard edits. **Reset → Restore** also resets window placement.

<details>
<summary>Preferences</summary>

<img src="docs/settings.png" width="368" alt="Clouck preferences with live preview">

</details>

## Build

Install rustup. The project pins Rust 1.100.1 in rust-toolchain.toml. On Windows use the MSVC toolchain and Visual Studio C++ build tools. Linux build dependencies are listed in [CI](.github/workflows/ci.yml).

```sh
cargo run --release --locked
cargo test --locked
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
```

The app uses the Winit backend and FemtoVG renderer. A graphical desktop with OpenGL support is required. Window stacking and positioning depend on the compositor, especially on Wayland. Exclusive full-screen overlays are not guaranteed.

## Settings

The XML reader accepts the legacy ClouckConfig format. The background uses #AARRGGBB on disk. Window size is logical, position is in physical pixels. Check placement after migrating between scaling factors.

| Platform | File |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Clouck\Clouck\config.xml` |
| macOS | `~/Library/Preferences/Clouck/Clouck/config.xml` |
| Linux | `$XDG_CONFIG_HOME/Clouck/Clouck/config.xml` (defaults to `~/.config/Clouck/Clouck/config.xml`) |

## Development

- `ui/app.slint` defines the clock and preferences.
- `src/main.rs` coordinates the windows, timers and settings.
- `src/clock.rs` and `src/config.rs` handle time and XML.
- `src/platform.rs` handles window geometry and native integration.

CI builds all three platforms. Pushing a `v*` tag triggers release packaging and publication after checks pass. The macOS app is ad-hoc signed.

Clouck source is [MIT licensed](LICENSE). Dependencies retain their own licenses. [Slint](https://slint.dev/) attribution is available in **About**.
