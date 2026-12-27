# LimberDev

**A compatibility environment for running an Xbox Series title on PC.**

LimberDev brings together a runtime, a desktop launcher, and tools for preparation and diagnostics. It provides a way to configure your own copy of the game on Windows, adjust image quality, monitor memory usage, and inspect system behavior. Experimental tools are also available for Linux and renderer testing.

This project is independent of the game's developer and publisher. It does not include the game, its content files, saved games, or third-party licenses. Each user needs a legitimate, compatible copy of the title.

## Contents

- [Project overview](#project-overview)
- [Before you begin](#before-you-begin)
- [Requirements](#requirements)
- [Windows installation](#windows-installation)
- [First launch](#first-launch)
- [Launcher guide](#launcher-guide)
- [Graphics configuration](#graphics-configuration)
- [Upscaling and frame generation](#upscaling-and-frame-generation)
- [Display and HDR](#display-and-hdr)
- [Controls and camera](#controls-and-camera)
- [Shaders and cache](#shaders-and-cache)
- [Saved games](#saved-games)
- [Mods](#mods)
- [Performance and measurements](#performance-and-measurements)
- [Troubleshooting](#troubleshooting)
- [Privacy and security](#privacy-and-security)
- [Experimental Linux support](#experimental-linux-support)
- [Command-line usage](#command-line-usage)
- [Building from source](#building-from-source)
- [Code organization](#code-organization)
- [Testing and development](#testing-and-development)
- [Frequently asked questions](#frequently-asked-questions)
- [License](#license)
- [Repository](#repository)

## Project overview

LimberDev consists of several pieces that work together during a session. The launcher saves preferences, locates the game installation, and prepares the required components. The main executable loads compatible content and handles execution. Diagnostic tools help you inspect what happens during startup and gameplay.

The main areas of the project include the following.

- **Desktop launcher.** Brings launching, settings, saves, mods, and system tools into one interface.
- **Graphics profiles.** Let you select a console profile and adjust image quality separately.
- **Shader preparation.** Offers preparation modes with different levels of work before a session.
- **Controls and menus.** Includes key bindings, controller options, and a settings menu available during gameplay.
- **Performance information.** Shows frames per second, frame times, and other data available through the overlays.
- **Maintenance tools.** Help inspect runtimes, paths, configuration files, and available storage.
- **Experimental options.** Some features depend on the operating system, driver, GPU, or specific project version.

Compatibility can change between releases. If an option is disabled or the log reports that a feature is unavailable, check its requirements before changing other settings.

## Before you begin

Prepare your own copy of the game and the LimberDev package for your system. Back up important saves before importing data, changing paths, or trying a new version.

1. Make sure your Windows account can access the game folder.
2. Choose a separate folder for LimberDev. Avoid mixing its files with another installation.
3. Check the free space available for runtimes, logs, and the shader cache.
4. Identify the GPU your system uses and check its driver version.
5. If you are moving from another installation, keep copies of the settings and saves you want to retain.

Some option names may vary with the launcher language. Configuration paths and log messages can help you locate a feature when its interface label differs.

## Requirements

### Windows

The Windows environment targets x64 systems running Windows 10 or 11. The processor must support the instructions required by the build, including AVX2 for the x86-64-v3 configuration. Some experimental features have additional operating system version requirements.

As a starting point, the project targets NVIDIA RTX and AMD Radeon RX 6000 or newer cards with at least 8 GB of video memory. AMD support remains experimental and depends on the model and driver. Meeting the minimum does not ensure that every option is available.

The renderer uses Direct3D 12 and may require Shader Model 6.6, specific resource binding capabilities, and support for wave operations. Ray tracing features require compatible DXR capabilities. On systems with multiple GPUs, check that the launcher and game are using the intended adapter.

### Runtime components

Some features need additional libraries. The launcher has a system runtime section where you can inspect installed components and, when appropriate, obtain optional ones. Availability depends on the distribution and platform.

The Windows launcher uses WebView2 to display its interface. If Windows reports that this component is missing, install or repair the corresponding runtime before opening the launcher again. The command-line executable can be used without the graphical interface once its runtime environment is ready.

Graphics components may include the Direct3D 12 Agility runtime and libraries for upscaling or frame generation. Review each component's terms before installing it. Features you do not use can remain uninstalled when the configuration permits.

### Memory and storage

Memory usage changes with resolution, console profile, texture quality, and enabled features. Memory reserved by other applications also reduces the headroom available to the game.

Shader preparation can create large files and take several minutes. The first session usually requires more work than a later session with a compatible cache. Leave free space on both the installation drive and the drive holding the cache.

If the system approaches its memory limit, try a lower output resolution and a more moderate quality profile. Check the result in a comparable scene before increasing individual settings.

## Windows installation

### Portable distribution

1. Obtain the LimberDev package from the repository listed at the end of this document.
2. If the distribution includes a SHA-256 checksum, compare the published value with the downloaded file before running it.
3. Extract the entire package into a folder where your account has write access.
4. Keep `LimberDev-launcher.exe` and `LimberDev.exe` alongside the other distribution files.
5. Open the launcher and select your game folder in the folder settings.

Do not run the executable directly from the archive. Some components need neighboring files and must write data during preparation. If Windows blocks a file, verify the package's origin and integrity first.

For a portable installation, the project supports a marker file named `LimberDev-portable.txt` next to the launcher. Create it before the first launch if you want to use the portable mode provided by that build. Check the active paths in the launcher to confirm where data is stored.

## First launch

The first launch checks that the launcher, game, and runtimes are located correctly. It also gives you a starting configuration that you can repeat when investigating a problem.

1. Open **Settings** and find the launcher folder section.
2. Select the folder containing the compatible game executable. If the distribution uses a `game` subfolder, check that the selector detects the correct location.
3. In **System**, review the hardware information and available runtimes.
4. Choose an initial graphics profile under **Settings → Graphics**. If you are unsure how much headroom your GPU has, start with moderate quality.
5. Check the resolution and target display under **Settings → Display**.
6. Prepare shaders if the option is available. Wait for the process to finish and review any warnings.
7. Select **Play**. Enter the game menu and check that the controls and image behave as expected.
8. Close the session normally so pending writes can finish.

If startup takes longer than expected, check the preparation status before closing the process. When an indicator stays unchanged for a long time, the logs and resource usage can help distinguish active work from a failure.

## Launcher guide

The launcher organizes its main controls into **Play**, **Settings**, **Saves**, **Mods**, and **System**. The visual arrangement may vary across versions and window sizes. Saved options are generally reused at the next launch, while some changes require restarting the game.

### Play

The main page displays launch status and a summary of the current configuration. You can open the game here when the required paths and components are available.

Before selecting **Play**, check that the profile, display, and estimated memory usage match what you intend to test. The memory estimate is a planning aid and can differ from actual usage in a demanding scene.

If the button offers additional actions, check the selected action's name. Preparing shaders, starting a session, and opening diagnostics are separate operations with different completion times.

### Settings

The settings page groups graphics, display, controls, game, and launcher options. Saved changes are reused on the next launch. Options available during a session may behave differently if they require the renderer to restart.

When changing a profile or preset, review which individual values changed. If the interface offers **Undo**, use it to restore the values affected by the most recent profile change in that session.

The launcher section includes paths, language, and component installation options. The launcher language is independent of the language the game may offer for text and subtitles.

### Saves

The saves page lets you locate the active folder and, depending on the version, use or import data from another installation. Before importing, check whether the destination folder already contains saves.

**Use this folder** changes the location in use without necessarily copying files. **Import** copies data when the import conditions are met. Keep an independent backup before either operation if your progress is important.

### Mods

The mods section lets you open the relevant folder and review detected add-ons. If you add files manually, return to the launcher to refresh the list when needed.

Add-ons can execute code inside the game process. Install only files from trusted sources and check compatibility with your version. Disable mods before investigating startup failures.

### System

The system section collects hardware information, runtimes, and diagnostic tools. Some versions include Windows configuration recommendations and measurement options.

Recommendations can affect system settings. Read the description of each change, save your work, and keep in mind that some changes require administrator access or a restart. Avoid applying unfamiliar changes simply to clear a warning.

## Graphics configuration

Graphics configuration combines a console profile with individual quality options. The profile establishes a baseline, while quality settings let you adapt the image to your system. A selection can change several options at once, so review the summary after each change.

### Choosing a profile

The Series S and Series X profiles represent different configurations. Series S can be a useful starting point when the GPU has less memory or when you want a moderate graphics workload. Series X may require more resources and produce visual differences in certain scenes.

Test both profiles at the same output resolution and FPS limit if you want to compare them. Visit an area with varied geometry, traffic, and effects. Check behavior while moving quickly as well, since resource loading can change throughout the route.

### Renderer

The standard renderer has the broadest integration with project options. An experimental native path also uses game data in a different way. Its availability depends on specific hardware capabilities, including mesh shaders and DXR.

The experimental path may require a recent Windows 11 version. Some features, including certain HDR, ray reconstruction, upscaling, and mod options, may be unavailable. Review the launcher messages and logs before enabling it.

The first launch of a new rendering path may require additional preparation. Follow the on-screen instructions and allow the processes to finish. If the application opens again after closing a preparation session, wait for the status to settle.

## Upscaling and frame generation

Upscaling produces an output image from a potentially different internal resolution. Available modes depend on the GPU, installed libraries, and selected renderer. The launcher may show an estimate of the internal resolution associated with the selected mode.

### Upscaling modes

- **Native / DLAA.** When available, uses an internal resolution close to or equal to the output resolution for the corresponding mode.
- **Quality.** Prioritizes a higher internal resolution among the usual upscaling modes.
- **Balanced.** Provides a middle ground between image quality and rendering workload.
- **Performance.** Reduces the internal resolution to lower part of the GPU workload.
- **Auto.** Selects a mode according to the active profile's rules. Check the effective value when comparing sessions.

Internal dimensions may be rounded to satisfy renderer requirements. Check the performance overlay if you need to see the size the game is actually using.

### DLSS, FSR, and XeSS

Available upscaling options may include DLSS, FSR, and XeSS. Each technology has its own hardware and component requirements. The launcher can display the required runtimes in the system section when the build provides that feature.

If a technology does not appear, first check the active adapter and installed components. Then review the driver version's compatibility. A saved setting may fall back to another mode when the requested feature is unavailable.

On compatible systems, DLSS may offer additional reconstruction options or experimental models. These features depend on the GPU generation and available libraries. Review installation messages before enabling them.

### Frame generation

Frame generation inserts additional images between rendered frames. The presented frame rate can rise without a proportional increase in the rate at which the game processes input. To evaluate responsiveness, also consider the base frame rate and any available latency measurements.

Select a generation technology and multiplier supported by your system. Some combinations require restarting the game. Low-latency options can depend on the active technology and driver.

When comparing configurations, record whether frame generation was enabled. To measure renderer cost, disable it during the test and keep the resolution and upscaling mode constant.

## Display and HDR

The display section lets you select the video output, resolution, and frame rate limit. On systems with multiple displays, choose the monitor where you want the game to open and review its available resolutions.

### Resolution and window placement

Automatic mode uses information from the selected display according to the available options. If you need a specific resolution, choose it before starting the game. Changes to the display or HDR mode may require a restart.

On Windows, some builds remember the window's position and size. If the game opens on an unexpected screen, review the monitor selection and Windows display configuration. Also check whether windowed mode retained an earlier position.

### HDR

To use HDR, enable it in Windows for the corresponding display and turn it on in the launcher. Restart the game so it can select the appropriate output. If the picture looks washed out, check the system and monitor HDR configuration first.

Settings may include peak brightness, black level, picture brightness, and interface brightness. Set peak brightness according to the actual capabilities of your display. Interface brightness controls the appearance of menus and overlays.

Custom values can override the game's own HDR settings. To restore the original behavior, reset the corresponding options to their defaults. Make adjustments in a scene containing both shadows and bright highlights.

## Controls and camera

Control options include keyboard bindings and settings for supported controllers. Review the key layout before starting a session and avoid assigning the same input to actions you need simultaneously.

### Keyboard and mouse

Open **Settings → Controls → Key bindings** to review assignments. Some builds allow you to edit `bindings.ini` and reload changes during a session. Save a copy before editing the file manually.

If you use a high-polling-rate mouse and notice irregular behavior, review the input processing options documented for your build. Try one change at a time and check both camera movement and frame times.

### Controllers

Multiple controllers or active remapping programs can cause duplicate input or delays. Temporarily disconnect additional devices and test the primary controller. Check whether an external application is creating a virtual controller.

Some PlayStation controllers may require SDL3 and the SDL input mode in settings. Restart the game after changing the input method. If automatic mode works correctly, you can keep it.

Vibration strength and trigger options depend on the device and input method. Check saved values when switching between input modes.

### In-game menu

- **F9** changes the performance display in the usual configuration. It can cycle through compact, full, and disabled overlays.
- **F10** opens the settings menu during gameplay. Use the mouse, keyboard, or controller as supported by the available options.
- **F11** can control performance alerts when that feature is active.
- **F7** can toggle the first-person camera when enabled in a compatible build.

If you change the overlay key, make sure it does not conflict with another action. The settings menu retains its reserved access key in the documented configurations.

## Shaders and cache

Shader preparation translates and organizes graphics work needed later during execution. The cache retains compatible results to reduce repeated work. Updating the project, driver, or certain settings can require partial preparation again.

### Preparation modes

When a build offers several modes, the launcher lets you choose how much work to perform before playing. Fast mode focuses on available translation. Balanced and full modes can also prepare graphics pipeline resources, with different coverage.

Full preparation can take longer and use more storage. Choose a mode based on the time available and how much work you prefer to perform in advance. Review the result for skipped or failed items when it finishes.

### Cache reuse

The cache can contain translated shader data, driver pipeline data, and startup information. Each type has its own compatibility checks. A driver update or a change to a shader can affect some entries while leaving others usable.

To compare startup times, keep the same project build, driver, settings, and cache path. Measure the first preparation separately from a subsequent launch. Check the logs for reused and newly created entries when those counters are available.

If you need to move the cache, close the game and launcher first. Confirm the new path in settings before preparing shaders again. Keep saved games separate from cache maintenance so that a cleanup cannot remove your progress.

## Saved games

The saves folder can be configured in the launcher. Before moving data, close the game and locate the active path. Copy the entire folder to a backup location that is not used as a write destination.

To use existing saves, open **Saves** and select the appropriate operation. Changing the active folder makes the project use that location. Importing copies files and may be limited to an empty destination folder.

After changing the location, start the game and verify that the expected progress appears. Close it normally before making another copy. If saves do not appear, check the path and permissions before creating a new save there.

Keep separate backups when testing experimental builds. A backup lets you recover an earlier state if the data format or configuration changes.

## Mods

Open **Mods → Folders** to locate the add-on folder. Depending on the build, supported files may include extensions such as `.dll` or `.asi`. Review the instructions for each add-on before copying it.

Install one add-on at a time and check that the game still starts. If a problem appears, disable the mods and reproduce the failure with the same graphics configuration. Keep a list of the files used so conflicts can be identified.

Executable mods can access files and resources on your system. Use trusted sources, check their origin, and avoid running unknown add-ons. Compatibility can change after updating LimberDev or the game.

## Performance and measurements

The performance overlay shows FPS and frame times during a session. The full view can display an interval graph and mark hitches. A high average can coexist with visible pauses, so frame consistency is worth checking as well.

### Comparing two configurations

1. Record the LimberDev version, driver, GPU, CPU, and available memory.
2. Fix the console profile, resolution, upscaling, frame generation, and FPS limit.
3. Choose a save and route you can repeat under similar conditions.
4. Separate initial loading from the segment you want to measure. For warm-cache runs, prepare both configurations the same way.
5. Repeat the route several times and keep the individual results.
6. Compare the average and frame times, along with any pauses you observe.

When using frame generation, record rendered and presented frame rates separately if the tool allows it. Figures obtained with different methods can describe different stages of the output.

## Troubleshooting

### The launcher does not open

Check that you extracted the entire package and that the executable is alongside its supporting files. If you see a WebView2 warning, check the installation of that component in Windows. Review available logs before reinstalling the project.

If Windows displays a security warning, verify the file's origin and checksum when available. Avoid disabling system protections to run a file whose origin you have not confirmed.

### The game is not detected

Check the selected path and confirm that the title's executable is in the expected location. Make sure the installation is complete and that you have read permission. An incompatible game version may require specific changes to the runtime.

Save the exact launcher message. If you moved the game folder, update its path and repeat the check before modifying the original files.

### Preparation appears stuck

Check the status and logs. Watch for changes to cache files and activity on the CPU or drive. Preparation can be substantial on the first launch.

If the process ends with an error, keep the log and check free storage. Confirm that the cache folder is writable and the driver is installed correctly. Avoid running multiple preparation jobs against the same folder at once.

### Unexpected crashes

Note when the crash happens and whether you can reproduce it. Review the graphics profile, driver version, and active mods. Try a known configuration without experimental options and keep the log from each attempt.

If the issue appeared after an update, compare the components in use and confirm that the launcher and executable belong to the same distribution. Keep a backup of your saves before trying another version.

### Visual errors

Record the area, camera movement, and active settings. Try disabling frame generation and then selecting another available upscaling mode. If the problem occurs only with a particular technology, include that detail in the report.

For HDR problems, check the selected display and Windows configuration. Restart the game after changing the output mode. If you use the experimental renderer, check which features it supports first.

### Controls do not respond

Make sure the game has focus and the bindings match the active device. Temporarily disconnect extra controllers and check remapping applications. If you change the controller input mode, restart the game when prompted.

### What to include in a report

- Project version and version of the title used.
- Operating system, GPU, driver, CPU, and available memory.
- Graphics profile, resolution, upscaling, and frame generation.
- Specific steps to reproduce the issue and the expected result.
- Error message and relevant log excerpt, reviewed for personal information.
- Results of additional tests and whether mods were used.

Submit the report through the repository's available options when appropriate. Do not attach game files, credentials, private saves, or memory dumps without reviewing their contents.

## Privacy and security

Local logs can contain usernames, paths, and system details. Review them before sharing. The launcher's diagnostic options may copy hardware and configuration information to help with analysis.

When a build offers crash report submission, review the information and consent option. Submission availability depends on how the project was built and configured. You can review the preferences in launcher settings.

Obtain distributions from the repository listed in this document. Check published checksums when available and avoid modified packages from unknown sources. Keep backups of your data and keep your operating system up to date.

## Experimental Linux support

The project includes tools for trying the runtime through Proton or Wine. Compatibility is experimental and depends on the distribution, Vulkan driver, adapter, and compatibility environment. Some Windows features may be missing or behave differently.

### Preparation

You need a compatible processor, a working 64-bit Vulkan driver, and the packages required by your distribution's launcher. The Linux documentation describes dependencies for graphical and terminal use. Make sure Vulkan identifies your physical GPU before investigating project failures.

Extract the Linux package into a writable folder. Keep the launcher, main executable, and supporting resources together. Select an installed Proton or Wine environment and check its prefix path.

### Graphical startup

1. Open the Linux launcher from the extracted folder.
2. Select the location of your game copy.
3. In **System**, choose the runtime environment and review the detected configuration.
4. Run the setup check and review any missing components.
5. Start with a moderate profile and frame generation disabled.
6. Prepare shaders and select **Play** when preparation finishes.

The first launch may create a prefix and download components for the selected environment. If the launcher offers to install a shader compiler, review its terms before confirming installation.

## Command-line usage

The main executable provides a command-line interface for inspecting configuration and performing certain tasks without opening the launcher. Run these examples from a terminal in the LimberDev folder. Replace example paths with paths on your system.

### Inspect options

```powershell
.\LimberDev.exe --help
.\LimberDev.exe config
```

The installed build's help lists available arguments. The configuration command lets you identify the data and cache paths used when launching the executable directly.

### Prepare shaders

```powershell
.\LimberDev.exe prepare-shaders "C:\Games\MyGame" --prepare-mode full
```

This example requests full preparation. Review the output and exit code. If the game is in another folder, provide its actual path. Available modes and preparation coverage depend on the build.

### Start a session

```powershell
.\LimberDev.exe run "C:\Games\MyGame\game_scarlett_master.exe" --execute --console series-s
```

Use a path from your installation. The profile option in this example selects Series S. Consult the help for the options and profiles supported by your version.

## Building from source

The repository contains a Rust workspace and a desktop interface built with Tauri. Building requires the tools specified by the project configuration files and the dependencies for your platform.

### Set up the development environment

On Windows, install the C++ build tools required by the MSVC target, along with Rust through its toolchain manager. The `rust-toolchain.toml` file defines the version used by the workspace.

The interface uses Node.js and pnpm. Check `launcher/package.json` and the lockfile for the scripts and dependencies of the current version. Use versions compatible with the project for reproducible results.

Open a terminal at the source root. Check that the tools run before starting a lengthy build.

```powershell
rustc --version
cargo --version
node --version
pnpm --version
```

### Build and check

Cargo manages the workspace dependencies. For an initial check, run the following commands from the root.

```powershell
cargo check --locked
cargo test --locked
```

Some tests need additional components or GPU capabilities. Consult the development documentation if a test requires specific setup. Review results and skipped tests before considering the build verified.

### Launcher interface

The `launcher` folder contains the frontend and Tauri backend. From that folder, install the locked dependencies and run the interface scripts.

```powershell
Set-Location .\launcher
pnpm install --frozen-lockfile
pnpm test
pnpm build
Set-Location ..
```

Building the frontend generates the interface assets. To validate the backend and integrated checks as well, use the project verification script from the root.

```powershell
.\scripts\check.ps1 -Scope Launcher
```

## Code organization

The main folders separate the application, libraries, interface, and supporting tools. Some internal package names are retained for compatibility with workspace paths and dependencies.

| Path | Contents |
| --- | --- |
| `apps/` | Applications and runtime entry points. |
| `crates/` | Loading, services, formats, graphics, and other libraries. |
| `launcher/` | Desktop interface and communication with the main process. |
| `shaders/` | Sources and replacement resources for graphics work. |
| `scripts/` | Verification, preparation, and packaging. |
| `docs/` | User guides, development notes, and technical analysis. |
| `linux/` | Tools and documentation for experimental Linux execution. |
| `native/` | Components for the experimental native renderer. |
| `third-party/` | Materials and notices for third-party components. |

## Testing and development

The project includes checks for different areas. Start with the one that covers the modified behavior and expand verification when a change affects multiple layers.

```powershell
.\scripts\check.ps1 -Scope Runtime
.\scripts\check.ps1 -Scope Launcher
.\scripts\check.ps1
```

The first command focuses on the runtime. The second verifies the interface and its integration. Without an explicit scope, the script runs the complete set of checks appropriate for the local environment.

## Frequently asked questions

### Does the repository include the game?

No. You need your own compatible copy of the title. Game files and personal saves are outside the project distribution.

### Can I change graphics settings while playing?

The in-game settings menu supports changes to several options. Some settings take effect immediately, while others require a restart. Check the description of the setting and verify the effective value after restarting.

### Why does the first launch take longer?

Shader translation and pipeline preparation can require additional work on the first run. Later launches may reuse compatible cached data. Check the preparation status and available disk space if the process takes longer than expected.

### Where are my saves stored?

Open **Saves** or the launcher's folder settings to find the active location. Portable installations and custom paths can change where data is stored. Back up the folder before switching locations or importing saves.

### Why is a graphics option unavailable?

Check the active GPU, driver, installed runtimes, and selected renderer. Some features require specific hardware capabilities or operating system versions. The system page and logs may provide additional information about unavailable components.

### How should I compare performance?

Use the same scene, resolution, profile, and frame generation setting for both runs. Repeat the test and compare frame times as well as average FPS. Include your system configuration when sharing results.

### How do I report an issue?

Use the repository listed below. Include the project version, relevant hardware and settings, steps to reproduce the problem, and a reviewed log excerpt. Remove personal paths and other private information before sharing the report.

## License

The project code is distributed under GPL-3.0-or-later. See `LICENSE` for the complete terms. Third-party components retain their own licenses and attribution notices.

If you redistribute a modified version, review the applicable license obligations and retain required notices. Third-party names and marks belong to their respective owners.

## Repository

[LimberDev on GitHub](https://github.com/rxmanocontact-del/LimberDev-main)
