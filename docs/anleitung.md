# blockstage: Anleitung

Die ausführliche Fassung auf Deutsch. Kurz und auf Englisch steht alles in der [README](../README.md),
der Aufbau und die Prüfungen in [entwicklung.md](entwicklung.md).

Alle Beispiele gehören in ein Deck mit diesem Kopf:

```typ no-run
#import "@preview/typstage:0.7.0": *
#import "@preview/blockstage:0.1.0": *
#show: presentation.with(title: [Mein Deck])
```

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
| `sb3-stage`, `sb3-still` | ein ganzes Scratch-Projekt aus der Datei `.sb3` |
| `sb3-figure(projekt, sprite: "Käfer")` | eine Figur daraus für das eigene Programm |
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
| `zoom` | was auf welchem Schritt groß zu sehen ist, siehe »Lange Programme« und »Große Bühne« |
| `still` | Bild auf Papier: `auto` (Ende, bei endlosen Programmen nach 4 s), Sekunden oder `(blocks: 12)` |
| `seed` | fester Startwert für Zufallszahlen |
| `speed` | `"slow"`, `"medium"` (Block für Block) oder `"full"` (wie Scratch); `auto` nimmt für kurze Programme `"medium"`, für lange, endlose und gesteuerte `"full"` |
| `position` | `true` zeigt x, y und Richtung der Figur auf der Bühne |
| `variables`, `monitors` | Startwerte und angezeigte Variablen und Listen |
| `local` | Variablen, die jede Figur und jeder Klon für sich hat |
| `backdrops` | Bühnenbild aus `costume(..)` oder eine Liste davon |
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
- **Mit der Mediensteuerung:** `k` startet und hält an, `l` geht einen Block vor, `j` einen zurück, im Saal wie am
  Pult und dort auch mit den drei Knöpfen neben der Folie, ohne Zeiger. Im Blatt »Medien« steht, der wievielte Block
  dran ist. War ein Programm einmal zu Ende, lässt es sich dort auch mit der Leiste auf einen Block stellen. Bei zwei
  Bühnen auf einer Folie gelten die Tasten beiden. Benutzt das laufende Programm selbst eine dieser Tasten, gehört sie
  ihm, solange die Bühne den Fokus hat.
- Wird der Beamer schwarz, hält das Programm an. Wird es wieder hell, läuft es weiter.
- Geht das Pult erst auf, wenn ein Programm schon läuft, läuft es im Saal weiter. Die Knöpfe am Pult bedienen es,
  die Vorschau dort bleibt aber stehen, bis jemand in ihr etwas anklickt. Dann beginnt der Lauf des Pults.
- Ist jedes Skript zu Ende, ist kein Block mehr umrandet, auch wenn das Programm noch auf Tasten horcht.
- Beim Verlassen der Folie hält das Programm an.

## Lange Programme

```typ ignore
#scratch-stage(zoom: ((2, 1), (3, "4-9"), (4, "follow"), (5, auto)), programm)
```

`zoom` sind Paare aus Folienschritt und Ziel: `2` ist das zweite Skript, `"4-9"` sind die Blöcke 4 bis 9 und `"7"`
ist einer, von oben nach unten gezählt. `"follow"` fährt mit dem laufenden Block mit, `auto` zeigt alles. Ein Klick
auf einen Block holt sein Skript heran, der nächste zeigt wieder alles; herangeholt lassen sich die Blöcke mit der Maus
verschieben. Was am Pult herangeholt wird, folgt im Saal. Auf Papier steht immer das ganze Programm.

## Große Bühne

```typ ignore
#scratch-stage(start: 2, zoom: ((2, "stage"), (3, auto)), spiel)
```

Mit `"stage"` füllt die Bühne die Folie, so groß es geht; die Knöpfe bleiben darunter. Blöcke und Titel sind so lange
zugedeckt. Dasselbe macht der letzte Knopf unter der Bühne, und noch einmal gedrückt macht er sie wieder klein. Das geht
bei jeder Bühne, auch bei Geräten, Roboter und Schildkröte, und mitten im Lauf. Am Pult gedrückt, wächst sie auch im
Saal. Auf dem Tablet blättert Wischen, ebenso ein Tipp neben die Bühne, links zurück und rechts weiter. Läuft ein
Programm, das auf den Mauszeiger hört, gehört der Finger auf der Bühne dem Programm. `zoom: "stage"` allein zeigt sie vom Aufruf der Folie an groß. Auf Papier bleibt sie neben den Blöcken.

## Projektdateien

Das alles braucht ein Blockst nach 0.4.5; mit 0.4.1 meldet sich eine unbekannte Funktion oder ein grauer Block.

```typ ignore
#sb3-stage(read("spiel.sb3", encoding: none), language: "de", sprite: "Käfer", scripts: (1, 3))
```

- **Scratch:** Das ganze Projekt läuft, mit Figuren, Kostümen, Bühnenbildern und Startwerten. Links stehen nur die Skripte
  der Figur `sprite`, mit `scripts` auch davon nur einige. Klänge fallen weg.
- **MakeCode:** `makecode-project` aus Blockst liest die gespeicherte Datei `.hex` oder `.mkcd` und gibt Text zurück.
- **Open Roberta:** `nepo-project` liest das exportierte `.xml`.

```typ ignore
#import "@preview/blockst:…": makecode-project, nepo-project
#let p = makecode-project(read("projekt.hex", encoding: none))
#calliope-stage(p.scripts.join("\n\n"), language: "de")   // alle Skripte
#calliope-stage(p.scripts.at(1), language: "de")          // nur das zweite

#let r = nepo-project(read("programm.xml"))
#roberta-stage(r.scripts.first())
```

`p.unknown` nennt die Blöcke, die Blockst nicht kennt, etwa aus Erweiterungen. Sie stehen grau im Bild; laufen soll das
Programm trotzdem mit `unsupported: "skip"`.

## Calliope mini

````typ ignore
#calliope-stage(language: "de", start: 2, ```
wenn Knopf [A v] geklickt
  ändere [Punkte v] um (1)
  zeige Zahl (Punkte)
ende
```)
````

Der Text ist der von Blocksts `makecode`. Start, Tempo, Einzelschritt, `still`, `seed`, `variables` und
`monitors` sind wie bei Scratch. Neu sind:

| Angabe | Bedeutung |
|---|---|
| `sensors` | Anfangswerte der Fühler: `temperature`, `light`, `sound`, `x`, `y`, `z`, etwa `(light: 40)` |
| `press` | Eingaben vor dem Bild auf Papier: `((1, "A"), (2, "shake"), (3, (light: 200)))`, Zeit in Sekunden |

- Die Knöpfe A und B und die Kontakte P0 bis P3 lassen sich anklicken, A und B auch mit den Tasten `a` und `b`.
  Wie am Gerät zählt ein Druck beim Loslassen. Bewegungen und Fühler, die das Programm benutzt, stehen als Knopf
  und Regler unter dem Calliope.
- Arrays beginnen wie in MakeCode bei 0. Sie entstehen mit `setze [liste v] auf (leeres Array)` und
  `(liste) füge Wert (5) am Ende hinzu`; Startwerte gehen über `variables: (liste: (3, 1, 4))`.
- Geht: LED-Matrix, Laufschrift, Symbole, Pfeile, Säulendiagramm, RGB-LEDs, Töne und Melodien, Pausen, alle
  Schleifen samt »abbrechen« und »fortsetzen«, Bedingungen, Variablen, Arrays, Rechnen, Texte, Schütteln und Neigen, Temperatur, Licht, Lautstärke,
  Beschleunigung.
- Geht nicht: Funk, Motoren, Servos, Grove-Sensoren. »ansonsten wenn«, `Array von (1) (2)` und Funktionen
  (`Funktion tuWas (zahl)` … `ende`, `Aufruf tuWas (5)`) kann Blockst 0.4.1 noch nicht setzen;
  statt »ansonsten wenn« im »ansonsten« ein neues »wenn« beginnen.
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

````typ ignore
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
````

Der Text ist der von Blocksts `nepo` für die Plattform `calliope`. `sensors`, `press` und alles Übrige sind wie beim
Calliope, Licht und Lautstärke gehen aber von 0 bis 100 Prozent.

- Die Einrückung zählt: Was in einer Schleife oder einem »wenn« steht, muss eingerückt sein. Sonst setzt Blockst es
  darunter, und so läuft es auch.
- Ein Programm fragt seine Tasten in der Schleife ab, statt auf ein Ereignis zu warten. Schaut die Klasse langsam
  zu, bleibt ein kurzer Klick darum zwei Blöcke lang gedrückt. Ist das Programm angehalten, bleibt die Taste unten,
  bis man sie noch einmal anklickt oder weiterlaufen lässt.
- Geht: Bilder, Animation, Text und Zeichen, eine RGB-LED, Noten, Tasten, Pins, Lage, Kompass, Lautstärke,
  Licht, Temperatur, Beschleunigung, Zeitgeber, alle Schleifen, Warten, Variablen, Listen, Rechnen, Zufall. Mit einem Blockst nach 0.4.5 auch »sonst wenn«,
  »Für Wert … aus der Liste«, Abbrechen, Rest, Wurzel, Winkel, Runden, »Erstelle Text aus«, einzelne LEDs und Töne.
- Funktionen (ab dem nächsten Blockst): `Funktion quadrat`, darunter eingerückt die Parameter als
  `Variable seite : Zahl` und der Rumpf, am Ende `gib zurück seite × seite`. Aufruf `quadrat(3)`, ohne Ergebnis
  `blinken()`. Früher hinaus geht es mit `wenn … gib zurück …`. Eine Funktion darf sich selbst aufrufen. Listen
  gehen als Parameter, nicht als Ergebnis. Markiert ist beim Aufruf erst der Block, dann das Innere der Funktion,
  bei »gib zurück« die ganze Funktion und danach wieder der Block, der das Ergebnis braucht.
- Geht nicht: Funk, Motoren, Grove-Sensoren. Unbekannten Text meldet Blockst selbst, auf
  Englisch und mit Zeilennummer.
- Anzeigedauern und Notenlängen sind am echten Gerät nicht nachgemessen.

## Roboter und Schildkröte

````typ ignore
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
````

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
eigene Blöcke mit Eingaben, mehrere Skripte und Figuren zugleich, Klone, Listen, Ebenen, Bühnenbilder,
Farben und Figuren berühren nach dem genauen Umriss, Mauszeiger, Grafikeffekte (Farbe, Helligkeit, Durchsichtigkeit).
Folgt eine Figur dem Mauszeiger, braucht das Pult dafür den Zeiger (`m`).

Geht nicht: Klänge, Musik, Video, Ziehen mit der Maus, die übrigen Grafikeffekte. Diese Blöcke und
Tippfehler melden sich beim Übersetzen mit Blocknummer und Begründung.

- **Klone:** höchstens 300 zugleich, wie in Scratch. Eine Variable gilt für alle Figuren; soll jeder Klon seine eigene
  haben, gehört ihr Name in `local: ("tempo",)`.
- **Listen:** Startwerte stehen bei den Variablen, `variables: (Zahlen: (3, 1, 4))`. Die Bühne zeigt sechs Einträge rund um
  den zuletzt geänderten.
- **Bühnenbilder:** `backdrops: (costume(read("tag.svg"), name: "Tag"), costume(read("nacht.svg"), name: "Nacht"))`.
- Berühren rechnet mit dem genauen Umriss, beim eingebauten Ball mit einem Kreis.
- Den Aufruf eines eigenen Blocks mit `call Vieleck (5)` schreiben, auch auf Deutsch. Ohne `call` läuft er
  ebenfalls, Blockst setzt ihn aber grau. Eine Definition gehört an den Anfang, sonst hängt Blockst sie an das
  Skript davor.
- **Pult und Saal:** Das Pult schickt Startwert, Eingaben und Rechenschritt, der Saal rechnet nach und zeigt
  dasselbe. Den Rückweg gibt es nicht: Was jemand im Saalfenster anklickt, sieht das Pult nicht. Bis zum nächsten
  Start oder Befehl am Pult laufen beide dann getrennt. Schweigt das Pult mitten im Lauf länger als eine Sekunde, etwa weil
  sein Fenster verdeckt ist, läuft der Saal allein weiter.
- Jede Bühne vergrößert die HTML-Datei um rund 0,4 MB, weil sie die Maschine mitbringt.
- Geprüft in Chrome. Safari und Firefox sind nicht geprüft.
