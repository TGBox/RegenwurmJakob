"""Sculpted figures: bodies modelled as 3D shapes in tools/sculpt/*.c, lit and turned into pixels.

Needs gcc. Each model takes an output file, the phase of its movement and the picture size.
"""
import math
import subprocess
import tempfile
from pathlib import Path

import cv2
import numpy as np

from make_sprites import save

SOURCES = Path(__file__).parent / "sculpt"


def pixel(img, width, height):
    """Shrinks a render to the pixel grid and sharpens its planes before that."""
    k = img.shape[0] / height
    solid = (img[..., 3] > 0).astype(np.float32)
    rgb = img[..., :3].astype(np.float32)
    rgb = np.clip(rgb + 0.7 * (rgb - cv2.GaussianBlur(rgb, (0, 0), k * 1.2)), 0, 255)
    cover = cv2.resize(solid, (width, height), interpolation=cv2.INTER_AREA)
    small = cv2.resize(rgb * solid[..., None], (width, height), interpolation=cv2.INTER_AREA)
    return small / np.maximum(cover, 0.01)[..., None], cover > 0.45


def palette(frames, colors):
    """Shared palette for all frames, chosen the way the eye sees colours."""
    lab = [cv2.cvtColor((rgb / 255).astype(np.float32), cv2.COLOR_BGR2Lab) for rgb, _ in frames]
    px = np.concatenate([a[m] for a, (_, m) in zip(lab, frames)])
    cv2.setRNGSeed(3)
    crit = (cv2.TERM_CRITERIA_EPS + cv2.TERM_CRITERIA_MAX_ITER, 20, 0.5)
    _, _, centers = cv2.kmeans(px, colors, None, crit, 3, cv2.KMEANS_PP_CENTERS)
    bgr = cv2.cvtColor(centers[None], cv2.COLOR_Lab2BGR)[0] * 255
    out = []
    for a, (_, m) in zip(lab, frames):
        cell = np.zeros((*m.shape, 4), np.uint8)
        near = ((a[m][:, None] - centers[None]) ** 2).sum(2).argmin(1)
        cell[m, :3] = np.clip(bgr[near], 0, 255)
        cell[m, 3] = 255
        out.append(outline(cell, m))
    return out


def outline(cell, m):
    """Edge in a dark shade of the colour next to it instead of one flat black line."""
    h, w = m.shape
    pad = np.pad(cell, ((1, 1), (1, 1), (0, 0))).astype(np.float32)
    total, count = np.zeros((h, w, 3), np.float32), np.zeros((h, w, 1), np.float32)
    for dy, dx in ((0, 1), (2, 1), (1, 0), (1, 2)):
        part = pad[dy:dy + h, dx:dx + w]
        total += part[..., :3] * (part[..., 3:] / 255)
        count += part[..., 3:] / 255
    edge = ~m & (count[..., 0] > 0)
    cell[edge, :3] = (total / np.maximum(count, 1))[edge] * 0.22 + (26, 8, 18)
    cell[edge, 3] = 255
    return cell


def compiled(name, folder):
    tool = Path(folder) / name
    flags = ["-O3", "-march=native", "-ffast-math", "-fopenmp"]
    subprocess.run(["gcc", *flags, str(SOURCES / f"{name}.c"), "-o", str(tool), "-lm"], check=True)
    return tool


def read(raw, width, height):
    return np.fromfile(raw, np.uint8).reshape(height, width, 4)[..., [2, 1, 0, 3]]


def cycle(name, frames, size, colors=44, zoom=5):
    """Renders one full cycle of a model's movement and saves the sheet."""
    with tempfile.TemporaryDirectory() as tmp:
        tool, raw, big = compiled(name, tmp), Path(tmp) / "raw", size * zoom
        cells = []
        for i in range(frames):
            subprocess.run([str(tool), str(raw), str(i / frames * math.tau), str(big)], check=True)
            cells.append(pixel(read(raw, big, big), size, size))
    save(name, np.concatenate(palette(cells, colors), 1))


# ---------------------------------------------------------------- Jakob ----
# Picture kinds of jakob.c: width, height and what lies in the middle of the picture.
BODY, HEAD, GUN, RING, BARROW = (0, 85, 97, 3.8, 54.9), (2, 52, 52, 2.4, 4.9), (3, 82, 82, 0, 0), (4, 52, 52, 0, 0), (5, 80, 80, 1.5, 4)
NO_NECK = (1, *BODY[1:])


def pose(kind, bob=0.0, legs=((-5, 0, 0), (6, 0, 0)), tilt=0.0, neck=True, sq=1.0, hx=2, hy=0, back=(-15, 14, 1.5),
         front=None, ang=0.0, mouth=0.25, look=(0.5, 0.0), blink=False, leaf=0.0, aim=0.0):
    """One input line for jakob.c: picture kind and pose."""
    values = [*(kind if neck else NO_NECK), bob, *legs[0], *legs[1], tilt, sq, hx, hy, *back, int(front is not None),
              *(front or (0, 0, 0)), ang, mouth, *look, int(blink), leaf, aim]
    return " ".join(str(float(x)) if i > 2 else str(x) for i, x in enumerate(values))


def body_poses():
    fr = []

    def add(**kw):
        fr.append(pose(BODY, **kw))

    looks = ((.5, 0), (.5, 0), (.6, -.4), (.6, -.4), (.6, -.4), (.4, 0), (.4, 0), (0, 0), (-.6, .2), (-.6, .2), (-.2, .2), (.4, 0))
    for i in range(12):  # 0-11 idle: breathing, tapping one boot, looking around and blinking
        t = i / 12 * math.tau
        breath = math.sin(t)
        add(back=(-13 - breath * .8, 15 - breath * 2, 1.7 + breath * .08), sq=1 + breath * .03, hy=-1.6 * math.sin(t - .7), hx=2 + 1.2 * math.sin(t - .4), ang=.05 * math.sin(t - .9),
            legs=((-6, 0, 0), (7, 0, -.34 if i % 4 in (1, 2) else 0)), leaf=0.3 * math.sin(t), blink=i == 7, look=looks[i])
    for i in range(12):  # 12-23 run: the lifted boot swings forward, the other one pushes back
        t = i / 12 * math.tau
        legs = []
        for ph in (0, math.pi):
            up = max(0.0, math.sin(t + ph))
            lx = 1 - math.cos(t + ph) * 17
            back = max(0.0, math.cos(t + ph))
            legs.append((lx, up * (8 + 5 * back), up * (1.5 * back - .5 * (1 - back)) - .30 * max(0.0, -math.cos(t + ph) - .8) * 5 * (up < .5)))
        swing = math.cos(t)
        add(back=(-11 + 15 * swing, 6 - 5 * abs(swing), 1.0 - 1.1 * swing), bob=2 + abs(math.sin(t)) * 4.5, legs=legs, tilt=0.20 + .03 * math.sin(2 * t), hx=9 + 1.5 * math.sin(2 * t - .8), hy=2.2 * math.sin(2 * t - 1.2),
            ang=.08 * math.sin(2 * t - 1.0), leaf=0.8 * math.sin(2 * t), mouth=0.45 + .2 * math.sin(2 * t), look=(.7, 0))
    add(back=(-14, -14, -2.2), bob=3, legs=((-8, 9, 0.7), (7, 5, -0.4)), tilt=-0.06, sq=1.06, hy=-2, mouth=0.75, look=(0.3, -0.7))  # 24 jump
    add(back=(-18, -4, -2.8), bob=3, legs=((-9, 5, 0.6), (9, 9, -0.6)), sq=1.0, hy=-1, mouth=0.5, look=(0.4, -0.3))  # 25 apex
    add(back=(-15, -15, -2.0), bob=3, legs=((-9, 3, 0.4), (9, 5, 0.3)), tilt=0.05, hy=-4, mouth=0.9, look=(0.2, 0.8), leaf=1.0)  # 26 fall
    add(back=(-17, -10, -2.4), bob=2, legs=((-7, 6, 0.6), (8, 3, 0.1)), tilt=0.08, hy=-5, mouth=1.0, look=(-0.2, 0.8), leaf=0.6)  # 27 fall
    for i in range(4):  # 28-31 leaf rotor
        add(bob=3, legs=((-6 + i % 2, 5, 0.5), (6, 7 - i % 2, 0.3)), hy=-3, mouth=0.15, look=(0.3, -0.8), leaf=i * math.pi / 4)
    for i in range(2):  # 32-33 crouch
        add(bob=-4, legs=((-9, 0, 0), (9, 0, 0)), sq=0.78, hy=4 + i, hx=5, mouth=0.1, look=(0.5, 0.4 - i * 0.6))
    for i in range(2):  # 34-35 hurt
        add(back=(-13, -12, -2.0), front=(16, -9 + i * 4, -0.6), bob=2, legs=((-11, 5, 0.9), (11, 8, -0.8)), tilt=-0.3, hx=-9, hy=-1 + i * 2, ang=-0.5, mouth=1.0, look=(-0.7 + i * 1.4, -0.7), leaf=1.2)
    for i in range(4):  # 36-39 dizzy defeat
        a = i / 4 * math.tau
        add(back=(-13, 16, 1.6), front=(14, 16, 1.4), bob=-6, legs=((-13, 0, 0), (13, 0, 0)), sq=0.7, hx=math.cos(a) * 5, hy=6 + math.sin(a) * 2, ang=math.sin(a) * 0.4, mouth=0.8,
            look=(math.cos(a), math.sin(a)))
    for i in range(3):  # 40-42 body without head: stand, air, crouch (head attack / hanging)
        add(neck=False, bob=(0, 3, -4)[i], legs=(((-7, 0, 0), (8, 0, 0)), ((-6, 6, 0.6), (7, 9, 0.2)), ((-9, 0, 0), (9, 0, 0)))[i], sq=(1, 1, 0.78)[i])
    return fr


def neck(zoom=5):
    """Seamless piece of skin, bent along the neck by the game."""
    with tempfile.TemporaryDirectory() as tmp:
        tool = compiled("jakob", tmp)
        subprocess.run([str(tool), f"{tmp}/p", str(zoom)], input=pose((4, 18, 32, 0, 0)).encode(), check=True)
        save("neck", palette([pixel(read(f"{tmp}/p000", 18 * zoom, 32 * zoom), 18, 32)], 14)[0])


def jakob(zoom=5):
    hero = body_poses()
    heads = [pose(HEAD, ang=a, mouth=m, look=(0.9, 0), leaf=0.5) for a in (0, -0.6, 0.55) for m in (0.3, 1.0)]
    guns = [pose(GUN, aim=k * math.pi / 4) for k in range(-2, 3)]
    carts = [pose(BARROW, bob=k * math.pi / 2, mouth=0.9, look=(0.4, -0.4), leaf=k * 0.7) for k in range(4)]
    with tempfile.TemporaryDirectory() as tmp:
        tool = compiled("jakob", tmp)
        lines = "\n".join(hero + heads + guns + carts)
        subprocess.run([str(tool), f"{tmp}/p", str(zoom)], input=lines.encode(), check=True)
        cells, n = {}, 0
        for name, kind, count in (("hero", BODY, len(hero)), ("hero_head", HEAD, 6), ("hero_spout", GUN, 5), ("hero_barrow", BARROW, 4)):
            w, h = kind[1:3]
            cells[name] = [pixel(read(f"{tmp}/p{n + i:03}", w * zoom, h * zoom), w, h) for i in range(count)]
            n += count
    for name, frames in cells.items():
        save(name, np.concatenate(palette(frames, 72), 1))


# ---------------------------------------------------------------- enemies ----
# Middle of the picture, turn of the camera and size of each kind in mobs.c. Walkers stand on row 74
# of their cell, flyers have their body on row 42.
GROUND, AIR = 34, 2
MOBS = ((1, GROUND, 0.70, 1.22), (-4, AIR, 0.55, 0.92), (0, AIR, 0.50, 1.0), (1, GROUND, 0.70, 1.25), (0, AIR, 0.80, 1.2),
        (-3, AIR, 0.55, 0.92), (0, AIR, 0.70, 1.0), (2, GROUND, 0.50, 1.18), (0, GROUND, 0.45, 1.0),
        (0, AIR, 0.95, 0.95), (0, GROUND, 0.60, 1.15), (0, GROUND, 0.35, 1.2))


# Phase, then the expression as in mobs.c: mouth, eyelids, lean, width, height, push. Winding up,
# two pictures of the attack, being hit.
CALM = (0, 0, 0, 1, 1, 0)
ACTIONS = ((0.6, -1.0, 0.12, 0.20, 1.08, 0.90, -3), (0.8, 5.0, -0.22, -0.20, 1.08, 0.98, 3), (2.6, 2.4, -0.16, -0.12, 1.04, 1.02, 2),
           (1.4, 3.2, 1.0, 0.34, 1.12, 0.84, -4))


def mobs(zoom=5, size=96, small=80):
    poses = [(i / 8 * math.tau, *CALM) for i in range(8)] + list(ACTIONS)
    lines = [f"{kind} {t} {size} {size} {cx} {cy / scale if cy == GROUND else cy} {yaw} {scale} " + " ".join(map(str, look))
             for kind, (cx, cy, yaw, scale) in enumerate(MOBS) for t, *look in poses]
    with tempfile.TemporaryDirectory() as tmp:
        tool, big = compiled("mobs", tmp), size * zoom
        subprocess.run([str(tool), f"{tmp}/p", str(zoom)], input="\n".join(lines).encode(), check=True)
        cells = [pixel(read(f"{tmp}/p{n:03}", big, big), size, size) for n in range(len(lines))]
    edge, loops, acts = (size - small) // 2, [], []
    for k in range(0, len(cells), len(poses)):
        frames = palette(cells[k:k + len(poses)], 48)
        loops += [frame[edge:-edge, edge:-edge] for frame in frames[:8]]
        acts += list(frames[8:])
    save("mobs", np.concatenate(loops, 1))
    save("mob_acts", np.concatenate(acts, 1))


# ---------------------------------------------------------------- bosses ----
BOSSES = ("horst", "locher", "quietsch", "suppe", "schmalz", "knoll")
TURN = (0.80, 0.62, 0.55, 0.65, 0.72, 0.65)
# Picture heights; Horst needs room for his raised arms.
TALL = (176, 160, 144, 144, 144, 144)
WIDE = (196, 160, 160, 196, 160, 196)


def boss_pose(kind, step=0.0, jaw=0.2, arms=(0.3, 0.3), wave=0.0, sq=1.0, tilt=0.0, bob=0.0, spin=0.0, door=0.0, brow=1.0, wreck=0, legs=((0, 0), (0, 0))):
    """One input line for bosses.c. Tilt leans back, `legs` are the near and the far foot (forward, up)."""
    values = (TURN[kind], step, jaw, *arms, wave, sq, tilt, bob, spin, door, brow, wreck, *legs[0], *legs[1])
    return f"{kind} {WIDE[kind]} {TALL[kind]} " + " ".join(str(float(v)) for v in values)


def stride(t, reach=11, lift=10):
    """Both feet at phase t: the lifted one swings forward."""
    return tuple((-math.cos(t + ph) * reach, max(0.0, math.sin(t + ph)) * lift) for ph in (0, math.pi))


def boss_poses(kind):
    """0-7 walk, 8-11 spit, 12-15 throw, 16 squat, 17 air, 18 impact, 19-25 falling apart."""
    fr = []

    def add(**kw):
        fr.append(boss_pose(kind, **kw))

    for i in range(8):
        t = i / 8 * math.tau
        w = math.sin(t)
        add(step=t, jaw=0.2 + 0.12 * w, wave=w, arms=(0.3 + 0.15 * w, 0.3 - 0.15 * w), tilt=0.05 * w, bob=abs(w) * 3, legs=stride(t))
    for jaw, tilt in ((0.1, 0.06), (0.6, 0.02), (1, -0.12), (0.7, -0.06)):
        add(jaw=jaw, tilt=tilt, arms=(0.35 + 0.2 * jaw, 0.45), wave=jaw, step=jaw)
    for lift, tilt in ((0.6, 0.06), (1, 0.14), (0.75, -0.06), (0.05, -0.16)):
        add(jaw=0.45, arms=(0.25, lift), tilt=tilt, step=lift)
    add(jaw=0.1, sq=0.72, arms=(0.05, 0.05), bob=-6)
    add(jaw=1, arms=(0.95, 0.95), bob=8, legs=((4, 10), (-6, 7)))
    add(jaw=0.6, sq=0.64, arms=(0.6, 0.6), bob=-7, legs=((8, 0), (-6, 0)))
    for i in range(7):
        add(jaw=0.9 - i * 0.1, tilt=0.12 * math.sin(i * 2) + i * 0.03, sq=1 - i * 0.075, arms=(0.9 - i * 0.13, 0.75 - i * 0.1), brow=-1, wreck=i + 1, step=i, bob=-i)
    return fr


def horst_poses():
    """The washing machine has more to do, see the comments."""
    fr = []

    def add(**kw):
        fr.append(boss_pose(0, **kw))

    for i in range(8):  # 0-7 idle: rattling spin cycle
        t = i / 8 * math.tau
        add(bob=1.5 + math.sin(2 * t) * 1.5, spin=t / 7 * 5, sq=1 + 0.02 * math.sin(2 * t), arms=(0.25 + 0.12 * math.sin(t), 0.25 - 0.12 * math.sin(t)), jaw=0.2 + 0.12 * math.sin(t), tilt=0.025 * math.sin(3 * t), brow=0)
    for i in range(8):  # 8-15 stomp
        t = i / 8 * math.tau
        add(bob=abs(math.sin(t)) * 4, legs=stride(t, 13, 12), spin=t / 7 * 5, tilt=0.07 * math.sin(t), arms=(0.4 + 0.3 * math.cos(t), 0.4 - 0.3 * math.cos(t)), jaw=0.4, brow=0.6)
    for i in range(6):  # 16-21 spit laundry
        k = (0.1, 0.5, 1.0, 1.0, 0.7, 0.3)[i]
        add(bob=(-2, -4, 3, 4, 2, 0)[i], sq=(0.94, 0.88, 1.07, 1.06, 1.02, 1.0)[i], spin=i * 0.7, door=k, jaw=0.3 + 0.9 * k, arms=(0.2 + 0.5 * k, 0.2 + 0.5 * k), tilt=(0.04, 0.09, -0.08, -0.06, 0, 0)[i])
    for i in range(6):  # 22-27 overhead throw
        add(bob=(0, 1, 2, 2, -2, 0)[i], tilt=(0, 0.08, 0.14, 0.15, -0.16, -0.07)[i], spin=i * 0.4, arms=(0.2, (0.3, 0.75, 1.0, 1.0, 0.35, 0.1)[i]), jaw=(0.2, 0.3, 0.5, 0.6, 1.0, 0.5)[i])
    add(bob=-8, sq=0.74, jaw=0.1, arms=(0.0, 0.0))  # 28 slam: squat
    add(bob=8, sq=1.08, legs=((6, 12), (-6, 9)), jaw=1.0, spin=1.0, arms=(0.9, 0.9), brow=0.4)  # 29 rising
    add(bob=8, sq=1.03, legs=((-6, 10), (8, 10)), jaw=1.1, spin=2.0, arms=(1.0, 1.0))  # 30 falling
    add(bob=-9, sq=0.66, legs=((9, 0), (-7, 0)), jaw=0.9, spin=2.4, arms=(0.1, 0.1))  # 31 impact
    for i in range(3):  # 32-34 exhausted after an attack
        add(bob=-3 + i, sq=0.9 + i * 0.02, jaw=0.7, spin=i * 0.2, arms=(0.0, 0.0), brow=-0.8, tilt=0.05 * (i - 1))
    for i in range(6):  # 35-40 falling apart
        add(bob=-2 * i, sq=1 - 0.06 * i, spin=i * 1.4, tilt=0.11 * (-1) ** i, jaw=1.0, door=0.4 + 0.1 * i, brow=-1, arms=(0.9 - i * 0.12, 0.6 + 0.3 * (i % 2)), wreck=1 + i)
    return fr


def bosses(kinds=range(6), zoom=2):
    for kind in kinds:
        lines = horst_poses() if kind == 0 else boss_poses(kind)
        with tempfile.TemporaryDirectory() as tmp:
            tool = compiled("bosses", tmp)
            subprocess.run([str(tool), f"{tmp}/p", str(zoom)], input="\n".join(lines).encode(), check=True)
            # The models look to the right, the sheets to the left.
            cells = [pixel(read(f"{tmp}/p{n:03}", WIDE[kind] * zoom, TALL[kind] * zoom)[:, ::-1].copy(), WIDE[kind], TALL[kind]) for n in range(len(lines))]
        save(f"boss_{BOSSES[kind]}", np.concatenate(palette(cells, 96), 1))


# ---------------------------------------------------------------- special figures ----
# Model in special.c, phases of its pictures, turn of the camera and size, in the order of the sheet.
PI = math.pi
SPECIAL = (
    (0, (0, 1), 0.45, 0.95), (1, (0,), 0.60, 1.0), (2, (0, 0.5), 0.50, 1.0), (3, (0,), 0.60, 1.0),
    (4, (0, PI / 2, PI, PI * 1.5), 0.50, 1.0), (5, (0, PI / 2, PI, PI * 1.5), 0.70, 0.90),
    (6, (0, PI), 1.0, 1.0), (7, (-PI / 2, PI / 2), 0.90, 1.0), (8, (-1, 1), 1.0, 1.0), (9, (0, 0.5), 0.0, 1.0),
    (10, (0, 1), 1.45, 1.0), (11, (0, 2), 0.85, 0.92), (12, (0,), 0.85, 1.0), (13, (0,), 0.50, 1.0), (14, (1,), 0.50, 1.0),
    (15, (0,), 0.75, 1.0), (16, (0,), 0.75, 1.0),
)


def special(zoom=3, size=96):
    sheet = []
    with tempfile.TemporaryDirectory() as tmp:
        tool, big = compiled("special", tmp), size * zoom
        for kind, phases, yaw, scale in SPECIAL:
            lines = [f"{kind} {t} {size} {size} 0 42 {yaw} {scale}" for t in phases]
            subprocess.run([str(tool), f"{tmp}/p", str(zoom)], input="\n".join(lines).encode(), check=True)
            sheet += palette([pixel(read(f"{tmp}/p{n:03}", big, big), size, size) for n in range(len(lines))], 64)
    save("special", np.concatenate(sheet, 1))


# ---------------------------------------------------------------- scenery ----
# Objects of decor.c that stand around in each world; 40 and up are the creatures in the sky.
DECOR = {"schrott": range(8), "amt": range(8, 13), "rohr": range(13, 18), "suppe": range(18, 23),
         "planet": (23, 24, 25, 26, 23), "ohr": range(27, 32), "keller": (32, 33, 34, 35, 32)}
SKY = {"schrott": 40, "amt": 41, "rohr": 42, "suppe": 43, "planet": 44, "ohr": 45, "keller": 46}
STONE = 60


def decor_views(views, width, height, middle, yaw, scale=1.0, colors=64, stone=((0, 0, 0), (0, 0, 0)), zoom=2):
    """Renders (object, phase) pairs of decor.c into cells that share a palette."""
    tint = " ".join(f"{v:.3f}" for rgb in stone for v in rgb)
    lines = [f"{kind} {t} {width} {height} 0 {middle} {yaw} {scale} {tint}" for kind, t in views]
    with tempfile.TemporaryDirectory() as tmp:
        tool = compiled("decor", tmp)
        subprocess.run([str(tool), f"{tmp}/p", str(zoom)], input="\n".join(lines).encode(), check=True)
        return palette([pixel(read(f"{tmp}/p{n:03}", width * zoom, height * zoom), width, height) for n in range(len(lines))], colors)


def decor(phases=8):
    for name, kinds in DECOR.items():
        kinds = list(kinds)
        cells = decor_views([(k, i / phases * math.tau) for k in dict.fromkeys(kinds) for i in range(phases)], 96, 96, 47, 1.0, colors=12 * len(kinds))
        cells += cells[:(len(kinds) * phases) - len(cells)]  # the first object may close the row again
        save(f"{name}_decor", np.concatenate(cells, 1))


# ---------------------------------------------------------------- props ----
GNOME, TUB, PULL, OUTHOUSE, SOCK, PANTS, FOAM, JELLY, MALLET, TONGUE = range(10)
BEETLE, SHROOM, DEW, MOLE, WORM, SEGMENT, SPROUT, SPORES, POTATO, CLOD, WALL_EYE, ROCKET, SOUP = range(10, 23)
COIL, BARREL, CHAIN, MINE, FANG, PLANK, BOARD, SCRAP, GUMS = range(23, 32)
PEBBLE, THORN, HOLE, JUNK, BLOOM, BRAID, TRUMPET, SOUND, PAPER, PUDDLE, CABIN, WHEEL, DRAIN, TOILET, CABBAGE, DENTURES, LID, BOUNCER, BLOWER = range(32, 51)
FRONT = math.tau / 4


def prop_views(views, width, height, colors, zoom=4):
    """Renders (kind, variant, phase, height of the middle, yaw) tuples of props.c into cells with one palette."""
    lines = [f"{kind} {variant} {t} {width} {height} {middle} {yaw}" for kind, variant, t, middle, yaw in views]
    with tempfile.TemporaryDirectory() as tmp:
        tool = compiled("props", tmp)
        subprocess.run([str(tool), f"{tmp}/p", str(zoom)], input="\n".join(lines).encode(), check=True)
        return palette([pixel(read(f"{tmp}/p{n:03}", width * zoom, height * zoom), width, height) for n in range(len(lines))], colors)


def turns(kind, variant, count, middle, yaw):
    return [(kind, variant, i / count * math.tau, middle, yaw) for i in range(count)]


def recast(cell, ramp):
    """Moves the shades of a picture to those of another metal, from dark to light."""
    light = np.clip(cell[..., :3].astype(np.float32) @ (0.15, 0.5, 0.35) / 205, 0, 1) ** 0.85 * 4
    for channel in range(3):
        cell[..., channel] = np.interp(light, range(5), [shade[channel] for shade in ramp])
    return cell


def props():
    def sheet(name, views, *look):
        save(name, np.concatenate(prop_views(views, *look), 1))

    sheet("props", [(GNOME, 0, 0, 28, 1.1), (GNOME, 1, 0, 28, 1.1), (TUB, 0, 0, 30, 1.35), (PULL, 0, 0, 0, FRONT),
                    (OUTHOUSE, 0, 0, 30, 1.25), (OUTHOUSE, 1, 0, 30, 1.25), *((SOCK, k, 0, 0, FRONT) for k in range(4)),
                    *((PANTS, k, 0, 0, FRONT) for k in range(4)), (FOAM, 0, 0, 30, FRONT), (FOAM, 0, 3, 30, FRONT)], 64, 64, 80)
    sheet("tongue", turns(TONGUE, 0, 4, 24, FRONT), 64, 48, 24)
    sheet("jelly", [(JELLY, k, 0, 28, FRONT) for k in range(4)], 72, 60, 36)
    sheet("leaf", [(CABBAGE, k, 0, -8, FRONT) for k in range(2)], 120, 44, 40)
    # Drain by its open sides: across, down, four bends, four mouths (see PIPE_PIECES in scenery.rs)
    sheet("pipes", [(DRAIN, sides, 0, 0, FRONT) for sides in (10, 5, 3, 6, 12, 9, 1, 2, 4, 8)], 56, 56, 48)
    sheet("toilet", [(TOILET, k, 0, 28, FRONT) for k in range(2)], 64, 64, 40)
    # 0 cabin of the paternoster, 1-3 its wheel turning by one tooth
    sheet("paternoster", [(CABIN, 0, 0, 36, FRONT), *((WHEEL, 0, k / 3 * math.tau / 12, 0, FRONT) for k in range(3))], 96, 100, 56)
    # What bosses throw: 0-3 paper disc, 4-7 puddle of soup.
    sheet("boss_shots", [*turns(PAPER, 0, 4, 0, FRONT), *turns(PUDDLE, 0, 4, 6, FRONT)], 64, 32, 48)
    # 0-1 asleep, 2 breathing in, 3-5 blowing, 6 ring of sound, 7-8 notes
    sheet("trumpet", [*((TRUMPET, 0, t, 27, FRONT) for t in (0, 3)), (TRUMPET, 1, 0, 27, FRONT), *((TRUMPET, 2, t, 27, FRONT) for t in (0, 2, 4)),
                      *((SOUND, k, 0, 0, FRONT) for k in range(3))], 72, 72, 64)
    # Golden gnome turning round: the usual one, its shades moved to gold
    gold = (8, 6, 26), (14, 74, 150), (28, 150, 226), (90, 214, 255), (214, 250, 255)
    save("gnome_gold", np.concatenate(
        [recast(cell, gold) for cell in prop_views([(GNOME, 0, 0, 31, 1.1 + i / 8 * math.tau) for i in range(8)], 44, 72, 40, 5)], 1))
    # Medals for fast times: lids of rust, tin and gold
    rust = (14, 8, 24), (26, 44, 96), (44, 84, 160), (92, 142, 214), (176, 208, 244)
    tin = (26, 18, 20), (92, 74, 66), (160, 142, 130), (220, 208, 198), (255, 252, 248)
    face = prop_views([(LID, 0, 0, 0, 0.18)], 56, 56, 40, 5)[0]
    save("lids", np.concatenate([recast(face.copy(), ramp) for ramp in (rust, tin, gold)], 1))
    # Wind-up dentures biting; they look to the right
    sheet("dentures", turns(DENTURES, 0, 6, 20, 2.2), 48, 48, 48, 5)
    sheet("mallet", [(MALLET, k, 0, 26, FRONT) for k in range(2)], 96, 64, 44)
    # 0 coil, 1 barrel of the seesaw, 2 two links of a chain, 3-10 mine that looks right, down, left, up, 11 fang
    sheet("traps", [(COIL, 0, 0, 0, FRONT), (BARREL, 0, 0, 0, 1.2), (CHAIN, 0, 0, 0, .9),
                    *((MINE, k, 0, 0, FRONT) for k in range(8)), (FANG, 0, 0, 0, FRONT)], 64, 64, 64)
    # Plank of the seesaw, flying ironing board; then the pieces that repeat sideways: live scrap, gums.
    sheet("planks", [(PLANK, 0, 0, 0, FRONT), *((BOARD, 0, i / 4 * math.tau / 3, -8, FRONT) for i in range(4))], 144, 48, 48)
    sheet("trap_tiles", [(SCRAP, 0, 0, -40, FRONT), (GUMS, 0, 0, -40, FRONT)], 64, 80, 48)
    # Garden: 0-5 beetle walking, 6-9 chewing, 10 asleep, 11-12 mushroom off/on, 13 dewdrop.
    sheet("garden_mobs", [*turns(BEETLE, 0, 6, 16, .55), *turns(BEETLE, 2, 4, 16, .55), (BEETLE, 1, 0, 16, .55),
                          (SHROOM, 0, 0, 16, FRONT), (SHROOM, 1, 0, 16, FRONT), (DEW, 0, 0, 0, FRONT)], 48, 36, 72)
    # Trampoline mushroom at rest and under load
    sheet("garden_bouncer", [(BOUNCER, k, 0, 16, FRONT - .2) for k in range(2)], 52, 40, 40, 5)
    # 0-2 flower blowing upwards, 3 flying seed
    sheet("garden_blower", [*((BLOWER, k, 0, 16, FRONT - .2) for k in range(3)), (BLOWER, 3, 0, 0, FRONT)], 52, 44, 48, 5)
    # 0-1 pebble of each channel, 2-4 thorns, 5 way out, 6-11 junk buried in the soil, 12-14 flowers
    sheet("garden_parts", [*((PEBBLE, k, 0, 20, FRONT) for k in range(2)), *((THORN, k, 0, 20, FRONT) for k in range(3)),
                           (HOLE, 0, 0, 0, 1.3), *((JUNK, k, 0, 0, 1.2) for k in range(6)), *((BLOOM, k, 0, 20, 1.2) for k in range(3))], 48, 48, 80)
    sheet("garden_gate", [(BRAID, k, 0, 0, FRONT) for k in range(2)], 16, 64, 28, 6)
    sheet("garden_mole", [*turns(MOLE, 0, 4, 0, .5), *turns(MOLE, 1, 4, 0, .5)], 144, 128, 72, 3)
    # Small worm: head, head blinking, one ring of the body, the two leaves of its rear end.
    sheet("garden_worm", [(WORM, 0, 0, 0, .75), (WORM, 1, 0, 0, .75), (SEGMENT, 0, 0, 0, .3), (SPROUT, 0, 0, 0, .3)], 26, 28, 48, 6)


def main():
    decor()
    props()
    bosses()
    special()
    mobs()
    jakob()
    neck()
    cycle("sepp", 8, 108)
