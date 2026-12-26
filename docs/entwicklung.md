# blockstage: Entwicklung

## Bauen und prüfen

`typst` ab 0.15 und das lokale typstage 0.7.0 genügen. Installiert wird nichts, der Paketpfad liegt in `build/`.

```bash
bash scripts/beispiele.sh    # je Deck in examples/ .html, .pdf und -handout.pdf in build/
bash scripts/pruefen.sh      # alle Prüfungen, braucht Node ab 21 und Chrome
node scripts/readme.js       # übersetzt jedes Beispiel der README und erneuert die Bilder in docs/
bash scripts/build.sh        # nur nach Änderungen in rust/, braucht rustup
```

Liegt typstage woanders, nennt `TYPSTAGE=/pfad/zu/0.7.0` den Ort.

## Wie es gebaut ist

Blockst liest den Text und gibt einen Baum heraus. Eine kleine Maschine in Rust (WASM, rund 300 KB) führt ihn
aus: Typst ruft sie für das Standbild auf, der Browser für den Lauf. Papier und Folie können darum nicht
verschieden rechnen. Schleifen geben je Durchlauf ein Bild ab, 30 je Sekunde, wie in Scratch.

Die Umrisse zum Hervorheben stammen aus dem SVG von Blockst. Passt ihre Zahl nicht zum Baum, wird nichts
hervorgehoben.

In der Mediensteuerung meldet sich die Bühne über die Brücke als Medium an (`medium`, ab typstage 0.7.0), ein Schritt
ist ein Block. typstage schickt jeden Befehl an genau ein Fenster. Meist führt das Pult; lief das Programm aber schon,
bevor es aufging, führt der Saal. Er übernimmt vom Pult darum nur einen neuen Stand, nicht die Wiederholung eines alten.

Für die große Bühne wächst der Rahmen selbst auf die ganze Folie. typstage kennt das nicht; blockstage legt dafür ein
Stilblatt in die Seite und liest die Farbe der Folie aus ihrer ersten Fläche (`papier` in `assets/buehne-boot.js`).

### Warum keine vorhandene Lösung

Stand Dezember 2026:

| Lösung | Lizenz | Warum nicht |
|---|---|---|
| scratch-vm, scratch-editor | AGPL-3.0 | verträgt sich nicht mit MIT; Paket mit rund 25 bis 56 MB; liest nur .sb3 |
| TurboWarp/scratch-vm | MPL-2.0 | Lizenz ginge; für .sb3-Projekte samt Renderer gebaut, nicht für Text |
| leopard mit sb-edit | MIT | führt JavaScript-Klassen aus, die erst aus .sb3 übersetzt werden müssen |
| Scratch als WASM | | in einer kurzen Suche nichts Brauchbares gefunden |

Keine davon könnte beim Übersetzen in Typst das Standbild rechnen. Übernommen wurde kein fremder Code, bei
Calliope und micro:bit nur Schrift und Symbole der LED-Matrix (siehe Lizenz).

`model` aus typstage taugt nicht als Bühne: Es bewegt feste Formen auf vorberechneten Wegen und kennt weder
Eingaben noch Knöpfe. `embed` mit einem eigenen Rahmen kann beides.

## Was den beiden Paketen fehlt

**blockst**
1. Das SVG samt einer Kennung je Block herausgeben (etwa `data-line`). Heute wird es über eine `show`-Regel für
   Bilder abgefangen und seine Gestalt gedeutet. Das ist die brüchigste Stelle.
2. Zeilennummern des Quelltexts im Baum, damit Meldungen die Zeile nennen können.
3. Aufrufe eigener Blöcke ohne `call` erkennen, wenn die Definition im Text steht.
4. Eine Definition als eigenes Skript setzen, auch wenn sie nicht vorn steht.
5. Parameter im Rumpf rosa statt orange setzen.
6. Blockly und jwinf: »wiederhole solange <…>« ohne Auswahlfeld erkennen; »sonst falls« wie unter 8; »setze Farbe RGB (…)«;
   Aufgabenblöcke wie »hebe Murmel auf« farbig statt grau setzen.
7. Open Roberta: Nummern für die Blöcke im Baum wie bei den anderen Sprachen; dieselbe Alternativbeschreibung im Bild.
8. MakeCode: »spiele Ton … für … Schlag« und »runde« erkennen; Ereignisblöcke mit Abstand setzen.
9. Open Roberta: Motoren und Pins im Katalog. Funktionen sind in 50.

Unterwegs, als offene Pull-Requests bei Loewe1000/blockst: 47 (Projekte aus Scratch in der richtigen Sprache), 48 (»sonst
wenn« als Feld `else-ifs`), 49 (Wörter, die zwei Blöcke meinen), 50 (Projektdateien aus MakeCode und Open Roberta,
Funktionen, Arrays, weitere Blöcke für NEPO). blockstage kann das alles schon ausführen. Sobald ein Blockst damit
erschienen ist: die Einfuhr in `src/` und `examples/` anheben, den Fall »ansonsten wenn« in `tests/meldungen.sh` streichen und
die Hinweise auf 0.4.1 in README und Anleitung löschen. Bis dahin prüft `BLOCKST=/pfad/zu/preview/blockst/0.4.1
bash scripts/pruefen.sh` gegen eine lokale Fassung; ohne `BLOCKST` überspringen die Prüfungen, was 0.4.1 nicht liest.

**typstage**
1. Ein Rückweg vom Saal zum Pult für `bridge`-Rahmen.
2. Ein öffentlicher Name für „nur in Übersicht und Druck zeigen“. Heute wird `ts-model-still` mitbenutzt.
3. `bridge-job` sollte als Schritt zählen. Heute steht daneben ein unsichtbares `anim`.
4. Typst-Inhalt in einen Rahmen geben, damit Figuren auch in Typst gezeichnet werden können.
5. Das Farbschema der Rahmen am dunklen Pult festlegen. Sonst werden durchsichtige Rahmen dort weiß.
6. Eigene Knöpfe am Pult. Ein Rahmen meldet sie an (`{typstage: 1, knoepfe: [{id, titel, bild, an}]}`), das Pult
   zeigt sie in seiner Leiste, solange die Folie da ist, und schickt den Druck zurück (`{typstage: 1, knopf: id}`).
   Dann braucht es weder Zeigermodus noch kleine Knöpfe in der Vorschau, und der Stift bleibt in der Hand.
7. Eine Datei, die mehrere Rahmen gemeinsam nutzen, damit die Maschine nur einmal im Deck liegt.
8. Ein Rahmen darf die ganze Folie verlangen und erfährt ihre Farbe. Heute greift die große Bühne dafür in die Seite.
