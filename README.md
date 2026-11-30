# Clean Copy

[![Build status for Windows, macOS, and Linux](https://github.com/hamedkazemi/Clean-Copy/actions/workflows/build.yml/badge.svg?branch=main)](https://github.com/hamedkazemi/Clean-Copy/actions/workflows/build.yml?query=branch%3Amain)

Clean Copy is a lightweight Rust utility for Windows, macOS, and Linux. Right-click a project folder to copy it without `node_modules`, `.git`, or files excluded by `.gitignore`. Change the exclusions from the system tray or macOS menu bar.

For example, when you copy a Node.js project, the defaults keep `src/`, `package.json`, and your lockfile while skipping installed dependencies and Git history. Clean Copy skips excluded directories before visiting their contents. A dependency tree with thousands of files can be omitted with one directory check.

## Install

Open a successful **Build Clean Copy** run on `main`, download the artifact for your platform, and unzip it. Each installer applies to the current user. The packages are unsigned. [View builds and downloads on GitHub Actions](https://github.com/hamedkazemi/Clean-Copy/actions/workflows/build.yml?query=branch%3Amain)

| Platform | Artifact | Installation |
| --- | --- | --- |
| Windows x64 | `clean-copy-windows-x64` | Run the MSI. Select **Open Clean Copy in the system tray** on the Finish page to open settings. |
| macOS, Apple silicon | `clean-copy-macos-arm64` | Extract the inner `.tar.gz`, then run `sh unix.sh` from the extracted folder. |
| macOS, Intel | `clean-copy-macos-x64` | Extract the inner `.tar.gz`, then run `sh unix.sh` from the extracted folder. |
| Linux x64 | `clean-copy-linux-x64` | Extract the inner `.tar.gz`, then run `sh unix.sh` from the extracted folder. |

On Linux, the tray uses GTK 3 and an AppIndicator implementation. On Ubuntu, the runtime packages are `libgtk-3-0` and `libayatana-appindicator3-1`. GNOME needs an AppIndicator extension to display the tray menu.

## Copy a project folder

1. Right-click one local project folder in your file manager.
2. Choose **Clean Copy**. In Windows 11 Explorer, look under **Show more options**. In Finder, look under **Quick Actions** or **Services**. In Nautilus, open **Scripts**. In Dolphin, open **Actions**.
3. Select an existing destination folder outside the source. For a project named `my-app`, choosing `Exports` creates `Exports/my-app`. If that name already exists, Clean Copy creates `my-app (2)`.

The action works while the tray app is closed. Standard keyboard copy and paste still use your file manager. If the Finder action is missing, enable **Clean Copy** under **System Settings > Keyboard > Keyboard Shortcuts > Services**.

## Configure folder exclusions and .gitignore

Open **Clean Copy** from the Start menu on Windows, your user Applications folder on macOS, or the applications menu on Linux. Click the tray or menu bar icon and open **Excluded folders**. On Windows, the icon may appear under the arrow beside the clock.

| Preset | Folder names | Default |
| --- | --- | --- |
| Version control | `.git`, `.hg`, `.svn` | On |
| JavaScript dependencies | `node_modules` | On |
| Python environments and caches | `.venv`, `__pycache__`, `.pytest_cache`, `.mypy_cache`, `.ruff_cache` | On |
| Build output | `target`, `dist`, `build`, `.next`, `.nuxt` | Off |

- **Custom folder names.** Choose **Exclude a folder by name** and select an example folder. Its exact, case-sensitive name applies at every depth. For example, selecting `web/cache` also excludes `api/cache`. Use **Remove custom exclusion** to undo the rule.
- **Git ignore rules.** **Respect .gitignore** is on by default. Clean Copy reads ignore files within the selected tree, including nested rules and `!` exceptions. This also works in exported projects without a Git repository. Enabled folder-name exclusions take precedence.
- **Build artifacts.** Turn on **Build output** to skip all five build directory names across projects. Leave it off to let each project's `.gitignore` decide which build outputs to keep.

Other hidden files and empty directories are copied unless excluded. Clean Copy skips symbolic links, Windows reparse points, and special files. If a transfer fails, the error gives the path to the partial copy.

## Command-line usage

The CLI uses the same exclusions as the context menu. Launch the executable without arguments to open the tray, or pass a source folder and an existing destination folder to copy without a picker.

```powershell
# Windows PowerShell, after MSI installation
& "$env:LOCALAPPDATA\Programs\CleanCopy\clean-copy.exe" copy "D:\Projects\my-app" "D:\Exports"
```

```sh
# Linux
~/.local/bin/clean-copy copy ~/Projects/my-app ~/Exports

# macOS
"$HOME/Applications/Clean Copy.app/Contents/MacOS/clean-copy" copy ~/Projects/my-app ~/Exports
```

## Build from source

Use stable Rust. On Windows, use the MSVC toolchain and Windows SDK. On Ubuntu, install `libgtk-3-dev`, `libayatana-appindicator3-dev`, and `libxdo-dev` before building.

```sh
git clone https://github.com/hamedkazemi/Clean-Copy.git
cd Clean-Copy
cargo test --locked
cargo build --release --locked
```

The executable is in `target/release/`. To install the file-manager action from a source build, run `sh install/unix.sh ./target/release/clean-copy` on macOS or Linux. To package the Windows MSI, install WiX Toolset 3.14 and run `.\install\windows\build.ps1` in PowerShell. The installer is written to `target/windows-installer/`.

GitHub Actions runs the tests, builds the release binaries, checks the installers, and uploads platform packages. [Build workflow](.github/workflows/build.yml)

## Uninstall

Quit Clean Copy from its tray menu first.

- **Windows MSI.** Open **Settings > Apps > Installed apps**, find **Clean Copy**, and select **Uninstall**.
- **Windows script installation.** Remove the Start menu shortcut, `%LOCALAPPDATA%\Programs\CleanCopy`, and the registry key `HKCU\Software\Classes\Directory\shell\CleanCopy`.
- **macOS.** Remove `~/Applications/Clean Copy.app` and `~/Library/Services/Clean Copy.workflow`.
- **Linux.** Remove `~/.local/bin/clean-copy`. Under `$XDG_DATA_HOME` (default `~/.local/share`), remove `applications/clean-copy.desktop`, `kio/servicemenus/clean-copy.desktop`, and `nautilus/scripts/Clean Copy`.

## License

[MIT License](LICENSE)
