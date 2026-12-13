"""Vérifie les masques des essais (solidcraft-cli plugin test --out DIR) contre un calcul à part.

Pour chaque cas : le volume du masque (plaque moins les fentes dans l'ouverture, plus le disque
central, la collerette ou le rebord et les languettes) et son encombrement.

    python outils/verifier.py <cli> <dossier des essais>
"""
import json
import math
import subprocess
import sys
from pathlib import Path

CLI, DIR = sys.argv[1], Path(sys.argv[2])
TESTS = Path(__file__).resolve().parent.parent / "plugins" / "bahtinov" / "tests"
DEFAULTS = {"instrument": "refractor", "aperture": 80.0, "focal": 600.0, "obstruction": 0.0, "factor": 150.0,
            "angle": 20.0, "bar": 3.0, "mount": "cap", "tube_out": 96.0, "tube_in": 90.0, "clearance": 0.4,
            "collar_height": 12.0, "collar_wall": 2.0, "rim": 4.0, "thickness": 2.0, "tabs": 2}
TAB_LEN, TAB_W, CIRCLE = 8.0, 12.0, 4096


def params(case):
    p = json.loads((TESTS / f"{case}.json").read_text(encoding="utf-8"))["params"]
    p = {k[:-3] if k.endswith("_en") else k: v for k, v in p.items() if k != "lang"}
    return {**DEFAULTS, **p}


def clip(poly, n, c):
    """La partie du polygone convexe où n·p <= c."""
    out = []
    for i, a in enumerate(poly):
        b = poly[(i + 1) % len(poly)]
        sa, sb = n[0] * a[0] + n[1] * a[1] - c, n[0] * b[0] + n[1] * b[1] - c
        if sa <= 0:
            out.append(a)
        if sa * sb < 0:
            t = sa / (sa - sb)
            out.append((a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])))
    return out


def area(poly):
    return abs(sum(poly[i][0] * poly[(i + 1) % len(poly)][1] - poly[(i + 1) % len(poly)][0] * poly[i][1] for i in range(len(poly)))) / 2


def in_disc(poly, r):
    """La partie du polygone dans le disque de rayon r (un polygone de CIRCLE côtés qui l'entoure)."""
    apothem = r * math.sqrt(math.pi / (CIRCLE * math.tan(math.pi / CIRCLE)))  # même aire que le disque
    for i in range(CIRCLE):
        if len(poly) < 3:
            return []
        a = 2 * math.pi * i / CIRCLE
        poly = clip(poly, (math.cos(a), math.sin(a)), apothem)
    return poly


def nearest(poly):
    """La distance de l'origine au polygone."""
    best = math.inf
    for i, a in enumerate(poly):
        b = poly[(i + 1) % len(poly)]
        d = (b[0] - a[0], b[1] - a[1])
        l2 = d[0] ** 2 + d[1] ** 2
        t = max(0.0, min(1.0, -(a[0] * d[0] + a[1] * d[1]) / l2)) if l2 else 0.0
        best = min(best, math.hypot(a[0] + t * d[0], a[1] + t * d[1]))
    return best


def open_area(ra, rc, bar, pitch, slot, theta):
    """L'aire ouverte du masque : chaque fente dans l'ouverture, hors du disque central."""
    h, big = bar / 2, 2 * ra + 10
    strips = []
    c = h
    while c <= ra - slot:
        strips.append([(-big, c), (big, c), (big, c + slot), (-big, c + slot)])
        c += pitch
    t = math.radians(theta)
    for side in (1, -1):
        # Le quart (côté x de signe side, y <= -h), bandes à side·θ partant du coin du quart.
        n = (-math.sin(side * t), math.cos(side * t))
        quarter = [(side * h, -big), (side * big, -big), (side * big, -h), (side * h, -h)]
        if side < 0:
            quarter.reverse()
        start = n[0] * side * h + n[1] * -h
        for k in range(-200, 200):
            c = start + k * pitch
            s = clip(clip(quarter, n, c + slot), (-n[0], -n[1]), -c)
            if len(s) >= 3:
                strips.append(s)
    total, count = 0.0, 0
    for s in strips:
        inside = in_disc(s, ra)
        if len(inside) < 3 or nearest(inside) > ra - slot:
            continue
        a = area(inside)
        if rc > 0:
            core = in_disc(s, rc)
            if len(core) >= 3:
                if abs(area(core) - a) < 1e-6:
                    continue
                a -= area(core)
        total += a
        count += 1
    return total, count


def tab_outside(rp):
    """L'aire d'une languette hors de la plaque."""
    hw = TAB_W / 2
    r0, r1 = rp - 1, rp + TAB_LEN - hw
    n = 20000
    inside = sum(max(0.0, math.sqrt(rp * rp - y * y) - r0) for y in ((-hw + (i + 0.5) * TAB_W / n) for i in range(n))) * TAB_W / n
    return TAB_W * (r1 - r0) + math.pi * hw * hw / 2 - inside


def expected(p):
    ra = p["aperture"] / 2
    share = {"newton": 0.25, "sct": 0.35}.get(p["instrument"], 0.0)
    obstruction = p["obstruction"] if p["obstruction"] > 0 else round(p["aperture"] * share)
    rc = obstruction / 2 if p["instrument"] != "refractor" else 0.0
    pitch = p["focal"] / p["factor"]
    slot, e, cl = pitch / 2, p["thickness"], p["clearance"]
    hc, w = p["collar_height"], p["collar_wall"]
    mount = 0.0
    if p["mount"] == "cap":
        rin = p["tube_out"] / 2 + cl
        rp = rin + w
        mount = math.pi * (rp ** 2 - rin ** 2) * hc
    elif p["mount"] == "plug":
        rout = p["tube_in"] / 2 - cl
        rp = p["tube_in"] / 2 + p["rim"]
        mount = math.pi * (rout ** 2 - (rout - w) ** 2) * hc
    else:
        rp = ra + p["rim"]
    opened, count = open_area(ra, rc, p["bar"], pitch, slot, p["angle"])
    volume = e * (math.pi * rp * rp - opened + p["tabs"] * tab_outside(rp)) + mount
    height = e + (hc if p["mount"] != "plate" else 0)
    return volume, rp, height, count


fails = 0


def check(label, got, want, tol):
    global fails
    ok = abs(got - want) <= tol
    fails += not ok
    print(f"  {'ok ' if ok else 'ÉCHEC'} {label} : {got:.2f} (attendu {want:.2f} ± {tol:.2f})")


for design in sorted(DIR.glob("*.sc")):
    case = design.stem
    if json.loads((TESTS / f"{case}.json").read_text(encoding="utf-8"))["entry"] != "masque":
        continue  # les essais du panneau : vus par les essais du code
    p = params(case)
    print(case)
    ev = DIR / f"{case}.eval.json"
    r = subprocess.run([CLI, "eval", str(design), "--json-out", str(ev), "--quiet"], capture_output=True, text=True, encoding="utf-8")
    if r.returncode:
        raise SystemExit(f"{case}: {r.stderr}")
    bodies = json.loads(ev.read_text(encoding="utf-8"))["bodies"]
    check("nombre de corps", len(bodies), 1, 0)
    b = bodies[0]
    volume, rp, height, count = expected(p)
    print(f"  --  {count} fentes, plaque de {2 * rp:.2f} mm")
    check("volume (mm³)", b["volume_mm3"], volume, max(1.0, volume * 2e-4))
    bb = b["bbox"]
    span = [bb["max"][i] - bb["min"][i] for i in range(3)]
    tabs = p["tabs"]
    # Trois languettes : celles à 210° et 330° dépassent en x de leur arrondi (centre à rp + 2).
    side = max(rp, (rp + TAB_LEN - TAB_W / 2) * math.cos(math.radians(30)) + TAB_W / 2) if tabs == 3 else rp + (TAB_LEN if tabs == 2 else 0)
    check("encombrement x", span[0], 2 * side, 0.01)
    check("encombrement y", span[1], 2 * rp + (TAB_LEN if tabs == 3 else 0), 0.01)
    check("hauteur", span[2], height, 0.01)
    check("dessous à z = 0", bb["min"][2], 0.0, 0.001)

print("Tout est bon." if not fails else f"{fails} échec(s).")
sys.exit(1 if fails else 0)
