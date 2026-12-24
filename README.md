# RegenwurmJakob

Ein abgedrehter Jump'n'Run in Rust mit **Macroquad** und **Gilrs**, in der Spielmechanik angelehnt an die Klassiker der 16-Bit-Zeit, aber mit eigenen Figuren, Welten und Namen. Dazu gehören eine **Kampagne** von *Schrottopia* bis *Ohrwurmhausen*, die Bonus-Stage *Der Kompostkeller* und das eigenständige Rätselspiel *Jakobs Garten*. Läuft am Desktop und als **WASM-Browser-Build**.

## Features

- **Komplette 8-Stage-Kampagne & Level-Auswahl:**
  - **Level 1 (*Schrottopia*):** Schrottplatz unter einem sabbernden Mond, mit bissigen Klavieren, überkochenden Klos und Steinblöcken mit Gesicht, in 5 Zonen. Mit Glibber-Trampolinen, Klospülungs-Zügen zum Schwingen (direkt vom Boden & aus der Luft, mit Anzeige der passenden Taste), Stromschrott & Schleim, wütenden Fleischklopfern und dem Badewannen-Gartenzwerg-Katapult. Gegner: **Flatterwecker**, **Beißer** und **Rollaugen**. Endboss ist die Waschmaschine **Schleuder-Horst** in 3 Phasen, danach kommt der Zwerg aus dem Orbit zurück.
  - **Bonus-Zwischenlevel (*Schubkarren-Rallye*):** Pseudo-3D-Rennen durch einen Tunnel voller Augen, in der Raketen-Schubkarre gegen den **Turbo-Toaster**, mit Turbo-Donuts und wütenden Fleischbällchen.
  - **Level 2 (*Amt des Grauens*):** Höllische Behörde in 5 Zonen und mehreren Stockwerken: **Paternoster** tragen Jakob über Aktentürme und Lava, im Stempelsaal schlagen die Pressen als Welle zu. Mit spuckenden **Kaffeemaschinen**, bissigen **Aktenflattern** und dem Bosskampf gegen den Riesenlocher **Oberamtsrat Locher**.
  - **Level 3 (*Rohrbruch*):** Überflutete Sanitärwelt, in der Jakob ins Klo springt und **durch die Rohre gespült** wird, mit glotzenden Minen, **Klobürstenfischen**, einer Fahrt im **Badewannen-U-Boot** (360°-Schubsteuerung, Sauerstoff- & Hüllenanzeige, Blubber-Lufttankstellen) und dem Bosskampf gegen die Riesen-Quietscheente **Admiral Quietsch**, angefeuert von **Kernseife Kevin**.
  - **Level 4 (*Schnodder-Duell*):** Vertikales 3-Runden-Bungee-Duell gegen **Schnodder-Sepp** mit elastischer Seil-Physik, Kopfstößen in Stachelwände und einem hungrigen Abfluss am Boden.
  - **Level 5 (*Suppenlabor*):** Labor voller brodelnder Suppe mit Verdunkelungskorridor, rasantem **Staubsauger-Ritt** (Gegner in Reihe wegschlürfen gibt steigenden Bonus), **Hirngläsern** auf Hühnerbeinen, fliegenden **Spiegeleiern** und dem Bosskampf gegen **Professor Suppenhirn**.
  - **Level 6 (*Gassi mit Knödel*):** Begleite den nervösen **Knödel** zu seinem Kochtopf und stoße ihn kurz vor der Kante mit dem Kopf über die zahnigen Krater (die passende Taste erscheint über ihm). **Hydranten** spritzen Jakob im Takt hoch in die Luft und lassen den Knödel hüpfen. Wird er getroffen, verwandelt er sich kurz in ein gefräßiges Monster.
  - **Level 7 (*Ohrwurmhausen*, Finale):** Stadt aus Ohren und Schmalz voller Zahnfallen und **Wattestäbchen-Wespen**, mit **Schalltrichtern**, die Jakob im Takt nach oben pusten, bis zum Showdown gegen **Königin Ohrenschmalz**. Zur Belohnung gibt es das *Heilige Käsebrötchen*.
  - **Bonus-Stage (*Der Kompostkeller*, eigene Kreation):** Feuchter Gewölbekeller mit Faulschlamm-Becken, **Kohlblättern, die unter Jakob versinken**, Wurzel-Plattformen und Peitschenhaken über dem großen Schlammbecken. Neue Gegner: **Schimmelsporen** (stoßen bei Annäherung einen Sporenring aus) und **Kellerasseln** (rollen sich nach jedem Treffer zur unverwundbaren Kugel ein und rollen auf dich zu). Endboss **König Knollgrimm**, eine riesige Kartoffel, die sich eingräbt, unter dir wieder auftaucht und Keimlinge verschießt. Nur über die Level-Auswahl erreichbar, mit eigenem Synth-Soundtrack.
  - **Obere Wege:** Ab dem Suppenlabor (und im Kompostkeller) führen Simse, Schwebebänke und Haken zu zusätzlicher Beute. Unten geht es immer auch ohne sie weiter.
  - **Kampagne fortsetzen:** Nach jedem geschafften Level werden Leben, Mega-Plasma und Punkte gesichert. Im Titelmenü geht es dort weiter, mit `Links`/`Rechts` wählst du stattdessen einen Neubeginn.
  - **Eigene Boss-Angriffe:** Papierregen vom Locher, Entenhüpfer von Admiral Quietsch (unten durchlaufen!), heiße Suppenpfützen vom Professor und Wespenruf der Königin, jeweils ab der zweiten Phase.
  - **Bosse mit Auftritt:** Jeder Boss wird mit Kameraschwenk und Namenstafel vorgestellt und kommentiert den Kampf in Sprechblasen.
  - **Schräge Zusatzmunition:** Das **Klappergebiss** hoppelt über den Boden, kehrt an Wänden um und beißt mehrmals zu; die **Stinkesocke** fliegt als Bumerang durch Gegner hindurch und lässt sich auffangen. Beide fliegen zusätzlich zum Plasma los.
  - **Alles lebt:** Dekoration wackelt und beschwert sich, wenn du sie triffst, und am Himmel blinzeln schlecht gelaunte Himmelskörper. Steht Jakob länger herum, geht sein Kopf auf Wanderschaft.
  - **Schwierigkeitsgrad:** Auf *Normal* und *Schwer* füllen zusätzliche Gegner ruhige Abschnitte. Je höher der Grad, desto schneller jagen Gegner und Bosse, und Hunde und Mutanten springen hoch, wenn du über sie hinwegwillst. Ein Treffer wirft Jakob zurück, und auch unverwundbar kommt er nicht durch Gegner hindurch. Jeder dritte besiegte Gegner hinterlässt ein Atom, das den Anzug repariert.
  - **Goldzwerge:** In sieben Levels verstecken sich je drei. Sieben schalten den **Wasserkopf** frei, alle 21 endlose Zusatzmunition.
  - **Deckel für schnelle Zeiten:** Rost-, Blech- und Golddeckel in sieben Levels, zu sehen nach dem Level und in der Level-Auswahl.
- **Jakobs Garten (eigenes Rätselspiel, direkt im Hauptmenü):**
  - Jakob, ein Regenwurm mit Eichelhut, kann sich **teilen**: Sein Hinterteil hält Schalter gedrückt, lenkt Käfer ab und dient als Sprungfeder. Das Vorderteil allein ist kleiner und schneller, aber verletzlich.
  - Das Vorderteil kann sich außerdem durch **lockere Erde graben**.
  - 25 Räume in drei Teilen: *Der Schalter*, *Die Trittstufe*, *Der Köder*, *Alles zusammen*, *Lockere Erde*, *Der Kompostberg*, *Das Fenster*, *Der Schacht* und die Verfolgungsjagd *Der Maulwurf*; danach mit Hüpfpilzen, brüchiger Kruste und dem Hinterteil als Floß *Der Hüpfpilz*, *Die Kruste*, *Das Floß*, *Der Pilzturm*, *Dünner Boden*, *Der lange Fluss* und *Maulwurf, die Zweite*; zuletzt mit Pusteblumen, deren Wind nur einen halben Jakob trägt, *Die Pusteblume*, *Die Windbrücke*, *Der fliegende Köder*, *Luft, Wasser, Erde*, *Der Dachboden*, *Die Schleuse*, *Maulwurf, die Dritte*, *Nur geliehen* und *Langer Atem*. Dazu Leuchtpilze als Checkpoints und Tautropfen zum Sammeln.
  - Erreichte Räume lassen sich auf der Titelseite des Gartens mit `Links`/`Rechts` direkt anwählen (die Gesamt-Bestzeit zählt nur ab Raum 1, jeder Raum hat zusätzlich eine eigene je Schwierigkeitsgrad).
  - Der **Schwierigkeitsgrad** aus den Einstellungen regelt das Tempo des Maulwurfs und die Kauzeit der Käfer.
  - **Räume live umbauen:** Textkarte ändern, speichern, im Raum `F5` drücken und sofort weiterspielen (mit `cargo run` aus dem Projektordner). Fehler in der Karte meldet das Spiel mit Zeilennummer.
  - Die Räume liegen als Textkarten in `src/game/garden/rooms/`; Legende, Maße und Anleitung stehen dort in `BAUANLEITUNG.md`, Lösungen zum Nachschlagen in `LOESUNGEN.md`. Bot-Tests spielen jeden Raum durch und prüfen, dass keiner ohne Teilen lösbar ist.
- **Speedrun-Geist & Fairness:**
  - Jede Stage zeichnet deinen Lauf auf. Eine neue Bestzeit speichert ihn als **Speedrun-Geist**, der beim nächsten Versuch mitläuft (`F7` blendet ihn aus). Dazu ein Live-Timer unter der HUD-Leiste mit der Bestzeit.
  - **Abgrund-Rettung:** Auf *Leicht*/*Normal* setzt dich ein Sturz in den Abgrund für 20/35 Anzug-Schaden auf den letzten sicheren Boden zurück, statt ein Leben zu kosten. Auf *Schwer* bleibt er tödlich.
  - **Checkpoints heilen** je nach Schwierigkeitsgrad auf 100 %/60 %/0 %, und alle **20.000 Punkte** pro Stage gibt es ein Extraleben.
- **Einstellungsmenü, Hot-Reload & Steuerung (Tastatur & Gamepad):**
  - `120 Hz` Fixed-Timestep-Physik mit Coyote Time, Jump Buffering, variabler Sprunghöhe, Helikopter-Kopf, 8-Wege-Plasma-Blaster, Mega-Plasma, 8-Wege-Kopf-Peitsche & Haken-Schwung.
  - **`EINSTELLUNGEN`** (Haupt- & Pausemenü): Schwierigkeitsgrad (*Leicht / Normal / Schwer*), getrennte SFX-/BGM-Lautstärke, 3 Tastatur-Schemata (*Standard*, *Klassik*, *Linkshänder*), Bildformat und Röhrenfilter.
  - **Gamepad-Unterstützung:** `gilrs` am Desktop sowie **HTML5 Gamepad API** im Browser (`web/index.html`). Am Desktop vibriert der Controller bei Treffern, Gebrüll und Explosionen (in den Einstellungen abschaltbar).
- **WASM-Browser-Build, Bestenliste & Assets:**
  - Kompilierbar nach `wasm32-unknown-unknown` mit [`web/index.html`](web/index.html), **`localStorage`-Persistenz** und eingebetteten Sprites & **52** Synth-Audio-Tracks.
  - Persistente Top-5-**Bestenliste** sowie Rekord-Punkte, Bestzeiten, Speedrun-Geister & Einstellungen (`save_data.cfg` am Desktop, `localStorage` im Browser).
  - Fenstermodus (`1280×720`) & Vollbild (`F11`), Retro-4:3-Modus (`F10`), CRT-Scanlines (`F9`), Debug-Inspektor (`F8`), **Asset Hot-Reload (`F5`)** und Stummschaltung (`M`).
  - Sofort spielbar; eigene Audiodateien lassen sich in `assets/audio/` ablegen (siehe [`assets/README.md`](assets/README.md)).

## Steuerung

| Aktion | Tastatur (Standard) | Gamepad |
| --- | --- | --- |
| Laufen / Zielen / Seil klettern | `W A S D` oder `Pfeiltasten` | Linker Stick / D-Pad |
| Ducken / Durchfallen | `S` / `Pfeil runter` (+ `Sprung`) | Stick / D-Pad runter |
| Springen / Helikopter-Kopf / Turbo | `Leertaste`, `Z`, `Y` oder `K` | `South` (`A` / `×`) |
| Plasma-Blaster | `X`, `J` oder `Strg` | `West` (`X` / `□`) oder `RT` |
| Mega-Plasma | `U`, `V` oder `Umschalt (Shift)` | `North` (`Y` / `△`) oder `RB` |
| Kopf-Peitsche & Haken-Schwung | `E`, `C` oder `L` (Tipp/Halten) | `East` (`B` / `○`) |
| Kopf-Peitsche richten | Richtung halten: hoch, schräg, in der Luft auch runter | Stick / D-Pad |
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
│   ├── sheets/               # Eigene animierte Sprites (erzeugt, im Programm eingebettet)
│   └── README.md             # Anleitung zum Einbinden lokaler Assets
├── src/
│   ├── game/                 # Engine-unabhängige Spiellogik & Headless-Tests
│   │   ├── level/            # Ein Level-Builder pro Stage (new_junk_city.rs … compost_cellar.rs), obere Wege in upper_paths.rs
│   │   ├── actors.rs         # Gegner-KI, Pickups, Checkpoints, Knödel & Boss-Ablauf
│   │   ├── andy_asteroids.rs # Pseudo-3D-Tunnelrennen gegen den Turbo-Toaster
│   │   ├── boss.rs           # Boss-KI (inkl. König Knollgrimm mit Eingrab-Angriff)
│   │   ├── camera.rs         # Look-Ahead-Kamera & Screen-Shake
│   │   ├── combat.rs         # Plasma, Peitschen-Treffer, Projektile & Schaden
│   │   ├── constants.rs      # Physik-, Kampf- & UI-Konstanten
│   │   ├── decor.rs          # Lebende Dekoration: Verteilung, Treffer & Sprüche
│   │   ├── effects.rs        # Partikel, Hit-Stop & schwebende Texte
│   │   ├── entities.rs       # Gegner, Pickups, AirStation, HamsterMount, PeterPuppy
│   │   ├── garden/           # Jakobs Garten: Regeln, Raum-Parser, Textkarten & Bot-Tests
│   │   ├── ghost.rs          # Speedrun-Geist: Aufzeichnung, Wiedergabe & Kodierung
│   │   ├── level.rs          # Gemeinsame Level-Typen (StageId, Plattformen, Gefahren)
│   │   ├── math.rs           # Vec2, Rect & Hilfsfunktionen
│   │   ├── menus.rs          # Titel, Level-Auswahl, Einstellungen, Pause & Endbildschirme
│   │   ├── player.rs         # Spielerzustand, U-Boot-/Hamster-Werte & Peitsche
│   │   ├── player_physics.rs # Plattformer-, Schwung- & U-Boot-Physik, Kollisionen
│   │   ├── population.rs     # Zusätzliche Gegner je nach Schwierigkeitsgrad
│   │   ├── progression.rs    # Abgrund-Rettung, sicherer Boden, Extraleben, Kompostkeller-Ende
│   │   ├── save.rs           # Bestenliste, Geister & Einstellungen (Schwierigkeit/Audio/Steuerung)
│   │   ├── snot_a_problem.rs # Level 4: Vertikales Bungee-Duell gegen Schnodder-Sepp
│   │   ├── tests*.rs         # Deterministische Unit-Tests
│   │   ├── terrain.rs        # Hügel auf den flachen Bodenblöcken
│   │   └── mod.rs            # GameState, Kampagnen-Steuerung & 120-Hz-Simulation
│   ├── assets/               # Sprite-Bögen, Pixelschrift & 52 Audio-Tracks
│   ├── render/               # Renderer nach Ebenen (scenery, world, actors, bosses, hero, overlays, garden), HUD
│   ├── gamepad.rs            # Gamepad-Treiber (gilrs native, HTML5 Gamepad API unter WASM)
│   ├── save_io.rs            # Atomare Speicherung (save_data.cfg native, localStorage unter WASM)
│   └── main.rs               # Macroquad-Fenster, Input-Schemata, F5-Reload & Game-Loop
├── tools/                    # make_sprites.py erzeugt alle Bilder in assets/sheets/; die Figuren sind 3D-Modelle in sculpt/ (Python: cairocffi, opencv, numpy; dazu gcc)
├── .github/workflows/ci.yml  # GitHub Actions CI: Prüfungen, Release- & WASM-Build
├── web/
│   └── index.html            # HTML5/WASM-Launcher (mq_js_bundle + Bridge-Plugin)
├── Cargo.toml
└── README.md
```
