# Search (Arch / Linux port)

Minimal Rust + GTK3/WebKit2GTK port of [`kingslashrelo/Search_my_ver`](https://github.com/kingslashrelo/Search_my_ver) (macOS WebKit browser).

## Why this fits the "under 10 MB" goal
- Release binary: ~0.5 MB (stripped, LTO).
- Uses system WebKitGTK (same model as the macOS app using system WebKit).

## Features (MVP)
- Tabs (left sidebar), new/close tab
- Address bar: URL or search (DuckDuckGo)
- Back/forward/reload/home
- Private tab (ephemeral WebContext)
- Session restore (non-private tabs)
- Local history + bookmark (basic)
- Keyboard shortcuts: Ctrl+T/W/L/R/K/Q, Ctrl+Shift+N, Alt+Left/Right

## Build (Arch)
```bash
sudo pacman -S --needed webkit2gtk-4.1 gtk3
cargo build --release
./target/release/search-browser
```

## Notes
This is a Linux port scaffold, not a 1:1 port of the macOS Swift app (161k LOC, AppKit/SwiftUI/iCloud/Keychain/Handoff/etc.). It keeps the core "small browser, system WebKit" idea.
