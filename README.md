# RegenwurmJakob

Ein spielbares **1:1-Remake von SNES *Earthworm Jim*** in Rust mit **Macroquad** und **Gilrs** (inkl. **WASM-Browser-Build**, **`localStorage`-Savegames**, **HTML5 Gamepad API** und **GitHub Actions CI/Pages**) — mit der kompletten **8-Stage-Kampagne** von *New Junk City* bis *Buttville*.

## Features

- **Komplette 8-Stage-Kampagne & Level-Auswahl:**
  - **Level 1 (*New Junk City*):** Schrottplatz in 5 Zonen mit Reifenstapeln, Kranhaken-Pendelschwüngen (direkt vom Boden & aus der Luft einhakbar, `[E]`-Anzeige, Seilklettern), Stromschrott & Giftöl, Schrottpressen, Kuh-&-Kühlschrank-Katapult, Psycho-Krähen, Wachhunden und dem 3-Phasen-Endboss *Chuck* samt Kuh-Orbit-Finale.
  - **Bonus-Zwischenlevel (*Andy Asteroids!*):** Pseudo-3D-Wurmloch-Rennen auf dem Pocket-Rocket gegen *Psy-Crow* mit Raketen-Turbo, Schild- & Boost-Sphären sowie zerstörbaren Asteroiden.
  - **Level 2 (*What the Heck?*):** 5 Höllen- & Bürokratie-Zonen mit Lava-Gruben, Feuerball-werfenden Schneemännern, Dämonen-Imps, Höllen-Glocken-Katapult und dem 3-Phasen-Bosskampf gegen *Evil the Cat*.
  - **Level 3 (*Down the Tubes*):** Unterwasser-Röhrenlabor mit Unterwasserminen, Tube-Fischen, **Bathysphere-U-Boot-Sektion** (360°-Schubsteuerung, Sauerstoff- & Hüllenanzeige, `AirStation`-Lufttankstellen) und dem 3-Phasen-Bosskampf gegen die **Mecha-Katze & Bob der Goldfisch**.
  - **Level 4 (*Snot a Problem*):** Vertikales 3-Runden-Bungee-Schleimduell gegen **Major Mucus** mit elastischer Seil-Physik, Peitschen-Slams in Stachelwände und dem Riesen-Schleimmonster am Boden.
  - **Level 5 (*Labor des Professors*):** Bio-Labor mit Säurebecken, Verdunkelungskorridor samt Spotlight-Effekt, rasantem **Taschen-Hamster-Ritt**, `LabMutant`/`Eyeball`-Gegnern und Bosskampf gegen **Professor Chicken**.
  - **Level 6 (*For Pete's Sake!*):** Escort-Level mit **Peter Puppy** — peitsche ihn rechtzeitig über Meteorkrater in Richtung Hundehütte (bei Treffern verwandelt er sich kurzzeitig ins gefräßige Monster).
  - **Level 7 (*Buttville* Finale):** Bienenstock-Tunnel voller Dornenfallen und `HiveWasp`-Gegner bis zum Showdown gegen **Queen Slug-for-a-Butt** — gefolgt von *Prinzessin What's-Her-Name* im Kampagnen-Finale!
- **Einstellungsmenü, Hot-Reload & Steuerung (Tastatur & Gamepad):**
  - `120 Hz` Fixed-Timestep-Physik mit Coyote Time, Jump Buffering, variabler Sprunghöhe, Helikopter-Kopf, 8-Wege-Plasma-Blaster, Mega-Plasma, Kopf-Peitsche & Haken-Schwung.
  - **`EINSTELLUNGEN`** (Haupt- & Pausemenü): Schwierigkeitsgrad (*Leicht / Normal / Schwer*), getrennte SFX-/BGM-Lautstärke und 3 Tastatur-Schemata (*Standard*, *Klassik*, *Linkshänder*).
  - **Gamepad-Unterstützung:** `gilrs` am Desktop sowie **HTML5 Gamepad API** im Browser (`web/index.html`).
- **WASM-Browser-Build, Bestenliste & Assets:**
  - Kompilierbar nach `wasm32-unknown-unknown` mit [`web/index.html`](web/index.html), **`localStorage`-Persistenz** und automatischem In-Memory-Fallback für alle **58** prozeduralen 16-Bit-Sprites & **33** Synth-Audio-Tracks.
  - Persistente Top-5-**Bestenliste** sowie Rekord-Punkte, Bestzeiten & Einstellungen (`save_data.cfg` am Desktop, `localStorage` im Browser).
  - Fenstermodus (`1280×720`) & Vollbild (`F11`), Retro-4:3-Modus (`F10`), CRT-Scanlines (`F9`), Debug-Inspektor (`F8`), **Asset Hot-Reload (`F5`)** und Stummschaltung (`M`).
  - Sofort spielbar oder anpassbar mit eigenen lokalen SNES-Spritesheets (`atlas.cfg` inkl. `grid(...)`-Slicing) & Audiodateien in `assets/` (siehe [`assets/README.md`](assets/README.md)).

## Steuerung

| Aktion | Tastatur (Standard) | Gamepad |
| --- | --- | --- |
| Laufen / Zielen / Seil klettern | `W A S D` oder `Pfeiltasten` | Linker Stick / D-Pad |
| Ducken / Durchfallen | `S` / `Pfeil runter` (+ `Sprung`) | Stick / D-Pad runter |
| Springen / Helikopter-Kopf / Turbo | `Leertaste`, `Z`, `Y` oder `K` | `South` (`A` / `×`) |
| Plasma-Blaster | `X`, `J` oder `Strg` | `West` (`X` / `□`) oder `RT` |
| Mega-Plasma | `U`, `V` oder `Umschalt (Shift)` | `North` (`Y` / `△`) oder `RB` |
| Kopf-Peitsche & Haken-Schwung | `E`, `C` oder `L` (Tipp/Halten) | `East` (`B` / `○`) |
| Pause / Zurück | `ESC` oder `P` | `Start` |
| Schnell-Neustart | `R` | `Select` |
| Vollbild / 4:3 / CRT / Debug / Reload / Stumm | `F11` / `F10` / `F9` / `F8` / `F5` / `M` | — |

## Schnellstart

Voraussetzungen: [Rust & Cargo](https://rustup.rs/)

```bash
# Spiel starten
cargo run

# Headless Unit-Tests ausführen
cargo test

# Formatierung & Clippy-Prüfung
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings

# Release-Build erstellen (Desktop)
cargo build --release

# WASM-Browser-Build erstellen & lokal starten
rustup target add wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown --release
cp target/wasm32-unknown-unknown/release/RegenwurmJakob.wasm web/RegenwurmJakob.wasm
python -m http.server 8080 --directory web
# Danach im Browser http://localhost:8080/ öffnen
```

## Projektstruktur

```text
RegenwurmJakob/
├── assets/
│   ├── audio/                # Optionale lokale SFX/BGM (.wav / .ogg)
│   ├── fonts/                # Optionale lokale Schriftart
│   ├── sprites/              # Optionale SNES-Spritesheets + atlas.cfg
│   └── README.md             # Anleitung zum Einbinden lokaler Assets
├── src/
│   ├── game/                 # Engine-unabhängige Spiellogik & Headless-Tests
│   │   ├── andy_asteroids.rs # Pseudo-3D-Tunnelrennen gegen Psy-Crow
│   │   ├── boss.rs           # Boss-KI (Chuck, Evil, Mecha-Katze, Chicken, Queen Slug)
│   │   ├── camera.rs         # Look-Ahead-Kamera & Screen-Shake
│   │   ├── constants.rs      # Physik-, Kampf- & UI-Konstanten
│   │   ├── effects.rs        # Partikel, Hit-Stop & schwebende Texte
│   │   ├── entities.rs       # Gegner, Pickups, AirStation, HamsterMount, PeterPuppy
│   │   ├── level.rs          # Level-Aufbau (New Junk City bis Buttville)
│   │   ├── math.rs           # Vec2, Rect & Hilfsfunktionen
│   │   ├── player.rs         # Spielerzustand, U-Boot-/Hamster-Werte & Peitsche
│   │   ├── save.rs           # 8-Stage Bestenliste & Einstellungen (Schwierigkeit/Audio/Steuerung)
│   │   ├── snot_a_problem.rs # Level 4: Vertikales Bungee-Duell gegen Major Mucus
│   │   ├── tests.rs          # Deterministische Unit-Tests (49 Tests)
│   │   └── mod.rs            # Kampagnen-Steuerung & 120-Hz-Simulation
│   ├── assets/               # Atlas-Parser (Rect & Grid), 58 Sprites & 33 Audio-Tracks
│   ├── render/               # Welt-/Tunnel-/Bungee-/Spotlight-Renderer, Debug & HUD
│   ├── gamepad.rs            # Gamepad-Treiber (gilrs native, HTML5 Gamepad API unter WASM)
│   ├── save_io.rs            # Atomare Speicherung (save_data.cfg native, localStorage unter WASM)
│   └── main.rs               # Macroquad-Fenster, Input-Schemata, F5-Reload & Game-Loop
├── .github/workflows/ci.yml  # GitHub Actions CI & GitHub Pages WASM-Deployment
├── web/
│   └── index.html            # HTML5/WASM-Launcher (mq_js_bundle + Bridge-Plugin)
├── Cargo.toml
└── README.md
```
