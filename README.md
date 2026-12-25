<div align="center">

# LockIn

**Ultra-lightweight mobile companion (PWA for Android & iOS) + native Rust PC agent for League of Legends.**

Accept Ready Check, ban, pick, swap Summoner Spells, import 1-tap meta runes, and equip skins straight from your phone while away from your PC.

[![Release](https://img.shields.io/github/v/release/xKrysti4n/LockIn?style=flat-square&color=c8aa6e)](https://github.com/xKrysti4n/LockIn/releases)
[![PWA Live](https://img.shields.io/badge/PWA-GitHub%20Pages-0ac8b9?style=flat-square)](https://xkrysti4n.github.io/LockIn/)
[![Rust](https://img.shields.io/badge/Agent-Rust-dea584?style=flat-square)](./agent)
[![Svelte 5](https://img.shields.io/badge/Frontend-Svelte%205%20%2B%20Tailwind%20v4-ff3e00?style=flat-square)](./web)

</div>

---

## Quick Install (Windows)

Open **PowerShell** and run:

```powershell
irm https://raw.githubusercontent.com/xKrysti4n/LockIn/main/install.ps1 | iex
```

No admin rights, no Electron, no Overwolf, no manual HTTPS or Firewall setup required.

### How to use

1. Start LockIn from the **Windows Start Menu** or run `lockin` in PowerShell (or `lockin --mock` to test without opening LoL).
2. Scan the **QR code** shown in the terminal (or click the **LockIn** icon in the Windows System Tray).
3. Install the app on your phone **once**:
   - **Android (Chrome / Edge):** tap the **Install / PWA** button right inside the app.
   - **iPhone (Safari):** tap **Share → Add to Home Screen**, then open **LockIn** from your Home Screen.

> LockIn uses only the official local League Client API (**LCU**). It never touches game memory and is safe with Riot Vanguard.

---

## Features

- **Ready Check & Queue Monitor** — live elapsed queue timer, Screen Wake Lock, Web Audio chimes + vibration, and thumb-friendly **Accept / Decline** controls.
- **One-Handed Champ Select** — phase countdown bar, expandable teams & bans overview, pinned **Top Mastery** bar, instant champion search & class filters, **Hover / Ban / Lock-In**.
- **Summoner Spells with Flash `D` / `F` Memory** — swap spells in 1 tap while keeping Flash on your preferred key.
- **1-Tap Meta Runes** — fetches patch-accurate builds (*Most Popular*, *Highest Winrate*, *Riot Recommended*) from U.GG + Riot LCU and imports `LockIn: <Champion>` directly into the League client.
- **Skin Carousel** — swipeable HD splash-art carousel of your owned skins in Champ Select.
- **Locked-Screen Push Notifications (VAPID)** — get notified on Android & iOS when Ready Check pops or it's your turn to Ban/Pick, even with your screen locked.
- **Zero-Config HTTPS (`--tunnel`)** — built-in Cloudflare Quick Tunnel + permanent GitHub Pages PWA ([xkrysti4n.github.io/LockIn](https://xkrysti4n.github.io/LockIn/)), so it works over Wi-Fi **and** 5G/LTE without touching Windows Firewall.
- **Native Desktop Polish** — single ~5 MB Rust binary (`rust-embed`), Windows System Tray icon with QR page, and optional **Start with Windows**.

---

## CLI Usage

```powershell
lockin                        # Live LoL + auto-HTTPS Quick Tunnel (default)
lockin --mock                 # Full simulated draft (Queue -> Ready Check -> Ban -> Pick -> Finalize)
lockin-agent --port 8742      # Local LAN-only mode (no tunnel)
lockin --new-token            # Rotate saved pairing token
lockin --no-tray              # Run headless without System Tray icon
```

| Flag | Description |
| --- | --- |
| `--tunnel` | Starts a free, zero-account Cloudflare Quick Tunnel (auto-downloads `cloudflared.exe` on first run). |
| `--pwa-url <URL>` | Permanent hosted PWA URL (defaults to `https://xkrysti4n.github.io/LockIn` via installer, persisted in `%APPDATA%\LockIn\config.json`). |
| `--mock` | Simulates a complete match flow so you can test the mobile UI without League running. |
| `--port <PORT>` | HTTP/WebSocket port (default: `8742`). |
| `--public-url <URL>` | Use your own HTTPS endpoint (e.g. Tailscale Serve — also auto-detected when `tailscale serve --bg 8742` is active). |
| `--lockfile <PATH>` | Explicit path to League's `lockfile` if auto-detection doesn't find your install. |

---

## Uninstall

```powershell
irm https://raw.githubusercontent.com/xKrysti4n/LockIn/main/uninstall.ps1 | iex
```

---

## Build from Source

Requirements: **Rust** (MSVC toolchain on Windows) and **Bun**.

```powershell
# 1. Build the Svelte 5 PWA
cd web
bun install
bun run build
cd ..

# 2. Build the single-file Rust binary (embeds web/dist automatically)
cargo build --release --manifest-path agent/Cargo.toml
```

Output binary: `agent\target\release\lockin-agent.exe`

### Architecture

```text
LockIn/
├── agent/              # Native Rust PC companion (~5 MB single exe, <15 MB RAM)
│   └── src/
│       ├── lcu/        # Auto-discovery (lockfile + LeagueClientUx.exe), REST & WAMP WS
│       ├── runes/      # Meta-runes engine (U.GG + Riot LCU recommended + fallback cache)
│       ├── push/       # Pure-Rust RFC 8291 (aes128gcm) + RFC 8292 (VAPID ES256) Web Push
│       ├── server/     # Axum HTTP/WS bridge + rust-embed PWA + localhost /pair QR page
│       ├── tunnel.rs   # Built-in Cloudflare Quick Tunnel manager
│       ├── tray.rs     # Windows System Tray + HKCU autostart
│       └── mock/       # Full match flow simulator (--mock)
├── web/                # Svelte 5 + Tailwind CSS v4 + TypeScript + custom Push SW
├── install.ps1         # 1-line Windows PowerShell installer
└── uninstall.ps1       # 1-line Windows PowerShell uninstaller
```
