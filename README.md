# blockstage

Scratch-Programme, die auf der Folie laufen: links die Blöcke, gesetzt mit
[blockst](https://github.com/Loewe1000/blockst), rechts eine Bühne, auf der dasselbe Programm läuft.
Ebenso MakeCode auf einem gezeichneten Calliope mini oder micro:bit, Open Roberta auf dem Calliope mini, und
Roboter und Schildkröte mit den Blöcken des Jugendwettbewerbs Informatik.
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
bash scripts/beispiele.sh    # je Deck in examples/ .html, .pdf und -handout.pdf in build/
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
| `calliope-stage(code, ..)` | MakeCode-Blöcke und Calliope mini auf der Folie |
| `calliope-still`, `calliope-result` | dasselbe als Bild und als Daten (LEDs, RGB, Ton, Variablen) |
| `microbit-stage`, `microbit-still`, `microbit-result` | MakeCode auf dem micro:bit |
| `roberta-stage`, `roberta-still`, `roberta-result` | Open Roberta (NEPO) auf dem Calliope mini |
| `robot-stage`, `robot-still`, `robot-result` | Roboter im Gitter, Blöcke des Jugendwettbewerbs |
| `turtle-stage`, `turtle-still`, `turtle-result` | Schildkröte mit Stift, Blöcke des Jugendwettbewerbs |
| `actor(name, code: .., figure: .., x: .., y: ..)` | weitere Figur mit eigenem Programm |
| `costume(read("schiff.svg"), width: 48)` | eigenes Kostüm aus SVG, PNG, JPEG, GIF oder WebP |

Wichtige Angaben für `scratch-stage`:

| Angabe | Bedeutung |
|---|---|
| `language` | Sprache der Blöcke, `"de"` und `"en"` sind geprüft |
| `figure`, `figure-name`, `x`, `y`, `direction`, `size` | Hauptfigur; eingebaut sind `arrow`, `beetle`, `beetle2`, `ball`, `paddle`, `box`, `turtle` |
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
- **Mit der Mediensteuerung:** typstage behandelt die Bühne wie einen Film. `k` startet und hält an, `l` geht einen
  Block vor, `j` einen zurück, im Saal wie am Pult und dort auch mit den drei Knöpfen neben der Folie, ohne Zeiger.
  In der Zeitleiste des Blatts »Medien« sind zehn Sekunden ein Block. Bei zwei Bühnen auf einer Folie gelten die
  Tasten beiden. Benutzt das laufende Programm selbst eine dieser Tasten, gehört sie ihm, solange die Bühne den Fokus hat.
- Ist jedes Skript zu Ende, ist kein Block mehr umrandet, auch wenn das Programm noch auf Tasten horcht.
- Beim Verlassen der Folie hält das Programm an.

## Calliope mini

```typ
#calliope-stage(language: "de", start: 2, ```
wenn Knopf [A v] geklickt
  ändere [Punkte v] um (1)
  zeige Zahl (Punkte)
ende
```)
```

Der Text ist der von Blocksts `makecode`. Start, Tempo, Einzelschritt, `still`, `seed`, `variables` und
`monitors` sind wie bei Scratch. Neu sind:

| Angabe | Bedeutung |
|---|---|
| `sensors` | Anfangswerte der Fühler: `temperature`, `light`, `sound`, `x`, `y`, `z`, etwa `(light: 40)` |
| `press` | Eingaben vor dem Bild auf Papier: `((1, "A"), (2, "shake"), (3, (light: 200)))`, Zeit in Sekunden |

- Die Knöpfe A und B und die Kontakte P0 bis P3 lassen sich anklicken, A und B auch mit den Tasten `a` und `b`.
  Wie am Gerät zählt ein Druck beim Loslassen. Bewegungen und Fühler, die das Programm benutzt, stehen als Knopf
  und Regler unter dem Calliope.
- Geht: LED-Matrix, Laufschrift, Symbole, Pfeile, Säulendiagramm, RGB-LEDs, Töne und Melodien, Pausen, alle
  Schleifen, Bedingungen, Variablen, Rechnen, Texte, Schütteln und Neigen, Temperatur, Licht, Lautstärke,
  Beschleunigung.
- Geht nicht: Funk, Motoren, Servos, Grove-Sensoren, Funktionen, Listen, »abbrechen«, »ansonsten wenn«.
- Wer das Gerät schüttelt oder neigt, sieht es sich bewegen.
- Töne laufen nach der Uhr, auch wenn die Blöcke langsam oder einzeln drankommen.
- Der Ton kommt nur aus dem Fenster für den Beamer, nicht vom Pult. Der Browser gibt ihn frei, sobald dort einmal
  geklickt oder eine Taste gedrückt wurde.
- Anzeigedauer von Symbolen, Text und Zahlen folgt der Quelle von MakeCode. Am echten Gerät ist sie nicht
  nachgemessen. Eine Note der Melodie dauert einen Schlag. RGB-LEDs zeigen drei gleiche Lampen wie der
  Calliope mini 3.
- Umlaute erscheinen in der Laufschrift als Fragezeichen, weil die Schrift des Geräts sie nicht enthält.

## micro:bit

`microbit-stage` nimmt denselben Text wie `calliope-stage` und dieselben Angaben. Unterschiede:

- Dazu kommt das berührbare Logo mit »wenn Logo [gedrückt v]« und »Logo ist gedrückt«; andere Arten der Berührung
  nicht.
- Es gibt P0 bis P2 und keine RGB-LEDs.
- `sensors` kennt auch `compass` (0 bis 359), auf beiden Geräten.

## Open Roberta

```typ
#roberta-stage(start: 2, ```
Start
Wiederhole unendlich oft
  wenn Taste A gedrückt?
    Zeige Bild Herz
  sonst
    Lösche Bildschirm
  Ende
Ende
```)
```

Der Text ist der von Blocksts `nepo` für die Plattform `calliope`. `sensors`, `press` und alles Übrige sind wie beim
Calliope, Licht und Lautstärke gehen aber von 0 bis 100 Prozent.

- Die Einrückung zählt: Was in einer Schleife oder einem »wenn« steht, muss eingerückt sein. Sonst setzt Blockst es
  darunter, und so läuft es auch.
- Ein Programm fragt seine Tasten in der Schleife ab, statt auf ein Ereignis zu warten. Schaut die Klasse langsam
  zu, bleibt ein kurzer Klick darum zwei Blöcke lang gedrückt. Ist das Programm angehalten, bleibt die Taste unten,
  bis man sie noch einmal anklickt oder weiterlaufen lässt.
- Geht: Bilder, Animation, Text und Zeichen, eine RGB-LED, Noten C4 bis H4, Tasten, Pins, Lage, Kompass, Lautstärke,
  Licht, Temperatur, Beschleunigung, Zeitgeber, alle Schleifen, Warten, Variablen, Rechnen, Zufall.
- Geht nicht: Funk, Listen, Grove-Sensoren, Funktionen, »sonst wenn«. Unbekannten Text meldet Blockst selbst, auf
  Englisch und mit Zeilennummer.
- Anzeigedauern und Notenlängen sind am echten Gerät nicht nachgemessen.

## Roboter und Schildkröte

```typ
#robot-stage(start: 2, field: ```
>..##
##..Z
```, ```
Roboter-Programm
gehe
gehe
drehe nach rechts
gehe
drehe nach links
gehe
gehe
```)
```

`field` ist der Plan des Gitters, ein Zeichen je Feld:

| Zeichen | Feld |
|---|---|
| `.` `#` | frei, Hindernis |
| `>` `v` `<` `^` | Roboter mit Blickrichtung |
| `Z` | Ziel |
| `o` `B` | Objekt, Behälter dafür |
| `K` `x` `*` | Kiste zum Schieben, Platz dafür, Kiste auf ihrem Platz |
| `0` bis `9`, `T` | Zahl zum Lesen, leere Tafel zum Beschreiben |

- **Wann ist es geschafft?** Das folgt aus dem Plan: Ziel erreicht, alle Objekte aufgehoben oder im Behälter, alle
  Kisten auf ihrem Platz. Das Ergebnis steht am Ende unter dem Gitter. Läuft der Roboter gegen ein Hindernis oder
  aus dem Gitter, hält das Programm an und die Bühne sagt, warum.
- **Eigene Blocknamen:** Im Wettbewerb heißen Befehle je Aufgabe anders. »hebe … auf«, »sammle … ein«, »nimm …«,
  »lege … ab« und »schiebe …« versteht die Bühne so. Für andere sagt `commands`, was sie tun, etwa
  `commands: ("hüpfe weiter": "forward", "auf Muschel": "on-object")`. Blöcke, die Blockst nicht kennt, setzt es grau.
- **Schildkröte:** Sie beginnt in der Mitte, schaut nach oben und hat den Stift unten. `step` ist die Länge eines
  Schritts, die Bühne ist 480 breit und 360 hoch. `x`, `y`, `direction`, `figure`, `size` und `position` sind wie bei
  Scratch.
- Unterprogramme: `um [name v]` … `ende` beschreibt eins, `name ::funktionen` ruft es auf.
- Schleifen mit Bedingung brauchen das Auswahlfeld: »wiederhole [solange v] <…>« oder »wiederhole [bis v] <…>«.
- »mache« nicht mitschreiben, das setzt Blockst selbst.
- Geht nicht: springen und Plattformen, Laser, Listen, Textblöcke, Eingabewert, Funktionen mit Rückgabe, »sonst
  falls«. Die Blöcke gibt es nur auf Deutsch.

## Was geht und was nicht (Scratch)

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

Blockst liest den Text und gibt einen Baum heraus. Eine kleine Maschine in Rust (WASM, rund 300 KB) führt ihn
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
6. Blockly und jwinf: »wiederhole solange <…>« ohne Auswahlfeld und »sonst falls« erkennen; »setze Farbe RGB (…)«;
   Aufgabenblöcke wie »hebe Murmel auf« farbig statt grau setzen.
7. Open Roberta: Nummern für die Blöcke im Baum wie bei den anderen Sprachen; dieselbe Alternativbeschreibung im Bild.
8. MakeCode: »ansonsten wenn«, »spiele Ton … für … Schlag« und »runde« erkennen; Ereignisblöcke mit Abstand setzen.

**typstage**
1. Ein Rückweg vom Saal zum Pult für `bridge`-Rahmen.
2. Ein öffentlicher Name für „nur in Übersicht und Druck zeigen“. Heute wird `ts-model-still` mitbenutzt.
3. `bridge-job` sollte als Schritt zählen. Heute steht daneben ein unsichtbares `anim`.
4. Typst-Inhalt in einen Rahmen geben, damit Figuren auch in Typst gezeichnet werden können.
5. Das Farbschema der Rahmen am dunklen Pult festlegen. Sonst werden durchsichtige Rahmen dort weiß.
6. Eigene Knöpfe am Pult. Ein Rahmen meldet sie an (`{typstage: 1, knoepfe: [{id, titel, bild, an}]}`), das Pult
   zeigt sie in seiner Leiste, solange die Folie da ist, und schickt den Druck zurück (`{typstage: 1, knopf: id}`).
   Dann braucht es weder Zeigermodus noch kleine Knöpfe in der Vorschau, und der Stift bleibt in der Hand.
7. Ein eingebettetes Dokument in der Mediensteuerung. Heute steht dafür ein leerer `video` neben der Bühne, dem sie
   ihren Lauf leiht (`leiheFilm` in `assets/buehne-boot.js`). Sauberer wäre eine Anmeldung über die Brücke mit
   eigener Sprungweite, damit statt »10 s« ein Block dasteht.
8. Eine Datei, die mehrere Rahmen gemeinsam nutzen, damit die Maschine nur einmal im Deck liegt.

## Lizenz

MIT. Die Figuren sind eigens gezeichnet. Scratch ist eine Marke der Scratch Foundation; dieses Paket steht in
keiner Verbindung zu ihr.

Schrift und Symbole der LED-Matrix stammen aus microbit-dal und pxt-calliope, beide MIT; die Texte stehen in
`LICENSE-THIRD-PARTY`. Beide Geräte sind eigens und vereinfacht gezeichnet, ohne ihre Logos. Calliope mini, micro:bit,
MakeCode und Open Roberta gehören der Calliope gGmbH, der Micro:bit Educational Foundation, Microsoft und
Fraunhofer; auch zu ihnen besteht keine Verbindung.

Gitter, Roboter, Kisten und Schildkröte stammen nicht aus dem Jugendwettbewerb Informatik, und das Paket gehört
nicht zu ihm. Die Aufgaben in `examples/jwinf.typ` sind selbst erfunden.
