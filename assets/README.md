# Assets

## Grafik (`assets/sheets/`)

Alle Figuren und Kulissen sind eigene Entwürfe. Sie werden von einem Skript gezeichnet und beim Bauen ins Programm eingebettet, das Spiel braucht also keine Bilddateien daneben.

Zum Ändern `tools/make_scenery.py` (Gelände und Hintergründe aller Level), `tools/make_cards.py` (Vorschaubilder der Level-Auswahl), `tools/make_sculpts.py` (alle modellierten Figuren, Requisiten und Kulissen aus `tools/sculpt/`, braucht gcc) oder `tools/make_effects.py` (Schüsse, Explosionen, Schriftzug; braucht die Schrift Poppins Bold) anpassen, im Projektordner `python tools/make_sprites.py` ausführen und neu bauen. Das Modellieren rechnet lange, je nach Rechner bis zu einer Stunde; einzelne Gruppen gehen schneller, zum Beispiel mit `python -c "import sys; sys.path.insert(0, 'tools'); import make_sculpts as m; m.special()"`. Nötig sind die Python-Pakete `cairocffi`, `opencv-python` und `numpy`.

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
- `sfx_player_hurt.wav` / `.ogg` — Jakob nimmt Schaden
- `sfx_fall_apart.wav` / `.ogg` — Jakob verliert ein Leben (Kopf fliegt hoch, Kanne scheppert davon)
- `sfx_chatter.wav` / `.ogg` — Klappergebiss wird losgeschickt
- `sfx_sneeze.wav` / `.ogg` — Ziel der Schubkarren-Rallye: Der Schlund holt 0,85 Sekunden Luft und niest
- `sfx_pickup.wav` / `.ogg` — Atom / Munition / Extraleben eingesammelt
- `sfx_checkpoint.wav` / `.ogg` — Checkpoint aktiviert
- `sfx_cow_moo.wav` / `.ogg` — Gartenzwerg-Katapult
- `sfx_decor_squeak.wav` / `.ogg` — Getroffene Dekoration quietscht
- `sfx_compactor_slam.wav` / `.ogg` — Schrottpresse schlägt auf
- `sfx_boss_roar.wav` / `.ogg` — Boss erscheint / brüllt
- `sfx_boss_defeat.wav` / `.ogg` — Boss besiegt
- `sfx_groovy.wav` / `.ogg` — „WURMIG GUT!“ Level-Sieg-Fanfare
- `sfx_rocket_boost.wav` / `.ogg` — Raketen-Turbo in *Schubkarren-Rallye*
- `sfx_fireball.wav` / `.ogg` — Feuerball-Wurf (*Amt des Grauens*)
- `sfx_acid_spit.wav` / `.ogg` — Spiegeleier spucken Säure
- `sfx_spore_puff.wav` / `.ogg` — Schimmelspore stößt ihren Sporenring aus
- `sfx_splash.wav` / `.ogg` — Jakob fällt in Suppe, Schleim oder Lava
- `sfx_flush.wav` / `.ogg` — Jakob wird durchs Rohr gespült (*Rohrbruch*)
- `sfx_trumpet_blast.wav` / `.ogg` — Schalltrichter pustet los (*Ohrwurmhausen*)
- `sfx_gust.wav` / `.ogg` — Pusteblume hebt eine Hälfte an (*Jakobs Garten*)
- `sfx_sub_bump.wav` / `.ogg` — Bathysphere-U-Boot-Kollision (*Rohrbruch*)
- `sfx_bungee_snap.wav` / `.ogg` — Bungee-Seil-Aufprall (*Schnodder-Duell*)
- `sfx_peter_whipped.wav` / `.ogg` — Knödel weggeschleudert (*Gassi mit Knödel*)
- `sfx_peter_monster.wav` / `.ogg` — Knödel verwandelt sich ins Monster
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

### Hintergrundmusik (BGM) — 44 Audio-Keys insgesamt

- `bgm_new_junk_city.ogg` / `.wav` — Level-1-Musik (*Schrottopia*)
- `bgm_andy_asteroids.ogg` / `.wav` — Tunnelrennen-Musik (*Schubkarren-Rallye*)
- `bgm_what_the_heck.ogg` / `.wav` — Level-2-Musik (*Amt des Grauens*)
- `bgm_down_the_tubes.ogg` / `.wav` — Level-3-Musik (*Rohrbruch*)
- `bgm_snot_a_problem.ogg` / `.wav` — Level-4-Musik (*Schnodder-Duell*)
- `bgm_level_five.ogg` / `.wav` — Level-5-Musik (*Suppenlabor*)
- `bgm_for_petes_sake.ogg` / `.wav` — Level-6-Musik (*Gassi mit Knödel*)
- `bgm_buttville.ogg` / `.wav` — Level-7-Musik (*Ohrwurmhausen*)
- `bgm_compost_cellar.ogg` / `.wav` — Musik im *Kompostkeller*
- `bgm_boss.ogg` / `.wav` — Bosskampf-Musik (alle Bosse)

---

1. Schriftart (`assets/fonts/`)

Das Spiel nutzt eine eigene gestochen scharfe 8×8-Pixel-Bitmap-Schrift mit voller Unterstützung für deutsche Umlaute (`Ä Ö Ü ä ö ü ß`).  
Optional kannst du eine eigene `.ttf`-Schriftart als `assets/fonts/retro.ttf` ablegen; standardmäßig wird die eingebaute Pixel-Schrift verwendet.
