# LimberDev

LimberDev is a community compatibility project and desktop launcher for running a user-provided Xbox Series version of the title on Windows. It combines a native runtime, graphics options, controller tools, and setup helpers in one portable folder.

You must provide your own game files. This project does not include game code, assets, saves, proprietary SDK files, or shader caches. LimberDev is independent of the game's publisher and is not endorsed by it.

## What LimberDev includes

- A Windows x64 runtime and graphical launcher.
- NVIDIA-focused graphics options, with experimental support for selected AMD GPUs.
- DLSS, FSR, and XeSS options where supported by the installed hardware and runtime components.
- Controller configuration, native keyboard and mouse support, and an in-game settings menu.
- An optional performance overlay, ultrawide display support, and shader preparation tools.
- Runtime setup and repair helpers in the launcher.

Linux use through Wine or Proton is experimental. See the [Linux guide](linux/README.md) before trying it.

## System requirements

- Windows 10 or Windows 11, 64-bit.
- An x86-64-v3 processor with AVX2.
- A Direct3D 12 graphics card and driver with enhanced barriers, Shader Model 6.6, Resource Binding Tier 3, and 32-lane wave support. Hardware ray tracing also requires DXR.
- Microsoft Edge WebView2 Runtime for the graphical launcher.
- The Microsoft Direct3D 12 Agility SDK and optional upscaler or controller runtimes for the features you use. Install these from the launcher's **Runtimes** page.

NVIDIA GeForce RTX is the primary tested configuration. AMD Radeon RDNA 2 and newer support is experimental; Intel graphics are not verified. Results vary by GPU, driver, game build, and graphics profile.

## Download and install

1. Open the [LimberDev releases](https://github.com/rxmanocontact-del/LimberDev-main/releases) and choose the full package for your platform. A full package contains the runtime, launcher, replacement shaders, and supporting files.
2. Extract the package to a writable folder outside the game directory, for example `C:\Games\LimberDev`.
3. Keep the files together. The launcher and runtime need the accompanying shader and support folders.
4. Start `LimberDevLauncher.exe`.
5. On **Play**, select the folder containing your own game installation. Open **Runtimes** and install the recommended components for your GPU and selected features.
6. Use **Check setup** on the **System** page if the launcher reports a missing dependency. Use **Repair** for runtime files that fail verification.
7. Choose a graphics profile, then select **Play**.

If Windows reports that WebView2 is missing, install or repair the Evergreen WebView2 Runtime and reopen the launcher.

## Portable folder layout

Keep the full extracted folder together. A typical Windows installation looks like this:

```text
LimberDev/
├── LimberDev.exe
├── LimberDevLauncher.exe
├── shader-replace/
├── scripts/
├── licenses/
└── other files from the full package
```

Do not distribute a single executable as a substitute for the full package. Other users will not inherit your local game path or settings; each person selects their own game folder on first launch.

## First launch and common settings

- The launcher follows the Windows display language by default. Change it under **Settings → Game & Paths → Launcher Language**.
- Graphics choices are on **Play** and save automatically. Controller bindings are under **Settings → Controls**.
- Use **Settings → Game & Paths → Skip Intro Movies** to control whether the opening videos play.
- If a PlayStation controller is not detected, install SDL3 under **Runtimes**, select **SDL** for PlayStation input, and restart the game.
- If the pointer remains visible during controller play, try `LARP_HIDE_PAD_CURSOR=1`.
- On a laptop with both integrated and dedicated graphics, set `LimberDev.exe` to **High performance** in Windows **Settings → System → Display → Graphics**.

The runtime and launcher can use folders beside the program for a portable setup. Run `LimberDev.exe config` to see the active data and cache paths. You can set `LARP_DATA_DIR` or `LARP_CACHE_DIR` to choose other locations.

## Graphics and performance options

LimberDev supports several rendering paths, depending on the game profile, GPU, driver, and installed runtimes:

- DLSS, FidelityFX Super Resolution, and Intel XeSS upscaling.
- Frame generation options provided by supported graphics runtimes.
- Hardware ray tracing where supported by the selected profile and graphics card.
- A performance panel toggled in-game with **F9** and configurable from **Graphics** or **F10 → Picture**.
- Shader preparation to reduce pauses while the game builds pipelines. The first run can take longer and may use substantial memory.
- Ultrawide and custom display resolutions through the launcher's **Graphics** page.

Start with a conservative graphics profile, then change one option at a time. If you see missing objects, flicker, or crashes, restore the recommended settings for your GPU and check the launcher log.

## Keyboard and mouse

The runtime includes native keyboard and mouse controls. The default bindings cover common on-foot and vehicle actions; edit them in the launcher's **Settings → Controls** page. The in-game **F10 → Controls** menu can also change supported bindings while playing.

Useful in-game keys include:

| Key | Action |
| --- | --- |
| **F5** | Toggle the supported on-foot mode |
| **F6** | Lock or release the mouse cursor |
| **F7** | Switch camera mode on supported game builds |
| **F9** | Show or hide the performance panel |
| **F10** | Open in-game settings and controls |
| **Alt+Enter** | Toggle borderless fullscreen |

Bindings are configurable and may differ if you have changed your control settings.

## Mods and saves

The launcher provides a **Mods** page for managing compatible native mods. Only install files from sources you trust: native mods can access files and run code on your computer. Close the game before enabling or disabling mods.

Save import tools preserve existing saves by backing them up before an import. Keep your own backups before moving installations or changing game folders.

## Command line

Open PowerShell in the extracted LimberDev folder. The launcher is optional when using the runtime directly. For example, install selected runtime components and start the game with the Series S profile:

```powershell
.\scripts\get-runtimes.ps1 -Components D3D12,DLSS,Streamline,FSR,SDL3
.\LimberDev.exe run 'F:\Games\YourGame\game_scarlett_master.exe' --execute --console series-s
```

To inspect the active paths:

```powershell
.\LimberDev.exe config
```

The runtime downloader verifies pinned SHA-256 digests and stores the relevant license terms beside downloaded components. Omit optional components you do not need.

## Troubleshooting

- **The launcher cannot find the game:** select the folder containing the game's main executable and data files, not the LimberDev folder.
- **A runtime file is missing or damaged:** open **Runtimes** and use **Repair**.
- **The game closes during startup:** check `launcher.log`, confirm the selected GPU and graphics profile, and ensure the full package was extracted with its folders intact.
- **Long pauses on the first run:** shader translation and pipeline preparation can take time. Keep the shader cache when updating.
- **An update behaves unexpectedly:** use a full package that matches your platform and release channel; keep a copy of custom settings and mods.
- **Need more detail?** Read the [Linux guide](linux/README.md), the documentation in `docs/`, and the release notes in `CHANGELOG.md`.

## Build from source

The repository includes the runtime, launcher, shader sources, and build scripts. Install the toolchains listed in the repository's Rust and launcher configuration files, then follow the build instructions in [`scripts/build-release.ps1`](scripts/build-release.ps1) and [`scripts/check.ps1`](scripts/check.ps1). Builds do not contain game files; supply your own game installation when running the program.

## License and acknowledgements

LimberDev is distributed under **GPL-3.0-or-later**. See [`LICENSE`](LICENSE) and the license files in the repository for the complete terms and third-party notices. When distributing a compiled version, provide access to the corresponding source and preserve all notices required by those licenses.

The project builds on work from the open-source compatibility-layer community and includes third-party components and contributions. Their notices remain with the source and license files. Names and product marks belong to their respective owners.
