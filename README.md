# RegenwurmJakob

A Rust based adaptation of Earthworm Jim.

## Framework

Dieses Spiel basiert auf **Macroquad (2D & WASM)**.

## Steuerung & Features

- **WASD / Pfeiltasten:** Spielerfigur bewegen (zeitbasiert mit Delta-Time)
- **F11:** Vollbildmodus umschalten (Toggle zwischen Fenster- und Vollbildmodus)
- **ESC:** Spiel beenden
- **Entkoppelte Spiellogik:** Kernzustand in `src/game.rs`, Engine-Loop in `src/main.rs`

## Schnellstart

Voraussetzungen: [Rust & Cargo](https://rustup.rs/)

- Spiel starten:

```bash
cargo run
```

- Unit-Tests (Spiellogik) ausführen:

```bash
cargo test
```

- Code formatieren & prüfen:

```bash
cargo fmt
cargo clippy --all-targets -- -D warnings
```

- Release-Build erstellen:

```bash
cargo build --release
```

## Projektstruktur

```text
RegenwurmJakob/
├── assets/
│   ├── audio/        # Sound-Effekte und Musik
│   ├── fonts/        # Schriftarten (.ttf, .otf)
│   └── sprites/      # Texturen und Sprites
├── src/
│   ├── game.rs       # Engine-unabhängige Spiellogik & Unit-Tests
│   └── main.rs       # Engine-Setup, Game-Loop & Rendering
├── Cargo.toml
└── README.md
```
