#!/usr/bin/env python3
"""Baut examples/labyrinth.sb3, ein kleines Scratch-Projekt mit eigenen Bildern.

    python3 examples/labyrinth.py

Das Projekt laesst sich auch in Scratch oeffnen.
"""
import hashlib, json, pathlib, zipfile

dateien = {}
def bild(svg):
    d = svg.encode()
    h = hashlib.md5(d).hexdigest()
    dateien[h + ".svg"] = d
    return dict(assetId=h, md5ext=h + ".svg", dataFormat="svg", bitmapResolution=1)
def svg(b, h, i): return f'<svg xmlns="http://www.w3.org/2000/svg" width="{b}" height="{h}" viewBox="0 0 {b} {h}">{i}</svg>'

WAND = "#b3261e"
labyrinth = svg(480, 360, f'<path d="M0 0H480V360H0Z" fill="#f3f6f1"/><path d="M4 4H476V356H4ZM4 120H380M100 240H476" fill="none" stroke="{WAND}" stroke-width="8"/>'
    '<path d="M400 20H460V100H400Z" fill="#9fd3a8"/>')
def kaefer(v):
    bein = lambda x, d: f"M{x} 20L{x+d} 4M{x} 20L{x-d} 36"
    return svg(52, 40, f'<path d="{bein(14, v)}{bein(23, -v)}{bein(32, v)}M42 16L49 11M42 24L49 29" stroke="#26323f" stroke-width="2.4" stroke-linecap="round" fill="none"/>'
        '<circle cx="40" cy="20" r="6.5" fill="#26323f"/><ellipse cx="22" cy="20" rx="17" ry="12.5" fill="#2f8f83" stroke="#1b5b53" stroke-width="2"/><path d="M5 20H39" stroke="#1b5b53" stroke-width="1.6"/>')
muenze = svg(24, 24, '<circle cx="12" cy="12" r="10.5" fill="#f0b429" stroke="#8a5a00" stroke-width="2"/><circle cx="12" cy="12" r="6" fill="none" stroke="#8a5a00" stroke-width="1.4"/>')

# Ein Block ist (opcode, Eingaben, Felder); eine Liste davon ist ein Stapel.
class Figur:
    def __init__(self): self.b, self.n = {}, 0
    def neu(self):
        self.n += 1
        return f"b{self.n}"
    def wert(self, v, art, eltern):
        if isinstance(v, list): return [2, self.stapel(v, eltern)]
        if isinstance(v, tuple) and v[0] == "var": return [3, [12, v[1], v[1]], [art, "0"]]
        if isinstance(v, tuple) and v[0] == "menue":
            i = self.neu()
            self.b[i] = dict(opcode=v[1], next=None, parent=eltern, inputs={}, fields={v[2]: [v[3], None]}, shadow=True, topLevel=False)
            return [1, i]
        if isinstance(v, tuple) and v[0] == "sendung": return [1, [11, v[1], v[1]]]
        if isinstance(v, tuple): return [2 if art is None else 3, self.block(v, eltern)] + ([] if art is None else [[art, "0"]])
        if isinstance(v, str) and v.startswith("#"): return [1, [9, v]]
        return [1, [10 if isinstance(v, str) else 4, str(v)]]
    def block(self, t, eltern, oben=None):
        i = self.neu()
        ein, felder = (t[1:] + ({}, {}))[:2]
        self.b[i] = b = dict(opcode=t[0], next=None, parent=eltern, inputs={}, fields={k: [v, v] for k, v in felder.items()}, shadow=False, topLevel=oben is not None)
        if oben: b["x"], b["y"] = oben
        for k, v in ein.items(): b["inputs"][k] = self.wert(v, None if k in ("CONDITION", "OPERAND") else 10, i)
        return i
    def stapel(self, l, eltern=None, oben=None):
        erster = vor = None
        for t in l:
            i = self.block(t, vor or eltern, None if vor else oben)
            if vor: self.b[vor]["next"] = i
            erster, vor = erster or i, i
        return erster
    def skript(self, *l): self.stapel(l, oben=(40, 40 + 400 * sum(b["topLevel"] for b in self.b.values()))); return self

FLAGGE = ("event_whenflagclicked",)
def taste(name, richtung):
    return ("control_if", dict(CONDITION=("sensing_keypressed", dict(KEY_OPTION=("menue", "sensing_keyoptions", "KEY_OPTION", name))), SUBSTACK=[
        ("motion_pointindirection", dict(DIRECTION=richtung)),
        ("motion_movesteps", dict(STEPS=4)),
        ("looks_nextcostume",),
        ("control_if", dict(CONDITION=("sensing_touchingcolor", dict(COLOR=WAND)), SUBSTACK=[("motion_movesteps", dict(STEPS=-4))])),
    ]))
k = (Figur()
    .skript(FLAGGE, ("motion_gotoxy", dict(X=-190, Y=-120)), ("control_forever", dict(SUBSTACK=[
        taste("right arrow", 90), taste("left arrow", -90), taste("up arrow", 0), taste("down arrow", 180)])))
    .skript(("event_whenkeypressed", {}, dict(KEY_OPTION="y")), ("motion_gotoxy", dict(X=-190, Y=-120)), ("looks_sayforsecs", dict(MESSAGE="Auf ein Neues!", SECS=1)))
    .skript(FLAGGE, ("control_wait_until", dict(CONDITION=("sensing_touchingcolor", dict(COLOR="#9fd3a8")))),
        ("looks_say", dict(MESSAGE=("operator_join", dict(STRING1="Münzen: ", STRING2=("var", "Punkte")))))))
m = (Figur()
    .skript(FLAGGE, ("looks_hide",), ("data_setvariableto", dict(VALUE=0), dict(VARIABLE="Punkte")), ("data_setvariableto", dict(VALUE=0), dict(VARIABLE="Nr")),
        ("control_repeat", dict(TIMES=6, SUBSTACK=[("data_changevariableby", dict(VALUE=1), dict(VARIABLE="Nr")),
            ("control_create_clone_of", dict(CLONE_OPTION=("menue", "control_create_clone_of_menu", "CLONE_OPTION", "_myself_")))])))
    .skript(("control_start_as_clone",),
        ("motion_gotoxy", dict(X=("operator_subtract", dict(NUM1=("operator_multiply", dict(NUM1=180, NUM2=("operator_mod", dict(NUM1=("var", "Nr"), NUM2=2)))), NUM2=60)),
            Y=("operator_subtract", dict(NUM1=("operator_multiply", dict(NUM1=120, NUM2=("operator_mathop", dict(NUM=("operator_divide", dict(NUM1=("var", "Nr"), NUM2=2.1))), dict(OPERATOR="floor")))), NUM2=120)))),
        ("looks_show",),
        ("control_wait_until", dict(CONDITION=("sensing_touchingobject", dict(TOUCHINGOBJECTMENU=("menue", "sensing_touchingobjectmenu", "TOUCHINGOBJECTMENU", "Käfer"))))),
        ("data_changevariableby", dict(VALUE=1), dict(VARIABLE="Punkte")),
        ("control_delete_this_clone",)))

def kostuem(name, s, cx, cy): return dict(name=name, rotationCenterX=cx, rotationCenterY=cy, **bild(s))
def ziel(name, stage, blocks, kostueme, ebene, **mehr):
    return dict(isStage=stage, name=name, variables={}, lists={}, broadcasts={}, blocks=blocks, comments={}, currentCostume=0, costumes=kostueme, sounds=[], volume=100, layerOrder=ebene) | mehr
figur = dict(visible=True, direction=90, draggable=False, rotationStyle="all around")
projekt = dict(
    targets=[
        ziel("Stage", True, {}, [kostuem("Labyrinth", labyrinth, 240, 180)], 0, variables={"Punkte": ["Punkte", 0]}, tempo=60, videoTransparency=50, videoState="on", textToSpeechLanguage=None),
        ziel("Käfer", False, k.b, [kostuem("Käfer1", kaefer(3), 26, 20), kostuem("Käfer2", kaefer(-3), 26, 20)], 2, x=-190, y=-120, size=80, **figur),
        ziel("Münze", False, m.b, [kostuem("Münze", muenze, 12, 12)], 1, x=0, y=0, size=100, variables={"Nr": ["Nr", 0]}, **figur),
    ],
    monitors=[dict(id="Punkte", mode="default", opcode="data_variable", params=dict(VARIABLE="Punkte"), spriteName=None, value=0, width=0, height=0, x=5, y=5, visible=True, sliderMin=0, sliderMax=100, isDiscrete=True)],
    extensions=[], meta=dict(semver="3.0.0", vm="0.2.0", agent=""))

with zipfile.ZipFile(pathlib.Path(__file__).with_suffix(".sb3"), "w", zipfile.ZIP_DEFLATED) as z:
    for n, d in {"project.json": json.dumps(projekt, ensure_ascii=False).encode(), **dateien}.items():
        z.writestr(zipfile.ZipInfo(n, (2026, 1, 1, 0, 0, 0)), d, zipfile.ZIP_DEFLATED)
