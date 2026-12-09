# LimberDev --- NVIDIA Edition

[![Latest
Release](https://img.shields.io/github/v/release/rxmanocontact-del/LimberDev-main?label=latest%20release)](https://github.com/rxmanocontact-del/LimberDev-main/releases)
[![License:
GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)

**LimberDev** is an independently maintained Windows compatibility
project focused on running the Xbox Series version of the supported
title on NVIDIA GeForce RTX hardware. The project combines a customized
compatibility layer, graphics improvements, DLSS upscaling, frame
generation, configurable controls, and real-time performance monitoring.

The current documented configuration uses the Series X profile at **2560
× 1440**, DLSS upscaling, optional **2x--6x frame generation** where
supported, an in-game **F1 settings menu**, and an **F3 performance
overlay**.

LimberDev is developed and tested through repeated builds, gameplay
runs, performance measurements, and compatibility checks. Results vary
by hardware, drivers, game scene, settings, and release.

> **Bring your own game files.** This repository and its releases do not
> contain the game, game assets, or NVIDIA SDK files. You must provide
> your own legally obtained copy of the supported Xbox Series build.
> LimberDev is not affiliated with or endorsed by the game's developer,
> publisher, or NVIDIA.

> **Technical naming note:** LimberDev is the public project name. Some
> internal executable names, folder paths, configuration files,
> command-line options, and environment variables still use identifiers
> such as `victory.exe`, `VICTORY_*`, or `VICTORY_HOME`. These are part
> of the current implementation. Keep them unchanged when following
> commands unless a future release explicitly renames them.

------------------------------------------------------------------------

## Reporting a Problem

When reporting a crash or performance issue, attach both logs from the
same run. Without the logs it is difficult to identify the cause.

Open File Explorer and enter `%LOCALAPPDATA%` in the address bar. Unless
you changed the data location with `VICTORY_HOME`, check these
locations:

1.  **Play log:** `%LOCALAPPDATA%\victory\logs\`. Attach the newest
    `victory-nvidia-play-<date>-<time>-<number>.log` created by
    `victory.exe`, or the newest `victory-nvidia-<date>-<time>.log`
    created by the script launcher. The console window prints its
    location on the `Log: ...` line.
2.  **Crash log:** `%LOCALAPPDATA%\VIctory\data\7952987A\crashes.log`.
    If the same run created a separate crash report, also attach the
    newest `victory-<date>-<time>-<number>.crash.log` from
    `%LOCALAPPDATA%\VIctory\data\7952987A\temp\`.

Include your GPU model, Windows version (10 or 11), LimberDev release
number, and the steps that caused the problem. Check
[Troubleshooting](docs/troubleshooting.md) before opening a new report.

------------------------------------------------------------------------

## Frame Generation: Hardware Support

  -----------------------------------------------------------------------
  Graphics card           Available               Limits and notes
                          frame-generation path   
  ----------------------- ----------------------- -----------------------
  GeForce RTX 40 and RTX  NVIDIA DLSS Frame       2x on RTX 40; higher
  50                      Generation              multipliers, up to 6x,
                                                  require RTX 50 hardware

  GeForce RTX 20 and RTX  AMD FSR 3 Frame         FSR 3 supports up to
  30                      Generation, or optional 2x. The MFG Unlocker is
                          third-party MFG         a third-party
                          Unlocker                modification, not made
                                                  or supported by NVIDIA
                                                  or LimberDev

  Other cards without     No supported            FSR 3 frame generation
  DLSS support            frame-generation path   also requires DLSS
                          in the documented       upscaling to be enabled
                          configuration           in this implementation
  -----------------------------------------------------------------------

At startup, the program displays which frame-generation method is active
and explains why it could not be enabled, when applicable. This notice
appears near the top of the game image for approximately 30 seconds and
is also written to the console.

In the F1 menu:

-   **FRAME GEN TYPE** can be set to `AUTO`, `DLSS`, or `FSR 3`.
-   `AUTO` selects DLSS when the GPU supports it and otherwise selects
    FSR 3.
-   **FRAME GENERATION** enables or disables the selected method.
-   FSR 3 requires DLSS upscaling to remain enabled in the supported
    profiles.

### AMD FidelityFX files

FSR 3 frame generation requires AMD's files:

-   `amd_fidelityfx_loader_dx12.dll`
-   `amd_fidelityfx_framegeneration_dx12.dll`

These files are supplied by AMD and are not included in LimberDev. When
FSR 3 is selected or the GPU does not support DLSS Frame Generation, the
first launch can offer to retrieve them from AMD's official FidelityFX
SDK repository. They can also be requested later with:

``` powershell
.\victory.exe get-fsr
```

For the script launcher, use the supplied `Get-AMD-FSR.cmd` file when it
is present. The program checks the files against the tested versions and
validates AMD's signature before loading them. A `fidelityfx` folder
beside the executable or the `VICTORY_FIDELITYFX_DIR` environment
variable can be used to point to an existing copy.

------------------------------------------------------------------------

## Quick Start

### The simplest method: use the packaged executable

1.  Open the [LimberDev Releases
    page](https://github.com/rxmanocontact-del/LimberDev-main/releases).
2.  Download the executable or package provided by the release you want
    to use.
3.  Place the runtime executable in the folder containing your own
    supported game files, beside `game_scarlett_master.exe`, if the
    release instructions specify this layout.
4.  Run the launcher and follow the on-screen instructions.

Windows may display an unknown-publisher warning because the executable
is not signed. Only continue if you downloaded the file from the
official LimberDev repository and have checked the release information.

### NVIDIA DLSS components

On first launch, the program may ask whether it should download NVIDIA's
DLSS and frame-generation runtime files (approximately 70 MB) from
NVIDIA's own GitHub distribution. These files belong to NVIDIA and are
not part of this repository. If you decline, the game can still run
using its available upscaling path, but frame generation will not be
available through those files.

The repository includes `Get-NVIDIA-DLSS.cmd` for obtaining the required
NVIDIA components separately. The files are downloaded from NVIDIA
rather than redistributed in this repository, in accordance with
NVIDIA's licensing terms.

### Direct3D 12 runtime on Windows 10

The translated shaders require Shader Model 6.6. Windows 10's built-in
Direct3D 12 runtime may expose only Shader Model 6.5, which can result
in a black screen followed by an early exit.

When required, the first launch can offer to download Microsoft's
Direct3D 12 Agility SDK runtime (`D3D12Core.dll`, approximately 22 MB)
from Microsoft's NuGet distribution. It is placed in a `D3D12` folder
beside the executable.

You can also request it manually:

``` powershell
.\victory.exe get-d3d12
```

For a source build, `Get-D3D12.cmd` can place the runtime under
`target\release\D3D12`. The supplied script launcher can also check for
the required runtime. The downloaded file is checked against Microsoft's
signature and the tested SHA-256 value. Windows 11 normally uses its own
Direct3D 12 runtime.

### Choosing where settings, saves and caches are stored

By default, settings, saves, caches, logs, and downloaded graphics
components are stored under `%LOCALAPPDATA%\victory`.

To use another location, open PowerShell and set `VICTORY_HOME` before
launching:

``` powershell
$env:VICTORY_HOME = 'E:\LimberDev Data'
.\victory.exe config
```

The configuration command displays the active cache and save
directories. To make the location persistent for future terminals:

``` powershell
setx VICTORY_HOME "E:\LimberDev Data"
```

Open a new terminal after using `setx`. Use an absolute path outside the
source repository. The program creates missing folders; existing files
remain where they are unless you move them.

To continue using existing saves, close the game before copying the
`data` folder, or set `VICTORY_DATA_DIR` to the location of the existing
data.

`VICTORY_CACHE_DIR` and `VICTORY_DATA_DIR` can override the
corresponding `[paths]` values in `victory.toml`. Those configuration
entries take precedence over the default `cache` and `data` folders
under `VICTORY_HOME`. The Pareto launcher uses `cache-pareto` unless
`VICTORY_CACHE_DIR` is set. Graphics drivers and third-party SDKs
maintain their own caches separately.

### First launch and shader compilation

The first launch of a new build may take noticeably longer because
shaders and graphics pipelines need to be translated and compiled.
During this process, the frame rate can be much lower than it will be
during later runs. The program reports progress in the console.

Once the warm-up for that build is complete, it is recorded under
`%LOCALAPPDATA%\victory\warmed`, so the same work should not need to be
repeated for that version. Driver updates or a new build can require
another warm-up.

The earlier warm-up/restart behavior can be requested with:

``` powershell
--set VICTORY_WARMUP_RESTART=10
```

### General system requirements

The documented setup calls for:

-   Windows 10 or Windows 11, 64-bit
-   A CPU supporting AVX2
-   32 GB RAM or more
-   An SSD
-   An NVIDIA GeForce RTX graphics card and a recent driver
-   Hardware-accelerated GPU scheduling for the documented
    frame-generation path
-   RTX 40 or later for NVIDIA DLSS Frame Generation; RTX 50 for
    multipliers above 2x
-   A legally obtained copy of the supported Xbox Series game build

The translated shaders require a Direct3D 12 runtime and GPU driver
supporting Shader Model 6.6 with directly indexed descriptor heaps. Some
world geometry also uses mesh shaders and requires the relevant D3D12
feature support. GeForce RTX 20 series and later support the required
feature; GTX 10 series cards do not gain it simply by installing the
Agility SDK.

------------------------------------------------------------------------

## Optional Frame Generation on RTX 20 and RTX 30

NVIDIA officially provides DLSS Frame Generation on RTX 40 and later.
RTX 20 and RTX 30 users can use the supported FSR 3 path, or experiment
with third-party modifications where compatible.

### MFG Unlocker

The optional MFG Unlocker is a third-party modification. It is not made,
maintained, or supported by NVIDIA or LimberDev, and its operation on
RTX 20 and RTX 30 hardware is not guaranteed.

When available in the installed build, it can be enabled from **F1 → MFG
UNLOCKER → ON**, followed by a restart. The next launch can download the
mod from its own release page into
`%LOCALAPPDATA%\victory\mfg-unlocker`. The downloaded file is checked
against the SHA-256 published by its author.

The mod unlocks DLSS frame generation, so DLSS upscaling must be enabled
and **FRAME GENERATION** must be set to 2x or higher. It is not loaded
when frame generation is off or FSR 3 is selected. Generated frames
appear only while the game window is focused, not on the title screen or
during loading.

The mod can also be downloaded manually:

``` powershell
.\victory.exe get-mfg
```

Its own logs and settings are stored beside the executable, and its
configuration menu is opened with Backspace. If the game crashes or
frame generation does not work correctly, disable the option in F1. FSR
3 at 2x is the supported alternative for these GPU generations.

A `winmm.dll` copy of the modification beside the executable may also be
detected by the loader.

### DLSS Enabler

Some RTX 20 and RTX 30 configurations may also work with DLSS Enabler,
another third-party project. It is not part of LimberDev and has its own
installation steps and known limitations. Read [the DLSS
guide](docs/dlss.md) before attempting that configuration.

------------------------------------------------------------------------

## Selecting a GPU on Multi-GPU Systems

If the runtime chooses the wrong graphics adapter, open PowerShell in
the folder containing the executable. Set `VICTORY_ADAPTER` to a
distinctive part of the intended GPU's name, then launch from that same
PowerShell window:

``` powershell
$env:VICTORY_ADAPTER = 'RTX 4060 Ti'
.\victory.exe
```

Replace the example with the name of your own graphics card. The runtime
selects the first hardware adapter whose name contains that text,
without case sensitivity. If no match is found, its default selection is
used.

To verify the selected GPU, inspect the `adapter` field on the
`host device on the card` line in the play log.

------------------------------------------------------------------------

## In-Game Settings and Controls

### F1 settings menu

Press **F1** to open the settings menu. Use the arrow keys to select and
change options, then press Enter to confirm.

Depending on the build, the menu includes:

-   DLSS mode and upscaling settings
-   Frame-generation type and multiplier
-   Frame-rate cap
-   Console profile and output resolution
-   Vehicle camera auto-center
-   Water-light options
-   Main performance switches
-   Controller and keyboard settings
-   F3 stats-panel visibility

Settings are stored in `victory-settings.txt`. Options marked **LIVE**
apply immediately. Other options require a restart. **SAVE AND RESTART
NOW** saves and restarts the game; **SAVE AND CLOSE GAME** saves and
exits.

### Controller navigation in F1

Controller navigation is disabled by default. To enable menu navigation
with the controller, set this variable before launching:

``` powershell
$env:VICTORY_MENU_PAD = 'menu'
```

Open F1 using the keyboard or a controller button mapped to F1. On the
controller in slot 0:

-   D-pad Up/Down selects a row.
-   D-pad Left/Right changes the selected value.
-   A (Cross) activates an option.
-   B (Circle) goes back.

Select **STATS PANEL (F3)** to toggle the performance panel.

To use L3 + R3 as an F1 toggle, set:

``` powershell
$env:VICTORY_MENU_PAD = '1'
```

Press both sticks within 250 ms while the presses overlap, then release
both to re-arm the shortcut. Because the game can also receive the
original stick-click inputs, use `menu` with a dedicated F1 binding if
L3 + R3 is already used by the game.

### F3 performance overlay

Press **F3** to show the stats panel. Depending on the build, it reports
frame rate, frame time, generated frames, draw calls, GPU activity,
submitting-thread activity, copy operations, system RAM, and VRAM use.

The F1 menu can also toggle the F3 panel.

### Controller modes

The F1 **CONTROLS** option offers Auto, Keyboard, Gamepad, and DualSense
(Native). Save and restart to apply the selected mode.

-   **Auto:** keeps the mixed input behavior.
-   **Keyboard:** uses keyboard-to-gamepad emulation. Mouse capture is
    configured separately.
-   **Gamepad:** accepts XInput and can use native Sony HID when XInput
    is unavailable.
-   **DualSense (Native):** reads DualSense and DualSense Edge over USB
    or Bluetooth, even when a virtual XInput controller is present.

Supported controller types can include Xbox/XInput pads, PlayStation 4
and PlayStation 5 controllers, and generic HID/DirectInput pads. Generic
pads do not provide rumble. When an Xbox controller is connected, it
takes priority over generic pads.

Flight sticks and steering wheels may also be detected as generic pads.
If an attached device moves the camera unexpectedly, disable generic-pad
input:

``` powershell
VICTORY_GENERIC_PADS=0
```

To disable only PlayStation pad support:

``` powershell
VICTORY_DUALSENSE=0
```

If a generic controller's buttons are mapped incorrectly, run:

``` powershell
.\victory.exe pads
```

Press each controller button and note the number reported. Add a
`VICTORY_PAD_BUTTONS=` line to
`%LOCALAPPDATA%\victory\victory-settings.txt`, using the order A, B, X,
Y, LB, RB, LT, RT, View, Menu, LS, RS. The default mapping is:

``` text
VICTORY_PAD_BUTTONS=3,2,4,1,5,6,7,8,9,10,11,12
```

### Mouse and keyboard

Native 1:1 mouse aiming is enabled by default in the documented
configuration:

``` powershell
VICTORY_NATIVE_MOUSE=1
```

Set it to `0` to fall back to the older `VICTORY_MOUSE_CAPTURE` behavior
and the F1 **MOUSE AND KEYBOARD** settings.

In native mode, raw mouse movement drives camera movement with the
game's aiming and zoom scaling. The cursor is released for menus such as
Pause, Map, Shop/modal screens, and the F1 overlay. Click back into the
game to capture it again.

Default keyboard mapping:

  Key                   Action
  --------------------- -------------------------------
  W / A / S / D         Movement and vehicle steering
  Left Mouse Button     Fire / accelerator
  Right Mouse Button    Aim / brake
  Middle Mouse Button   Look behind / R3
  Shift / F             L3
  Space / Enter         A
  R / Backspace         B
  Q / E                 LB / RB
  Esc                   Menu
  Tab                   View
  Arrow keys            D-pad

The radial wheel is opened with Q. Move the mouse to select a sector and
use the mouse wheel to cycle through sub-slot items. Set
`VICTORY_WHEEL_SCROLL_INVERT=1` to reverse the wheel direction.

For vehicles, W accelerates, S brakes or reverses, A/D steer, Space
activates A, E activates the handbrake, F uses L3, and the middle mouse
button looks behind. Some mappings differ for aircraft, bikes, and
boats.

Mouse and wheel sensitivity can be adjusted with:

``` text
VICTORY_MOUSE_SENS=0.0015
VICTORY_MOUSE_INVERT_Y=1
VICTORY_WHEEL_SENS=0.008
VICTORY_WHEEL_SCROLL_INVERT=1
VICTORY_VEHICLE_AUTO_CENTER=1
VICTORY_NATIVE_MOUSE=0
```

F9 toggles mouse-cursor capture. The `[` and `]` keys lower or raise
mouse sensitivity by 15%. F8 toggles vehicle camera auto-center bypass.
The F1 **VEHICLE AUTO-CENTER** option can also re-enable it.

------------------------------------------------------------------------

## Launching Through Steam

Steam's **Add a Non-Steam Game** browser lists executable files, not
PowerShell scripts. The supplied `scripts\play-foxhound.exe` wrapper can
be used to start the PowerShell launcher while keeping Steam Overlay and
Steam Input available.

1.  Build the wrapper once, from the repository folder:

    ``` powershell
    scripts\build-steam-launcher.cmd
    ```

2.  In Steam, open **Games → Add a Non-Steam Game → Browse**. Select the
    generated `scripts\play-foxhound.exe`, then add it to the library.

3.  Open the new entry's **Properties → Launch Options** and enter the
    full path to your own `game_scarlett_master.exe`:

    ``` text
    "D:\Games\MyDump\game_scarlett_master.exe"
    ```

A first argument that is not a switch is treated as the game executable
path. Additional launcher options can follow it, for example:

``` text
"D:\Games\MyDump\game_scarlett_master.exe" -FrameGen -Dlss balanced
```

Alternatively, put one argument per line in `scripts\play-args.txt`.
Lines beginning with `#` are comments.

The wrapper accepts additional environment switches through `-More`,
written as comma-separated `NAME=VALUE` pairs:

``` text
-More VICTORY_GAMEPAD_LOG=1,VICTORY_AMBIENT=0.8
```

Use `NAME=` to unset a switch.

### Steam Input and controllers

In Steam, open **Settings → Controller** and enable Steam Input for the
controller type you use. For generic controllers, also enable **Generic
Gamepad Configuration Support**. Start the game from Steam and select a
controller layout in the game's controller settings.

Steam Input only reaches games launched by Steam. Pair the controller
first and confirm Steam detects it. If the controller is not responding,
temporarily enable controller logging:

``` text
-More VICTORY_GAMEPAD_LOG=1
```

The play log reports which controller path answered for each slot and
what input was received.

If F1's **MOUSE AND KEYBOARD** option is enabled (`VICTORY_MNK=1`), the
controller reader is disabled because mouse and keyboard act as the
controller instead. Turn that option off when you want to use a physical
controller.

The entire launch chain remains under Steam: Steam starts PowerShell,
the script, the runtime, and then the game. This allows Steam Overlay
and Steam Input to remain active until the game closes.

------------------------------------------------------------------------

## Building LimberDev from Source

Install Rust using [rustup](https://rustup.rs/) and install [Visual
Studio Build
Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with
**Desktop development with C++** selected.

Then open PowerShell:

``` powershell
git clone https://github.com/rxmanocontact-del/LimberDev-main
cd LimberDev-main
copy victory.example.toml victory.toml
```

Edit `victory.toml` and set `game_dir` to the folder containing your own
`game_scarlett_master.exe`. Keep that game folder outside the source
repository.

Retrieve the required NVIDIA components:

``` powershell
.\Get-NVIDIA-DLSS.cmd
```

On Windows 10, retrieve the newer Direct3D 12 runtime when required:

``` powershell
.\Get-D3D12.cmd
```

Launch the project using the supplied NVIDIA script:

``` powershell
scripts\play-nvidia.ps1 -Exe 'D:\Games\MyDump\game_scarlett_master.exe'
```

Replace the example path with the actual location of your game
executable. The first launch builds the compatibility layer and can take
several minutes.

The NVIDIA files are retrieved from NVIDIA's Streamline distribution
into the ignored `nvidia-sdk\` directory. Their licenses are saved
alongside them. The repository does not redistribute those files. If you
already have the Streamline SDK, `VICTORY_STREAMLINE_DIR` can point to
its folder.

### Launcher options

The `scripts\play-nvidia.ps1` launcher uses the following options:

  -----------------------------------------------------------------------
  Option                              Description
  ----------------------------------- -----------------------------------
  No options                          Series X profile, 2560 × 1440, DLSS
                                      Quality, no frame-rate cap, frame
                                      generation ready but disabled

  `-FrameGen`                         Enables frame generation at launch

  `-FrameGenX 4`                      Selects a frame-generation
                                      multiplier, from 2x to 6x where
                                      supported

  `-Dlss off`                         Uses the title's own upscaling path

  `-Dlss dlaa`                        Selects DLAA when supported

  `-Dlss balanced`                    Uses DLSS Balanced

  `-Dlss performance`                 Uses DLSS Performance

  `-Fps 60`                           Applies a frame-rate cap; 30 is the
                                      title's own default interval

  `-SeriesS`                          Uses the Series S profile,
                                      rendering internally at 1280 × 720

  `-Res 1080to1440`                   Uses a 1080p scene scaled by the
                                      title

  `-Res 4k`                           Uses the standard 3840 × 2160
                                      output

  `-FrameGenReady`                    Prepares frame generation so it can
                                      be enabled from F1 while playing;
                                      this can cost performance while
                                      ready

  `-FgType auto`                      Chooses DLSS when supported,
                                      otherwise FSR 3

  `-FgType dlss`                      Selects DLSS frame generation

  `-FgType fsr`                       Selects FSR 3 frame generation

  `-Preload`                          Compiles shaders and previously
                                      used pipelines before gameplay,
                                      with progress information

  `-Splash <file or URL>`             Uses a different image behind the
                                      preload progress window

  `-NoPreloadWindow`                  Shows preload progress in the
                                      console instead of a separate
                                      window

  `-Build diag`                       Uses a diagnostics build with
                                      captures, timelines, and
                                      recording-time controls in F3

  `-More NAME=VALUE`                  Adds or overrides supported runtime
                                      switches
  -----------------------------------------------------------------------

FSR 3 files can be loaded from `VICTORY_FIDELITYFX_DIR`, or from the
documented `amd-sdk\FidelityFX\bin` folder when present.

The script reads F1 settings from `victory-settings.txt` in
`VICTORY_HOME`, when configured, or from the repository folder by
default. Rename that file to restore the script's default settings.

To switch to borderless full screen, use Alt+Enter. Exclusive full
screen is not used. The supplied `scripts\fullscreen.ps1` helper can
also be run from another PowerShell window while the game is open.

The launcher prints its log path at startup. Run `victory.exe config` to
inspect the active save directory.

### Play-MyRig helper

`Play-MyRig.cmd` (backed by `scripts\play-rig.ps1`) wraps the runtime
and checks the PC before launch. It can inspect available commit memory,
leftover game processes, CPU core types, and graphics memory before
selecting settings.

Its `-Summary` option can summarize a run's log with frame-rate,
stutter, and memory information, helping compare settings. See [the rig
launcher guide](docs/rig-launcher.md).

If the menu works but loading into a scene closes the game, consult the
[Windows memory troubleshooting guide](docs/troubleshooting.md) for
checks involving 32 GB system RAM and GPUs with 8 GB VRAM.

------------------------------------------------------------------------

## Performance Snapshot and Known Limitations

The repository's published test snapshot is from one Windows 11 PC using
an Intel Core i5 14th Gen CPU, 16 GB RAM, and a GeForce RTX 4060 Ti. The
tested game build was the Xbox Series version v1.0.2.1, using the Series
X profile, 1440p output, and DLSS Quality.

  -----------------------------------------------------------------------
  Test area                           Reported result
  ----------------------------------- -----------------------------------
  Opening areas                       Mostly 26--30 rendered FPS
                                      (approximately 33--38 ms per frame)

  Frame generation                    2x to 6x output where supported

  Device losses and crashes           None during the measured runs

  Earlier Series S baseline           Approximately 15--17 FPS in the
                                      same areas at 720p internal output
                                      scaled to 1080p
  -----------------------------------------------------------------------

These results are a snapshot, not a guarantee for every PC or every
scene. Frame-generation output is not the same as the number of frames
the GPU renders.

### Known limitations

-   **The title's native ray tracing is not currently a working feature
    in the documented base.** The project uses an estimate for indirect
    lighting and reflections. Enabling the title's own ray-tracing path
    through `VICTORY_BVH_BUILDER=1` or the F1 **RAY TRACING** option can
    be slow and may produce an incorrect image on this base.
-   Frame generation requires available graphics memory. When enabled at
    startup, the launcher reserves part of the texture budget for it.
    Enabling it later on a full 12 GB card may still exceed the budget
    and cause uneven performance.
-   Generated frames are produced only while the game window is focused.
    A short delay may occur after changing frame-generation settings.
-   The first run of a new build can stutter while the graphics driver
    compiles pipelines. Use the preload option to prepare supported
    shaders ahead of gameplay.
-   **SAVE AND RESTART NOW** can sometimes leave an old game process
    running without a visible window. Restarting Windows clears that
    leftover process.
-   Some visual passes, including heat-haze behavior, may be absent, and
    cutscenes can still exhibit hitches.

------------------------------------------------------------------------

## Technical Documentation

For deeper details, use the guides maintained in this repository:

-   [Architecture](docs/architecture.md) --- components and runtime
    structure.
-   [Troubleshooting](docs/troubleshooting.md) --- common errors and
    recovery steps.
-   [Findings and measurements](docs/findings.md) --- performance
    measurements behind configuration choices.
-   [DLSS and Frame Generation](docs/dlss.md) --- graphics setup and
    known limitations.
-   [Linux / Proton](docs/linux-proton.md) --- experimental build and
    first-run information.
-   [Ray tracing and lighting estimate](docs/fork-ray-tracing.md) ---
    how the title's ray tracing path differs from the current lighting
    estimate.
-   [Asset policy](docs/asset-policy.md) --- what can and cannot be
    included in this repository.
-   [Crash addresses](docs/crash-addresses.md) --- known crash locations
    and current findings.
-   [Foxhound base documentation](docs/README-foxhound.md) ---
    documentation for the underlying base and its setup.

------------------------------------------------------------------------

## Development Background and Contributions

LimberDev has been shaped by testing, comparing, and measuring multiple
open-source compatibility-layer projects on NVIDIA hardware. The
repository preserves the history of the upstream work and the changes
made on top of it.

Development has focused on:

### Rendering and visual correctness

-   Improving draw submission on NVIDIA hardware where descriptor-heap
    limits caused large numbers of draws to be skipped.
-   Restoring interface elements such as menus, loading screens,
    subtitles, and animated face data in supported profiles.
-   Correcting intro-video frame ordering and visual artifacts caused by
    shader values.
-   Investigating lighting and ray-tracing structure issues that could
    cause hazy scenes, missing reflections, or visual corruption.

### Performance work

-   Moving selected memory comparisons to the GPU to reduce CPU
    overhead.
-   Measuring settings in repeatable scenes rather than relying on
    assumptions.
-   Comparing different code bases and configurations on the same
    hardware.
-   Removing or adjusting frame-rate limits where they came from the
    compatibility layer rather than the title itself.

### Image reconstruction and frame delivery

-   Replacing the title's upscaling path with DLSS Super Resolution
    where supported.
-   Integrating NVIDIA Streamline-based DLSS Frame Generation.
-   Supporting 2x, 4x, and 6x output multipliers where the GPU supports
    them.
-   Improving memory budgeting so frame generation can operate on
    supported cards.
-   Displaying rendered FPS and generated output FPS separately.

### In-game tools

-   F1 configuration menu for graphics, frame generation, profile,
    resolution, and performance options.
-   F3 panel for frame rate, frame time, draw calls, GPU and CPU
    submission activity, RAM, and VRAM.
-   Water-light controls for hardware configurations where the title's
    original water-light programs can produce dark tile artifacts.
-   A launcher that applies saved settings and prepares the runtime.

The published performance figures are based on measured runs, not a
promise of identical results on other systems. Contributions from
upstream projects and community developers remain acknowledged in the
repository history and documentation.

------------------------------------------------------------------------

## Credits

LimberDev incorporates and builds upon work from other open-source
projects and contributors. Their authorship and license notices remain
part of the project's history.

-   **foxhound** by readmet3xt-lab --- the base used by this project
    since 2026-11-26.
-   **VIctory** by Marvisak and its contributors --- loader, runtime
    services, Direct3D 12 backend, and shader recompiler.
-   **fxceless/victory-fork**
-   **avatarmanz/VIctory-7900XTX**
-   **codec-d/cool_fox**
-   **DexNom/VIctory**
-   **Belobug/VIctory-Belobug-AMD**
-   Other projects and contributors documented in the upstream history.
-   **NVIDIA Streamline, DLSS, and Reflex** --- NVIDIA technologies
    loaded at runtime from files supplied by the user.
-   Community testers and contributors whose reports, measurements, and
    pull requests helped identify issues and validate changes.

This project also acknowledges the use of development tools, including
Claude Code, as described in the repository's existing credits.

------------------------------------------------------------------------

## License and Third-Party Components

The project code is distributed under **GPL-3.0-or-later**, consistent
with the upstream components identified in the repository. See the
[`LICENSE`](LICENSE) file for the complete terms.

NVIDIA SDK files and other third-party runtime components are not
bundled in this repository. They remain subject to their respective
owners' licenses. The asset policy identifies any files or components
that are not covered by the main project license.

------------------------------------------------------------------------

## Official Project Links

-   **Repository:** https://github.com/rxmanocontact-del/LimberDev-main
-   **Latest releases:**
    https://github.com/rxmanocontact-del/LimberDev-main/releases
-   **Issues and bug reports:**
    https://github.com/rxmanocontact-del/LimberDev-main/issues

**LimberDev --- built independently, tested carefully, and improved
release after release.**
