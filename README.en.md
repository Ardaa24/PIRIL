# Pırıl

[![CI](https://github.com/Ardaa24/PIRIL/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Ardaa24/PIRIL/actions/workflows/ci.yml)

[Türkçe](README.md) · **English**

Pırıl is an open source, lightweight and transparent performance tool for Windows 10/11. It shows what is using your computer's resources and helps you tidy up startup apps, temporary files, preinstalled apps and services, **always showing what it will do first** and **keeping every change reversible**.

> **Status:** Early development. The first release (v0.1.0) is being prepared.

![Overview screen: CPU, memory and disk usage](docs/images/genel-bakis.png)

![Services screen, dark theme: suggested services and what would change](docs/images/servisler.png)

The interface is currently in Turkish only.

## Download and install

1. Download the latest `Piril_…_x64-setup.exe` from the [Releases](https://github.com/Ardaa24/PIRIL/releases) page.
2. Run it. It does not ask for administrator rights and installs for your user only.

To uninstall: Settings > Apps > Installed apps > Piril. If you tick "Delete the application data", the change log and Undo information are deleted too.

**"Windows protected your PC" warning:** The installer is not code signed, because signing certificates cost money, so Windows SmartScreen may show a warning. Download the file only from the page above, check its hash first if you like, then continue with **More info > Run anyway**.

**Checking the file:** Run this in PowerShell, in the folder you downloaded to. The value must match the one in `SHA256SUMS.txt` on the same page (upper or lower case does not matter).

```powershell
Get-FileHash .\Piril_*_x64-setup.exe -Algorithm SHA256
```

**Windows 10:** Pırıl's interface is drawn with Microsoft WebView2. It is preinstalled on Windows 11; if your computer does not have it, the installer downloads it from Microsoft, which needs an internet connection at that moment.

There are no automatic updates; download new versions from the Releases page and install over the old one. Changes are listed in [CHANGELOG.md](CHANGELOG.md).

## Privacy

Pırıl **never sends any data off your computer.**

- No telemetry.
- No analytics or usage statistics.
- No network requests: no update checks, no ads, no remote configuration. (The one exception is the installer, not the app: it downloads WebView2 from Microsoft if it is missing.)

This is enforced in code, not just promised: the UI's Content Security Policy (CSP) blocks connections to external hosts, and the app's permissions (Tauri capabilities) are kept as narrow as possible. The code is open, so anyone can verify this.

## Safety principles

Every operation that changes your system (disabling a startup item, uninstalling an app, changing how a service starts, turning off a Windows feature) follows these rules:

1. **Dry run first:** Pırıl first shows what would happen, without changing anything.
2. **Confirmation screen:** Nothing happens until you have seen exactly what will change and approved it.
3. **Restore point:** When possible, a Windows System Restore point is created before the operation.
4. **Undo:** Every change is written to a local log (JSON) and can be undone.
5. **Protected list:** Critical Windows services and system apps are protected; Pırıl never touches them.

## Performance goals

| Metric | Goal | Measured (v0.1.0) |
|---|---|---|
| Startup (until the window is visible) | < 1 s | first cold start ~0.75 s, later starts ~0.37 s |
| Idle CPU (window minimized) | ~0% | Pırıl process 0%; ~0.1% in total including WebView2 |
| CPU with the monitor screen open | low | ~0.6% in total (Pırıl process 0.07%) |
| RAM | as low as possible | Pırıl process ~12 MB; ~190 MB private memory including WebView2 |
| App binary | small | ~3.7 MB (installer ~3.3 MB) |

Measured on Windows 11, a 12-core laptop, release build; startup is the median of 10 launches, CPU is a 10-second sample. The cold start was measured in step 3. Most of the RAM belongs to Windows' shared WebView2 component (mainly its GPU process).

Release builds use `opt-level = "s"`. Compared with `3`, the binary is about 27% smaller (5.1 → 3.8 MB); startup time over 12 launches each was the same (median 353 and 352 ms), and the Pırıl process showed no difference in CPU or memory use.

System data is collected every 2 seconds, only while the relevant screen is open. When the window is minimized, WebView2 is told it is not visible; monitoring and rendering stop.

## Roadmap

- [x] Project skeleton (Tauri 2 + Rust + Vue 3)
- [x] Repository setup and documentation
- [x] Design system and splash screen
- [x] System monitor (CPU, RAM, disk, processes)
- [x] Startup apps manager
- [x] Temporary file cleanup
- [x] Change log, Undo and restore point infrastructure
- [x] Removing preinstalled apps (with a protected list)
- [x] Service manager
- [x] Release builds and automated publishing
- [x] Before/after performance measurement ([#28](https://github.com/Ardaa24/PIRIL/issues/28))
- [x] Debloating Windows ([#29](https://github.com/Ardaa24/PIRIL/issues/29))
- [ ] Background activity and RAM ([#30](https://github.com/Ardaa24/PIRIL/issues/30))
- [ ] Performance and gaming settings ([#31](https://github.com/Ardaa24/PIRIL/issues/31))
- [ ] Deep disk cleanup ([#32](https://github.com/Ardaa24/PIRIL/issues/32))

## Development

**Requirements**

- [Rust](https://www.rust-lang.org/tools/install) (stable, `x86_64-pc-windows-msvc`)
- [Node.js](https://nodejs.org/) 20 or newer
- Visual Studio Build Tools with the "Desktop development with C++" workload
- WebView2 (preinstalled on Windows 11)

**Run**

```bash
npm install
npm run tauri dev
```

**Release build**

```bash
npm run tauri build
```

The installer is written to `src-tauri/target/release/bundle/nsis/`. The version number lives only in `src-tauri/Cargo.toml`.

See [CONTRIBUTING.md](CONTRIBUTING.md) to contribute and [SECURITY.md](SECURITY.md) to report a vulnerability.

## Built with

[Tauri 2](https://tauri.app/) · [Rust](https://www.rust-lang.org/) · [Vue 3](https://vuejs.org/) · [Vite](https://vite.dev/) · TypeScript

## License

[MIT](LICENSE)
