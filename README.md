# RegenwurmJakob

Ein spielbarer **1:1-MVP-Nachbau von SNES *Earthworm Jim* — Level 1 (*New Junk City*)** in Rust mit **Macroquad**.

## Features (Level 1: *New Junk City*)

- **Originalgetreue Kernmechaniken:**
  - Präzise Platformer-Physik (`120 Hz` Fixed-Timestep) mit Coyote Time, Jump Buffering, variabler Sprunghöhe und Durchfallen durch einseitige Stahlträger
  - **Helikopter-Kopf:** Sprungtaste in der Luft gedrückt halten, um kontrolliert zu schweben
  - **8-Wege-Plasma-Blaster** mit automatischer Munitions-Regeneration bis 100 sowie **Mega-Plasma**
  - **Kopf-Peitsche:** Nahkampfhieb, Projektil-Abwehr, Seilzug-Auslöser und **Pendelschwung** an Kranhaken
  - **Reifenstapel-Sprünge** (inkl. Super-Bounce), **Schrottpressen**, **fahrende Kran-Plattformen** und Gefahrenzonen (Stromschrott & Giftöl)
  - **Kuh-&-Kühlschrank-Katapult:** Seilzug peitschen/beschießen und die Kuh in den Orbit befördern — inklusive legendärem Finale nach dem Bosskampf!
  - **Gegner & Endboss:** Psycho-Krähen, Schrottplatz-Wachhunde, rollende Reifen sowie **3-Phasen-Bosskampf gegen Chuck**
- **Präsentation & Komfort:**
  - Fenstermodus (skalierbar, Standard `1280×720`) & Vollbild (`F11`)
  - Retro-4:3-Modus (`F10`), optionale CRT-Scanlines (`F9`) und Stummschaltung (`M`)
  - Deutsche Menüs, deutsches HUD und eigene 8×8-Pixel-Schrift mit Umlauten (`Ä Ö Ü ä ö ü ß`)
  - Sofort spielbar dank prozeduraler 16-Bit-Pixel-Art & synthetisierter Retro-SFX/Musik — oder mit eigenen lokalen SNES-Spritesheets & Audiodateien in `assets/` (siehe [`assets/README.md`](assets/README.md))

## Steuerung

| Aktion | Tasten |
| --- | --- |
| Laufen / 8-Wege-Zielen | `W A S D` oder `Pfeiltasten` |
| Ducken / Durchfallen | `S` / `Pfeil runter` (+ `Sprung`) |
| Springen / Helikopter-Kopf | `Leertaste`, `Z`, `Y` oder `K` |
| Plasma-Blaster | `X`, `J` oder `Strg` |
| Mega-Plasma | `U`, `V` oder `Umschalt (Shift)` |
| Kopf-Peitsche & Haken-Schwung | `E`, `C` oder `L` |
| Pause / Zurück | `ESC` oder `P` |
| Schnell-Neustart | `R` |
| Vollbild / 4:3 / CRT / Stumm | `F11` / `F10` / `F9` / `M` |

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
│   ├── audio/              # Optionale lokale SFX/BGM (.wav / .ogg)
│   ├── fonts/              # Optionale lokale Schriftart
│   ├── sprites/            # Optionale SNES-Spritesheets + atlas.cfg
│   └── README.md           # Anleitung zum Einbinden lokaler Assets
├── src/
│   ├── game/               # Engine-unabhängige Spiellogik & Headless-Tests
│   │   ├── boss.rs         # Boss Chuck (3 Phasen) & Kuh-Orbit-Finale
│   │   ├── camera.rs       # Look-Ahead-Kamera & Screen-Shake
│   │   ├── constants.rs    # Physik-, Kampf- & UI-Konstanten
│   │   ├── effects.rs      # Partikel, Hit-Stop & schwebende Texte
│   │   ├── entities.rs     # Gegner, Pickups, Kuh-Katapult, Pressen, Haken
│   │   ├── level.rs        # Level-1-Aufbau (5 Zonen in New Junk City)
│   │   ├── math.rs         # Vec2, Rect & Hilfsfunktionen
│   │   ├── player.rs       # Spielerzustand, 8-Wege-Zielen & Peitsche
│   │   ├── tests.rs        # Deterministische Unit-Tests
│   │   └── mod.rs          # Fixed-Timestep-Simulation & Kollisionen
│   ├── assets/             # Atlas-Parser, 16-Bit-Fallbacks & Retro-Synth-Audio
│   ├── render/             # Parallax-Weltrenderer, CRT-Filter & deutsches HUD
│   └── main.rs             # Macroquad-Fenster, Input & Game-Loop
├── Cargo.toml
└── README.md
```
