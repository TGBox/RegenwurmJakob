# RegenwurmJakob

Ein spielbares **1:1-Remake von SNES *Earthworm Jim*** in Rust mit **Macroquad** und **Gilrs** — mit **Level 1 (*New Junk City*)**, dem Zwischenlevel ***Andy Asteroids!*** und **Level 2 (*What the Heck?*)**.

## Features

- **3-Stage-Kampagne & Level-Auswahl:**
  - **Level 1 (*New Junk City*):** Schrottplatz in 5 Zonen mit Reifenstapeln, Kranhaken-Pendelschwüngen (inkl. Seilklettern), Stromschrott & Giftöl, Schrottpressen, Kuh-&-Kühlschrank-Katapult, Psycho-Krähen, Wachhunden und dem 3-Phasen-Endboss *Chuck* samt Kuh-Orbit-Finale.
  - **Bonus-Zwischenlevel (*Andy Asteroids!*):** Pseudo-3D-Wurmloch-Rennen auf dem Pocket-Rocket gegen *Psy-Crow* mit Raketen-Turbo, Schild- & Boost-Sphären sowie zerstörbaren Asteroiden.
  - **Level 2 (*What the Heck?*):** 5 Höllen- & Bürokratie-Zonen mit Lava-Gruben, Feuerball-werfenden Schneemännern, Dämonen-Imps, Höllen-Glocken-Katapult und dem 3-Phasen-Bosskampf gegen *Evil the Cat*.
- **Originalgetreue Steuerung (Tastatur & Gamepad):**
  - `120 Hz` Fixed-Timestep-Physik mit Coyote Time, Jump Buffering, variabler Sprunghöhe, Helikopter-Kopf, 8-Wege-Plasma-Blaster, Mega-Plasma und Kopf-Peitsche.
  - Vollständige **Gamepad-Unterstützung** (`gilrs`) mit Analog-Stick-Deadzone, D-Pad und Face-Buttons.
- **Bestenliste, Komfort & Assets:**
  - Persistente Top-5-**Bestenliste** sowie Rekord-Punkte & Bestzeiten pro Level (`save_data.cfg`, atomar gespeichert).
  - Fenstermodus (`1280×720`) & Vollbild (`F11`), Retro-4:3-Modus (`F10`), CRT-Scanlines (`F9`), Debug- & Atlas-Inspektor (`F8`) und Stummschaltung (`M`).
  - Sofort spielbar dank prozeduraler 16-Bit-Pixel-Art & synthetisierter Retro-SFX/BGM — oder mit eigenen lokalen SNES-Spritesheets (`atlas.cfg` inkl. `grid(...)`-Slicing) & Audiodateien in `assets/` (siehe [`assets/README.md`](assets/README.md)).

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

# Release-Build erstellen
cargo build --release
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
│   │   ├── boss.rs           # Boss-KI (Chuck & Evil the Cat) + Kuh-Finale
│   │   ├── camera.rs         # Look-Ahead-Kamera & Screen-Shake
│   │   ├── constants.rs      # Physik-, Kampf- & UI-Konstanten
│   │   ├── effects.rs        # Partikel, Hit-Stop & schwebende Texte
│   │   ├── entities.rs       # Gegner, Pickups, Kuh-Katapult, Pressen, Haken
│   │   ├── level.rs          # Level-Aufbau (New Junk City & What the Heck?)
│   │   ├── math.rs           # Vec2, Rect & Hilfsfunktionen
│   │   ├── player.rs         # Spielerzustand, 8-Wege-Zielen & Peitsche
│   │   ├── save.rs           # Top-5-Bestenliste & Level-Rekorde
│   │   ├── tests.rs          # Deterministische Unit-Tests
│   │   └── mod.rs            # Kampagnen-Steuerung & 120-Hz-Simulation
│   ├── assets/               # Atlas-Parser (Rect & Grid), 16-Bit-Art & Synth-Audio
│   ├── render/               # Welt-/Tunnel-Renderer, Debug-Overlay & deutsches HUD
│   ├── gamepad.rs            # Cross-Platform-Gamepad-Treiber (gilrs)
│   ├── save_io.rs            # Atomare Speicherung von save_data.cfg
│   └── main.rs               # Macroquad-Fenster, Input & Game-Loop
├── Cargo.toml
└── README.md
```
