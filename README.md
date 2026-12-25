<div align="center">

<img src="./web/public/icon.svg" alt="LockIn Logo" width="84" height="84" />

# LockIn

**Ultra-lightweight mobile companion (PWA for Android & iOS) + native Rust PC agent for League of Legends.**

Step away from your PC while in queue — accept Ready Check, ban, pick, swap Summoner Spells, import 1-tap meta runes, and equip skins directly from your phone.

[![Release](https://img.shields.io/github/v/release/xKrysti4n/LockIn?style=flat-square&color=c8aa6e&label=release)](https://github.com/xKrysti4n/LockIn/releases)
[![Windows Build](https://img.shields.io/github/actions/workflow/status/xKrysti4n/LockIn/release.yml?style=flat-square&label=windows%20release)](https://github.com/xKrysti4n/LockIn/actions/workflows/release.yml)
[![PWA Live](https://img.shields.io/badge/PWA-Live%20App-0ac8b9?style=flat-square)](https://xkrysti4n.github.io/LockIn/)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue?style=flat-square)](./LICENSE)

</div>

---

## Quick Install (Windows)

Run one command in **PowerShell** (no Administrator privileges required):

```powershell
irm https://raw.githubusercontent.com/xKrysti4n/LockIn/main/install.ps1 | iex
```

What the installer does:
- Downloads the latest SHA-256 verified `lockin-agent.exe` (~5 MB single native binary) to `%LOCALAPPDATA%\LockIn\`.
- Registers the `lockin` CLI command in your user `PATH` (`lockin`, `lockin --mock`, `lockin update`, `lockin uninstall`).
- Creates a **LockIn** Start Menu shortcut and a standard **Windows Installed Apps** entry for clean removal.
- Pre-configures the permanent HTTPS PWA ([xkrysti4n.github.io/LockIn](https://xkrysti4n.github.io/LockIn/)).

---

## Getting Started in 30 Seconds

1. **Start LockIn** from the Windows Start Menu or run `lockin` in PowerShell *(or `lockin --mock` to try the full draft simulator without opening League)*.
2. **Scan the QR code** shown in the terminal — or click the **LockIn** icon in the Windows System Tray.
3. **Install the PWA on your phone (one-time):**
   - **Android (Chrome / Edge):** tap **Install** on the in-app banner (or the **PWA** button in the top bar).
   - **iPhone (Safari):** tap **Share → Add to Home Screen**, then open **LockIn** from your Home Screen.

---

## Features

| Feature | Details |
| --- | --- |
| **Ready Check & Queue** | Live queue timer, Screen Wake Lock, synthesized Web Audio chimes + vibration, thumb-zone **Accept / Decline**. |
| **One-Handed Champ Select** | Phase countdown bar, expandable teams & bans drawer, pinned **Top Mastery** bar, instant search & class filters, **Hover / Ban / Lock-In**. |
| **Summoner Spells (`D`/`F`)** | Quick spell swapper that remembers whether you keep **Flash on `D` or `F`**. |
| **1-Tap Meta Runes** | Pulls patch-accurate *Most Popular*, *Highest Winrate*, and *Riot Recommended* builds (U.GG + Riot LCU) and imports `LockIn: <Champ>` in one tap. |
| **Skin Carousel** | Swipeable HD splash-art carousel of your owned skins during Champ Select & Finalization. |
| **Locked-Screen Push** | Pure-Rust RFC 8291/8292 Web Push (**VAPID**) alerts on Android & iOS when Ready Check pops or your Ban/Pick turn starts. |
| **Zero-Config HTTPS** | Built-in Cloudflare Quick Tunnel (`--tunnel`) — works over Wi-Fi and 5G/LTE with zero account, port-forwarding, or Firewall setup. |
| **Ultra-Lightweight** | Native Rust binary (~5 MB on disk, <15 MB RAM, ~0% CPU), Svelte 5 PWA (~52 KB gzipped), Windows System Tray + optional **Start with Windows**. |

---

## Architecture

```text
League Client (LCU 127.0.0.1)
        │  HTTPS + WAMP WebSocket (local only, Vanguard-safe)
        ▼
LockIn PC Agent (Rust · Axum · ~5 MB single .exe)
        │  Auto Cloudflare Quick Tunnel (HTTPS / WSS)  ─or─  Local LAN / Tailscale
        ▼
Mobile PWA (Svelte 5 + Tailwind v4 · GitHub Pages HTTPS)
        └─ Android & iOS Home Screen App + Locked-Screen Web Push (VAPID)
```

### Security & Anti-Cheat
- **Vanguard-Safe:** Communicates exclusively with Riot's official local LCU API — never injects into or reads game process memory.
- **Token-Authenticated:** Every WebSocket & API request requires a persistent 32-char hex session token (constant-time comparison). Rotate anytime with `lockin --new-token`.
- **Verified Binaries & Zero Telemetry:** Built transparently via GitHub Actions with SHA-256 verification in `install.ps1`.

---

## CLI Reference

```powershell
lockin                   # Start live LCU bridge + auto-HTTPS Quick Tunnel
lockin --mock            # Full simulated match flow (no League required)
lockin local             # Local LAN-only mode (no tunnel)
lockin update            # Update to the latest GitHub Release
lockin uninstall         # Remove LockIn cleanly
```

<details>
<summary>All <code>lockin-agent.exe</code> flags</summary>

| Flag | Description |
| --- | --- |
| `--tunnel` | Starts a free Cloudflare Quick Tunnel (auto-downloads official `cloudflared.exe` on first run). |
| `--pwa-url <URL>` | Permanent hosted PWA URL (persisted in `%APPDATA%\LockIn\config.json`). |
| `--mock` | Runs the interactive draft simulator (`Queue → Ready Check → Ban → Pick → Finalize`). |
| `--port <PORT>` | Local HTTP/WebSocket bind port (default: `8742`). |
| `--public-url <URL>` | Custom HTTPS endpoint (Tailscale Serve is also auto-detected when `tailscale serve --bg 8742` is active). |
| `--new-token` | Generates a new pairing token and invalidates old sessions. |
| `--no-tray` | Disables the Windows System Tray icon. |
| `--lockfile <PATH>` | Explicit path to League's `lockfile`. |
| `--web-dir <PATH>` | Serve PWA files from disk instead of the embedded binary bundle. |

</details>

---

## Uninstall

Run `lockin uninstall`, use **Windows Settings → Installed Apps → LockIn**, or run:

```powershell
irm https://raw.githubusercontent.com/xKrysti4n/LockIn/main/uninstall.ps1 | iex
```

---

## Build from Source

Requires **Rust** (Windows MSVC toolchain) and **Bun**.

```powershell
cd web && bun install && bun run build && cd ..
cargo build --release --manifest-path agent/Cargo.toml
```

Output: `agent\target\release\lockin-agent.exe` (includes the embedded PWA via `rust-embed`).

---

## License

[MIT](./LICENSE) © 2026 [xKrysti4n](https://github.com/xKrysti4n)
