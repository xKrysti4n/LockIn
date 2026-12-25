# LockIn

Ultralekka aplikacja mobilna (**PWA na Android i iOS**) + pojedyncza natywna binarka PC w **Ruście** (z wbudowanym PWA, auto-tunelem HTTPS, ikoną w Windows System Tray i Web Push VAPID) do zdalnej obsługi lobby League of Legends.

Zobacz [HANDOFF.md](./HANDOFF.md) po pełną specyfikację techniczną i roadmapę.

---

## Funkcje

- **Ready Check & Kolejka** — pulsujący licznik kolejki, Wake Lock, dźwięk + wibracja, duże przyciski **ACCEPT / DECLINE** pod obsługę jedną ręką.
- **Champ Select** — fazy, timer, rozwijany podgląd drużyn i banów, przypięte **Top Mastery**, wyszukiwarka + filtry klas, **Hover / Ban / Lock-In**, szybkie **Summoner Spells** z preferencją **Flash `D` / `F`**.
- **Auto-Runy 1-Tap** — pobieranie meta-run pod aktualny patch, bohatera i rolę (**U.GG** + rekomendacje **Riot LCU** + fallback), 1-tap import jako `LockIn: <Bohater>` w kliencie LoL-a.
- **Karuzela Skinów** — podgląd posiadanych skinów z LCU z HD splash artami Data Dragon i wyborem jednym kliknięciem.
- **Zero-config HTTPS & Instalacja PWA (Android / iOS)** — wbudowany **Cloudflare Quick Tunnel (`--tunnel`)** bez konta i bez grzebania w Zaporze Windowsa + obsługa stałego hostingu na **GitHub Pages** (`--pwa-url`).
- **Powiadomienia Push (VAPID)** — działają na **zablokowanym ekranie** Androida i iOS.
- **Windows System Tray & Autostart** — ikona w zasobniku systemowym z podglądem kodu QR (`/pair`), przełącznikiem **Start with Windows** i czystym zamykaniem.

---

## Publikacja na GitHubie (Stałe PWA na GitHub Pages + Zero-Config `--tunnel`)

Repozytorium zawiera gotowe workflow w `.github/workflows/`:
1. **GitHub Pages** (`.github/workflows/deploy-pages.yml`):
   - W ustawieniach repozytorium GitHub przejdź do **Settings → Pages → Source: GitHub Actions**.
   - Po wypchnięciu na `main` aplikacja PWA automatycznie zbuduje się pod stałym HTTPS: `https://<TWOJ_NICK>.github.io/<NAZWA_REPO>/`.
2. **Windows Release** (`.github/workflows/release.yml`):
   - Wypchnij tag (np. `git tag v0.3.0 && git push --tags`), a GitHub Actions automatycznie zbuduje i opublikuje pojedynczy plik `lockin-agent.exe` w **GitHub Releases**.
3. **Jak uruchamia to użytkownik (zero konfiguracji HTTPS / Firewalla):**
   ```powershell
   .\lockin-agent.exe --tunnel --pwa-url https://<TWOJ_NICK>.github.io/<NAZWA_REPO>
   ```
   *(Flaga `--pwa-url` zapisuje się w `%APPDATA%\LockIn\config.json`, więc przy kolejnych uruchomieniach wystarczy samo `.\lockin-agent.exe --tunnel`!)*
   - Agent przy pierwszym uruchomieniu sam pobiera oficjalny `cloudflared.exe` (bez żadnego konta), otwiera bezpieczny tunel HTTPS i wyświetla kod QR otwierający stałe PWA z GitHub Pages.
   - Gracz instaluje PWA **raz na zawsze** (Android: przycisk **Zainstaluj**, iOS: *Udostępnij → Dodaj do ekranu początkowego*).

---

## Budowanie lokalne

### 1. Zbuduj frontend PWA (`web/`)
```powershell
cd web
bun install
bun run build
cd ..
```

### 2. Zbuduj pojedynczą binarkę produkcyjną (`agent/`)
```powershell
cargo build --release --manifest-path agent/Cargo.toml
```
Gotowa binarka: `agent\target\release\lockin-agent.exe` (zawiera wbudowane PWA przez `rust-embed`).

---

## Flagi CLI agenta

- `--tunnel` — automatyczny, darmowy Cloudflare Quick Tunnel HTTPS (zero konta, zero konfiguracji Firewalla)
- `--pwa-url <HTTPS_URL>` — stały adres PWA na GitHub Pages (zapamiętywany po pierwszym podaniu)
- `--mock` — symulator pełnego cyklu (Lobby → Queue → Ready Check → Ban → Pick → Finalize)
- `--port 8742` — port serwera HTTP/WS (domyślnie `8742`)
- `--public-url <HTTPS_URL>` — własny adres HTTPS (np. Tailscale Serve; Tailscale wykrywa się też automatycznie po `tailscale serve --bg 8742`)
- `--new-token` — wygeneruj nowy zapisany token parowania
- `--no-tray` — uruchom bez ikony w Windows System Tray
- `--lockfile <PATH>` — ręczna ścieżka do `lockfile` LoL-a
- `--web-dir <PATH>` — nadpisz wbudowane PWA katalogiem z dysku (dev)
