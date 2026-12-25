<p align="center">
  <img src="./assets/hero.jpg" alt="LockIn — League of Legends Mobile Companion" width="100%" />
</p>

<p align="center">
  <strong>League of Legends lobby, in your pocket.</strong>
  &nbsp;&middot;&nbsp;
  <strong><a href="https://xkrysti4n.github.io/LockIn/">xkrysti4n.github.io/LockIn</a></strong>
</p>

<p align="center">
  <a href="https://github.com/xKrysti4n/LockIn/releases"><img src="https://img.shields.io/github/v/release/xKrysti4n/LockIn?style=flat&colorA=222222&colorB=c8aa6e&label=release" alt="Release" /></a>
  <a href="https://github.com/xKrysti4n/LockIn/actions/workflows/release.yml"><img src="https://img.shields.io/github/actions/workflow/status/xKrysti4n/LockIn/release.yml?style=flat&colorA=222222&colorB=3FB950&label=windows%20build" alt="Windows Build" /></a>
  <a href="https://xkrysti4n.github.io/LockIn/"><img src="https://img.shields.io/badge/PWA-live-0ac8b9?style=flat&colorA=222222" alt="Live PWA" /></a>
  <a href="./LICENSE"><img src="https://img.shields.io/github/license/xKrysti4n/LockIn?style=flat&colorA=222222&colorB=58A6FF" alt="License" /></a>
  <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/Rust-DEA584?style=flat&colorA=222222&logo=rust&logoColor=white" alt="Rust" /></a>
  <a href="https://svelte.dev"><img src="https://img.shields.io/badge/Svelte%205-FF3E00?style=flat&colorA=222222&logo=svelte&logoColor=white" alt="Svelte 5" /></a>
  <a href="https://tailwindcss.com"><img src="https://img.shields.io/badge/Tailwind%20v4-38BDF8?style=flat&colorA=222222&logo=tailwindcss&logoColor=white" alt="Tailwind CSS v4" /></a>
</p>

<br />

Create a lobby, pick your game mode &amp; roles, invite friends, accept incoming invites, chat with friends, and start queue right from your phone. Accept **Ready Check**, ban, hover, lock in, swap **Summoner Spells**, import **1-tap U.GG meta runes**, and equip your **skin** — all one-handed from a fast Android & iOS PWA.

**~5 MB** single `.exe` &middot; **&lt;15 MB** RAM &middot; **~52 KB** gzipped PWA &middot; **0** Electron / Overwolf &middot; **100%** Vanguard-safe LCU API.

> [!NOTE]
> **Vanguard-safe by design:** LockIn talks exclusively to Riot's official local League Client API (**LCU** on `127.0.0.1`). It never reads or touches game memory.

---

## Live Walkthrough

<table>
  <tr>
    <td width="340" align="center" valign="middle">
      <img src="./assets/demo.gif" alt="LockIn mobile walkthrough — Queue to Ready Check, Ban, Pick, 1-Tap Meta Runes & Skins" width="310" />
    </td>
    <td valign="top">
      <h3>The "Step Away From PC" Flow</h3>
      <ol>
        <li><strong>Remote Lobby, Friends &amp; Chat</strong> — Choose game mode (<em>Ranked Solo/Duo, Flex, Draft, Swiftplay, ARAM, Arena</em>), set roles, invite online friends, accept/decline incoming lobby invites, message friends in 1:1 League chat, and start or cancel queue from your phone.</li>
        <li><strong>Ready Check Alert</strong> — Synthesized chime, vibration, and locked-screen Web Push with giant thumb-zone <strong>Accept / Decline</strong>.</li>
        <li><strong>One-Handed Champ Select</strong> — Pinned <strong>Top Mastery</strong> quick-bar, instant search &amp; class filters, live ally/enemy draft drawer, hover, ban &amp; lock-in.</li>
        <li><strong>1-Tap Meta Runes</strong> — Live patch builds from <strong>U.GG</strong> &amp; <strong>Riot LCU</strong> (<em>Most Popular</em> / <em>Highest Winrate</em>) imported directly as <code>LockIn: &lt;Champ&gt;</code>.</li>
        <li><strong>Skins &amp; Flash D/F</strong> — Swipeable HD splash-art carousel of owned skins + Summoner Spells with remembered <strong>Flash <code>D</code> / <code>F</code></strong> key preference.</li>
      </ol>
      <br />
      <blockquote>
        Try the entire flow right now without opening League using <code>lockin --mock</code>.
      </blockquote>
    </td>
  </tr>
</table>

---

## Screenshots

<table>
  <tr>
    <td align="center" width="25%">
      <img src="./assets/screen-readycheck.png" alt="Ready Check screen" width="210" />
      <br /><sub><strong>Ready Check</strong><br />Countdown ring + thumb CTA</sub>
    </td>
    <td align="center" width="25%">
      <img src="./assets/screen-champselect.png" alt="Champ Select screen" width="210" />
      <br /><sub><strong>Champ Select</strong><br />Top Mastery + search + lock-in</sub>
    </td>
    <td align="center" width="25%">
      <img src="./assets/screen-finalization.png" alt="Meta Runes 1-tap import screen" width="210" />
      <br /><sub><strong>1-Tap Meta Runes</strong><br />Live U.GG + Riot builds</sub>
    </td>
    <td align="center" width="25%">
      <img src="./assets/screen-skins.png" alt="Skins carousel and Summoner Spells screen" width="210" />
      <br /><sub><strong>Skins &amp; Spells</strong><br />HD carousel + Flash D/F</sub>
    </td>
  </tr>
</table>

---

## Install

**Windows (PowerShell — Recommended)**

```powershell
irm https://raw.githubusercontent.com/xKrysti4n/LockIn/main/install.ps1 | iex
```

The installer downloads the prebuilt single-file binary from [GitHub Releases](https://github.com/xKrysti4n/LockIn/releases), verifies its **SHA-256** checksum, installs to `%LOCALAPPDATA%\LockIn` (no Administrator privileges required), registers the `lockin` CLI command, creates a **Start Menu** shortcut, and adds a clean **Windows Installed Apps** entry.

### Pair Your Phone (30 seconds)

1. Run `lockin` in PowerShell *(or launch **LockIn** from the Windows Start Menu)*.
2. Scan the **QR code** printed in the terminal — or left-click the **LockIn** icon in the Windows System Tray.
3. **Install as a real app (one-time):**
   - **Android (Chrome / Edge):** tap **Install** on the in-app banner (or the **PWA** button in the top bar).
   - **iPhone (Safari):** tap **Share &rarr; Add to Home Screen**, then open **LockIn** from your Home Screen.
4. Enable **Locked-Screen Push** inside the app to get native notifications even when your phone is locked.

> [!TIP]
> **Zero HTTPS or Firewall setup:** `lockin` automatically starts a free, zero-account **Cloudflare Quick Tunnel** (`--tunnel`) paired with the permanent HTTPS PWA at [xkrysti4n.github.io/LockIn](https://xkrysti4n.github.io/LockIn/) — so it works over Wi-Fi **and** 5G/LTE out of the box.

### Update &amp; Uninstall

```powershell
# Update to latest GitHub Release
lockin update

# Uninstall cleanly (or use Windows Settings -> Installed Apps -> LockIn)
lockin uninstall
```

Or uninstall remotely in one line:

```powershell
irm https://raw.githubusercontent.com/xKrysti4n/LockIn/main/uninstall.ps1 | iex
```

---

## How It Works

```text
League Client (LCU · 127.0.0.1)
        │  Local HTTPS + WAMP WebSocket (auto-detects lockfile & LeagueClientUx.exe)
        ▼
LockIn PC Agent (Rust · Axum · ~5 MB single binary · System Tray)
        │  Auto Cloudflare Quick Tunnel (HTTPS / WSS)  ─or─  Local LAN / Tailscale Serve
        ▼
Mobile PWA (Svelte 5 + Tailwind v4 · GitHub Pages HTTPS)
        └─ Android & iOS Home Screen App + Pure-Rust RFC 8291/8292 Web Push (VAPID)
```

---

## CLI Reference

| Command | Description |
| --- | --- |
| `lockin` | Start live LCU bridge + auto-HTTPS Quick Tunnel + Windows System Tray |
| `lockin --mock` | Full interactive draft simulator (`Queue → Ready Check → Ban → Pick → Finalize`) |
| `lockin local` | Local LAN-only mode without tunnel |
| `lockin update` | Download and verify the latest release binary |
| `lockin uninstall` | Remove binary, Start Menu shortcut, autostart, PATH & config |

<details>
<summary>All <code>lockin-agent.exe</code> flags</summary>

| Flag | Description |
| --- | --- |
| `--tunnel` | Start a free Cloudflare Quick Tunnel (auto-downloads official `cloudflared.exe` on first run). |
| `--pwa-url <URL>` | Permanent hosted PWA URL (persisted in `%APPDATA%\LockIn\config.json`). |
| `--mock` | Run the simulated match flow without League of Legends open. |
| `--port <PORT>` | HTTP/WebSocket bind port (default: `8742`). |
| `--public-url <URL>` | Custom HTTPS URL (Tailscale Serve is also auto-detected when `tailscale serve --bg 8742` is active). |
| `--new-token` | Rotate the persisted 32-char pairing token (invalidates previously paired phones). |
| `--no-tray` | Disable the Windows System Tray icon. |
| `--lockfile <PATH>` | Explicit path to League's `lockfile`. |
| `--web-dir <PATH>` | Serve PWA files from disk instead of the embedded binary bundle. |

</details>

---

## Build from Source

Requires **Rust** (Windows MSVC toolchain) and **Bun**.

```powershell
# 1. Build the Svelte 5 PWA
cd web && bun install && bun run build && cd ..

# 2. Build the single-file Rust binary (embeds web/dist via rust-embed)
cargo build --release --manifest-path agent/Cargo.toml
```

Output binary: `agent\target\release\lockin-agent.exe`

<details>
<summary>Repository layout</summary>

```text
LockIn/
├── agent/                  # Native Rust PC companion (~5 MB exe, <15 MB RAM)
│   └── src/
│       ├── lcu/            # Auto-discovery (lockfile + process), REST & WAMP WS
│       ├── runes/          # Meta-runes engine (U.GG + Riot LCU + fallback cache)
│       ├── push/           # Pure-Rust RFC 8291 (aes128gcm) + RFC 8292 (VAPID ES256)
│       ├── server/         # Axum HTTP/WS bridge + rust-embed PWA + localhost /pair QR
│       ├── tunnel.rs       # Built-in Cloudflare Quick Tunnel manager
│       ├── tray.rs         # Windows System Tray + HKCU autostart
│       └── mock/           # Full match flow simulator (--mock)
├── web/                    # Svelte 5 + Tailwind CSS v4 + TypeScript + custom Push SW
├── assets/                 # Hero banner, animated demo.gif & live mobile screenshots
├── install.ps1             # One-line Windows PowerShell installer (SHA-256 verified)
└── uninstall.ps1           # One-line Windows PowerShell uninstaller
```

</details>

---

<p align="center">
  <a href="./LICENSE">MIT License</a> &copy; 2026 <a href="https://github.com/xKrysti4n">xKrysti4n</a>
</p>
