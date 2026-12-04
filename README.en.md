# Pırıl

[Türkçe](README.md) · **English**

Pırıl is an open source, lightweight and transparent performance tool for Windows 10/11. It shows what is using your computer's resources and helps you tidy up startup apps, temporary files, preinstalled apps and services, **always showing what it will do first** and **keeping every change reversible**.

> **Status:** Early development. There is no release ready for use yet.

## Privacy

Pırıl **never sends any data off your computer.**

- No telemetry.
- No analytics or usage statistics.
- No network requests: no update checks, no ads, no remote configuration.

This is enforced in code, not just promised: the UI's Content Security Policy (CSP) blocks connections to external hosts, and the app's permissions (Tauri capabilities) are kept as narrow as possible. The code is open, so anyone can verify this.

## Safety principles

Every operation that changes your system (disabling a startup item, uninstalling an app, stopping a service) follows these rules:

1. **Dry run first:** Pırıl first shows what would happen, without changing anything.
2. **Confirmation screen:** Nothing happens until you have seen exactly what will change and approved it.
3. **Restore point:** When possible, a Windows System Restore point is created before the operation.
4. **Undo:** Every change is written to a local log (JSON) and can be undone.
5. **Protected list:** Critical Windows services and system apps are protected; Pırıl never touches them.

## Performance goals

| Metric | Goal | Measured |
|---|---|---|
| Cold start | < 1 s | not measured yet |
| Idle RAM | as low as possible | not measured yet |
| Idle CPU | ~0% | not measured yet |

System data is collected only while the relevant screen is open; monitoring stops while the window is hidden.

## Roadmap

- [x] Project skeleton (Tauri 2 + Rust + Vue 3)
- [ ] Repository setup and documentation
- [ ] Design system and splash screen
- [ ] System monitor (CPU, RAM, disk, processes)
- [ ] Startup apps manager
- [ ] Temporary file cleanup
- [ ] Change log, Undo and restore point infrastructure
- [ ] Removing preinstalled apps (with a protected list)
- [ ] Service manager
- [ ] Release builds and automated publishing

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

See [CONTRIBUTING.md](CONTRIBUTING.md) to contribute and [SECURITY.md](SECURITY.md) to report a vulnerability.

## Built with

[Tauri 2](https://tauri.app/) · [Rust](https://www.rust-lang.org/) · [Vue 3](https://vuejs.org/) · [Vite](https://vite.dev/) · TypeScript

## License

[MIT](LICENSE)
