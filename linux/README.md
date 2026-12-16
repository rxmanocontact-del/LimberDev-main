# LimberDev on Linux (Experimental)

LimberDev's desktop launcher is available for Windows and Linux. On Linux, the native launcher can start the Windows runtime through [umu-launcher](https://github.com/Open-Wine-Components/umu-launcher) with Proton, or through a configured Wine prefix. The command-line scripts offer the same setup and launch path without the graphical interface. Direct3D 12 is provided through [vkd3d-proton](https://github.com/HansKristian-Work/vkd3d-proton); the Windows Agility SDK is not used on Linux.

Linux support is experimental. You need an x86-64-v3 CPU with AVX2, a current 64-bit Vulkan driver, a supported GPU, and your own game files. Check `vulkaninfo --summary` to confirm that the intended hardware GPU is available. A software renderer is not suitable. Driver, GPU, and release combinations vary in compatibility.

## Desktop quick start

Use a graphical Linux session with GTK 3, WebKitGTK 4.1, desktop fonts, and `xdg-utils` for opening links and folders. On Ubuntu 22.04, the relevant packages include `libgtk-3-0` and `libwebkit2gtk-4.1-0`.

Keep the launcher, `LimberDev.exe`, `linux/`, and `shader-replace/` together in the extracted package.

1. Install Bash, coreutils, grep, curl, cabextract, [umu-launcher](https://github.com/Open-Wine-Components/umu-launcher), and a recent [GE-Proton](https://github.com/GloriousEggroll/proton-ge-custom) or Proton Experimental. For an existing Wine prefix, see [Using Wine](#using-an-existing-wine-installation).
2. Download the Linux full archive and its `SHA256SUMS.txt` from the same release. Verify the archive against the published checksum before extracting it to a writable directory on a Linux filesystem, separate from the game files.

```bash
sha256sum LimberDev-linux-x86_64.tar.gz
# Compare the result with the release checksum before continuing.
tar -xzf LimberDev-linux-x86_64.tar.gz
cd LimberDev
./LimberDevLauncher
```

3. If you have settings from a previous installation, use **Import settings** to copy them. The original settings file is left unchanged. Select the game executable, its folder, or the parent folder containing a `game/` subdirectory.
4. Open **System** and select a runner. Start with **Proton**, the **Series S** profile, and frame generation **Off**. Automatic discovery checks common Steam locations for GE-Proton and Proton Experimental. Under **Runner paths**, you can choose a Proton or Wine executable and a separate prefix for each runner.
5. Select **Check setup**. If the shader compiler is missing, choose **Install shader compiler…**, review Microsoft's Windows SDK license, and confirm the download. The launcher verifies the downloaded files before installing them. Run the check again after installation.
6. Select **Prepare shaders** before your first session. **Full** prepares all available pipelines; **Balanced** prepares compute and previously used graphics pipelines; **Fast** translates shaders only. Initial setup can take time while umu initializes its prefix and downloads its Steam runtime.
7. Select **Play**. Close the game normally before quitting the launcher. Use **Logs** to review errors. Before sharing a log, check it for personal paths.

Use **Saves** to import, back up, or restore save data. Back up important files before changing runners or installations.

## Terminal quick start with Proton

Use the extracted Linux package. Alternatively, download the matching Windows full archive and checksum, verify it, and extract it to a writable folder on a Linux filesystem. Install Bash, coreutils, curl, cabextract, and umu-launcher through your distribution or trusted upstream packages. Install a recent GE-Proton or Proton Experimental. To select a specific Proton installation, set `PROTONPATH` to its directory.

Review Microsoft's Windows SDK license before downloading the compiler. The setup script checks the cabinet and DLL hashes before placing the compiler beside the runtime. Skip the download if the same verified compiler is already available in your prefix.

```bash
bash linux/setup.sh --install-compiler
bash linux/setup.sh --check
bash linux/run.sh --config
bash linux/run.sh --dry-run "/path/to/title" -- --console series-s
bash linux/run.sh --prepare full "/path/to/title"
LARP_FRAME_GENERATION=off bash linux/run.sh "/path/to/title" -- --console series-s
```

Only the last command starts gameplay. Replace `full` with `balanced` or `fast` to choose a shader preparation mode. Preparation uses the same prefix and cache as gameplay. `setup.sh --check` checks local files and required tools. `run.sh --print-env "/path/to/title"` previews the launch environment without starting a runner or creating state. The first Proton launch may initialize the prefix and provision umu's Steam runtime. A dry run loads the supplied image and binds imports without executing the game; it does not verify rendering.

## Using an existing Wine installation

Use a dedicated, initialized 64-bit prefix with the standard `Z:` mapping to `/`. Configure x64 **vkd3d-proton** (`d3d12.dll`, `d3d12core.dll`) and **[DXVK](https://github.com/doitsujin/dxvk)** (`dxgi.dll`) in the prefix's `drive_c/windows/system32`, or place trusted x64 copies beside `LimberDev.exe`. Wine's built-in components alone are insufficient. Do not use one prefix interchangeably with Wine and Proton.

In the launcher's **System → Runner** settings, choose **Wine**, then set the Wine executable and prefix under **Runner paths**. The wrapper requests native D3D12 and DXGI for Wine and the native shader compiler for either runner. It does not overwrite DLLs in the prefix.

## Graphics and optional libraries

The portable archives do not include optional GPU runtimes. Automatic upscaling prefers DLSS when available, then FSR, then the game's own upscaler. For FSR, use a trusted matching pair of Windows x64 files named `amd_fidelityfx_loader_dx12.dll` and `amd_fidelityfx_upscaler_dx12.dll`, and set `LARP_FSR_PATH` to their folder before starting the wrapper.

```bash
export LARP_FSR_PATH="$HOME/.local/share/LimberDev/fsr"
bash linux/run.sh --print-env "/path/to/title"
```

The preview shows translated paths. The wrapper can convert absolute Linux paths in `LARP_DLSS_PATH`, `LARP_STREAMLINE_DIR`, `LARP_XESS_PATH`, `LARP_SDL_PATH`, `LARP_MODS_DIR`, and `LARP_MNK_BINDINGS`. The final variable names a file; the others name directories. Windows paths pass through unchanged.

The graphics driver must expose Shader Model 6.6 and enhanced barriers through vkd3d-proton. Steam Deck and other integrated GPUs are unverified. If the game is on removable storage, use its full path under `/run/media/` and confirm that the drive is mounted before launching.

## Paths, options, and troubleshooting

- **Launcher does not open:** run `./LimberDevLauncher` from a terminal in your graphical session. To find missing shared libraries in a trusted release, run `ldd ./LimberDevLauncher | grep 'not found'`. Check GTK 3, WebKitGTK 4.1, your display session, and `/usr/bin/xdg-open`.
- **Settings and logs:** the launcher shows its active settings and log folders. Keep configuration, prefixes, saves, and caches outside the source tree and back up saves before changing builds or runners.
- **Game path:** set `LARP_GAME_EXE` to reuse a game executable path. Runtime options go after `--`, for example `LARP_FRAME_RATE=60 bash linux/run.sh "$LARP_GAME_EXE" -- --console series-s`.
- **Runner output:** Proton may write terminal output to a separate log. The launcher shows the log location. Set `LARP_LOG_FILE` to an absolute path in an existing writable directory to select a log file; each launch replaces that file. Review the contents for personal paths before sharing.
- **Missing imports:** check that you extracted the complete archive and that the selected runner has the required x64 libraries.
- **Shader compiler errors:** run `bash linux/setup.sh --check`. If the compiler is missing, use `bash linux/setup.sh --install-compiler`, then start the game through `linux/run.sh`. The wrapper requests the native compiler for that launch only.
- **Shader translation failure:** capture the runner, GPU, driver, and terminal output. Shader options can change translation results and may rebuild caches; restore the default by unsetting any experimental option you enabled.

Linux updates are manual. Extract each new release to a fresh folder, then bring over only the configuration, prefixes, saves, and cache you want to keep. Re-run the setup checks before launching. If you keep the old installation, use **Use bundled core** to select the runtime in the new folder.

## Build from a source checkout

The source-only `linux/build.sh` cross-compiles the Windows runtime. It requires rustup, [cargo-xwin](https://github.com/rust-cross/cargo-xwin), LLVM (`clang-cl`, `llvm-lib`, `lld-link`), and the Linux [DirectX Shader Compiler](https://github.com/microsoft/DirectXShaderCompiler/releases) on `PATH`. Set `DXC` to choose a specific compiler. Review cargo-xwin's Microsoft license terms before building; it may download SDK and CRT files on first use.

```bash
bash linux/build.sh --check-deps
bash linux/build.sh
```

The build places the Windows runtime in Cargo's target directory and compiles replacement shaders under `target/shader-replace/`. Keep the runtime and shader directory together when staging a package. Run the package's setup and launch commands from the extracted package root. The offline launcher checks are available with `bash linux/tests/launcher.sh`.

### Build the native Linux launcher

Use a clean source checkout on x86-64 Ubuntu 22.04 with the pinned Rust toolchain, Node.js 24, pnpm 11.21.0, and the native packages listed in `.github/workflows/linux.yml`. Run `bash linux/build-native.sh`. It builds the shared interface and native launcher, then prints a build ID, executable path, and SHA-256 digest.

Transfer the launcher and its independently recorded digest to the Windows packaging machine. Package it with a matching source revision and build ID; the Linux release archive is the one that contains the native launcher. To package an extracted matching portable archive directly on Linux:

```bash
python3 -B linux/package.py /path/to/LimberDev-win64 LimberDev-linux-x86_64.tar.gz \
  --native "$LinuxLauncher" --sha256 "$LinuxLauncherSha256" \
  --commit "$(git rev-parse HEAD)" --version "$version" --build-id "$BuildId"
```

Run offline archive checks with `python3 -B -m unittest discover -s linux/tests`. After building the interface, run the launcher checks with Cargo from `launcher/src-tauri`.

## License and acknowledgements

LimberDev is licensed under **GPL-3.0-or-later**. See the repository's license files for full terms and third-party notices. When sharing a compiled build, provide the corresponding source and preserve the notices required by each included component.

Thanks to HadesX23 and XiRIseven for Linux launcher, compiler, and Proton improvements; to LarpCity for the original Linux scripts; and to portastorta and theolindqvistcode for independent testing and troubleshooting. The codebase also includes work from the broader compatibility-layer community; see the source files and license notices for details.
