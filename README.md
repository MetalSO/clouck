# Clouck

[![Windows](https://github.com/MetalSO/clouck/actions/workflows/windows.yml/badge.svg?branch=main)](https://github.com/MetalSO/clouck/actions/workflows/windows.yml)
[![Linux](https://github.com/MetalSO/clouck/actions/workflows/linux.yml/badge.svg?branch=main)](https://github.com/MetalSO/clouck/actions/workflows/linux.yml)
[![macOS](https://github.com/MetalSO/clouck/actions/workflows/macos.yml/badge.svg?branch=main)](https://github.com/MetalSO/clouck/actions/workflows/macos.yml)

[中文](README.zh.md) · [Releases](https://github.com/MetalSO/clouck/releases) · [Build guide](#build-from-source)

Clouck is a floating desktop clock built with Rust and Slint. Keep the time in sight while working in a full-screen editor.

![Clouck](docs/clock.png)

## Using Clouck

- **Move and resize** by dragging the clock or its lower-right corner.
- **Appearance** — Right-click to preview five palettes or enter custom `#RRGGBB` colors. Adjust font size and background opacity independently.
- **Time zone and stacking** — Choose local time or an IANA time zone. Select **Always on top** to keep the clock above other windows.
- **Save or reset** — Choose **Apply** to save, or close preferences to discard changes. **Reset → Restore** also resets the time zone and window position.

<details>
<summary>Preview the settings panel</summary>

<img src="docs/settings.png" width="368" alt="Clock preferences with live preview">

</details>

## Build from source

### 1. Choose a source version

To build **v2.0.0**, run the commands below. Omit `--branch v2.0.0` for the latest **main** branch. If you already have the source, start in the repository root.

```sh
git clone --branch v2.0.0 https://github.com/MetalSO/clouck.git
cd clouck
```

### 2. Prepare your platform

Use [rustup](https://rustup.rs/) on all platforms. [rust-toolchain.toml](rust-toolchain.toml) selects Rust **1.100.1**. Cargo fetches Slint **1.19.1** as pinned in [Cargo.lock](Cargo.lock).

| Platform | Requirements |
| --- | --- |
| Windows | Use the MSVC toolchain with the **Desktop development with C++** workload and Windows SDK in Visual Studio Build Tools. |
| macOS | Use Xcode Command Line Tools (`xcode-select --install`). |
| Linux | Use a C/C++ compiler, pkg-config and graphics libraries. On Ubuntu or Debian, run the commands below. |

```sh
sudo apt update
sudo apt install build-essential pkg-config libxkbcommon-dev libwayland-dev libfontconfig1-dev libgl1-mesa-dev
```

### 3. Build and run

The same commands work on all three platforms. Choose the command for your preferred profile. `cargo run` builds the app before launching it.

| Profile | Build only | Build and run |
| --- | --- | --- |
| Development (Dev) | `cargo build --locked` | `cargo run --locked` |
| Optimized (Release) | `cargo build --release --locked` | `cargo run --release --locked` |

| Platform | Dev binary | Release binary |
| --- | --- | --- |
| Windows | `target\debug\clouck.exe` | `target\release\clouck.exe` |
| macOS / Linux | `target/debug/clouck` | `target/release/clouck` |

Local builds produce executables. [GitHub Actions](.github/workflows/build.yml) also packages a Windows ZIP, a macOS app bundle (`Clouck.app`) and a Linux tar.gz archive.

> Running Clouck requires an OpenGL-capable desktop. On Wayland, stacking and positioning depend on the compositor. Exclusive full-screen apps may cover the clock.

## Releases

Push a version tag such as `v2.0.1` to create a release. Each platform uploads its archive and matching `.sha256` file independently, even if another platform fails.

To rebuild a platform, open [Actions → Release](https://github.com/MetalSO/clouck/actions/workflows/release.yml) and choose **Run workflow**.

1. Keep the workflow branch on `main` and enter an existing tag such as `v2.0.0`. The build uses the tagged source.
2. Choose a platform. macOS defaults to **Universal**, with Apple Silicon and Intel available separately.
3. Select **Attach missing assets** to publish missing files. By default, the run produces workflow artifacts only. Existing release assets are preserved.

## Configuration

Clouck saves preferences in `config.xml` and reads the legacy `ClouckConfig` format.

| Platform | Default path |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Clouck\Clouck\config.xml` |
| macOS | `~/Library/Preferences/Clouck/Clouck/config.xml` |
| Linux | `~/.config/Clouck/Clouck/config.xml` |

On Linux, `XDG_CONFIG_HOME` overrides `~/.config` when set.

## Development checks

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

## License

Clouck source is [MIT licensed](LICENSE). Dependencies retain their own licenses. [Slint](https://slint.dev/) attribution is available in **About**.
