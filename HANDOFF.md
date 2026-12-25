# LockIn — Project Handoff & Engineering Spec

> **Cel dokumentu:** Kompletny kontekst projektowy do natychmiastowego przejęcia prac przez nowego agenta w workspace `lockin`.

## 1. Wizja projektu

**LockIn** to ultralekka, nowoczesna aplikacja towarzysząca do **League of Legends** działająca na **Androidzie i iPhonie jako PWA**, spięta z minimalistycznym agentem w **Ruście** na Windowsie.

**Główny przypadek użycia („idę do łazienki w trakcie kolejki/lobby”):**
Gracz włącza kolejkę na PC, odchodzi od komputera z telefonem i z poziomu telefonu może:
1. Dostać wyraźny sygnał o znalezieniu meczu i zatwierdzić (**Accept / Decline**) Ready Check.
2. Przejść przez **Champ Select** obsługując telefon jedną ręką (Ban, Hover, Lock-In, podgląd picków obu drużyn i timera, szybki dostęp do najczęściej granych postaci z Masterii).
3. Ustawić **Summoner Spells** (z zapamiętaną preferencją Flash na `D` lub `F`).
4. Jednym kliknięciem zaimportować **najlepsze meta-runy** dla wybranej postaci i przypisanej roli (pobrane z zewnętrznego źródła statystyk), a na koniec wybrać skina.

**Kluczowe wymagania użytkownika:**
- **Działa na Androidzie i iOS** → **PWA** (bez App Store / Google Play).
- **Ultra-lightweight** → brak Electrona i Overwolfa; agent PC jako pojedyncza natywna binarka w Ruście (<15 MB RAM, ~0% CPU), lekki frontend PWA.
- **Cutting-edge stack** → nowoczesny Rust + Svelte 5 + Tailwind CSS v4 + WebSockets + QR pairing.

---

## 2. Zweryfikowane środowisko lokalne (Windows)

Sprawdzone narzędzia dostępne w systemie użytkownika:
- **OS:** Windows
- **Rust:** `rustc 1.98.0` / `cargo 1.98.0`
- **Node / npm:** `node v24.20.0` / `npm 12.0.2`
- **Bun:** `bun 1.4.2` (preferowany do szybkiego zarządzania pakietami i budowania `web/`)
- **Git:** `2.55.0`

---

## 3. Architektura i struktura monorepo

```text
lockin/
├── agent/              # Rust PC companion daemon (LCU bridge + serwer PWA + QR)
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs     # CLI args (--mock, --port), startup, QR code, graceful shutdown
│       ├── lcu/        # Wykrywanie lockfile / procesu LoL, klient HTTPS + WebSocket (WAMP)
│       ├── mock/       # Symulator LCU (--mock) do testowania całego flow bez odpalonego LoL-a
│       ├── state.rs    # Ujednolicony, lekki stan wysyłany do PWA
│       ├── server/     # Axum HTTP + WS bridge, autoryzacja tokenem, serwowanie statycznego PWA
│       └── runes/      # (Etap 2) Pobieranie meta-run (U.GG / Lolalytics) + cache DDragon
├── web/                # Mobilne PWA (Svelte 5 + Vite + Tailwind CSS v4 + TypeScript)
│   ├── package.json
│   └── src/
├── HANDOFF.md          # Ten dokument
└── README.md
```

### Zalecany stack technologiczny
- **PC Agent (`agent/`):**
  - `tokio` (async runtime), `axum` (HTTP + WebSocket server), `tokio-tungstenite` (LCU WS client z `rustls` / TLS bez weryfikacji self-signed certu wyłącznie dla `127.0.0.1`), `reqwest` (LCU REST + DDragon + meta-runy), `serde` / `serde_json`, `qrcode` (wyświetlanie kodu QR w terminalu / UI), `local-ip-address`, `rand` (token sesyjny), opcjonalnie `rust-embed` (wbudowanie builda `web/dist` w pojedynczą binarkę w trybie release) oraz `tray-icon` (Etap 3).
- **Mobile PWA (`web/`):**
  - **Svelte 5** (runes API `$state`, `$derived`, `$effect`), **Vite**, **Tailwind CSS v4**, **TypeScript**, `vite-plugin-pwa`.
  - Mobile-first UI pod jedną rękę: ciemny, minimalistyczny styl, duże strefy dotyku, Screen Wake Lock API (żeby ekran nie gasł w kolejce), Web Audio / Vibration API (z bezpiecznym fallbackiem dla iOS Safari).

---

## 4. Integracja z League of Legends (LCU API)

Klient LoL-a wystawia lokalne API HTTPS + WebSocket (samopodpisany certyfikat na `127.0.0.1`). **Nie ingeruje w pamięć samej gry (bezpieczne względem Vanguarda).**

### Wykrywanie klienta (Windows)
1. Odczyt pliku `lockfile` (format: `LeagueClient:PID:PORT:PASSWORD:PROTOCOL`) ze standardowych ścieżek instalacji LoL-a lub wykrycie uruchomionego procesu `LeagueClientUx.exe` i wyciągnięcie flag `--app-port=` oraz `--remoting-auth-token=` (fallback + możliwość podania ścieżki w konfiguracji).
2. Autoryzacja: `Basic base64("riot:<password>")`.
3. Automatyczny reconnect loop (agent może być włączony zanim gracz uruchomi klienta LoL-a).

### Kluczowe eventy WebSocket (protokół WAMP)
Po połączeniu z `wss://127.0.0.1:<port>/` wyślij `[5, "OnJsonApiEvent"]` (lub węższe subskrypcje na konkretne endpointy) i przetwarzaj:
- `/lol-gameflow/v1/gameflow-phase` — aktualny stan (`None`, `Lobby`, `Matchmaking`, `ReadyCheck`, `ChampSelect`, `InProgress`, itd.).
- `/lol-matchmaking/v1/search` — czas w kolejce (`timeInQueue`, `estimatedQueueTime`).
- `/lol-matchmaking/v1/ready-check` — stan Ready Check (`state`, `playerResponse`, `timer`).
- `/lol-champ-select/v1/session` — pełny stan Champ Select (fazy, timer, `actions`, `myTeam`, `theirTeam`, `localPlayerCellId`, `assignedPosition`, aktywne bany/picki).

### Kluczowe akcje REST (LCU)
- **Accept / Decline:**
  - `POST /lol-matchmaking/v1/ready-check/accept`
  - `POST /lol-matchmaking/v1/ready-check/decline`
- **Champ Select (Hover / Ban / Pick / Lock-In):**
  - `PATCH /lol-champ-select/v1/session/actions/{actionId}` z body `{ "championId": <id>, "completed": <bool> }`
- **Summoner Spells & Skin:**
  - `PATCH /lol-champ-select/v1/session/my-selection` z `{ "spell1Id": <id>, "spell2Id": <id> }` lub `{ "selectedSkinId": <id> }`
- **Ulubione postacie (Mastery):**
  - `GET /lol-champion-mastery/v1/local-player/champion-mastery` — do przypięcia Top postaci na górze ekranu wyboru.
- **Runy (Etap 2):**
  - `GET /lol-perks/v1/pages`, `DELETE /lol-perks/v1/pages/{id}`, `POST /lol-perks/v1/pages` — nadpisanie/utworzenie edytowalnej strony run (`LockIn: <Champ>`).

### Dane statyczne (Ikony & nazwy)
- Pobierane z **Data Dragon** (`https://ddragon.leagueoflegends.com/api/versions.json` → championy, summoner spelle, drzewka run) lub **CommunityDragon**, z lekkim lokalnym cache'em.

---

## 5. Sieć, bezpieczeństwo i niuans iOS PWA

1. **Parowanie LAN (Etap 1 — zero konfiguracji):**
   - Agent generuje przy starcie losowy token sesyjny (np. 32 znaki hex) i wyświetla **kod QR** z adresem `http://<LOCAL_IP>:<PORT>/?token=<TOKEN>`.
   - Token jest zapisywany w `localStorage` telefonu i wymagany przy każdym połączeniu WebSocket / wywołaniu API agenta.
2. **Ważny detal dla iOS (Etap 3):**
   - W trybie lokalnego HTTP po LAN aplikacja działa od razu przez przeglądarkę + WebSocket + Wake Lock (gdy ekran jest włączony).
   - Pełne **Service Workery i Web Push (VAPID) na zablokowanym ekranie iPhone'a** (iOS 16.4+ po „Dodaj do ekranu głównego”) wymagają **HTTPS**. Architektura komunikacji w `web/` powinna więc relatywnie korzystać z `window.location.origin` (automatyczne przełączanie `ws://` ↔ `wss://`), aby w Etapie 3 bez przeróbek podpiąć darmowy tunel HTTPS (np. Cloudflare Tunnel lub Tailscale).

---

## 6. Roadmap (Etapy realizacji)

### Etap 1 — MVP („Idę do łazienki”)
- [x] Szkielet `agent/` (Rust) + `web/` (Svelte 5 + Tailwind v4).
- [x] **Tryb `--mock`** w agencie symulujący pełny cykl (Lobby → Queue → Ready Check → Ban → Pick → Finalize), żeby błyskawicznie przetestować UI na telefonie bez wchodzenia do gry.
- [x] Prawdziwy konektor LCU (auto-wykrywanie `lockfile` / procesu + reconnect + WebSocket).
- [x] Parowanie przez **kod QR** + autoryzacja tokenem.
- [x] Widoki mobilne:
  - Status połączenia (PC / LoL) + licznik kolejki.
  - Ekran **Ready Check** (duży przycisk ACCEPT / DECLINE, pierścień odliczania, dźwięk/wibracja).
  - Ekran **Champ Select** (faza + timer, drużyny, szybki pasek Top Mastery + wyszukiwarka bohaterów, Hover / Ban / Lock-In).
  - Szybki wybór **Summoner Spells** + przełącznik preferencji Flash (`D` / `F`).

### Etap 2 — Auto-Runy i Finalizacja
- [x] Silnik pobierania meta-run w `agent/src/runes/` (pobieranie buildów pod aktualny patch, bohatera i przypisaną rolę z U.GG / Riot LCU + fallback).
- [x] Karty run w PWA (*Highest Winrate* / *Most Popular*) + **1-tap import** do klienta LoL-a przez LCU.
- [x] Wybór **skina** (na podstawie posiadanych skinów z `/lol-champ-select/v1/skin-carousel-skins` + splash arty DDragon).

### Etap 3 — Powiadomienia Push i Desktop Polish
- [x] Obsługa HTTPS (Cloudflare Tunnel / Tailscale Serve auto-detect) + **Web Push (VAPID)** działający na zablokowanym ekranie Androida i iOS.
- [x] Ikona w Windows System Tray (`tray-icon`) z podglądem kodu QR (`/pair`) i opcją autostartu.
- [x] Pakowanie produkcyjne: `rust-embed` (jedna plikowa binarka `.exe` zawierająca serwer + zbudowane PWA).

---

## 7. Pierwsze kroki dla nowego agenta

1. Przeczytaj ten plik (`HANDOFF.md`) i potwierdź z użytkownikiem start od **Etapu 1 (MVP)**.
2. Zainicjalizuj projekt Rust (`agent/`) oraz Svelte 5 + Vite + Tailwind v4 (`web/`, używając `bun`).
3. Zbuduj najpierw wspólny protokół wiadomości (Rust ↔ PWA WebSocket) + tryb `--mock`, aby użytkownik mógł od razu zeskanować QR telefonem i przeklikać cały flow Ready Check + Champ Select.
4. Następnie podepnij prawdziwego klienta LCU (`lockfile` + `LeagueClientUx.exe` + WAMP WebSocket) i przetestuj na żywo w Custom/Practice Tool lobby.
