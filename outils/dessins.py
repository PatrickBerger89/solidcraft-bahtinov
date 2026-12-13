"""Dessine les images des listes « Fixation » et « Instrument » de la fenêtre du masque.

SolidCraft montre ces images en petit (environ 170 points de large dans l'aperçu de la liste) :
des formes simples, des traits épais, aucun texte.

    python outils/dessins.py <dossier de sortie>

Écrit fixation-coiffe.png, fixation-dans-le-tube.png, fixation-plaque.png, instrument-lunette.png,
instrument-newton.png et instrument-sct.png, en 512 × 384.
"""
import sys
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import Arc, Ellipse, Polygon, Rectangle

OUT = Path(sys.argv[1])
INK, FILL, MASK, MASK_EDGE, LIGHT, BLOCK, CARD = "#34465b", "#d5dce6", "#328bd3", "#1f5f96", "#f2b134", "#e8735a", "#ffffff"
plt.rcParams["hatch.linewidth"] = 1.4
plt.rcParams["hatch.color"] = "#8a98ab"


def figure():
    fig = plt.figure(figsize=(5.12, 3.84), dpi=100)
    fig.patch.set_facecolor(CARD)
    ax = fig.add_axes([0, 0, 1, 1])
    ax.set_xlim(-4.4, 4.4)
    ax.set_ylim(0, 6.6)
    ax.set_aspect("equal")
    ax.axis("off")
    return fig, ax


def save(fig, name):
    fig.savefig(OUT / name, dpi=100, facecolor=CARD)
    plt.close(fig)


def zigzag(x0, x1, y, n=2, h=0.14):
    return [(x0 + (x1 - x0) * i / n, y + ((h if i % 2 else -h) if 0 < i < n else 0)) for i in range(n + 1)]


def box(ax, x0, x1, y0, y1, colour=MASK, edge=MASK_EDGE, z=3, lw=2.5):
    ax.add_patch(Rectangle((x0, y0), x1 - x0, y1 - y0, facecolor=colour, edgecolor=edge, linewidth=lw, zorder=z))


# --- Fixation : le bout du tube en coupe, le masque posé dessus ---------------------------------

WALL, TUBE_TOP = 0.5, 4.4  # épaisseur de la paroi du tube, hauteur de son bout
PLATE = 0.55  # épaisseur de la plaque


def tube(ax, outside, faded=False):
    """Les deux parois du tube, de rayon extérieur `outside`, coupées en bas."""
    for s in (-1, 1):
        x0, x1 = sorted((s * outside, s * (outside - WALL)))
        pts = [*zigzag(x0, x1, 0.5), (x1, TUBE_TOP), (x0, TUBE_TOP)]
        ax.add_patch(Polygon(pts, closed=True, facecolor=FILL, edgecolor=INK, hatch="//", linewidth=3.0, alpha=0.35 if faded else 1.0,
                             linestyle="--" if faded else "-"))


def slotted_plate(ax, half, y0, aperture):
    """La plaque en coupe, de demi-largeur `half`, avec des fentes dans l'ouverture."""
    pitch, slot = 0.62, 0.3
    xs = [-half]
    x = -aperture + 0.2
    while x + slot <= aperture - 0.1:
        xs += [x, x + slot]
        x += pitch
    xs.append(half)
    for a, b in zip(xs[::2], xs[1::2]):
        box(ax, a, b, y0, y0 + PLATE)


def mount(kind):
    fig, ax = figure()
    r = 3.0  # le rayon extérieur du tube
    if kind == "cap":
        tube(ax, r)
        gap, collar = 0.12, 0.4
        rin = r + gap
        slotted_plate(ax, rin + collar, TUBE_TOP + gap, r - WALL)
        for s in (-1, 1):
            box(ax, *sorted((s * rin, s * (rin + collar))), TUBE_TOP - 1.9, TUBE_TOP + gap + 0.01)
        save(fig, "fixation-coiffe.png")
    elif kind == "plug":
        tube(ax, r)
        gap, rim = 0.12, 0.4
        rout = r - WALL - gap
        slotted_plate(ax, r + 0.5, TUBE_TOP, rout - rim)
        for s in (-1, 1):
            box(ax, *sorted((s * (rout - rim), s * rout)), TUBE_TOP - 1.9, TUBE_TOP + 0.01)
        save(fig, "fixation-dans-le-tube.png")
    else:
        tube(ax, r, faded=True)
        slotted_plate(ax, r - 0.2, TUBE_TOP + 0.9, r - WALL - 0.1)
        save(fig, "fixation-plaque.png")


# --- Instrument : le tube vu en coupe, la lumière, l'optique et ce qui cache le centre ----------

Y = 3.3  # l'axe optique


def walls(ax, x0, x1, half=1.75, t=0.22):
    for s in (-1, 1):
        y0 = Y + s * half
        box(ax, x0, x1, min(y0, y0 + s * t), max(y0, y0 + s * t), FILL, INK, 2, 2.5)


def ray(ax, pts):
    ax.plot([p[0] for p in pts], [p[1] for p in pts], color=LIGHT, linewidth=2.6, zorder=1, solid_joinstyle="round")


def eyepiece(ax, x0, x1, y0, y1):
    box(ax, x0, x1, y0, y1, INK, INK, 2, 2)


def instrument(kind):
    fig, ax = figure()
    heights = [-1.3, -0.75, 0.75, 1.3]
    if kind == "refractor":
        walls(ax, -3.5, 3.0)
        ax.add_patch(Ellipse((-3.4, Y), 0.75, 3.5, facecolor=MASK, edgecolor=MASK_EDGE, linewidth=2.5, zorder=3))
        focus = (3.3, Y)
        for h in [-1.3, -0.65, 0, 0.65, 1.3]:
            ray(ax, [(-4.4, Y + h), (-3.4, Y + h), focus])
        eyepiece(ax, 3.0, 4.0, Y - 0.32, Y + 0.32)
        save(fig, "instrument-lunette.png")
    elif kind == "newton":
        walls(ax, -3.6, 3.6)
        ax.add_patch(Arc((-3.9, Y), 14.6, 14.6, theta1=-14, theta2=14, color=MASK, linewidth=9, zorder=3))
        sec = (-1.9, Y)
        for h in heights:
            ray(ax, [(-4.4, Y + h), (3.32, Y + h), (sec[0], Y + h * 0.18)])
        for h in (-0.25, 0.25):
            ray(ax, [(sec[0] + h, Y + h), (sec[0] + h * 0.3, 5.75)])
        ax.plot([sec[0] - 0.42, sec[0] + 0.42], [Y - 0.42, Y + 0.42], color=BLOCK, linewidth=9, solid_capstyle="butt", zorder=4)
        eyepiece(ax, sec[0] - 0.36, sec[0] + 0.36, Y + 1.97, 6.1)
        save(fig, "instrument-newton.png")
    else:
        walls(ax, -2.9, 2.6)
        ax.plot([-2.9, -2.9], [Y - 1.75, Y + 1.75], color=MASK, linewidth=4, zorder=3)  # la lame
        ax.add_patch(Ellipse((-2.75, Y), 0.32, 1.1, facecolor=BLOCK, edgecolor="#b4513b", linewidth=2, zorder=4))  # le secondaire
        for a, b in ((4.5, 15.5), (-15.5, -4.5)):  # le miroir, percé au centre
            ax.add_patch(Arc((-3.9, Y), 13.0, 13.0, theta1=a, theta2=b, color=MASK, linewidth=9, zorder=3))
        for h in heights:
            ray(ax, [(-4.4, Y + h), (2.4, Y + h), (-2.6, Y + h * 0.28), (3.6, Y)])
        eyepiece(ax, 2.6, 3.4, Y - 0.32, Y + 0.32)
        save(fig, "instrument-sct.png")


OUT.mkdir(parents=True, exist_ok=True)
for k in ("cap", "plug", "plate"):
    mount(k)
for k in ("refractor", "newton", "sct"):
    instrument(k)
