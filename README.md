# blockstage

**Block programs that run on your slides: the blocks on the left, the stage on the right.**

Write a Scratch, MakeCode, Open Roberta or Blockly program as text.
[Blockst](https://typst.app/universe/package/blockst) typesets its blocks, blockstage runs the same text next to them
on a [typstage](https://typst.app/universe/package/typstage) slide. In the PDF and on the handout stands the picture
at the end of the run.

![Animation: a Scratch program draws a square. The block that is running is outlined, and a beetle leaves a line on the stage](docs/square.gif)

````typ
#import "@preview/typstage:0.7.0": *
#import "@preview/blockstage:0.1.0": *
#show: presentation.with(title: [Loops])

== A square
#scratch-stage(figure: "beetle", start: 2, ```
when green flag clicked
pen down
repeat (4)
  move (100) steps
  turn right (90) degrees
end
```)
````

```bash
typst compile deck.typ deck.html --format html --features html   # the talk, the program runs
typst compile deck.typ deck.pdf                                  # the slides as PDF
```

The HTML file is self-contained: no server, no network, nothing to install. Typst 0.15 or later is required.

## What runs

| Function | Blocks | Runs on |
|---|---|---|
| `scratch-stage` | Scratch | a stage with one or more figures |
| `calliope-stage` | MakeCode | a Calliope mini with working buttons and sensors |
| `microbit-stage` | MakeCode | a micro:bit |
| `roberta-stage` | Open Roberta (NEPO, German) | a Calliope mini |
| `robot-stage` | Blockly as in the Jugendwettbewerb Informatik (German) | a robot in a grid |
| `turtle-stage` | Blockly as in the Jugendwettbewerb Informatik (German) | a turtle with a pen |

Each has two companions that need no slide. `scratch-still(..)` is the stage as a plain picture, for a worksheet;
`scratch-result(..)` is the final state as data and needs `context`. The other five are named alike.

## On the slide

- **Buttons:** start and pause, one block back, one block forward, back to the beginning.
- **Speed:** slow and medium run block by block, outline the running block and count the rounds of a loop. Fast is the
  pace of Scratch.
- **Keys:** `k` starts and pauses, `l` goes one block forward, `j` one back. A key the running program listens to
  belongs to the program while the stage has the focus; `Esc` gives it back.
- **Speaker view:** typstage's media buttons beside the slide do the same as `j`, `k` and `l`. In pointer mode (`m`) you
  can also click in the preview. The projector shows the same run, with the same random numbers.
- **Long programs:** `zoom: ((2, 1), (3, "4-9"), (4, "follow"), (5, auto))` looks at script 1 on step 2, at blocks 4 to 9
  on step 3, then follows the running block, then shows everything. Clicking a block zooms in on its script.
- **Large stage:** the last button below the stage lets it fill the slide, for playing a game or for the back row. With
  `zoom: ((2, "stage"), (3, auto))` paging does the same.
- **Touch:** swiping over the blocks or the stage pages, and so does a tap beside a large stage, left for back. While a
  program that follows the mouse is running, the finger on the stage belongs to it.
- **Paging:** `start: 2` starts the program on step 2 of the slide. `steps: ((2, "step"), (3, "step"), (4, "resume"))`
  spreads it over several.

![The speaker view of typstage with a blockstage slide, and the media buttons below it](docs/speaker.png)

## Scratch

````typ
#import "@preview/typstage:0.7.0": *
#import "@preview/blockstage:0.1.0": *
#show: presentation

== Catch the ball
#scratch-stage(
  figure: "paddle", y: -150,
  variables: (Points: 0),
  actors: (actor("Ball", figure: "ball", x: 40, y: 120, code: ```
  when green flag clicked
  forever
    change y by (-5)
    if <touching (Paddle v)?> then
      change [Points v] by (1)
      go to x: (pick random (-200) to (200)) y: (150)
    end
    if <(y position) < (-170)> then
      go to x: (pick random (-200) to (200)) y: (150)
    end
  end
  ```),),
  figure-name: "Paddle",
  ```
  when green flag clicked
  forever
    if <key [right arrow v] pressed?> then
      change x by (8)
    end
    if <key [left arrow v] pressed?> then
      change x by (-8)
    end
  end
  ```,
)
````

![A paddle at the bottom of the stage, a ball above it and a counter for the points](docs/catch.png)

| Argument | Meaning |
|---|---|
| `language` | language of the blocks; `"en"` and `"de"` are tested |
| `figure`, `x`, `y`, `direction`, `size` | the main figure: `arrow`, `beetle`, `beetle2`, `ball`, `paddle`, `box`, `turtle`, or `costume(read("ship.svg"), width: 48)` |
| `actors`, `figure-name` | more figures with programs of their own, and what they call the main figure |
| `variables`, `monitors` | start values, and which variables are shown |
| `local` | variables of which every figure and every clone has its own, such as `("speed",)` |
| `backdrops` | `costume(read("forest.svg"), name: "forest")`, or a list of them |
| `position` | `true` shows x, y and direction |
| `start`, `steps` | when the program runs, see above |
| `speed` | `"slow"`, `"medium"`, `"full"` or `auto` |
| `still` | the picture on paper: `auto` is the end of the run, or 4 seconds in if it never ends; a number is seconds; `(blocks: 12)` |
| `seed` | fixes the random numbers |
| `height`, `stage-width`, `max-scale` | the layout |
| `unsupported` | `"skip"` runs a program without the blocks the stage does not know, instead of an error |
| `name` | needed only for two stages on one slide |

Lists get start values like variables, `variables: (numbers: (3, 1, 4))`, and are shown on the stage as well.

All stages share the arguments from `variables` on, except `local` and `backdrops`, which only Scratch has, and
`position`, which only Scratch and the turtle have.

## Calliope mini and micro:bit

````typ
#import "@preview/typstage:0.7.0": *
#import "@preview/blockstage:0.1.0": *
#show: presentation

== Shake the dice
#calliope-stage(press: ((1, "shake"),), seed: 3, ```
on [shake v]
  set [Roll v] to (pick random (1) to (6))
  show number (Roll)
end

on button [A v] pressed
  show icon [heart v]
end
```)
````

![The Calliope mini after shaking: the LEDs show the number that was rolled](docs/calliope.png)

Click the buttons, or press `a` and `b`. Whatever else the program uses, such as shaking, tilting, light or temperature,
appears as a button or slider below the device, and the device moves when it is shaken. Sound comes from the projector window.

`sensors: (light: 40)` sets start values. `press` lists what happens before the picture on paper, with the time in seconds.

## Open Roberta

````typ
#import "@preview/typstage:0.7.0": *
#import "@preview/blockstage:0.1.0": *
#show: presentation

== Ask for the button
#roberta-stage(press: ((1, "A"),), still: 1.1, ```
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

![Open Roberta blocks and a Calliope mini that shows a heart](docs/roberta.png)

Indentation counts: what belongs into a loop has to be indented. These programs ask for their buttons instead of waiting
for an event, so a short click lasts for two blocks at slow and medium speed.

## Robot and turtle

````typ
#import "@preview/typstage:0.7.0": *
#import "@preview/blockstage:0.1.0": *
#show: presentation

== Collect the marbles
#robot-stage(field: ">oo.oZ", ```
Roboter-Programm
wiederhole (5) mal:
  gehe
  falls <auf Objekt>
    hebe Murmel auf
  ende
ende
```)

== A square
#turtle-stage(```
Schildkröten-Programm
wiederhole (4) mal:
  gehe (100) Schritte
  drehe um (90)° nach rechts ↻
ende
```)
````

![A robot has collected all marbles and stands on the goal](docs/robot.png)

![A turtle has drawn a square](docs/turtle.png)

`field` is the plan of the grid, one character per cell:

| Character | Cell |
|---|---|
| `.` `#` | free, obstacle |
| `>` `v` `<` `^` | the robot and where it looks |
| `Z` | goal |
| `o` `B` | object, container for objects |
| `K` `x` `*` | box to push, place for a box, box on its place |
| `0` to `9`, `T` | a number to read, an empty board to write on |

What has to be achieved follows from the plan, and the stage says at the end whether it was, or why the robot stopped.
Blocks have different names from task to task; `commands: ("hüpfe weiter": "forward")` tells what a new one does.

## Project files

`sb3-stage(read("game.sb3", encoding: none), sprite: "Beetle", scripts: 1)` runs a whole Scratch project with its
sprites and backdrops, and shows the scripts of one sprite. Blockst's `makecode-project` and `nepo-project` turn a saved
MakeCode or Open Roberta project into text for `calliope-stage`, `microbit-stage` and `roberta-stage`. All three need a
Blockst newer than 0.4.5; see the [manual](docs/anleitung.md).

## Limits

- **Scratch:** no sounds, music, video or dragging. Of the graphic effects there are color, brightness and ghost.
- **Calliope mini and micro:bit:** no radio, motors or Grove sensors. "else if", functions and filled arrays cannot be
  typeset by Blockst 0.4.1; put a new "if" inside "else" instead.
- **Open Roberta:** no motors or radio. Functions need a Blockst after 0.4.5; one cannot return a list.
- **Robot and turtle:** no jumping, platforms, lists or "else if". Blocks Blockst does not know are typeset in grey.
- A block that cannot run is reported when the deck is compiled, with its number and the reason.
- Display times and note lengths have not been compared with real devices.
- Tested in Chrome, not in Safari or Firefox.
- Every stage adds about 0.4 MB to the HTML file.

## More

- [Manual in German](docs/anleitung.md), with every detail
- [How it is built, and how to test it](docs/entwicklung.md), in German

## License

MIT. The interpreter and all figures were made for this package; it contains no code from Scratch, MakeCode or Open
Roberta. Font and icons of the LED matrix come from microbit-dal and pxt-calliope, both MIT; costumes are read with resvg. See
[LICENSE-THIRD-PARTY](LICENSE-THIRD-PARTY).

Scratch, Calliope mini, micro:bit, MakeCode and Open Roberta are names of their owners: the Scratch Foundation, Calliope
gGmbH, the Micro:bit Educational Foundation, Microsoft and Fraunhofer. Neither they nor the Jugendwettbewerb
Informatik are connected with this package.
