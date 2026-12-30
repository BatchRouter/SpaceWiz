<p align="center"><img src=".github/wiz-mark.svg" width="96" height="96" alt=""></p>
<h1 align="center">SpaceWiz</h1>
<p align="center">Find what filled your disk and follow the biggest tiles down to the files behind them.</p>

<a name="download"></a>

## Install

**[Download the universal installer for SpaceWiz (.ewz)](https://github.com/BatchRouter/SpaceWiz/releases/latest/download/SpaceWiz-Setup.ewz)**

Windows, macOS and Linux, on x64 and ARM64.

Compare `SpaceWiz-Setup.ewz` with the [SHA-256 checksums](https://github.com/BatchRouter/SpaceWiz/releases/latest/download/SHA256SUMS.txt) and open it with [ExeWiz](https://batchrouter.github.io/ExeWiz/). You can also install SpaceWiz through [StoreWiz](https://batchrouter.github.io/StoreWiz/) or use a native download below. Browse the full catalog on [StartWiz](https://batchrouter.github.io/StartWiz/).

---

The installers download the latest release, check the package against the release’s SHA-256 manifest, and install the app and both terminal commands for your account.

### Windows

Run in PowerShell.

```powershell
irm https://batchrouter.github.io/SpaceWiz/install.ps1 | iex
```

### macOS and Linux

Open a terminal with `curl`.

```sh
curl -fsSL https://batchrouter.github.io/SpaceWiz/install.sh | sh
```

You can review the installer source before running it. [PowerShell installer](https://batchrouter.github.io/SpaceWiz/install.ps1) · [Shell installer](https://batchrouter.github.io/SpaceWiz/install.sh)

<details>
<summary>All platform downloads and installer options</summary>

### Downloads

| System | Installer | Without installing |
| --- | --- | --- |
| Every system, with [ExeWiz](https://github.com/BatchRouter/ExeWiz) | [SpaceWiz-Setup.ewz](https://github.com/BatchRouter/SpaceWiz/releases/latest/download/SpaceWiz-Setup.ewz) |  |
| Windows x64 | [Setup](https://github.com/BatchRouter/SpaceWiz/releases/latest/download/spacewiz-windows-x64-setup.exe) | [ZIP](https://github.com/BatchRouter/SpaceWiz/releases/latest/download/spacewiz-x86_64-pc-windows-msvc.zip) |
| Windows ARM64 | [Setup](https://github.com/BatchRouter/SpaceWiz/releases/latest/download/spacewiz-windows-arm64-setup.exe) | [ZIP](https://github.com/BatchRouter/SpaceWiz/releases/latest/download/spacewiz-aarch64-pc-windows-msvc.zip) |
| macOS 11 or later | [Disk image](https://github.com/BatchRouter/SpaceWiz/releases/latest/download/spacewiz-macos-universal.dmg), [Package](https://github.com/BatchRouter/SpaceWiz/releases/latest/download/spacewiz-macos-universal.pkg), [Disk image for Apple silicon](https://github.com/BatchRouter/SpaceWiz/releases/latest/download/spacewiz-macos-apple-silicon.dmg), [Disk image for Intel](https://github.com/BatchRouter/SpaceWiz/releases/latest/download/spacewiz-macos-intel.dmg) | [Apple silicon](https://github.com/BatchRouter/SpaceWiz/releases/latest/download/spacewiz-aarch64-apple-darwin.tar.gz), [Intel](https://github.com/BatchRouter/SpaceWiz/releases/latest/download/spacewiz-x86_64-apple-darwin.tar.gz) |
| Linux x64 | [DEB](https://github.com/BatchRouter/SpaceWiz/releases/latest/download/spacewiz-linux-x64.deb), [RPM](https://github.com/BatchRouter/SpaceWiz/releases/latest/download/spacewiz-linux-x64.rpm) | [AppImage](https://github.com/BatchRouter/SpaceWiz/releases/latest/download/spacewiz-linux-x64.AppImage), [tar.gz](https://github.com/BatchRouter/SpaceWiz/releases/latest/download/spacewiz-x86_64-unknown-linux-gnu.tar.gz) |
| Linux ARM64 | [DEB](https://github.com/BatchRouter/SpaceWiz/releases/latest/download/spacewiz-linux-arm64.deb), [RPM](https://github.com/BatchRouter/SpaceWiz/releases/latest/download/spacewiz-linux-arm64.rpm) | [AppImage](https://github.com/BatchRouter/SpaceWiz/releases/latest/download/spacewiz-linux-arm64.AppImage), [tar.gz](https://github.com/BatchRouter/SpaceWiz/releases/latest/download/spacewiz-aarch64-unknown-linux-gnu.tar.gz) |

- **Windows.** Run the setup EXE, or extract the ZIP and open `spacewiz.exe`.
- **macOS.** Open a DMG and drag SpaceWiz into Applications, or extract the tar archive and open `SpaceWiz.app`.
- **Linux.** Run `sudo apt install ./spacewiz-linux-x64.deb` on Debian-based systems or `sudo dnf install ./spacewiz-linux-x64.rpm` on Fedora. The files for ARM64 have `arm64` or `aarch64` in their name. From the extracted tar archive, run `./spacewiz`. To use the AppImage, make it executable with `chmod +x` and open it. It needs no installation or administrator rights. Run `./spacewiz-linux-x64.AppImage swz` for the terminal scanner. If your system has no FUSE, add `--appimage-extract-and-run` as the first argument. AppImage tools such as [AppManager](https://github.com/kem-a/AppManager) and [AppImageUpdate](https://github.com/AppImageCommunity/AppImageUpdate) can update it to the latest release.

### Scoop for Windows x64

If you already use [Scoop](https://scoop.sh/), install SpaceWiz from the published StartWiz manifest. It pins the release and provides a Start menu shortcut and both scanner commands.

```powershell
scoop install https://raw.githubusercontent.com/BatchRouter/StartWiz/main/bucket/spacewiz.json
```

[StartWiz install options](https://batchrouter.github.io/StartWiz/#product-space)

### Scripted installation

The quick-install commands above fetch these same scripts. You can also download a script from the release, compare its hash with the release manifest, and run it yourself. Either way, the script installs the latest release by default and checks the package it downloads against the same manifest.

| System | Script | Run after downloading |
| --- | --- | --- |
| Windows | [install.ps1](https://github.com/BatchRouter/SpaceWiz/releases/latest/download/install.ps1) | `powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1` |
| macOS and Linux | [install.sh](https://github.com/BatchRouter/SpaceWiz/releases/latest/download/install.sh) | `sh ./install.sh` |

**Pick a release or show the setup wizard.** `irm | iex` can’t pass parameters, so run the script as a script block instead:

```powershell
& ([scriptblock]::Create((irm https://batchrouter.github.io/SpaceWiz/install.ps1))) -Version v0.7.4 -Interactive
```

Or set `$env:SPACEWIZ_VERSION = 'v0.7.4'` (and `$env:SPACEWIZ_INTERACTIVE = '1'`) before running the quick-install command. On macOS and Linux, use `curl -fsSL https://batchrouter.github.io/SpaceWiz/install.sh | sh -s -- --version v0.7.4`.

**“install.ps1 is not digitally signed”?** Windows marks downloaded files, and the common `RemoteSigned` execution policy then refuses to run them as scripts. The quick-install command isn’t affected, because it never saves a file. For a downloaded copy, either run it with a one-off bypass, `powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1`, or clear the download mark with `Unblock-File .\install.ps1` and then run `.\install.ps1`.

On Linux, the shell installer adds a desktop launcher and puts the executables in `~/.local/bin`. On macOS, it installs the app in `~/Applications` and links the terminal scanner into `~/.local/bin`.

### Release notes and verification

Compare the downloaded file’s SHA-256 hash with the entry for that filename in the manifest. Use `Get-FileHash` in PowerShell, `shasum -a 256` on macOS, or `sha256sum` on Linux. [Release notes](https://github.com/BatchRouter/SpaceWiz/releases/latest) · [SHA-256 manifest](https://github.com/BatchRouter/SpaceWiz/releases/latest/download/SHA256SUMS.txt) · [Build from source](#build-from-source)

<details>
<summary>Platform requirements, signing, and Linux app menu setup</summary>

- **Windows.** Setup installs for the current user, adds a Start menu shortcut, and puts the terminal scanner on the user’s `PATH`. The Windows executables are unsigned, so SmartScreen may show a prompt. Vertical mouse wheel scrolling follows the Windows mouse setting. If the app reports a missing `VCRUNTIME140.dll`, install the [Microsoft Visual C++ v14 Redistributable for x64](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist/#latest-supported-redistributable-version).
- **Linux.** The packages are built on Ubuntu 22.04 and uses OpenGL/EGL on Wayland or X11. If X11 startup reports a missing `libxkbcommon-x11.so`, run `sudo apt install libxkbcommon-x11-0` on Ubuntu or Debian. If the file picker is unavailable, enter a location in **New scan**. Older distributions may need a [build from source](#build-from-source).
- **macOS.** The DMG app bundles are ad-hoc signed and ship without Apple notarization. For a Gatekeeper prompt, see [Apple’s instructions for opening an app from an unidentified developer](https://support.apple.com/en-us/102445).

To add SpaceWiz to the Linux desktop app menu, run these commands from the extracted archive with `~/.local/bin` on your desktop session’s `PATH`.

```sh
install -Dm755 spacewiz ~/.local/bin/spacewiz
install -Dm644 share/applications/org.spacewiz.SpaceWiz.desktop ~/.local/share/applications/org.spacewiz.SpaceWiz.desktop
install -Dm644 share/icons/hicolor/scalable/apps/org.spacewiz.SpaceWiz.svg ~/.local/share/icons/hicolor/scalable/apps/org.spacewiz.SpaceWiz.svg
```

</details>

</details>

[Website](https://batchrouter.github.io/SpaceWiz/) · [Downloads](https://github.com/BatchRouter/SpaceWiz/releases) · [Docs](https://batchrouter.github.io/DocWiz/spacewiz/) · [Contribute](CONTRIBUTING.md)

![In an 80 GB demo drive, Media is the largest folder at 32 GB. Opening it reveals Film.mov at 14 GB, Collection at 10 GB, and Clips at 8 GB.](docs/media/readme.png)

Start with a full drive, an archive folder, or a mounted share. In the demo drive, **Media** accounts for 32 of 80 GB and leads to a 14 GB film. Use the same approach in Explorer, check cache files in Cleaner, or scan from a terminal with `swz` on Windows, Linux, and macOS. [Try the disk map](https://batchrouter.github.io/SpaceWiz/#demo).

<a name="what-it-does"></a>

## Quick start

1. Open SpaceWiz and choose a drive card or **New scan** to enter a folder, a file, or a network location.
2. Click a folder in **Map** to open it. Larger tiles represent more logical bytes. Use **List** for entries that take up no space, including empty files and skipped links.
3. Use **Find** to search the whole scan or **Filter this folder** for the current view. Right-click a result to copy its path or show it in your file manager.

In a new terminal, run `swz 'C:\'` on Windows or `swz "$HOME"` on macOS and Linux. [Terminal scanner](#terminal-scanner) · [Keyboard shortcuts](#keyboard-shortcuts)

## Features

In builds with DesignWiz 0.9 or later, settings groups have borders by default. To hide them in SpaceWiz and other compatible Wiz apps, turn off **Show settings borders** in [ShellWiz](https://batchrouter.github.io/ShellWiz/) under **Themes**.

The desktop app follows the palette selected in [ShellWiz](https://github.com/BatchRouter/ShellWiz) under **Personalization → Themes**. Changes apply while the app is open. Without a shared preference, or with **Use each app’s original colors** enabled, SpaceWiz uses its own palette.

Open Settings with `Ctrl+,` or `Cmd+,`. `Ctrl+F` or `Cmd+F` there searches the settings, such as for `refresh`, `network` or `startup`. `swz --tui .` browses a folder in the terminal. [Terminal scanner](#terminal-scanner)

| [Explorer](#explore-a-drive) | [Cleaner](#review-caches) | [Installed apps](#manage-installed-apps) |
| --- | --- | --- |
| Follow large folders and files in a live, nested disk map. | Preview old cache files and choose what to clear. | Compare app sizes and review how each app can be removed. |

### Explore a drive

1. **Start anywhere.** Click a drive card to scan the entire volume. The card shows free space when the system reports it. **New scan** also takes a folder, a single file, or a network path. You can browse while the scan runs, and **Stop scan** keeps the results you already have.
2. **Follow the biggest block.** Each tile shows a file or folder’s share of the bytes in the current folder. Large folders preview their contents. Click anywhere in a folder tile to go one level deeper. Click a file for its size and location, or switch to **List** to see empty files, links, and skipped mounts.
3. **Find it on disk.** Use **Find** to search the entire scan by name, or **Filter this folder** for the current folder only. Follow breadcrumbs or use the Back and Forward arrows to retrace your steps. Right-click a tile or row for **Show in file manager** and **Copy path**. Use the arrow beside **More** to open the current folder, or choose **Copy current folder path** in that menu. On Linux, file managers without a select-in-folder action open the containing directory.

<p align="center">
  <img src="docs/spacewiz-map.png" width="860" alt="Example disk map of a Demo Library. Media is the largest folder, with its video, audio, and photo tiles visible inside it.">
</p>
<p align="center"><em>Explorer disk map with an illustrative Demo Library.</em></p>

#### Keep the map current

After a scan completes, SpaceWiz keeps an eye on that location for filesystem changes, including while you use Cleaner or Installed apps. Explorer’s map and list update automatically and keep your current folder and selection when they still exist.

The Explorer footer shows **Watching for changes** or **Periodic refresh**. If notifications are lost, SpaceWiz checks whether the selected folder was replaced and reconnects its watch as needed. Network locations and filesystems that cannot be watched refresh periodically. Press **F5** to rescan the open location. The map stays available while a refresh runs.

To stop scans from updating on their own, turn off **Refresh scans automatically** under **Settings → Advanced**. **F5** still rescans.

When you reopen SpaceWiz, it starts a fresh scan of the last location you chose. Clear **Remember last scan on startup** under **New scan** to stop automatic startup scans and forget the saved location.

#### Scan a NAS or network share

Open **Network drives** on the Explorer start screen or under **New scan**. Choose a mapped or mounted drive to scan it. For a share you use often, choose **Add network location** to save a shortcut. On Windows, enter a UNC path such as `\\NAS\Photos`. On macOS or Linux, connect to the share in your operating system first, then enter its mounted directory, such as `/Volumes/Photos` or `/mnt/nas/photos`.

Click the saved shortcut to scan using your existing access. To scan once without saving, enter the path in **New scan**. Right-click a saved location and choose **Remove saved shortcut** to remove it from SpaceWiz. Local drive and network location cards wrap to fit the window. Hover over a card to see its full name and path.

<details>
<summary>What the scan measures</summary>

Explorer reads directory entries and file metadata without opening file contents or elevating privileges. It reports access errors and continues where it can.

- **Logical size** is the length of the files at their paths. Sparse or compressed files may occupy less space. Each name for a hard-linked file counts separately. On Windows, OneDrive and other cloud folders are scanned without downloading anything, and online-only files count only the space they take on this computer.
- **Symlinks and Windows junctions** are listed and skipped. Scan a link’s target directly to explore it. On Linux and macOS, desktop scans stay on the starting filesystem. You can scan other mounted volumes separately.
- **Scan time** depends on the drive, filesystem cache and directory tree. See the [reported fixtures and their conditions](docs/research.md).

</details>

### Review caches

Cleaner previews recognized cache files and their paths before you confirm deletion.

1. **Choose locations.** Open **Cleaner**. Recognized temporary folders start selected. Add individual cache locations or choose **Include all caches**. Cleaner discovers these sources independently of Explorer scans.
2. **Preview the candidates.** Choose **Preview**. Filter files by filename, path or source. Use the source sidebar on a wide window or the source picker on a narrow one. Selection starts empty. **Select visible** includes every file matching your filters, including files below the fold. The footer tracks your selections across filters.
3. **Check before deleting.** Close affected apps and choose **Review deletion…** to see the paths, sizes and what might be rebuilt. **Confirmed cleanup permanently deletes the selected files, bypassing the Recycle Bin or Trash.**

Cleaner checks recognized temporary and cache locations for nonempty regular files at least seven days old. It skips links and hard-linked files, keeps directories, and rechecks file identity before removal. On Linux and macOS, a changed file that requires recovery stops cleanup and shows its preserved path. Logical bytes can differ from the space recovered.

Open **Preview details** or **Partial preview** to see access issues, cancellation, or limits. On Linux and macOS, the details also show preserved items found after an interrupted cleanup. Choose **Refresh locations** if an app has recreated or moved its cache. For system files on Windows, **Windows storage settings** opens the platform’s own cleanup recommendations. [Microsoft’s guide to freeing drive space](https://support.microsoft.com/en-us/windows/experience/storage-filemanagement/free-up-drive-space-in-windows)

| Sources | Examples and details |
| --- | --- |
| Temporary files | Old `.tmp`, `.temp` and `.dmp` files directly inside recognized temporary folders. |
| Browsers and desktop apps | Chrome, Edge, Brave, Firefox, Codex Desktop, Claude Desktop, Discord and VS Code caches where recognized. Browser profiles appear separately. [Browser and app cache locations](docs/cache-browser-sources.md) |
| Graphics and thumbnails | DirectX, GPU shader caches, Windows Explorer thumbnails, and Linux Mesa and NVIDIA caches. Games can stutter while shaders recompile. [Graphics cache locations](docs/cache-graphics-sources.md) |
| Developer tools | Claude Code installer files, pip HTTP responses and NuGet HTTP caches. Clearing responses can require downloads on the next build. [Developer cache locations](docs/cache-developer-sources.md) |
| Media and launchers | Adobe-generated peak and media index files, Epic Games Launcher web caches, and supported Blender and GIMP thumbnail locations. [Media and launcher cache locations](docs/cache-other-sources.md) |

### Manage installed apps

Search by name or publisher, filter by source or scope, and sort by name or reported size. Installed apps shows native app icons when available and an initial when an icon is missing. Some apps lack size metadata or an installation record. Explorer can help find portable apps and measure their files.

1. **Review one batch.** Select apps and choose **Review selected…**. Check the named apps, their removal methods, installation scopes, and any app-data effects. Confirm with **Uninstall 1 app** or **Uninstall N apps**. Removal can begin immediately after this confirmation.
2. **Follow the progress.** SpaceWiz starts each authorized uninstall in sequence and advances after confirmed removal. Follow any operating-system or vendor prompts. **Stop after this app** lets the current action finish and skips the remaining apps. A cancellation or failure pauses the batch, where you can choose **Continue** or **End session**.
3. **Check the result.** A launched external uninstaller stays **Removal unconfirmed** until targeted verification succeeds. SpaceWiz checks periodically, and **Check removal** checks again. Finish or close that uninstaller and acknowledge it before continuing if removal remains unconfirmed. The installed-app inventory refreshes when the session ends.

Entries without a supported direct removal method are marked **Unavailable** and cannot be selected. Reported app size is an estimate, and removal may recover a different amount of disk space.

| System | Where apps come from | Available actions |
| --- | --- | --- |
| Windows | Registered desktop apps, Steam uninstall registrations, and current-user Microsoft Store or MSIX apps | Windows Installer, supported registered uninstallers, Steam, or Windows’ current-user package-removal API performs the removal. Store removal can delete app-local data. Unsupported registrations stay unavailable. [Windows details](docs/apps-windows-sources.md) |
| Linux | Flatpak apps, desktop Snaps, and package-owned desktop launchers | Flatpak preserves app data. Standard Snap removal can remove Snap data. Debian `dpkg`, RPM, or Pacman removes a launcher’s package after ownership and authorization checks. Unmapped or unsupported entries stay unavailable. [Linux details](docs/apps-unix-sources.md#linux) |
| macOS | App bundles in system and user Applications folders | Run a verified signed vendor uninstaller, uninstall a matched Homebrew cask, or move an eligible standalone bundle to Trash. Homebrew uses regular uninstall without `--zap` and can remove cask-managed support components. Standalone Trash moves only the bundle. Apps without a verified route stay unavailable. [macOS details](docs/apps-unix-sources.md#macos) |

### Keyboard shortcuts

| Key | Action |
| --- | --- |
| `Ctrl+,` or `Cmd+,` | Open Settings |
| `Ctrl+O` or `Cmd+O` | Choose a drive, folder, or path |
| `Ctrl+K` or `Cmd+K` | Find a file or folder anywhere in the scan |
| `Ctrl+F` or `Cmd+F` | Focus the current-folder filter |
| `Alt+Left` or `Alt+Right` | Go back or forward in Explorer |
| `F5` | Rescan the starting location |
| `Backspace` | Go up a folder when typing focus is clear |
| `↑` or `↓`, then `Enter` | Move through Find results and choose one, or move through List rows and enter a folder |
| `Home` or `End` | Jump to the first or last row in List |
| `Esc` | Close Find, the location chooser, or Explorer item details |

### Terminal scanner

`swz` and `spacewiz-scan` accept the same arguments. A single path without disk-usage options prints the original `key=value` summary, including apparent bytes per pathname, item counts, scan timing, and skipped links and mounts. Use `--threads N` for 1–64 workers in this mode.

```sh
swz "$HOME"
swz -sh "$HOME"
swz -h --max-depth=1 "$HOME"
swz --json --max-depth=1 -- "$HOME"
swz --tui "$HOME"
```

```powershell
swz 'C:\Users'
swz -h --max-depth=1 'C:\Users'
swz --tui 'C:\Users'
```

`--du` selects per-path totals in 1 KiB blocks by default. Disk-usage options such as `-a`, `-s`, `-h`, and `--max-depth` also select this mode. `-h` uses powers of 1024, `--si` uses powers of 1000, and `-B` selects a fixed block size. `-a` includes files, `-s` gives one total per operand, and `-c` adds a grand total. Use `-0` for NUL-delimited paths, `--exclude=GLOB` to skip matching subtrees, and `-x` to stay on each operand’s filesystem. `-h` with nothing else shows help, as `--help` does. `--help` lists the options. Names shown in a terminal have control characters written as escapes.

Usage reports count allocated space from the filesystem by default. Use `--apparent-size` for logical lengths or `-b` for logical lengths in bytes. Hard-linked entries count once unless you pass `--count-links`. Allocated bytes can include directory blocks and can differ from reclaimable space on filesystems with shared blocks or snapshots. The original summary continues to count apparent bytes per pathname.

`--tui` displays sizes for the selected directory and its children. Use the arrow keys to select, Enter to open a directory, and Left or Backspace to go up. Press `s` to change the sort, `/` to filter names in the current directory, `?` for shortcuts, and `q` to quit. The TUI stays on the starting filesystem unless you pass `--cross-filesystems`.

`--json` emits one object with `size_kind` (`allocated` or `apparent`), `entries` (`path`, `kind`, `depth`, and `bytes`), `errors`, and `error_count`. With `--total`, it also includes `total_bytes`. Entries retain their raw byte amounts across unit settings. JSON path strings use Unicode replacement characters for names that cannot be represented in Unicode. A scan with read errors still returns its partial report.

Exit code `0` means the scan completed with zero reported errors, `1` means a usage or output error, and `2` means results may be incomplete. Individual read errors go to standard error in command-line reports. [CLI benchmark](docs/benchmarks/swz.md)

**Where to find it.** The Windows setup, the DEB and RPM packages, and the shell installers put both commands on your `PATH`. On Windows, open a new terminal to pick up the installer’s `PATH` change. On macOS and Linux, the shell installer places them in `~/.local/bin`. The macOS disk images keep both in `SpaceWiz.app/Contents/MacOS/`. From a portable archive, run them from the extracted folder, for example `./swz` or `.\swz.exe`.

## Research and benchmarks

SpaceWiz uses a Rust scanner with platform-specific directory walkers and shares desktop controls with DesignWiz and mount handling with CoreWiz. The release audit used synthetic fixtures and isolated uninstall and filesystem tests to guide changes in the scanner, disk map, and review screens. [Development and verification](docs/research.md) · [CoreWiz](https://github.com/BatchRouter/CoreWiz)

| Windows release-audit fixture | 0.3.2 | 0.3.3 |
| --- | ---: | ---: |
| Open a million-entry folder, time on the UI thread | 259 ms | 0.076 ms |
| Same folder, time until entries are ready | 259 ms | 249 ms |
| Scan 50,000 files in 100 directories, 8 workers and warm filesystem cache | 14.8 ms | 11.3 ms |

These are historical measurements from one Windows machine. The UI timings cover application code before rendering. The 0.5.0 release separately passed native build and packaging checks on Windows x64, Linux x64 and both macOS architectures. Each runner exercised 45 differential scans against an independent filesystem walk. [0.3.3 method and results](docs/release-audit-0.3.3.md) · [0.5.0 CI run](https://github.com/BatchRouter/SpaceWiz/actions/runs/49008723678)

## Build from source

Install [Git](https://git-scm.com/downloads) and the [stable Rust toolchain](https://rustup.rs/), then clone the source.

```sh
git clone https://github.com/BatchRouter/SpaceWiz.git
cd SpaceWiz
```

### Windows

Install [Microsoft C++ Build Tools](https://learn.microsoft.com/en-us/cpp/overview/acquire-msvc) with **Desktop development with C++** and a Windows SDK. Start PowerShell in the cloned repository.

```powershell
rustup toolchain install stable-x86_64-pc-windows-msvc
cargo +stable-x86_64-pc-windows-msvc run --locked --release --bin spacewiz -- 'C:\Users'
```

### Linux

On Ubuntu 24.04, install the compiler and desktop development libraries, then run SpaceWiz. Other distributions use the corresponding OpenGL/EGL, Wayland, X11, XCB and xkbcommon development packages. [BuildWiz](https://github.com/BatchRouter/BuildWiz) makes the packages, with the settings in [packaging/app.toml](packaging/app.toml).

```sh
sudo apt update
sudo apt install build-essential pkg-config libegl1-mesa-dev libgl1-mesa-dev \
  libwayland-dev libxkbcommon-dev libxkbcommon-x11-0 libx11-dev \
  libxcursor-dev libxi-dev libxrandr-dev libxcb-render0-dev \
  libxcb-shape0-dev libxcb-xfixes0-dev
cargo run --locked --release --bin spacewiz -- "$HOME"
```

### macOS

Install the Xcode Command Line Tools, then run the native desktop build from the cloned repository.

```sh
xcode-select --install
cargo run --locked --release --bin spacewiz -- "$HOME"
```

### Scanner and checks

Omit the final path to open the desktop app at its drive picker. The desktop and scanner binaries build into `target/release` by default. To build the scanner without the desktop dependencies and run the same source checks used by CI, use the following commands.

```sh
cargo build --locked --release --no-default-features --bin spacewiz-scan --bin swz
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo test --locked --no-default-features
```

To see changes in the window while you write them, use [live mode](https://github.com/BatchRouter/CoreWiz/blob/dev/AI/instructions/live.md) from CoreWiz.

## The Wiz family

Explore BatchRouter’s desktop and terminal tools on [StartWiz](https://batchrouter.github.io/StartWiz/).

| Tool | What it does | Terminal commands |
| --- | --- | --- |
| **SpaceWiz** (you are here) | Maps disk usage from folders down to files | `spacewiz-scan` · `swz` |
| [SearchWiz](https://batchrouter.github.io/SearchWiz/) | Finds files by name from an index you control | `searchwiz-cli` · `srw` |
| [CopyWiz](https://batchrouter.github.io/CopyWiz/) | Copies files and can verify their contents | `copywiz` · `cwz` |
| [ZipWiz](https://batchrouter.github.io/ZipWiz/) | Creates and manages archives | `zipwiz` |
| [McpWiz](https://batchrouter.github.io/McpWiz/) | Connects MCP clients to the Wiz tools | `mcpwiz` |
| [CoreWiz](https://batchrouter.github.io/CoreWiz/) | Provides shared Rust components for the Wiz family | — |

## License

SpaceWiz is licensed under the [Apache License 2.0](LICENSE). See [NOTICE](NOTICE) for project attribution. Third-party components retain their own licenses. Release archives include `LICENSE`, `NOTICE`, `THIRD-PARTY-NOTICES.txt`, and the Rust standard library's `COPYRIGHT-library.html`.
