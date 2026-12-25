# blockstage

Scratch-Programme, die auf der Folie laufen: links die Blöcke, gesetzt mit
[blockst](https://github.com/Loewe1000/blockst), rechts eine Bühne, auf der dasselbe Programm läuft.
Für Decks mit [typstage](https://github.com/Loewe1000/typstage). Erster Prototyp.

```typ
#import "@preview/typstage:0.6.0": *
#import "@preview/blockstage:0.1.0": scratch-stage
#show: presentation.with(title: [Schleifen])

== Ein Quadrat
#scratch-stage(language: "de", figure: "beetle", start: 2, ```
Wenn die grüne Flagge angeklickt
schalte Stift ein
wiederhole (4) mal
  gehe (100) er Schritt
  drehe dich nach rechts um (90) Grad
  warte (0.5) Sekunden
ende
```)
```

Im HTML läuft das Programm ab Schritt 2. Im PDF und im Handout steht der Endzustand.

## Ausprobieren

`typst` ab 0.15 und das lokale typstage 0.6.0 genügen. Installiert wird nichts, der Paketpfad liegt in `build/`.

```bash
bash scripts/beispiele.sh    # build/informatik.html, .pdf und -handout.pdf
bash scripts/pruefen.sh      # alle Prüfungen, braucht Node ab 21 und Chrome
bash scripts/build.sh        # nur nach Änderungen in rust/, braucht rustup
```

Liegt typstage woanders, nennt `TYPSTAGE=/pfad/zu/0.6.0` den Ort.

## Funktionen

| Funktion | Zweck |
|---|---|
| `scratch-stage(code, ..)` | Blöcke und Bühne auf der Folie |
| `scratch-still(code, width: ..)` | nur das Standbild, etwa für ein Arbeitsblatt |
| `scratch-result(code, ..)` | Endzustand als Daten (Ort, Variablen, Spur), braucht `context` |
| `actor(name, code: .., figure: .., x: .., y: ..)` | weitere Figur mit eigenem Programm |
| `costume(read("schiff.svg"), width: 48)` | eigenes Kostüm aus SVG, PNG, JPEG, GIF oder WebP |

Wichtige Angaben für `scratch-stage`:

| Angabe | Bedeutung |
|---|---|
| `language` | Sprache der Blöcke, `"de"` und `"en"` sind geprüft |
| `figure`, `figure-name`, `x`, `y`, `direction`, `size` | Hauptfigur; eingebaut sind `arrow`, `beetle`, `beetle2`, `ball`, `paddle`, `box` |
| `start` | Folienschritt, auf dem das Programm von selbst losläuft |
| `steps` | weitere Aufträge, etwa `((2, "step"), (3, "resume"))`; auch `"start"`, `"stop"`, `"pause"` |
| `still` | Bild auf Papier: `auto` (Ende, bei endlosen Programmen nach 4 s), Sekunden oder `(blocks: 12)` |
| `seed` | fester Startwert für Zufallszahlen |
| `speed` | `"slow"`, `"medium"` (Block für Block) oder `"full"` (wie Scratch); `auto` nimmt für kurze Programme `"medium"`, für lange, endlose und gesteuerte `"full"` |
| `position` | `true` zeigt x, y und Richtung der Figur auf der Bühne |
| `variables`, `monitors` | Startwerte und angezeigte Variablen |
| `height`, `stage-width` | Größe; mehrere Skripte stehen nebeneinander, wenn sie so größer werden |
| `unsupported` | `"error"` oder `"skip"` |
| `name` | nur nötig bei zwei Bühnen auf einer Folie |

Die vollständige Liste steht über `scratch-stage` in `src/buehne.typ`.

## Bedienung

- Knöpfe: Start (danach Pause und Weiter), ein Block zurück, ein Block weiter, zurück zum Anfang.
- Tempo, eine bis drei Pfeilspitzen: langsam und mittel führen Block für Block aus. Der Block ist umrandet,
  Wartezeiten entfallen dabei. Schnell ist das Tempo von Scratch.
- Im Fuß einer Schleife steht, der wievielte Durchlauf gerade läuft.
- Solange ein Programm läuft und die Bühne den Fokus hat, gehören ihr die Tasten, die es benutzt. Alle anderen
  blättern wie sonst. `Esc` gibt auch die übrigen zurück, ein Klick auf die Bühne holt sie wieder. Endet ein
  Programm, blättern seine Tasten noch 1,5 Sekunden lang nicht.
- **Vom Pult aus:** In der Sprecheransicht mit `m` den Zeiger wählen, dann lassen sich die Knöpfe in der Vorschau
  mit der Maus bedienen, und der Beamer zeigt dasselbe. Mit dem Stift, der anfangs gewählt ist, malt ein Klick.
  `start` und `steps` laufen auch ohne Zeiger über das gewöhnliche Weiterblättern.
- Beim Verlassen der Folie hält das Programm an.

## Was geht und was nicht

Geht: Bewegung, Drehen, Position, Rand und Abprallen, Stift und Stempel, sagen und denken, Kostüme, Größe,
warten, Schleifen, Bedingungen, Nachrichten, Tasten, Maus, fragen, Stoppuhr, Variablen, Operatoren, Zufall,
eigene Blöcke mit Eingaben, mehrere Skripte und Figuren zugleich.

Geht nicht: Listen, Klone, Klänge, Bühnenbilder, Grafikeffekte, Farben berühren, Ebenen. Diese Blöcke und
Tippfehler melden sich beim Übersetzen mit Blocknummer und Begründung.

- Berühren rechnet mit Rechteck oder Kreis, nicht mit der genauen Kontur.
- Den Aufruf eines eigenen Blocks mit `call Vieleck (5)` schreiben, auch auf Deutsch. Ohne `call` läuft er
  ebenfalls, Blockst setzt ihn aber grau. Eine Definition gehört an den Anfang, sonst hängt Blockst sie an das
  Skript davor.
- **Pult und Saal:** Das Pult schickt Startwert, Eingaben und Rechenschritt, der Saal rechnet nach und zeigt
  dasselbe. Den Rückweg gibt es nicht: Was jemand im Saalfenster anklickt, sieht das Pult nicht. Bis zum nächsten
  Start am Pult laufen beide dann getrennt. Schweigt das Pult mitten im Lauf länger als eine Sekunde, etwa weil
  sein Fenster verdeckt ist, läuft der Saal allein weiter.
- Jede Bühne vergrößert die HTML-Datei um rund 0,4 MB, weil sie die Maschine mitbringt.
- Geprüft in Chrome. Safari und Firefox sind nicht geprüft.

## Wie es gebaut ist

Blockst liest den Text und gibt einen Baum heraus. Eine kleine Maschine in Rust (WASM, rund 200 KB) führt ihn
aus: Typst ruft sie für das Standbild auf, der Browser für den Lauf. Papier und Folie können darum nicht
verschieden rechnen. Schleifen geben je Durchlauf ein Bild ab, 30 je Sekunde, wie in Scratch.

Die Umrisse zum Hervorheben stammen aus dem SVG von Blockst. Passt ihre Zahl nicht zum Baum, wird nichts
hervorgehoben.

### Warum keine vorhandene Lösung

Stand Dezember 2026:

| Lösung | Lizenz | Warum nicht |
|---|---|---|
| scratch-vm, scratch-editor | AGPL-3.0 | verträgt sich nicht mit MIT; Paket mit rund 25 bis 56 MB; erwartet .sb3 |
| TurboWarp/scratch-vm | MPL-2.0 | Lizenz ginge; für .sb3-Projekte samt Renderer gebaut, nicht für Text |
| leopard mit sb-edit | MIT | führt JavaScript-Klassen aus, die erst aus .sb3 übersetzt werden müssen |
| Scratch als WASM | | in einer kurzen Suche nichts Brauchbares gefunden |

Keine davon könnte beim Übersetzen in Typst das Standbild rechnen. Übernommen wurde kein fremder Code.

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

## Lizenz

MIT. Die Figuren sind eigens gezeichnet. Scratch ist eine Marke der Scratch Foundation; dieses Paket steht in
keiner Verbindung zu ihr.
