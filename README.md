# Vane

**A minimal, portable, low-footprint browser for Arch Linux.**  
Built in Rust + GTK3/WebKitGTK — fast to launch, small on disk, no Electron, no bundled browser engine.

> Vane is a Linux-native reimagining inspired by [`kingslashrelo/Search_my_ver`](https://github.com/kingslashrelo/Search_my_ver) (macOS "Search" browser). Same philosophy: *the browser should get out of the way.*

---

## Why Vane

- **Tiny footprint** — release binary is ~476 KB (stripped, LTO, `opt-level=z`). It uses your system WebKitGTK engine instead of shipping another Chromium.
- **Minimal by default** — clean layout: tabs, address bar, page. No clutter.
- **Portable** — simple Rust/GTK codebase, easy to build, hack, and package.
- **Flexible foundation** — designed to grow into a "best-of browsers" feature set without losing speed or simplicity.
- **Arch-friendly** — native packaging path (`PKGBUILD`) and system dependencies.

## Features (MVP)

- **Tabbed browsing** with a compact left sidebar
- **Smart address bar** — enter a URL or search directly (DuckDuckGo)
- **Navigation controls** — back / forward / reload / home
- **Private tab** — ephemeral WebKit context (no persistent cookies/session data)
- **Session restore** — restores non-private tabs on next launch
- **Local history** — lightweight local history tracking
- **Quick bookmark** — one-click bookmark for the current page
- **Keyboard-first shortcuts**
  - `Ctrl+T` new tab
  - `Ctrl+W` close tab
  - `Ctrl+L` focus address bar
  - `Ctrl+R` reload
  - `Ctrl+K` focus address bar
  - `Ctrl+Shift+N` private tab
  - `Alt+Left` / `Alt+Right` back/forward
  - `Ctrl+Q` quit

## Roadmap (planned)

- [ ] Ad/tracker blocking (content filters)
- [ ] Per-site permissions / privacy controls
- [ ] Built-in reader mode
- [ ] Tab groups / spaces
- [ ] Download manager
- [ ] Bookmark manager & import/export
- [ ] Find-in-page
- [ ] Picture-in-picture / media controls
- [ ] Password/keyring integration (Secret Service)
- [ ] Extension-friendly architecture (where WebKitGTK allows)
- [ ] Configurable search engines & themes
- [ ] Sync/export profile (portable config)

## Build (Arch Linux)

### Dependencies
```bash
sudo pacman -S --needed webkit2gtk-4.1 gtk3 rust cargo
```

### Build & run
```bash
cargo build --release
./target/release/vane
```

## Install (local / AUR-style)
A starter `PKGBUILD` is included:
```bash
makepkg -si
```

## Project structure

```text
src/
  main.rs     # entry point
  app.rs      # GTK application bootstrap
  browser.rs  # window, tabs, navigation, session, shortcuts
  tab.rs      # WebKit view + URL/search normalization
  config.rs   # local config/history/bookmarks
```

## Philosophy

Vane aims to combine the **smallness of a native webview browser**, the **focus of minimalist browsers**, and the **practical features people actually use** from mainstream browsers — without turning into a heavyweight platform.

## Status

Early MVP / active prototype. Expect rough edges; contributions and ideas welcome.

## License

GPL-3.0-or-later (see `LICENSE` when added).
