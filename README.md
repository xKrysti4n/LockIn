<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./assets/hero-dark.png">
    <img src="./assets/hero-light.png" alt="LockIn — League of Legends lobby, in your pocket" width="100%">
  </picture>
</p>

<p align="center">
  A native Rust companion &amp; mobile PWA for <b>League of Legends</b>, on <b>Windows · Android · iOS</b> (<a href="#install">install</a> · <a href="#faq">FAQ</a>).
</p>

<p align="center">
  <a href="https://github.com/xKrysti4n/LockIn/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/xKrysti4n/LockIn?style=flat-square&color=2e2e2e&labelColor=161616"></a>
  <a href="https://github.com/xKrysti4n/LockIn/actions/workflows/release.yml"><img alt="Windows Build" src="https://img.shields.io/github/actions/workflow/status/xKrysti4n/LockIn/release.yml?style=flat-square&label=windows%20x64&color=239f50&labelColor=161616"></a>
  <a href="https://xkrysti4n.github.io/LockIn/"><img alt="Android & iOS PWA" src="https://img.shields.io/badge/Android%20%26%20iOS-PWA-2e2e2e?style=flat-square&labelColor=161616"></a>
  <a href="https://www.rust-lang.org"><img alt="Rust" src="https://img.shields.io/badge/Rust-~6%20MB%20exe-2e2e2e?style=flat-square&logo=rust&logoColor=white&labelColor=161616"></a>
  <a href="https://svelte.dev"><img alt="Svelte 5" src="https://img.shields.io/badge/Svelte%205-PWA-2e2e2e?style=flat-square&logo=svelte&logoColor=white&labelColor=161616"></a>
  <a href="./LICENSE"><img alt="MIT License" src="https://img.shields.io/github/license/xKrysti4n/LockIn?style=flat-square&color=2e2e2e&labelColor=161616"></a>
</p>

<p align="center">
  <a href="https://github.com/xKrysti4n/LockIn/releases/latest"><img alt="Download from GitHub Releases" src="https://img.shields.io/badge/GitHub%20Releases-Download-161616?style=for-the-badge&logo=github&logoColor=white&labelColor=2e2e2e"></a>&emsp;<a href="https://xkrysti4n.github.io/LockIn/"><img alt="Open Live PWA" src="https://img.shields.io/badge/Live%20PWA-xkrysti4n.github.io-161616?style=for-the-badge&labelColor=2e2e2e"></a>&emsp;<a href="https://github.com/xKrysti4n/LockIn/stargazers"><img alt="GitHub Stars" src="https://img.shields.io/github/stars/xKrysti4n/LockIn?style=for-the-badge&logo=github&label=Star&color=161616&labelColor=2e2e2e"></a>
</p>

<p align="center">
  <sub>~6 MB single Windows .exe · &lt;15 MB RAM · Zero Electron / Overwolf · 100% Vanguard-safe official LCU API · Dark &amp; Light Monochrome.</sub>
</p>

<br>

<h3 align="center">Remote Lobby, Invites &amp; Friend Chat</h3>

<p align="center">
  Create or switch lobbies (<b>Solo/Duo, Flex, Draft, Swiftplay, ARAM, Arena</b>), pick primary &amp; secondary lanes with one tap, invite online friends, accept incoming party invites, and message friends in 1:1 League chat — all before sitting down at your PC.
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./assets/f-lobby-dark.png">
    <img src="./assets/f-lobby-light.png" width="100%" alt="LockIn mobile screens: Dark Lobby with lane icons, 1:1 Friend Chat, and Light Monochrome theme">
  </picture>
</p>

<br>

<h3 align="center">Ready Check, ARAM Bench &amp; 1-Tap Meta Runes</h3>

<p align="center">
  Walk away while in queue — locked-screen <b>Web Push</b> wakes your phone the instant Ready Check pops.<br>
  Ban, hover, lock in, reroll or swap champions on the <b>ARAM Bench</b>, swap with teammates, import live <b>U.GG &amp; Riot LCU</b> meta runes in one tap, equip owned skins, and keep <b>Flash D / F</b> remembered.
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./assets/f-aram-dark.png">
    <img src="./assets/f-aram-light.png" width="100%" alt="LockIn Ready Check, ARAM Bench with Reroll and U.GG Meta Runes, and Ranked Draft">
  </picture>
</p>

<br>

<h3 align="center">Silent Windows System Tray &amp; 1-Click Self-Updates</h3>

<p align="center">
  No terminal window left open. LockIn runs quietly in the Windows System Tray with a native WebView2 flyout, live LCU &amp; tunnel telemetry, instant QR pairing, and a built-in <b>SHA-256 verified 1-click updater</b>.
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./assets/f-tray-dark.png">
    <img src="./assets/f-tray-light.png" width="100%" alt="LockIn Windows System Tray panel in Dark and Light monochrome">
  </picture>
</p>

<br>

---

<a id="install"></a>

## Install in 10 Seconds

**Windows (PowerShell — no Administrator required)**

```powershell
irm https://raw.githubusercontent.com/xKrysti4n/LockIn/main/install.ps1 | iex
```

Downloads the latest single-file binary from [GitHub Releases](https://github.com/xKrysti4n/LockIn/releases), verifies its **SHA-256** checksum, installs to `%LOCALAPPDATA%\LockIn`, registers the `lockin` CLI command, and adds Start Menu &amp; Windows Installed Apps entries.

### Pair Your Phone

1. Launch **LockIn** from the Start Menu *(or run `lockin` in PowerShell — try `lockin --mock` without opening League)*.
2. Left-click the **LockIn** icon in the Windows System Tray and scan the **QR code**.
3. **Install as a native app (one-time):**
   - **Android (Chrome / Edge):** tap **App** in the top bar (or the install card).
   - **iPhone (Safari):** tap **Share &rarr; Add to Home Screen**, then open **LockIn** from your Home Screen.
4. Enable **Locked-Screen Push** inside the app to get native Ready Check, Lobby Invite, and Chat alerts even when your phone is locked.

> [!TIP]
> **Zero Firewall or HTTPS setup:** `lockin` automatically starts a free, zero-account **Cloudflare Quick Tunnel** paired with the permanent HTTPS PWA at [xkrysti4n.github.io/LockIn](https://xkrysti4n.github.io/LockIn/) — works over Wi-Fi **and** 5G/LTE out of the box.

### Update &amp; Uninstall

Click **Update Now** inside the Windows System Tray panel (or **Sprawdź aktualizacje** in the right-click menu). You can also use PowerShell:

```powershell
lockin update       # Update to latest release (SHA-256 verified)
lockin uninstall    # Remove binary, shortcuts, autostart & config
```

---

<details>
<summary><b>How It Works &amp; Architecture</b></summary>
<br>

```text
League Client (LCU · 127.0.0.1)
        │  Local HTTPS + WAMP WebSocket (auto-detects lockfile & LeagueClientUx.exe)
        ▼
LockIn PC Agent (Rust · Axum · ~6 MB single .exe · WebView2 System Tray)
        │  Auto Cloudflare Quick Tunnel (HTTPS / WSS)  ─or─  Local LAN / Tailscale Serve
        ▼
Mobile PWA (Svelte 5 + Tailwind v4 · GitHub Pages HTTPS)
        └─ Android & iOS Home Screen App + Pure-Rust RFC 8291/8292 Web Push (VAPID)
```

</details>

<details>
<summary><b>CLI Reference &amp; Flags</b></summary>
<br>

| Command | Description |
| --- | --- |
| `lockin` | Start live LCU bridge + auto-HTTPS Quick Tunnel + Windows System Tray |
| `lockin --mock` | Full interactive simulator (`Lobby → Queue → Ready Check → Draft / ARAM → Chat`) |
| `lockin local` | Local LAN-only mode without tunnel |
| `lockin update` | Download and verify the latest release binary |
| `lockin uninstall` | Remove binary, Start Menu shortcut, autostart, PATH &amp; config |

| Flag | Description |
| --- | --- |
| `--tunnel` | Start a free Cloudflare Quick Tunnel (auto-downloads official `cloudflared.exe` on first run) |
| `--pwa-url <URL>` | Permanent hosted PWA URL (persisted in `%APPDATA%\LockIn\config.json`) |
| `--mock` | Run the simulated match flow without League of Legends open |
| `--port <PORT>` | HTTP/WebSocket bind port (default: `8742`) |
| `--public-url <URL>` | Custom HTTPS URL (Tailscale Serve is also auto-detected when active) |
| `--new-token` | Rotate the persisted 32-char pairing token (invalidates previously paired phones) |
| `--no-tray` | Disable the Windows System Tray icon |
| `--silent` | Start minimized in the tray without opening the flyout |

</details>

<details>
<summary><b>Build from Source</b></summary>
<br>

Requires **Rust** (Windows MSVC toolchain) and **Bun**.

```powershell
# 1. Build the Svelte 5 PWA
cd web && bun install && bun run build && cd ..

# 2. Build the single-file Rust binary (embeds web/dist via rust-embed)
cargo build --release --manifest-path agent/Cargo.toml
```

Output binary: `agent\target\release\lockin-agent.exe`

</details>

<a id="faq"></a>

<details>
<summary><b>FAQ &amp; Vanguard Safety</b></summary>
<br>

- **Is LockIn safe with Riot Vanguard?** Yes. LockIn communicates exclusively with Riot's official local League Client REST &amp; WAMP WebSocket API (**LCU** on `127.0.0.1`), the same local interface used by companion apps like Porofessor, Blitz, and U.GG. It never reads or touches game memory.
- **Does it work when I'm not on Wi-Fi?** Yes. By default `lockin` opens a zero-account Cloudflare Quick Tunnel over HTTPS/WSS, so your phone stays connected over 5G/LTE too.
- **Can I try it without opening League of Legends?** Yes — run `lockin --mock` to test Lobby, Friends, Chat, Queue, Ready Check, Ranked Draft, and ARAM Bench end-to-end.
- **How do updates work?** LockIn checks GitHub Releases in the background and shows a 1-click **Update Now** button inside the System Tray panel. Every download is SHA-256 verified before replacing the binary, and the mobile PWA auto-reloads when a new version is live.

</details>

---

<p align="center">
  <sub>LockIn is an unofficial open-source companion and is not endorsed by Riot Games. <a href="./LICENSE">MIT License</a> &copy; 2026 <a href="https://github.com/xKrysti4n">xKrysti4n</a>.</sub>
</p>
