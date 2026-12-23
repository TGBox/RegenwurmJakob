# Lokale Assets (Sprites, Audio & Schriftarten)

**RegenwurmJakob** funktioniert sofort ohne externe Dateien dank integrierter prozeduraler 16-Bit-Pixel-Art und synthetisierter Retro-Soundeffekte/Musik.  
Für einen privaten, möglichst originalgetreuen Look & Sound kannst du eigene lokal gespeicherte SNES-Spritesheets und Audio-Dateien hier ablegen — sie werden über `.gitignore` automatisch aus Git herausgehalten.

---

1. Sprites (`assets/sprites/`)

1. Lege deine PNG-Spritesheets in `assets/sprites/` ab (z. B. `jim_sheet.png`, `enemies_sheet.png`, `chuck_sheet.png`, `hell_sheet.png`, `asteroids_sheet.png`, `tubes_sheet.png`, `mecha_cat.png`, `snot_sheet.png`, `lab_sheet.png`, `pete_sheet.png`, `hive_sheet.png`, `props_sheet.png` — insgesamt **58** Sprite-Keys unterstützt).
1. Öffne [`assets/sprites/atlas.cfg`](sprites/atlas.cfg), entferne das `#` vor den gewünschten Einträgen und passe Dateiname, Pixel-Rechteck (`x, y, w, h`) oder das komfortable Raster-Format `grid(datei.png, spalte, zeile, zell_b, zell_h[, pad_x, pad_y][, #RRGGBB])` an.
1. Im Spiel kannst du jederzeit **`F8`** drücken, um im **Debug- & Atlas-Inspektor** direkt zu sehen, wie viele externe Sprites & Audios geladen wurden, und mit **`F5`** (Hot-Reload) Änderungen ohne Neustart einlesen.
1. Alle nicht konfigurierten Keys nutzen automatisch den eingebauten 16-Bit-Fallback (auch im WASM-Browser-Build ohne Dateisystem-Zugriff).

---

1. Audio (`assets/audio/`)

Lege optionale `.wav`- oder `.ogg`-Dateien mit genau diesen Dateinamen in `assets/audio/` ab (`.wav` wird vor `.ogg` bevorzugt):

## Soundeffekte (SFX)

- `sfx_plasma.wav` / `.ogg` — Plasma-Blaster-Schuss
- `sfx_mega_plasma.wav` / `.ogg` — Mega-Plasma-Schuss
- `sfx_whip.wav` / `.ogg` — Kopf-Peitsche
- `sfx_whip_latch.wav` / `.ogg` — Einhaken am Kranhaken
- `sfx_jump.wav` / `.ogg` — Sprung
- `sfx_tire_bounce.wav` / `.ogg` — Reifenstapel-Sprung
- `sfx_enemy_hit.wav` / `.ogg` — Gegnertreffer
- `sfx_enemy_defeat.wav` / `.ogg` — Gegner besiegt
- `sfx_player_hurt.wav` / `.ogg` — Jim nimmt Schaden
- `sfx_pickup.wav` / `.ogg` — Atom / Munition / Extraleben eingesammelt
- `sfx_checkpoint.wav` / `.ogg` — Checkpoint aktiviert
- `sfx_cow_moo.wav` / `.ogg` — Kuh-Katapult („Muuuuh!“)
- `sfx_compactor_slam.wav` / `.ogg` — Schrottpresse schlägt auf
- `sfx_boss_roar.wav` / `.ogg` — Boss erscheint / brüllt
- `sfx_boss_defeat.wav` / `.ogg` — Boss besiegt
- `sfx_groovy.wav` / `.ogg` — „GROOVY!“ Level-Sieg-Fanfare
- `sfx_rocket_boost.wav` / `.ogg` — Raketen-Turbo in *Andy Asteroids!*
- `sfx_fireball.wav` / `.ogg` — Feuerball-Wurf (*What the Heck?*)
- `sfx_sub_bump.wav` / `.ogg` — Bathysphere-U-Boot-Kollision (*Down the Tubes*)
- `sfx_bungee_snap.wav` / `.ogg` — Bungee-Seil-Aufprall (*Snot a Problem*)
- `sfx_peter_whipped.wav` / `.ogg` — Peter Puppy per Peitsche geschleudert (*For Pete's Sake!*)
- `sfx_peter_monster.wav` / `.ogg` — Peter verwandelt sich ins Monster
- `sfx_menu_move.wav` / `.ogg` — Menü-Navigation
- `sfx_menu_select.wav` / `.ogg` — Menü-Auswahl

### Jakobs Garten

- `sfx_tail_throw.wav` / `.ogg` — Hinterteil geworfen oder abgelegt
- `sfx_tail_join.wav` / `.ogg` — Hinterteil angesetzt oder nachgewachsen
- `sfx_tail_spring.wav` / `.ogg` — Sprung vom Hinterteil
- `sfx_beetle_bite.wav` / `.ogg` — Käfer beißt zu, Maulwurf frisst
- `sfx_gate_move.wav` / `.ogg` — Schalter gedrückt oder losgelassen
- `sfx_dig.wav` / `.ogg` — Lockere Erde weggegraben
- `sfx_mole_rumble.wav` / `.ogg` — Maulwurf wacht auf
- `sfx_room_cleared.wav` / `.ogg` — Raum geschafft
- `bgm_garden.ogg` / `.wav` — Musik im ganzen Garten, auch auf Titelseite und Abspann

Sprung, Schaden, Tautropfen und Leuchtpilz nutzen die allgemeinen Klänge von oben (`sfx_jump`, `sfx_player_hurt`, `sfx_pickup`, `sfx_checkpoint`).

### Hintergrundmusik (BGM) — 43 Audio-Keys insgesamt

- `bgm_new_junk_city.ogg` / `.wav` — Level-1-Musik (*New Junk City*)
- `bgm_andy_asteroids.ogg` / `.wav` — Tunnelrennen-Musik (*Andy Asteroids!*)
- `bgm_what_the_heck.ogg` / `.wav` — Level-2-Musik (*What the Heck?*)
- `bgm_down_the_tubes.ogg` / `.wav` — Level-3-Musik (*Down the Tubes*)
- `bgm_snot_a_problem.ogg` / `.wav` — Level-4-Musik (*Snot a Problem*)
- `bgm_level_five.ogg` / `.wav` — Level-5-Musik (*Labor des Professors*)
- `bgm_for_petes_sake.ogg` / `.wav` — Level-6-Musik (*For Pete's Sake!*)
- `bgm_buttville.ogg` / `.wav` — Level-7-Musik (*Buttville*)
- `bgm_compost_cellar.ogg` / `.wav` — Musik im *Kompostkeller*
- `bgm_boss.ogg` / `.wav` — Bosskampf-Musik (*Chuck* / *Evil the Cat* / *Mecha-Katze* / *Professor Chicken* / *Queen Slug*)

---

1. Schriftart (`assets/fonts/`)

Das Spiel nutzt eine eigene gestochen scharfe 8×8-Pixel-Bitmap-Schrift mit voller Unterstützung für deutsche Umlaute (`Ä Ö Ü ä ö ü ß`).  
Optional kannst du eine eigene `.ttf`-Schriftart als `assets/fonts/retro.ttf` ablegen; standardmäßig wird die eingebaute Pixel-Schrift verwendet.
