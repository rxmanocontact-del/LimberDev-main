# Releases — which one do I download?

LimberDev releases are available on [GitHub](https://github.com/rxmanocontact-del/LimberDev-main/releases). Each release holds:

- **`limberdev-win64.zip`**: the LimberDev launcher (`limberdev-launcher.exe`), the game's runtime (`limberdev.exe`), the shipped
  pipeline list (`pipeline-recipes.bin`), Microsoft's Visual C++
  runtime DLLs and the licence. Extract it into a folder of its own and run `limberdev-launcher.exe`
  ([README](../README.md#installing-with-the-limberdev-launcher)).
- **`SHA256SUMS.txt`**: the SHA-256 of the zip, which the launcher checks before it installs an update.
- For Linux, when the release has them: **`limberdev_<version>_amd64.deb`**, **`limberdev-<version>-1.x86_64.rpm`**,
  **`limberdev-<version>-1-x86_64.pkg.tar.zst`** and **`limberdev-linux64.tar.gz`**, with the same files and the Linux launcher
  ([Linux guide](../launcher/README-LINUX.md#installing-from-a-package)).
- For Macs with Apple silicon, when the release has it: **`LimberDev.pkg`**, the installer: it puts LimberDev into the Applications folder of your home folder, and wants no password.
- The forge's own **source code** archives.

Once installed, the launcher offers each newer release itself: there is nothing else to download. Without the
launcher, see [Without the launcher](../README.md#without-the-launcher).

Builds of other projects are published by those projects, not here.
