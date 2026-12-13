"""Fait une image de présentation : de vrais masques construits par le plugin, de tailles, de
fixations et de couleurs différentes, posés sur une table (la plupart retournés, fentes en haut,
quelques-uns dans le sens de l'impression, une pile de plaques), rendus par SolidCraft.

    python outils/scene.py <solidcraft-cli> <paquet du plugin (dossier)> <dossier de travail>

L'image est écrite dans le dossier de travail : scene.png.
"""
import json
import math
import shutil
import subprocess
import sys
from pathlib import Path

CLI, PACKAGE, WORK = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
E, COLLAR = 2.0, 12.0  # épaisseur de la plaque et hauteur de la collerette (réglages par défaut)

PALETTE = ["#e8735a", "#2bb3a3", "#f2c14e", "#4a90d9", "#8e6bbf", "#7cbf5a", "#f28c38", "#e86a92", "#5ec4e0", "#c9a37a"]


def cap(d, f, tube, **o):
    return {"aperture": d, "focal": f, "mount": "cap", "tube_out": tube, **o}


def plug(d, f, tube, **o):
    return {"aperture": d, "focal": f, "mount": "plug", "tube_in": tube, **o}


def plate(d, f, **o):
    return {"aperture": d, "focal": f, "mount": "plate", **o}


def scope(kind, obstruction):
    return {"instrument": kind, "obstruction": obstruction}


# Chaque masque : ses réglages, sa place (x, y), son tour (degrés), retourné (fentes en haut) ou
# non, et sa hauteur de pile (z).
MASKS = [
    (cap(200, 1000, 230, **scope("newton", 50)), -270, 250, 12, True, 0),
    (cap(203, 2032, 228, factor=200, **scope("sct", 70)), 10, 270, -8, True, 0),
    (cap(150, 750, 175, **scope("newton", 40)), 275, 240, 20, False, 0),
    (cap(102, 714, 116), -350, 35, -15, True, 0),
    (cap(80, 600, 96), -190, 25, 30, False, 0),
    (plug(120, 900, 130), -5, 40, 5, True, 0),
    (plate(110, 800, tabs=2), 175, 45, -20, True, 0),
    (plate(95, 650, tabs=2), 178, 47, 25, True, E),
    (plate(75, 480, tabs=0), 176, 46, 0, True, 2 * E),
    (plate(90, 540, tabs=3), 340, 50, 10, True, 0),
    (plate(60, 420, tabs=3), -300, -140, -25, True, 0),
    (cap(70, 500, 86), -145, -125, 15, True, 0),
    (plate(50, 360, tabs=2), -10, -150, 40, True, 0),
    (plug(66, 400, 76), 130, -135, -10, True, 0),
    (cap(90, 810, 104), 290, -130, 0, False, 0),
]


def height(params):
    return E + (COLLAR if params["mount"] != "plate" else 0)


def place(x, y, z, deg, flipped):
    """Le masque tourné de deg autour de z, retourné (demi-tour autour de x) s'il le faut."""
    t = math.radians(deg)
    c, s = math.cos(t), math.sin(t)
    if flipped:
        return [c, s, 0, x, s, -c, 0, y, 0, 0, -1, z]
    return [c, -s, 0, x, s, c, 0, y, 0, 0, 1, z]


def cli(*args):
    r = subprocess.run([CLI, *map(str, args)], capture_output=True, text=True, encoding="utf-8")
    if r.returncode:
        raise SystemExit(f"{args[:3]}: {r.stderr or r.stdout}")
    return r.stdout


def build():
    plugin = WORK / "plugin"
    shutil.rmtree(plugin, ignore_errors=True)
    shutil.copytree(PACKAGE, plugin)
    tests = plugin / "tests"
    kept = [(t.name, t.read_text(encoding="utf-8")) for t in tests.glob("panneau-*.json")]  # les entrées du panneau
    shutil.rmtree(tests, ignore_errors=True)
    tests.mkdir()
    for name, text in kept:
        (tests / name).write_text(text, encoding="utf-8")
    for n, (params, *_) in enumerate(MASKS):
        (tests / f"masque-{n + 1:02}.json").write_text(json.dumps({"entry": "masque", "description": f"masque-{n + 1:02}", "params": params, "expect": {}}), encoding="utf-8")
    out = WORK / "dessins"
    shutil.rmtree(out, ignore_errors=True)
    cli("plugin", "test", plugin, "--out", out)
    return out


def bodies(design):
    ev = design.with_suffix(".eval.json")
    cli("eval", design, "--json-out", ev, "--quiet")
    return [b["name"] for b in json.loads(ev.read_text(encoding="utf-8"))["bodies"]]


if __name__ == "__main__":
    WORK.mkdir(parents=True, exist_ok=True)
    designs = build()
    colours, inserts, seen = [], [], set()
    for n, (params, x, y, deg, flipped, z) in enumerate(MASKS):
        name = f"masque-{n + 1:02}"
        design = designs / f"{name}.sc"
        at = z + (height(params) if flipped else 0)
        inserts.append({"command": "component.insert_design", "params": {"path": str(design), "name": name, "to_matrix": place(x, y, at, deg, flipped)}})
        for b in bodies(design):
            assert b not in seen, f"deux corps s'appellent {b} : changez une cote"
            seen.add(b)
            colours += ["--body", f"{b}:color={PALETTE[(n * 3) % len(PALETTE)]}"]
    scene = WORK / "scene.json"
    scene.write_text(json.dumps({"commands": inserts}), encoding="utf-8")
    saved = WORK / "scene.sc"
    cli("run", scene, "--save", saved, "--quiet")
    camera = {"target": [10, 75, 0], "yaw": -0.45, "pitch": 0.62, "distance": 700}
    cli("snapshot", saved, "--out", WORK / "scene.png", "--width", 2400, "--height", 1500, "--camera", json.dumps(camera), "--no-grid", "--no-axes", "--quality", "fine", *colours)
    print(WORK / "scene.png")
