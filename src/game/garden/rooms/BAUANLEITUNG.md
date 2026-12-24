# Eigene Räume für „Jakobs Garten“

Jeder Raum ist eine Textdatei. Ändern, speichern, im Raum `F5` drücken, weiterspielen
(mit `cargo run` aus dem Projektordner).

## Aufbau

```text
title: NAME DES RAUMS
hint: 4, 11, TEXT IM RAUM
map:
(22 Zeilen, alle gleich breit)
```

`hint:` steht beliebig oft vor `map:`, als Spalte, Zeile, Text. `{T}` wird durch die Wurftaste ersetzt.
`mole: 1.6` (freiwillig) macht den Maulwurf dieses Raums schneller, 1 ist das übliche Tempo.
Spalten und Zeilen zählen ab 0, Fehlermeldungen im Spiel dagegen ab 1 (erste Kartenzeile = 1).

| Zeichen | Bedeutung |
| --- | --- |
| `.` | Luft |
| `#` | Erde |
| `:` | lockere Erde, nur das Vorderteil gräbt sie weg |
| `^` | Dornen, tödlich für Jakob, harmlos für das Hinterteil |
| `=` | Kruste, trägt beide Hälften, bricht aber unter dem ganzen Jakob |
| `~` | Wasser, tödlich für Jakob, das Hinterteil schwimmt darauf als Floß |
| `p` | Hüpfpilz, zwei nebeneinander sehen am besten aus |
| `w` | Pusteblume, zwei nebeneinander, ihr Wind hebt nur die Hälften |
| `S` / `X` | Start / Ausgang (beide Pflicht) |
| `c` | Leuchtpilz (Checkpoint) |
| `o` | Tautropfen |
| `k` | Käfer |
| `a` / `b` | Schalter, mehrere nebeneinander ergeben einen breiten |
| `A` / `B` | passendes Tor, mehrere übereinander ergeben ein hohes |
| `M` | Maulwurfjagd (Position egal) |

## Maße in Kacheln (gemessen)

| Bewegung | Höhe | Weite auf ebenem Boden |
| --- | --- | --- |
| Sprung, ganzer Jakob | 3,3 | 4,7 |
| Sprung, nur Vorderteil | 3,3 | 6,4 |
| Sprung vom Hinterteil | 6,1 | 8,3 |
| Wurf flach | 1,7 | landet bei 5,5, rutscht bis 6,4 |
| Wurf steil | 6,5 | landet bei 6,9, rutscht bis 7,2 |

- Der Hüpfpilz wirft den ganzen Jakob 5,7 Kacheln hoch, das Vorderteil 9 und das Hinterteil 8,5
  (über dem Boden neben dem Pilz gemessen).
- Der Wind der Pusteblume reicht 10 Kacheln hoch (ihre eigene mitgezählt) oder bis zur ersten
  Decke. Das Vorderteil schwebt oben und kommt auf Stufen bis 9 Kacheln direkt neben der Blume.
  Auf ihr fallen gelassen, wird das Hinterteil zum Aufzug, von oben reicht der Federsprung noch
  6 Kacheln weiter. Steil in den Wind geworfen, fliegt es bis unter die Decke.
- Ein Floß treibt leer 1,2 Kacheln pro Sekunde nach rechts, mit Jakob an Bord 3,6. Es passt unter
  Blöcken hindurch, die eine Kachel über dem Wasser hängen, Jakob nicht.
- Zerbrochene Kruste ist nach einem Tod wieder heil.
- Stufen bis 3 Kacheln schafft jeder, 4 bis 6 nur mit dem Hinterteil als Feder.
- Durch 1 Kachel hohe Gänge passt nur das Vorderteil.
- Käfer riechen das Hinterteil bis 9 Kacheln weit auf gleicher Höhe und kauen 4 Sekunden
  (Leicht 5,6, Schwer 3,2).
- Käfer laufen ohne Köder nur 3 Kacheln um ihren Startpunkt.
- Vor jedem Leuchtpilz muss der ganze Jakob Platz haben (2 Kacheln hoch und breit).

## Einen neuen Raum hinzufügen

1. Datei in diesem Ordner anlegen, zum Beispiel `mein_raum.txt`. Beginnt der Name mit einer
   Zahl, muss sie zur Position im Spiel passen.
2. In `../room.rs` bei `ROOM_SOURCES` eine Zeile ergänzen und die Zahl davor um 1 erhöhen.
3. `cargo test` ausführen. Geprüft wird, ob die Karte gültig ist, kein Weg ohne Teilen zum
   Ausgang führt und alle Tautropfen erreichbar sind. Ob der Raum lösbar ist, zeigt nur Spielen
   oder ein eigener Bot-Test wie in `../tests.rs`.
   Testmeldungen zählen Räume ab 0: `room 7 needs no split` meint den achten Raum der Liste.

Neue Räume gehören ans Ende der Liste, sonst passen die gespeicherten Rekorde nicht mehr.
