# RegenwurmJakob

Ein spielbares **1:1-Remake von SNES *Earthworm Jim*** in Rust mit **Macroquad** und **Gilrs** (inkl. **WASM-Browser-Build**) — mit **5 vollständigen Stages** von *New Junk City* über *Andy Asteroids!*, *What the Heck?* und *Down the Tubes* bis *Snot a Problem*.

## Features

- **5-Stage-Kampagne & Level-Auswahl:**
  - **Level 1 (*New Junk City*):** Schrottplatz in 5 Zonen mit Reifenstapeln, Kranhaken-Pendelschwüngen (inkl. Seilklettern), Stromschrott & Giftöl, Schrottpressen, Kuh-&-Kühlschrank-Katapult, Psycho-Krähen, Wachhunden und dem 3-Phasen-Endboss *Chuck* samt Kuh-Orbit-Finale.
  - **Bonus-Zwischenlevel (*Andy Asteroids!*):** Pseudo-3D-Wurmloch-Rennen auf dem Pocket-Rocket gegen *Psy-Crow* mit Raketen-Turbo, Schild- & Boost-Sphären sowie zerstörbaren Asteroiden.
  - **Level 2 (*What the Heck?*):** 5 Höllen- & Bürokratie-Zonen mit Lava-Gruben, Feuerball-werfenden Schneemännern, Dämonen-Imps, Höllen-Glocken-Katapult und dem 3-Phasen-Bosskampf gegen *Evil the Cat*.
  - **Level 3 (*Down the Tubes*):** Unterwasser-Röhrenlabor mit Glasröhren-Plattformen, Unterwasserminen, Tube-Fischen, **Bathysphere-U-Boot-Sektion** (360°-Schubsteuerung, Sauerstoff- & Hüllenanzeige, `AirStation`-Lufttankstellen) und dem 3-Phasen-Bosskampf gegen die **Mecha-Katze & Bob der Goldfisch**.
  - **Level 4 (*Snot a Problem*):** Vertikales 3-Runden-Bungee-Schleimduell gegen **Major Mucus** mit elastischer Seil-Physik, Peitschen-Slams in Stachelwände und dem Riesen-Schleimmonster am Boden.
- **Originalgetreue Steuerung (Tastatur & Gamepad):**
  - `120 Hz` Fixed-Timestep-Physik mit Coyote Time, Jump Buffering, variabler Sprunghöhe, Helikopter-Kopf, 8-Wege-Plasma-Blaster, Mega-Plasma, Kopf-Peitsche und Bathysphere-U-Boot-Schub.
  - Vollständige **Gamepad-Unterstützung** (`gilrs`) auf Native-Targets mit Analog-Stick-Deadzone, D-Pad und Face-Buttons (sowie sauberem WASM-Stub im Browser).
- **WASM-Browser-Build, Bestenliste & Assets:**
  - Kompilierbar nach `wasm32-unknown-unknown` mit [`web/index.html`](web/index.html) und automatischem In-Memory-Fallback für alle **48** prozeduralen 16-Bit-Sprites & **28** Synth-Audio-Tracks.
  - Persistente Top-5-**Bestenliste** sowie Rekord-Punkte & Bestzeiten pro Level (`save_data.cfg`, atomar gespeichert auf Desktop).
  - Fenstermodus (`1280×720`) & Vollbild (`F11`), Retro-4:3-Modus (`F10`), CRT-Scanlines (`F9`), Debug- & Atlas-Inspektor (`F8`) und Stummschaltung (`M`).
  - Sofort spielbar oder anpassbar mit eigenen lokalen SNES-Spritesheets (`atlas.cfg` inkl. `grid(...)`-Slicing) & Audiodateien in `assets/` (siehe [`assets/README.md`](assets/README.md)).

## Steuerung

| Aktion | Tastatur | Gamepad |
| --- | --- | --- |
| Laufen / Zielen / Seil klettern | `W A S D` oder `Pfeiltasten` | Linker Stick / D-Pad |
| Ducken / Durchfallen | `S` / `Pfeil runter` (+ `Sprung`) | Stick / D-Pad runter |
| Springen / Helikopter-Kopf / Turbo | `Leertaste`, `Z`, `Y` oder `K` | `South` (`A` / `×`) |
| Plasma-Blaster | `X`, `J` oder `Strg` | `West` (`X` / `□`) oder `RT` |
| Mega-Plasma | `U`, `V` oder `Umschalt (Shift)` | `North` (`Y` / `△`) oder `RB` |
| Kopf-Peitsche & Haken-Schwung | `E`, `C` oder `L` | `East` (`B` / `○`) |
| Pause / Zurück | `ESC` oder `P` | `Start` |
| Schnell-Neustart | `R` | `Select` |
| Vollbild / 4:3 / CRT / Debug / Stumm | `F11` / `F10` / `F9` / `F8` / `M` | — |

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
│   │   ├── boss.rs           # Boss-KI (Chuck, Evil the Cat, Mecha-Katze) + Kuh-Finale
│   │   ├── camera.rs         # Look-Ahead-Kamera & Screen-Shake
│   │   ├── constants.rs      # Physik-, Kampf- & UI-Konstanten
│   │   ├── effects.rs        # Partikel, Hit-Stop & schwebende Texte
│   │   ├── entities.rs       # Gegner, Pickups, AirStation, SubmarineDock, Haken
│   │   ├── level.rs          # Level-Aufbau (Level 1 bis Level 3)
│   │   ├── math.rs           # Vec2, Rect & Hilfsfunktionen
│   │   ├── player.rs         # Spielerzustand, U-Boot-Werte, 8-Wege-Zielen & Peitsche
│   │   ├── save.rs           # 5-Stage Top-5-Bestenliste & Level-Rekorde
│   │   ├── snot_a_problem.rs # Level 4: Vertikales Bungee-Duell gegen Major Mucus
│   │   ├── tests.rs          # Deterministische Unit-Tests
│   │   └── mod.rs            # Kampagnen-Steuerung & 120-Hz-Simulation
│   ├── assets/               # Atlas-Parser (Rect & Grid), 16-Bit-Art & Synth-Audio
│   ├── render/               # Welt-/Tunnel-/Bungee-Renderer, Debug-Overlay & HUD
│   ├── gamepad.rs            # Gamepad-Treiber (gilrs native, Stub unter WASM)
│   ├── save_io.rs            # Atomare Speicherung (No-op unter WASM)
│   └── main.rs               # Macroquad-Fenster, Input & Game-Loop
├── web/
│   └── index.html            # HTML5/WASM-Launcher (mq_js_bundle + Canvas)
├── Cargo.toml
└── README.md
```
