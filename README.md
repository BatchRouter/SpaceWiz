<h1 align="center"><img src="assets/spacewiz.svg" width="48" height="48" alt=""><br>SpaceWiz</h1>
<p align="center"><strong>Your disk is full. SpaceWiz knows why.</strong></p>
<p align="center">
  Scan a whole drive, click the biggest block, and watch the mystery solve itself.<br>
  A fast, native Rust app for Windows, Linux, and macOS, with a terminal scanner called <code>swz</code>.
</p>
<p align="center">
  <a href="https://github.com/Linkek/SpaceWiz/releases/latest"><strong>Download SpaceWiz</strong></a>
  · <a href="https://linkek.github.io/SpaceWiz/">Try the disk map demo</a>
  · <a href="#terminal-scanner">Terminal scanner</a>
  · <a href="#keyboard-shortcuts">Keyboard shortcuts</a>
  · <a href="#the-wiz-family">The Wiz family</a>
</p>
<p align="center"><img src="site/assets/social-card.png" width="720" alt="SpaceWiz disk space analyzer for Windows, macOS, and Linux, illustrated with a teal disk map."></p>

Every drive eventually fills up with *something*: a forgotten game install, a 40 GB folder of screen recordings, a browser cache that has quietly been eating snacks for three years. SpaceWiz draws your disk as a map of nested blocks, where bigger blocks mean bigger files, so the culprit is usually the first thing you see.

| 🗺️ [Explorer](#explore-a-drive) | 🧹 [Cleaner](#review-caches) | 📦 [Installed apps](#manage-installed-apps) |
| --- | --- | --- |
| Follow large folders and files in a live, nested disk map. | Preview old cache files and choose what to clear. | Compare app sizes and review how each app can be removed. |

<a name="download"></a>

## Install

Every package has the desktop app and the [terminal scanner](#terminal-scanner). Pick your system and go.

### Quick install on Windows

Paste this into PowerShell. It works in the Windows PowerShell 5.1 that comes with Windows and in PowerShell 7:

```powershell
irm https://linkek.github.io/SpaceWiz/install.ps1 | iex
```

It downloads the setup EXE from the latest release, checks it against the release’s SHA-256 manifest, and installs SpaceWiz for your account with no admin prompt. The [script](install.ps1) is short and readable, so feel free to read it first.

On macOS or Linux, the shell installer works the same way:

```sh
curl -fsSL https://linkek.github.io/SpaceWiz/install.sh | sh
```

### Downloads

| System | Install | Portable |
| --- | --- | --- |
| Windows x64 | [Setup EXE](https://github.com/Linkek/SpaceWiz/releases/latest/download/spacewiz-windows-x64-setup.exe) | [ZIP](https://github.com/Linkek/SpaceWiz/releases/latest/download/spacewiz-x86_64-pc-windows-msvc.zip) |
| macOS with Apple Silicon | [Universal DMG](https://github.com/Linkek/SpaceWiz/releases/latest/download/spacewiz-macos-universal.dmg) · [Apple Silicon DMG](https://github.com/Linkek/SpaceWiz/releases/latest/download/spacewiz-macos-apple-silicon.dmg) | [Apple Silicon tar archive](https://github.com/Linkek/SpaceWiz/releases/latest/download/spacewiz-aarch64-apple-darwin.tar.gz) |
| macOS with Intel | [Universal DMG](https://github.com/Linkek/SpaceWiz/releases/latest/download/spacewiz-macos-universal.dmg) · [Intel DMG](https://github.com/Linkek/SpaceWiz/releases/latest/download/spacewiz-macos-intel.dmg) | [Intel tar archive](https://github.com/Linkek/SpaceWiz/releases/latest/download/spacewiz-x86_64-apple-darwin.tar.gz) |
| Linux x64 | [DEB](https://github.com/Linkek/SpaceWiz/releases/latest/download/spacewiz-linux-x64.deb) · [RPM](https://github.com/Linkek/SpaceWiz/releases/latest/download/spacewiz-linux-x64.rpm) | [Tar archive](https://github.com/Linkek/SpaceWiz/releases/latest/download/spacewiz-x86_64-unknown-linux-gnu.tar.gz) |

- **Windows.** Run the setup EXE, or extract the ZIP and open `spacewiz.exe`.
- **macOS.** Open a DMG and drag SpaceWiz into Applications, or extract the tar archive and open `SpaceWiz.app`.
- **Linux.** Run `sudo apt install ./spacewiz-linux-x64.deb` on Debian-based systems or `sudo dnf install ./spacewiz-linux-x64.rpm` on Fedora. From the extracted tar archive, run `./spacewiz`.

### Scripted installation

The quick-install commands above fetch these same scripts. You can also download a script from the release, compare its hash with the release manifest, and run it yourself. Either way, the script installs the latest release by default and checks the package it downloads against the same manifest.

| System | Script | Run after downloading |
| --- | --- | --- |
| Windows x64 | [install.ps1](https://github.com/Linkek/SpaceWiz/releases/latest/download/install.ps1) | `powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1` |
| macOS and Linux | [install.sh](https://github.com/Linkek/SpaceWiz/releases/latest/download/install.sh) | `sh ./install.sh` |

**Pick a release or show the setup wizard.** `irm | iex` can’t pass parameters, so run the script as a script block instead:

```powershell
& ([scriptblock]::Create((irm https://linkek.github.io/SpaceWiz/install.ps1))) -Version v0.4.0 -Interactive
```

Or set `$env:SPACEWIZ_VERSION = 'v0.4.0'` (and `$env:SPACEWIZ_INTERACTIVE = '1'`) before running the quick-install command. On macOS and Linux, use `curl -fsSL https://linkek.github.io/SpaceWiz/install.sh | sh -s -- --version v0.4.0`.

**“install.ps1 is not digitally signed”?** Windows marks downloaded files, and the common `RemoteSigned` execution policy then refuses to run them as scripts. The quick-install command isn’t affected, because it never saves a file. For a downloaded copy, either run it with a one-off bypass, `powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1`, or clear the download mark with `Unblock-File .\install.ps1` and then run `.\install.ps1`.

On Linux, the shell installer adds a desktop launcher and puts the executables in `~/.local/bin`. On macOS, it installs the app in `~/Applications` and links the terminal scanner into `~/.local/bin`.

### Release notes and verification

Trust, but verify: compare the downloaded file’s SHA-256 hash with the entry for that filename in the manifest. Use `Get-FileHash` in PowerShell, `shasum -a 256` on macOS, or `sha256sum` on Linux. [Release notes](https://github.com/Linkek/SpaceWiz/releases/latest) · [SHA-256 manifest](https://github.com/Linkek/SpaceWiz/releases/latest/download/SHA256SUMS.txt) · [Build from source](#build-from-source)

<details>
<summary>Platform requirements, signing, and Linux app menu setup</summary>

- **Windows.** Setup installs for the current user, adds a Start menu shortcut, and puts the terminal scanner on the user’s `PATH`. The Windows executables are unsigned, so SmartScreen may show a prompt. Vertical mouse wheel scrolling follows the Windows mouse setting. If the app reports a missing `VCRUNTIME140.dll`, install the [Microsoft Visual C++ v14 Redistributable for x64](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist/#latest-supported-redistributable-version).
- **Linux.** The archive is built on Ubuntu 24.04 and uses OpenGL/EGL on Wayland or X11. If X11 startup reports a missing `libxkbcommon-x11.so`, run `sudo apt install libxkbcommon-x11-0` on Ubuntu or Debian. If the file picker is unavailable, enter a location in **New scan**. Older distributions may need a [build from source](#build-from-source).
- **macOS.** The DMG app bundles are ad-hoc signed and ship without Apple notarization. For a Gatekeeper prompt, see [Apple’s instructions for opening an app from an unidentified developer](https://support.apple.com/en-us/102445).

To add SpaceWiz to the Linux desktop app menu, run these commands from the extracted archive with `~/.local/bin` on your desktop session’s `PATH`.

```sh
install -Dm755 spacewiz ~/.local/bin/spacewiz
install -Dm644 share/applications/org.spacewiz.SpaceWiz.desktop ~/.local/share/applications/org.spacewiz.SpaceWiz.desktop
install -Dm644 share/icons/hicolor/scalable/apps/org.spacewiz.SpaceWiz.svg ~/.local/share/icons/hicolor/scalable/apps/org.spacewiz.SpaceWiz.svg
```

</details>

## Explore a drive

1. **Start anywhere.** Click a drive card to scan the entire volume. The card shows free space when the system reports it. **New scan** also takes a folder, a single file, or a network path. You can browse while the scan runs, and **Stop scan** keeps the results you already have.
2. **Follow the biggest block.** Each tile shows a file or folder’s share of the bytes in the current folder. Large folders preview their contents. Click anywhere in a folder tile to go one level deeper. Click a file for its size and location, or switch to **List** to see empty files, links, and skipped mounts.
3. **Find it on disk.** Use **Find** to search the entire scan by name, or **Filter this folder** for the current folder only. Follow breadcrumbs or use the Back and Forward arrows to retrace your steps. Right-click a tile or row for **Show in file manager** and **Copy path**. Use the arrow beside **More** to open the current folder, or choose **Copy current folder path** in that menu. On Linux, file managers without a select-in-folder action open the containing directory.

<p align="center">
  <img src="docs/spacewiz-map.png" width="860" alt="Example disk map of a Demo Library. Media is the largest folder, with its video, audio, and photo tiles visible inside it.">
</p>
<p align="center"><em>Explorer disk map with an illustrative Demo Library. Spoiler: it’s always the videos.</em></p>

### Keep the map current

After a scan completes, SpaceWiz keeps an eye on that location for filesystem changes, including while you use Cleaner or Installed apps. Explorer’s map and list update automatically and keep your current folder and selection when they still exist.

The Explorer footer shows **Watching for changes** or **Periodic refresh**. Network locations and filesystems that cannot be watched refresh periodically. Press **F5** to rescan the open location. The map stays available while a refresh runs.

When you reopen SpaceWiz, it starts a fresh scan of the last location you chose. Clear **Remember last scan on startup** under **New scan** to stop automatic startup scans and forget the saved location.

### Scan a NAS or network share

Open **Network drives** on the Explorer start screen or under **New scan**. Choose a mapped or mounted drive to scan it. For a share you use often, choose **Add network location** to save a shortcut. On Windows, enter a UNC path such as `\\NAS\Photos`. On macOS or Linux, connect to the share in your operating system first, then enter its mounted directory, such as `/Volumes/Photos` or `/mnt/nas/photos`.

Click the saved shortcut to scan using your existing access. To scan once without saving, enter the path in **New scan**. Right-click a saved location and choose **Remove saved shortcut** to remove it from SpaceWiz. Local drive and network location cards wrap to fit the window. Hover over a card to see its full name and path.

<details>
<summary>What the scan measures</summary>

Explorer reads directory entries and file metadata without opening file contents or elevating privileges. It reports access errors and continues where it can.

- **Logical size** is the length of the files at their paths. Sparse or compressed files may occupy less space. Each name for a hard-linked file counts separately.
- **Symlinks and Windows junctions** are listed and skipped. Scan a link’s target directly to explore it. On Linux and macOS, desktop scans stay on the starting filesystem. You can scan other mounted volumes separately.
- **Scan time** depends on the drive, filesystem cache and directory tree. One Windows `C:\` scan found 2.44 million files in roughly 64 seconds. On the same machine, a separate 276,000-file scan took a median 3.4 seconds with eight workers and 18.1 seconds with one across three runs per mode.

</details>

## Review caches

Caches are useful right up until they’re not. Cleaner helps you find the stale ones, and it shows you everything before anything gets deleted.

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

## Manage installed apps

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

## Keyboard shortcuts

| Key | Action |
| --- | --- |
| `Ctrl+O` or `Cmd+O` | Choose a drive, folder, or path |
| `Ctrl+K` or `Cmd+K` | Find a file or folder anywhere in the scan |
| `Ctrl+F` or `Cmd+F` | Focus the current-folder filter |
| `Alt+Left` or `Alt+Right` | Go back or forward in Explorer |
| `F5` | Rescan the starting location |
| `Backspace` | Go up a folder when typing focus is clear |
| `↑` or `↓`, then `Enter` | Move through Find results and choose one, or move through List rows and enter a folder |
| `Home` or `End` | Jump to the first or last row in List |
| `Esc` | Close Find, the location chooser, or Explorer item details |

## Terminal scanner

No window? No problem. The terminal scanner answers the big question, *how much is in here?*, in plain `key=value` lines that are easy to read and easy to script.

It goes by two names: **`spacewiz-scan`** and the Wiz family shortcut **`swz`**. They’re the same scanner, so use whichever your fingers prefer. `swz` ships with releases after v0.4.0. Older releases only have `spacewiz-scan`.

```sh
swz "$HOME"
swz --threads 1 /var
swz --cross-filesystems /mnt
```

```powershell
swz 'C:\'
spacewiz-scan --threads 1 'C:\Users'
```

**Where to find it.** The Windows setup, the DEB and RPM packages, and the shell installers put both commands on your `PATH`. On Windows, open a new terminal to pick up the installer’s `PATH` change. On macOS and Linux, the shell installer places them in `~/.local/bin`. The macOS disk images keep both in `SpaceWiz.app/Contents/MacOS/`. From a portable archive, run them from the extracted folder, for example `./swz` or `.\swz.exe`.

Worker count is automatic by default. Use `--threads N` to choose 1–64 workers. On Linux and macOS, `--cross-filesystems` follows mounted filesystems within the starting path. Use one starting path per scan, and see `--help` for all options.

Standard output includes apparent bytes, file and directory counts, skipped links and mounts, elapsed time, and time to first results when available. Individual read errors go to standard error. Exit code `0` means the scan completed with zero reported errors, `1` means a usage error, and `2` means results may be incomplete.

## Build from source

Install the current [stable Rust toolchain](https://rustup.rs/). On Windows, use the MSVC Rust toolchain and Visual Studio C++ Build Tools. On macOS, install the Xcode Command Line Tools. On Ubuntu, follow the **Install Linux build dependencies** step in the [build workflow](.github/workflows/native.yml).

```sh
git clone https://github.com/Linkek/SpaceWiz.git
cd SpaceWiz
cargo run --locked --release --bin spacewiz
```

Append `-- /path/to/scan` to start the desktop app with a path. To build just the terminal scanner, run `cargo build --locked --release --no-default-features --bin spacewiz-scan --bin swz`. Cargo places release binaries in `target/release` by default.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
```

<a name="findwiz"></a>

## The Wiz family

SpaceWiz has siblings. Each one is a small native Rust tool with a desktop or terminal side, and every terminal command has a three-letter shortcut, so your muscle memory works across the whole set.

| Tool | What it does | Terminal commands |
| --- | --- | --- |
| **SpaceWiz** (you are here) | Shows what’s taking up space | `spacewiz-scan` · `swz` |
| [FindWiz](https://github.com/Linkek/FindWiz) | Finds files by name from an index you control | `findwiz-cli` · `fwz` |
| [CopyWiz](https://github.com/Linkek/CopyWiz) | Copies files fast *(coming soon)* | `copywiz` · `cwz` |

Found the giant folder with `swz`? Find its long-lost cousin with `fwz`, then move it somewhere roomier with `cwz`.

## License

The [SpaceWiz License 1.0](LICENSE) allows personal and business use, modification, and redistribution. Copies, forks, and repackaged downloads must be distributed free of charge with the original notices and the same terms. Independent, optional paid support is allowed. Third-party components retain their own licenses. Release archives include `LICENSE`, `THIRD-PARTY-NOTICES.txt`, and the Rust standard library's `COPYRIGHT-library.html`.
