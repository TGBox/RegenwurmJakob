# RegenwurmJakob

Ein spielbares **1:1-Remake von SNES *Earthworm Jim*** in Rust mit **Macroquad** und **Gilrs** (inkl. **WASM-Browser-Build**, **`localStorage`-Savegames**, **HTML5 Gamepad API** und **GitHub Actions CI/Pages**) — mit der kompletten **8-Stage-Kampagne** von *New Junk City* bis *Buttville* plus der eigenen Bonus-Stage *Der Kompostkeller* und dem eigenständigen Rätselspiel *Jakobs Garten*.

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
  - **Bonus-Stage (*Der Kompostkeller*, eigene Kreation):** Feuchter Gewölbekeller mit Faulschlamm-Becken, Wurzel-Plattformen und Peitschenhaken über dem großen Schlammbecken. Neue Gegner: **Schimmelsporen** (stoßen bei Annäherung einen Sporenring aus) und **Kellerasseln** (rollen sich nach jedem Treffer zur unverwundbaren Kugel ein und rollen auf dich zu). Endboss **König Knollgrimm**, eine riesige Kartoffel, die sich eingräbt, unter dir wieder auftaucht und Keimlinge verschießt. Nur über die Level-Auswahl erreichbar, mit eigenem Synth-Soundtrack.
- **Jakobs Garten (eigenes Rätselspiel, direkt im Hauptmenü):**
  - Jakob, ein Regenwurm mit Eichelhut, kann sich **teilen**: Sein Hinterteil hält Schalter gedrückt, lenkt Käfer ab und dient als Sprungfeder. Das Vorderteil allein ist kleiner und schneller, aber verletzlich.
  - Das Vorderteil kann sich außerdem durch **lockere Erde graben**.
  - Neun Räume: *Der Schalter*, *Der Köder*, *Die Trittstufe*, *Alles zusammen*, *Lockere Erde*, *Der Kompostberg*, *Das Fenster*, *Der Schacht* und die Verfolgungsjagd *Der Maulwurf*, mit Leuchtpilzen als Checkpoints und Tautropfen zum Sammeln.
  - Erreichte Räume lassen sich auf der Titelseite des Gartens mit `Links`/`Rechts` direkt anwählen (die Gesamt-Bestzeit zählt nur ab Raum 1, jeder Raum hat zusätzlich eine eigene je Schwierigkeitsgrad).
  - Der **Schwierigkeitsgrad** aus den Einstellungen regelt das Tempo des Maulwurfs und die Kauzeit der Käfer.
  - **Räume live umbauen:** Textkarte ändern, speichern, im Raum `F5` drücken und sofort weiterspielen (mit `cargo run` aus dem Projektordner). Fehler in der Karte meldet das Spiel mit Zeilennummer.
  - Die Räume liegen als Textkarten in `src/game/garden/rooms/`; Legende, Maße und Anleitung stehen dort in `BAUANLEITUNG.md`, Lösungen zum Nachschlagen in `LOESUNGEN.md`. Bot-Tests spielen jeden Raum durch und prüfen, dass keiner ohne Teilen lösbar ist.
- **Speedrun-Geist & Fairness:**
  - Jede Stage zeichnet deinen Lauf auf. Eine neue Bestzeit speichert ihn als **Speedrun-Geist**, der beim nächsten Versuch mitläuft (`F7` blendet ihn aus). Dazu ein Live-Timer unter der HUD-Leiste mit der Bestzeit.
  - **Abgrund-Rettung:** Auf *Leicht*/*Normal* setzt dich ein Sturz in den Abgrund für 20/35 Anzug-Schaden auf den letzten sicheren Boden zurück, statt ein Leben zu kosten. Auf *Schwer* bleibt er tödlich.
  - **Checkpoints heilen** je nach Schwierigkeitsgrad auf 100 %/60 %/0 %, und alle **20.000 Punkte** pro Stage gibt es ein Extraleben.
- **Einstellungsmenü, Hot-Reload & Steuerung (Tastatur & Gamepad):**
  - `120 Hz` Fixed-Timestep-Physik mit Coyote Time, Jump Buffering, variabler Sprunghöhe, Helikopter-Kopf, 8-Wege-Plasma-Blaster, Mega-Plasma, Kopf-Peitsche & Haken-Schwung.
  - **`EINSTELLUNGEN`** (Haupt- & Pausemenü): Schwierigkeitsgrad (*Leicht / Normal / Schwer*), getrennte SFX-/BGM-Lautstärke und 3 Tastatur-Schemata (*Standard*, *Klassik*, *Linkshänder*).
  - **Gamepad-Unterstützung:** `gilrs` am Desktop sowie **HTML5 Gamepad API** im Browser (`web/index.html`).
- **WASM-Browser-Build, Bestenliste & Assets:**
  - Kompilierbar nach `wasm32-unknown-unknown` mit [`web/index.html`](web/index.html), **`localStorage`-Persistenz** und automatischem In-Memory-Fallback für alle **58** prozeduralen 16-Bit-Sprites & **43** Synth-Audio-Tracks.
  - Persistente Top-5-**Bestenliste** sowie Rekord-Punkte, Bestzeiten, Speedrun-Geister & Einstellungen (`save_data.cfg` am Desktop, `localStorage` im Browser).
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
| Speedrun-Geist an/aus | `F7` | — |

### Jakobs Garten

| Aktion | Tastatur (Standard) | Gamepad |
| --- | --- | --- |
| Zielen / Hinterteil werfen | `X` halten / loslassen (mit `Hoch`: steil) | `West` (`X` / `□`) |
| Hinterteil ablegen und daraufspringen | `Runter` + `X` | Runter + `West` |
| Hinterteil wieder ansetzen | `X` direkt daneben | `West` |
| Hinterteil nachwachsen lassen | `Runter` halten | Runter halten |
| Graben (nur Vorderteil) | gegen lockere Erde laufen / `Runter` halten | Stick / D-Pad |
| Raum neu starten | `R` | `Select` |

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
│   │   ├── level/            # Ein Level-Builder pro Stage (new_junk_city.rs … compost_cellar.rs)
│   │   ├── actors.rs         # Gegner-KI, Pickups, Checkpoints, Peter Puppy & Boss-Ablauf
│   │   ├── andy_asteroids.rs # Pseudo-3D-Tunnelrennen gegen Psy-Crow
│   │   ├── boss.rs           # Boss-KI (inkl. König Knollgrimm mit Eingrab-Angriff)
│   │   ├── camera.rs         # Look-Ahead-Kamera & Screen-Shake
│   │   ├── combat.rs         # Plasma, Peitschen-Treffer, Projektile & Schaden
│   │   ├── constants.rs      # Physik-, Kampf- & UI-Konstanten
│   │   ├── effects.rs        # Partikel, Hit-Stop & schwebende Texte
│   │   ├── entities.rs       # Gegner, Pickups, AirStation, HamsterMount, PeterPuppy
│   │   ├── garden/           # Jakobs Garten: Regeln, Raum-Parser, Textkarten & Bot-Tests
│   │   ├── ghost.rs          # Speedrun-Geist: Aufzeichnung, Wiedergabe & Kodierung
│   │   ├── level.rs          # Gemeinsame Level-Typen (StageId, Plattformen, Gefahren)
│   │   ├── math.rs           # Vec2, Rect & Hilfsfunktionen
│   │   ├── menus.rs          # Titel, Level-Auswahl, Einstellungen, Pause & Endbildschirme
│   │   ├── player.rs         # Spielerzustand, U-Boot-/Hamster-Werte & Peitsche
│   │   ├── player_physics.rs # Plattformer-, Schwung- & U-Boot-Physik, Kollisionen
│   │   ├── progression.rs    # Abgrund-Rettung, sicherer Boden, Extraleben, Kompostkeller-Ende
│   │   ├── save.rs           # Bestenliste, Geister & Einstellungen (Schwierigkeit/Audio/Steuerung)
│   │   ├── snot_a_problem.rs # Level 4: Vertikales Bungee-Duell gegen Major Mucus
│   │   ├── tests*.rs         # Deterministische Unit-Tests (117 Tests insgesamt)
│   │   └── mod.rs            # GameState, Kampagnen-Steuerung & 120-Hz-Simulation
│   ├── assets/               # Atlas-Parser (Rect & Grid), 58 Sprites & 43 Audio-Tracks
│   ├── render/               # Renderer nach Ebenen (world, actors, overlays, compost, garden), HUD
│   ├── gamepad.rs            # Gamepad-Treiber (gilrs native, HTML5 Gamepad API unter WASM)
│   ├── save_io.rs            # Atomare Speicherung (save_data.cfg native, localStorage unter WASM)
│   └── main.rs               # Macroquad-Fenster, Input-Schemata, F5-Reload & Game-Loop
├── .github/workflows/ci.yml  # GitHub Actions CI & GitHub Pages WASM-Deployment
├── web/
│   └── index.html            # HTML5/WASM-Launcher (mq_js_bundle + Bridge-Plugin)
├── Cargo.toml
└── README.md
```
