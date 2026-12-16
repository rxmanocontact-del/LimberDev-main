# LimberDev

[![CI](https://github.com/rxmanocontact-del/LimberDev-main/actions/workflows/ci.yml/badge.svg)](https://github.com/rxmanocontact-del/LimberDev-main/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/rxmanocontact-del/LimberDev-main?label=latest%20release)](https://github.com/rxmanocontact-del/LimberDev-main/releases/latest)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)

LimberDev is a community-built compatibility layer for running a user-supplied Xbox Series version of the title on PC. It includes graphics and input enhancements, profile launchers, and tools for preparing shaders and diagnosing startup problems.

Bring your own game files. This repository and its release packages do not contain game code, assets, saves, or proprietary SDK files. LimberDev is an independent project and is not endorsed by the game's publisher.

## Get started

1. Open [Releases](https://github.com/rxmanocontact-del/LimberDev-main/releases) and choose a package for your platform and graphics card. Start with the **FULL** package for a new installation; an **UPDATE** package is for an existing LimberDev folder.
2. Extract the package so the `Larp` directory and its contents stay together. Do not extract only the runtime executable.
3. Run `configure.cmd` and select your own game folder when prompted.
4. Choose `series-s.cmd` for the Series S profile or `series-x.cmd` for Series X, then launch the game.
5. On the first run, allow shader preparation to finish before using input. It can take several minutes and uses system memory.

For laptops, set `Larp\bin\LimberDev.exe` to **High performance** in Windows **Settings → System → Display → Graphics**. NVIDIA users can review the `nv-profile` setup in the [quick-start guide](docs/setup-and-quickstart.md).

### Choose a release

| Build | Intended use |
| --- | --- |
| **Stable for Windows/NVIDIA** | Recommended starting point for supported NVIDIA cards. |
| **AMD test build** | Experimental Windows build for AMD Radeon hardware. |
| **Linux/Proton build** | Experimental use with Wine or Proton. |

Release names and channel details change over time. Check the [release guide](docs/releases.md) before downloading. Do not mix files from different channels.

## What LimberDev offers

- Series S and Series X launch profiles.
- DLSS, FSR, and XeSS options when supported by the GPU and installed components.
- Frame generation support for compatible graphics hardware and software.
- Keyboard, mouse, and controller input features, including DualSense support.
- Optional ultrawide resolutions and an in-game performance overlay.
- Shader and pipeline preparation tools, plus utilities for collecting diagnostic logs.

Feature availability depends on the game build, GPU, driver, and release channel. See the [controls guide](docs/controls-and-input.md), [frame-generation guide](docs/frame-generation.md), and [recommended settings](docs/recommended-settings.md) for details.

## Troubleshooting and help

- Start with [Common Issues and Quick Fixes](docs/troubleshooting-and-crashes.md).
- Check the [FAQ](docs/faq.md) for setup, performance, input, and save questions.
- Read about supported settings and environment options in the [configuration reference](docs/environment-variables.md).
- For Linux/Proton setup, use the [Linux guide](docs/linux.md).
- To report a bug, open a [GitHub Issue](https://github.com/rxmanocontact-del/LimberDev-main/issues) and include your GPU, driver, CPU, memory, selected profile, and a diagnostic log archive. Remove personal information before attaching files.

## Build from source

The repository contains the runtime, shader code, tools, and build configuration. Install the toolchain described in [`rust-toolchain.toml`](rust-toolchain.toml), then follow the build notes in the repository documentation. A source build does not include game files; use your own installation when running it.

## Project history and license

LimberDev develops an open-source compatibility layer from work by the wider community. Existing copyright notices and third-party acknowledgements remain with the relevant source files and licenses.

The project is licensed under **GPL-3.0-or-later**. Read [`LICENSE`](LICENSE) before modifying or redistributing the source or compiled packages. When sharing a compiled version, provide the corresponding source and preserve all required notices.

Questions and setup help are welcome in [GitHub Discussions](https://github.com/rxmanocontact-del/LimberDev-main/discussions). Use Issues for reproducible bugs and feature requests.
