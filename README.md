# Clouck

[![Release](https://github.com/MetalSO/clouck/actions/workflows/release.yml/badge.svg?branch=main&event=push)](https://github.com/MetalSO/clouck/actions/workflows/release.yml)
[![GitHub Release](https://img.shields.io/github/v/release/MetalSO/clouck)](https://github.com/MetalSO/clouck/releases/latest)

[中文](README.zh.md) · [Download](https://github.com/MetalSO/clouck/releases/latest) · [Build from source](#build-from-source)

Clouck is a floating desktop clock built with Rust and Slint. Keep hours, minutes and seconds visible above other windows, in your local time zone or another one.

![Clouck floating clock on a dark background](docs/clock.png)

## Quick start

Download and extract the archive for your system from [Releases](https://github.com/MetalSO/clouck/releases). Run `clouck.exe` on Windows, open `Clouck.app` on macOS, or run `./clouck` on Linux.

Version **2.0.1** adds centered settings, double right-click to quit and Esc to dismiss settings. On v2.0.0, use **Quit** in settings.

| Action | How |
| --- | --- |
| Move or resize | Drag the clock to move it or drag its lower-right corner to resize. Clouck remembers both on restart. |
| Open settings | Right-click once and pause. Settings open centered over the clock and shift inward near screen edges. |
| Save or discard | Select **Apply** to save. Press **Esc** or close the settings window to discard edits. |
| Restore defaults | Choose **Reset → Restore** to reset appearance, time zone and window position. |
| Quit | Double right-click the clock or select **Quit** in settings. |

Preview five palettes or enter custom `#RRGGBB` text and background colors. Adjust font size and background opacity independently. Choose local time or an IANA zone under **Time zone**. Toggle **Always on top** to control stacking.

<details>
<summary>Preview the settings panel</summary>

<img src="docs/settings.png" width="368" alt="Clock preferences with live preview">

</details>

## Build from source

### 1. Get the source

These commands fetch the latest `main` branch. If you already have the source, start in the repository root. To reproduce a release, add its tag after `git clone`, for example `--branch v2.0.0`.

```sh
git clone https://github.com/MetalSO/clouck.git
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

## Configuration

Clouck saves position and size automatically. **Apply** writes your other preferences to `config.xml`. Legacy `ClouckConfig` files still work. If the XML is malformed, Clouck backs it up as `config.invalid.xml` in the same folder and loads defaults.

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

## Releases

Push to `main` to publish. Once the Windows, Linux and universal macOS packages all build and pass SHA-256 verification, the workflow tags the commit and creates a release with three archives and their checksum files. Pull requests only run checks and builds.

The package version in `Cargo.toml` sets the baseline. Each subsequent first-parent commit increments the patch number. For example, the commit setting `2.0.1` releases as `v2.0.1` and the next mainline commit as `v2.0.2`. Update both `Cargo.toml` and `Cargo.lock` to start a new series. Reruns preserve existing releases.

Retry failed jobs after a build failure. Superseded builds skip publication, so version numbers can have gaps. Pushing a separate version tag also triggers a release.

To rebuild a platform, open [Actions → Release](https://github.com/MetalSO/clouck/actions/workflows/release.yml) and choose **Run workflow**.

1. Keep the workflow branch on `main` and enter an existing tag such as `v2.0.0`. The build uses the tagged source.
2. Choose a platform. macOS defaults to **Universal**, with Apple Silicon and Intel available separately.
3. Select **Attach missing assets** to publish missing files. By default, the run produces workflow artifacts only. Existing release assets are preserved.

## License

Clouck source is [MIT licensed](LICENSE). Dependencies retain their own licenses. [Slint](https://slint.dev/) attribution is available in **About**.
