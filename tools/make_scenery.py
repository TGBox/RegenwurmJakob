"""Terrain and backdrops: height maps with real light instead of flat shapes.

Every picture starts as a grey height field, gets normals, light from the upper left and a colour
ramp from violet shadow to warm light, and is reduced to a dithered palette at the end.
"""
import math

import cv2
import numpy as np

import make_sprites as ms
from make_sculpts import DECOR, FRONT, SKY, STONE, WALL_EYE, decor_views, palette, prop_views
from make_sprites import Pen, save

TAU = math.tau
BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]], np.float32) / 16 - 0.47


def noise(w, h, cells, seed, octaves=4, wrap_y=True):
    """Fractal noise in 0..1 that repeats horizontally (and vertically)."""
    rnd = np.random.default_rng(seed)
    out, amp, total = np.zeros((h, w), np.float32), 1.0, 0.0
    cx, cy = cells
    for _ in range(octaves):
        g = rnd.random((cy + (0 if wrap_y else 1), cx)).astype(np.float32)
        x, y = np.arange(w) * cx / w, np.arange(h) * cy / h
        xi, yi = x.astype(int), y.astype(int)
        fx, fy = x - xi, (y - yi)[:, None]
        fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
        y1 = (yi + 1) % g.shape[0]
        x1 = (xi + 1) % cx
        top = g[yi][:, xi] * (1 - fx) + g[yi][:, x1] * fx
        low = g[y1][:, xi] * (1 - fx) + g[y1][:, x1] * fx
        out += (top * (1 - fy) + low * fy) * amp
        total += amp
        amp *= 0.5
        cx, cy = min(cx * 2, w), min(cy * 2, h)
    return out / total


def cells(w, h, count, seed, squash=1.0):
    """Repeating Voronoi field: distance to the nearest and to the second nearest point, cell id."""
    rnd = np.random.default_rng(seed)
    pts = rnd.random((count, 2)) * (w, h)
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    best = np.full((h, w), 1e9, np.float32)
    second, idx = best.copy(), np.zeros((h, w), int)
    for i, (px, py) in enumerate(pts):
        for ox in (-w, 0, w):
            for oy in (-h, 0, h):
                d = np.hypot(xx - px - ox, (yy - py - oy) * squash)
                closer = d < best
                second = np.where(closer, best, np.minimum(second, d))
                idx = np.where(closer, i, idx)
                best = np.minimum(best, d)
    return best, second, idx


def rounded(mask, radius):
    """Inflates a flat mask into a bulging body."""
    d = cv2.distanceTransform(mask.astype(np.uint8), cv2.DIST_L2, 5)
    t = np.clip(d / radius, 0, 1)
    return np.sqrt(np.clip(1 - (1 - t) ** 2, 0, 1)) * radius


def light(height, wrap=True, relief=1.0):
    """Lambert light plus a soft highlight; 0 is deep shadow, 1 is full light."""
    pad = 12
    mode = cv2.BORDER_WRAP if wrap else cv2.BORDER_REPLICATE
    big = cv2.copyMakeBorder(height.astype(np.float32), pad, pad, pad, pad, mode)
    gx = cv2.Sobel(big, cv2.CV_32F, 1, 0, ksize=3) / 8 * relief
    gy = cv2.Sobel(big, cv2.CV_32F, 0, 1, ksize=3) / 8 * relief
    # Hollows get darker: compare with the smoothed surroundings.
    hollow = np.clip((big - cv2.GaussianBlur(big, (0, 0), 5)) * 0.07 * relief, -0.35, 0.25)
    n = 1 / np.sqrt(gx * gx + gy * gy + 1)
    diffuse = np.clip((gx * 0.52 + gy * 0.62 + 0.60) * n, 0, 1)
    shine = diffuse ** 10 * 0.35
    out = np.clip(diffuse * 0.92 + shine + hollow, 0, 1)
    return out[pad:-pad, pad:-pad]


def ramp(value, stops):
    """Maps 0..1 to colours (RGB 0..1) given as a list from dark to light."""
    xs = np.linspace(0, 1, len(stops))
    return np.stack([np.interp(value, xs, [s[k] for s in stops]) for k in range(3)], -1).astype(np.float32)


def reduce(rgb, colors, alpha=None, dither=0.05):
    """Ordered dithering to a small palette, the look of a hand-made console background."""
    h, w = rgb.shape[:2]
    pattern = np.tile(BAYER, (h // 4 + 1, w // 4 + 1))[:h, :w, None]
    px = np.clip(rgb + pattern * dither, 0, 1).reshape(-1, 3)
    solid = np.ones(h * w, bool) if alpha is None else alpha.reshape(-1)
    cv2.setRNGSeed(5)
    crit = (cv2.TERM_CRITERIA_EPS + cv2.TERM_CRITERIA_MAX_ITER, 14, 0.001)
    source = rgb.reshape(-1, 3)[solid]
    sample = np.ascontiguousarray(source[:: max(1, len(source) // 20000)], np.float32)
    _, _, pal = cv2.kmeans(sample, colors, None, crit, 2, cv2.KMEANS_PP_CENTERS)
    out = np.zeros((h * w, 4), np.uint8)
    for a in range(0, h * w, 60000):
        part = px[a:a + 60000]
        near = ((part[:, None] - pal[None]) ** 2).sum(2).argmin(1)
        out[a:a + 60000, :3] = (pal[near][:, ::-1] * 255).astype(np.uint8)
    out[solid, 3] = 255
    out[~solid] = 0
    return out.reshape(h, w, 4)


def layer(p):
    """Pen drawing as float RGB and mask."""
    a = p.raw().astype(np.float32) / 255
    m = a[..., 3] > 0.45
    rgb = a[..., 2::-1] / np.maximum(a[..., 3:], 0.01)
    return np.clip(rgb, 0, 1), m


def place(cell, w, h, x, y):
    """Puts a sculpted cell into an empty picture that repeats sideways; x, y is its upper left corner."""
    rgb, m = np.zeros((h, w, 3), np.float32), np.zeros((h, w), bool)
    top = max(0, -y)
    part = cell[top:h - y]
    rows = slice(y + top, y + top + part.shape[0])
    columns = np.arange(x, x + cell.shape[1]) % w
    rgb[rows, columns] = part[..., 2::-1] / 255
    m[rows, columns] = part[..., 3] > 0
    return rgb, m


# ---------------------------------------------------------------- materials ----
def rubble(w, h, seed):
    near, second, idx = cells(w, h, w * h // 900, seed, 1.25)
    stones = np.clip((second - near) * 0.9, 0, 11)
    tilt = np.random.default_rng(seed).random(400)[idx] * 7
    return stones + tilt + noise(w, h, (12, 12), seed + 1) * 9


def paper(w, h, seed):
    yy = np.arange(h)[:, None] + noise(w, h, (5, 4), seed, 3) * 26
    sheet = (yy * 0.22) % 1.0
    bundle = (yy * 0.22 / 7) % 1.0
    return sheet * 3.2 + np.clip(bundle * 14, 0, 9) + noise(w, h, (40, 6), seed + 2, 2) * 5


def pipes(w, h, seed):
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    size = 48
    a = (yy % size) / size * 2 - 1
    tube = np.sqrt(np.clip(1 - a * a, 0, 1)) * 15
    row = (yy // size).astype(int)
    joint = np.abs(((xx + row * 61) % 96) - 48)
    tube += np.where(joint < 9, 4.0, 0) * (np.abs(a) < 0.97)
    return tube + noise(w, h, (16, 16), seed) * 5


def bubbles(w, h, seed):
    rnd = np.random.default_rng(seed)
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    out = noise(w, h, (8, 8), seed) * 8
    for r0 in (26, 17, 10, 6):
        for _ in range(int(w * h / (r0 * r0 * 9))):
            px, py, r = rnd.random() * w, rnd.random() * h, r0 * rnd.uniform(0.75, 1.1)
            dx = np.abs(xx - px)
            dy = np.abs(yy - py)
            d2 = np.minimum(dx, w - dx) ** 2 + np.minimum(dy, h - dy) ** 2
            out = np.maximum(out, np.sqrt(np.clip(r * r - d2, 0, None)) * 0.8 + 3 * (d2 < r * r))
    return out


def folds(w, h, seed):
    n = noise(w, h, (4, 5), seed, 3)
    m = noise(w, h, (4, 4), seed + 9, 3)
    return (np.sin((n * 5 + m * 3) * TAU) * 0.5 + 0.5) ** 0.7 * 15 + noise(w, h, (24, 24), seed + 3) * 4


def drips(w, h, seed):
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    bend = noise(w, h, (4, 3), seed, 3) * 30
    column = np.abs(np.sin((xx + bend) / w * TAU * 4))
    blobs = np.abs(np.sin((yy + bend * 2 + np.floor((xx + bend) / (w / 8)) * 37) / h * TAU * 2))
    return column ** 0.6 * 13 + blobs * column * 7 + noise(w, h, (20, 20), seed + 1) * 4


def roots(w, h, seed):
    n = noise(w, h, (4, 6), seed, 4)
    ridge = 1 - np.abs(n * 2 - 1)
    ridge2 = 1 - np.abs(noise(w, h, (6, 5), seed + 4, 4) * 2 - 1)
    stones, second, _ = cells(w, h, w * h // 1500, seed + 7)
    return np.clip(ridge - 0.78, 0, 1) * 75 + np.clip(ridge2 - 0.8, 0, 1) * 60 + np.clip((second - stones) * 0.5, 0, 6) + noise(w, h, (24, 24), seed + 2) * 6


def col(*rgb):
    return tuple(v / 255 for v in rgb)


# rock: ramp of the ground, skin: ramp of its lit crust, far: ramp of the distant shapes,
# sky: top to horizon, cloud: colour of lit clouds, style: silhouettes of the backdrop.
LOOKS = {
    "schrott": dict(
        stuff=rubble, rock=[col(20, 8, 26), col(58, 26, 40), col(116, 58, 44), col(178, 104, 58), col(232, 176, 104)],
        skin=[col(14, 34, 24), col(28, 84, 30), col(76, 144, 26), col(160, 206, 50), col(236, 252, 150)],
        sky=[col(24, 14, 44), col(62, 26, 74), col(128, 46, 78), col(206, 92, 66), col(246, 176, 92)], cloud=col(255, 196, 130),
        far=[col(38, 18, 54), col(86, 36, 78), col(150, 68, 84), col(214, 120, 92)], style="stacks"),
    "amt": dict(
        stuff=paper, rock=[col(30, 8, 16), col(84, 30, 28), col(150, 84, 54), col(208, 154, 96), col(250, 224, 168)],
        skin=[col(50, 4, 14), col(122, 14, 18), col(196, 48, 22), col(250, 128, 34), col(255, 226, 130)],
        sky=[col(18, 6, 16), col(58, 10, 22), col(122, 22, 22), col(200, 66, 20), col(252, 160, 52)], cloud=col(255, 150, 60),
        far=[col(34, 8, 18), col(80, 18, 26), col(146, 42, 30), col(222, 98, 40)], style="shelves"),
    "rohr": dict(
        stuff=pipes, rock=[col(6, 14, 38), col(16, 50, 84), col(34, 98, 126), col(92, 162, 170), col(200, 238, 226)],
        skin=[col(4, 38, 58), col(8, 92, 104), col(34, 158, 146), col(130, 222, 194), col(244, 255, 240)],
        sky=[col(4, 10, 36), col(6, 32, 74), col(12, 74, 112), col(36, 132, 146), col(126, 202, 178)], cloud=col(150, 230, 214),
        far=[col(6, 26, 62), col(12, 60, 98), col(28, 104, 130), col(92, 170, 168)], style="tubes"),
    "suppe": dict(
        stuff=bubbles, rock=[col(12, 12, 34), col(26, 48, 66), col(44, 98, 92), col(104, 158, 108), col(214, 226, 150)],
        skin=[col(62, 20, 10), col(142, 58, 10), col(214, 122, 20), col(252, 194, 66), col(255, 246, 184)],
        sky=[col(8, 12, 32), col(10, 36, 56), col(18, 78, 80), col(66, 138, 92), col(186, 204, 110)], cloud=col(206, 236, 150),
        far=[col(10, 26, 46), col(18, 60, 72), col(40, 106, 94), col(118, 170, 108)], style="flasks"),
    "planet": dict(
        stuff=folds, rock=[col(24, 8, 46), col(70, 24, 84), col(136, 52, 116), col(204, 104, 142), col(252, 188, 184)],
        skin=[col(60, 10, 50), col(136, 28, 84), col(212, 70, 122), col(250, 148, 168), col(255, 232, 220)],
        sky=[col(10, 8, 38), col(34, 16, 82), col(86, 34, 122), col(170, 72, 134), col(248, 154, 138)], cloud=col(255, 180, 190),
        far=[col(28, 14, 66), col(66, 28, 100), col(126, 54, 128), col(202, 102, 144)], style="horns"),
    "ohr": dict(
        stuff=drips, rock=[col(44, 10, 28), col(108, 38, 42), col(172, 84, 66), col(222, 144, 106), col(255, 212, 172)],
        skin=[col(74, 30, 6), col(146, 78, 6), col(214, 142, 18), col(252, 206, 72), col(255, 248, 196)],
        sky=[col(30, 8, 28), col(74, 18, 42), col(142, 44, 52), col(214, 100, 62), col(252, 188, 110)], cloud=col(255, 206, 150),
        far=[col(58, 16, 38), col(112, 38, 50), col(174, 78, 64), col(230, 140, 92)], style="shells"),
    "keller": dict(
        stuff=roots, rock=[col(14, 8, 14), col(46, 30, 28), col(90, 62, 42), col(142, 106, 62), col(206, 176, 108)],
        skin=[col(14, 24, 12), col(38, 58, 14), col(82, 104, 24), col(144, 162, 48), col(222, 228, 130)],
        sky=[col(8, 6, 12), col(20, 16, 24), col(40, 34, 34), col(70, 64, 42), col(112, 108, 58)], cloud=col(150, 160, 90),
        far=[col(16, 12, 20), col(36, 30, 32), col(66, 58, 44), col(110, 102, 62)], style="caps"),
}


# ---------------------------------------------------------------- silhouettes ----
def shape(style, p, x, base, size, rnd):
    """One big organic structure, drawn as a plain mask; light comes later."""
    w = (1, 1, 1)
    j = rnd.uniform
    if style == "stacks":  # leaning heaps with chimneys, arches and dangling hooks
        top = base - size
        lean = j(-0.25, 0.25) * size
        p.blob([(x - size * .42, base + 20), (x - size * .3, base - size * .4), (x - size * .16 + lean, top), (x + size * .14 + lean, top + 6), (x + size * .26, base - size * .5), (x + size * .46, base + 20)], w)
        p.line([(x + lean, top + 8), (x + lean * 1.5, top - size * .22), (x + lean * 1.5 + size * .24, top - size * .3), (x + lean * 1.5 + size * .26, top - size * .12)], w, size * .06)
        for k in range(3):
            y = base - size * (.25 + k * .24)
            p.oval(x + lean * (.3 + k * .3) + j(-.2, .2) * size, y, size * j(.10, .16), size * j(.05, .10), w)
            p.line([(x, y), (x + rnd.choice((-1, 1)) * size * .42, y - size * .08)], w, size * .05)
    elif style == "shelves":
        top, tw = base - size, size * j(.16, .24)
        for k in range(5):
            y0 = base + 20 - k * (size + 20) / 5
            dx = math.sin(k * 1.3 + x) * size * .06
            p.poly([(x - tw + dx, y0), (x - tw * .86 + dx, y0 - size * .23), (x + tw * .9 + dx, y0 - size * .23), (x + tw + dx, y0)], w)
            p.line([(x - tw * 1.3 + dx, y0 - size * .23), (x + tw * 1.3 + dx, y0 - size * .23)], w, size * .035)
        p.poly([(x - tw, top + size * .05), (x, top - size * .22), (x + tw, top + size * .05)], w)
    elif style == "tubes":
        pts = [(x, base + 20)]
        cx, cy = x, base - size * .35
        pts += [(cx, cy), (cx + size * j(-.5, .5), cy - size * .22), (cx + size * j(-.4, .4), base - size)]
        p.line(pts, w, size * .20)
        for q in pts[1:]:
            p.oval(q[0], q[1], size * .15, size * .15, w)
        p.line([(pts[2][0], pts[2][1]), (pts[2][0] + size * .5, pts[2][1] - size * .05), (pts[2][0] + size * .55, base + 20)], w, size * .10)
    elif style == "flasks":
        p.oval(x, base - size * .25, size * .30, size * .30, w)
        p.line([(x, base - size * .3), (x + size * j(-.1, .1), base - size)], w, size * .16)
        p.oval(x + size * .02, base - size, size * .14, size * .05, w)
        p.line([(x, base - size * .8), (x + size * .3, base - size * .95), (x + size * .46, base - size * .6), (x + size * .4, base + 20)], w, size * .05)
    elif style == "horns":
        d = rnd.choice((-1, 1))
        pts = [(x + d * size * (.45 * math.sin(t * 2.3)) * t, base + 20 - (size + 20) * t) for t in np.linspace(0, 1, 14)]
        for (a, b), t in zip(pts, np.linspace(0, 1, 14)):
            r = size * (.24 * (1 - t) ** .8 + .015)
            p.oval(a, b, r, r, w)
        p.line([pts[5], (pts[5][0] - d * size * .3, pts[5][1] - size * .2)], w, size * .07)
    elif style == "shells":
        for k in range(26):  # rolled up like an ear or a snail
            t = k / 25
            a = t * TAU * 1.35 + 2.4
            r = size * (.40 - .27 * t)
            p.oval(x + math.cos(a) * r, base - size * .55 + math.sin(a) * r * 1.1, size * (.14 - .05 * t), size * (.14 - .05 * t), w)
        p.blob([(x - size * .2, base + 20), (x - size * .16, base - size * .3), (x + size * .12, base - size * .3), (x + size * .22, base + 20)], w)
    else:
        lean = j(-.2, .2) * size
        p.line([(x, base + 20), (x + lean * .4, base - size * .5), (x + lean, base - size * .85)], w, size * .16)
        p.blob([(x + lean - size * .46, base - size * .66), (x + lean - size * .26, base - size * .96), (x + lean, base - size * 1.05), (x + lean + size * .28, base - size * .95), (x + lean + size * .46, base - size * .68), (x + lean, base - size * .74)], w)
        p.line([(x, base - size * .3), (x + size * .3, base - size * .5)], w, size * .05)
        p.oval(x + size * .32, base - size * .52, size * .13, size * .07, w)


def bodies(style, w, h, spots, seed, ground):
    """Mask and height of several structures standing on a rolling ridge."""
    import random
    rnd = random.Random(seed)
    p = Pen(w, h)
    for x, size in spots:
        for ox in (-w, 0, w):
            state = rnd.getstate()
            shape(style, p, x + ox, ground, size, rnd)
            if ox < w:
                rnd.setstate(state)
    _, mask = layer(p)
    ridge = ground + (noise(w, 1, (7, 1), seed, 3)[0] - 0.5) * 60
    yy = np.arange(h)[:, None]
    mask |= yy > ridge[None]
    wide = np.concatenate([mask, mask, mask], 1)
    solid = np.vstack([wide, np.ones((40, w * 3), bool)])
    height = rounded(solid, 26)[:h, w:2 * w]
    return mask, height


# Upper left corner of the creature in the sky; multiples of four, because of the dither pattern.
SKY_X, SKY_Y = 344, 8


def far(name, look):
    w, h = 640, 360
    yy = np.linspace(0, 1, h)[:, None].repeat(w, 1).astype(np.float32)
    drift = noise(w, h, (3, 5), 11, 5, False)
    rgb = ramp(np.clip(yy * 1.25 + (drift - 0.5) * 0.35, 0, 1), look["sky"])
    # Two decks of clouds, lit from below by the horizon.
    for seed, cells_, cut, power in ((3, (3, 9), 0.52, 0.55), (8, (5, 16), 0.55, 0.45)):
        n = noise(w, h, cells_, seed, 5, False)
        body = np.clip((n - cut) * 5, 0, 1)
        lit = light(n * 46, True, 1.0)
        colr = ramp(np.clip(lit * 0.8 + yy * 0.35, 0, 1), [look["sky"][0], look["sky"][2], look["cloud"]])
        a = (body * power * (0.35 + 0.65 * yy))[..., None]
        rgb = rgb * (1 - a) + colr * a
    # The creature in the sky moves in six pictures, the last two close its eyes. Phases from 100 on
    # are eyelids for decor.c.
    phases = [i / 6 * TAU for i in range(6)] + [100.35, 100.70]
    cells = decor_views([(SKY[name], t) for t in phases], 192, 160, 0, TAU / 4)
    placed = [place(cell, w, h, SKY_X, SKY_Y) for cell in cells]
    glow = cv2.GaussianBlur(placed[0][1].astype(np.float32), (0, 0), 26)[..., None]
    rgb = np.clip(rgb + glow * np.array(look["cloud"], np.float32) * 0.45, 0, 1)
    pictures = [rgb.copy() for _ in placed]
    for picture, (art, m) in zip(pictures, placed):
        picture[m] = art[m] * 0.88 + np.array(look["cloud"], np.float32) * 0.10
    for depth, (seed, ground, sizes) in enumerate(((21, 262, (80, 130)), (34, 316, (110, 190)))):
        rnd = np.random.default_rng(seed + len(name))
        n = 9 - depth * 2
        spots = [((i + rnd.uniform(-.25, .25)) * w / n, rnd.uniform(*sizes)) for i in range(n)]
        mask, height = bodies(look["style"], w, h, spots, seed, ground)
        shade = light(height + noise(w, h, (30, 17), seed + 2) * 9, True, 0.9)
        body = ramp(np.clip(shade * 0.95, 0, 1), look["far"])
        haze = (0.52, 0.18)[depth]
        air = ramp(np.clip(yy * 1.2, 0, 1), look["sky"])
        # Mist gathers at the foot of every layer.
        fog = np.clip(haze + np.clip((yy * h - ground + 50) / 170, 0, 0.4), 0, 0.9)[..., None]
        body = body * (1 - fog) + air * fog
        for picture in pictures:
            picture[mask] = body[mask]
    # Backdrop and cut-outs share one palette and one dither pattern, so that no seam shows.
    size = (slice(SKY_Y, SKY_Y + 160), slice(SKY_X, SKY_X + 192))
    cuts = np.zeros((480, w, 3), np.float32) + pictures[0].mean((0, 1))
    for k, picture in enumerate(pictures):
        cuts[k // 3 * 160:k // 3 * 160 + 160, k % 3 * 192:k % 3 * 192 + 192] = picture[size]
    art = reduce(np.concatenate([pictures[0], cuts]), 96)
    save(f"{name}_far", art[:h])
    parts = [art[h + k // 3 * 160:h + k // 3 * 160 + 160, k % 3 * 192:k % 3 * 192 + 192] for k in range(8)]
    save(f"{name}_sky", np.concatenate(parts, 1))


def mid(name, look):
    w, h = 896, 330
    rnd = np.random.default_rng(len(name) * 7)
    spots = [((i + rnd.uniform(-.2, .2)) * w / 4 + 60, rnd.uniform(120, 215)) for i in range(4)]
    mask, height = bodies(look["style"], w, h, spots, 55, 276)
    stuff = look["stuff"](w // 4 * 2, h // 2 * 2 + 6, 5)
    tex = np.tile(stuff, (2, 3))[:h, :w]
    shade = light(height * 1.1 + tex * 0.55, True, 0.9)
    lowest = np.interp(np.arange(h), [0, 90, h], [1, 1, 0.4])[:, None]
    ramp_ = [ms.mix(a, b, 0.45) for a, b in zip(look["rock"][:4], look["far"])]
    rgb = ramp(np.clip(shade * lowest * 0.86, 0, 1), ramp_)
    # Two of the level's crazy inhabitants sit between the formations.
    size, figures = 130, decor_views([(kind, 0.8 + k) for k, kind in enumerate(DECOR[name][:2])], 130, 130, 47, 1.0, 1.35)
    (left, m), (right, n) = (place(cell, w, h, x - size // 2, 288 - size) for cell, x in zip(figures, (170, 640)))
    art, m = left + right, m | n
    rgb[m] = art[m] * 0.55 + np.array(look["far"][1], np.float32) * 0.32
    alpha = mask | m
    edge = cv2.dilate((~alpha).astype(np.uint8), np.ones((3, 3), np.uint8)).astype(bool) & alpha
    rgb[edge] *= 0.45
    # The layer repeats, so it can be turned until the creature in the sky is free at the level start.
    turn = -160 if name == "keller" else 0
    save(f"{name}_mid", np.roll(reduce(rgb, 64, alpha), turn, 1))


CRUST_UP = 12


def ground(name, look):
    size = 192
    # Deep ground: the raw material, with darker pockets.
    height = look["stuff"](size, size, 5)
    shade = light(height, True, 1.15)
    pockets = noise(size, size, (3, 3), 77, 3)
    rgb = ramp(np.clip(shade * (0.42 + 0.62 * pockets), 0, 1), look["rock"])
    save(f"{name}_deep", reduce(rgb, 48))

    # Crust: bulging lip that rises above the walkable line and hangs down in lobes.
    w, h = 384, 64
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    top = CRUST_UP - 3 - noise(w, 1, (9, 1), 4, 3)[0] * 9 + np.sin(xx[0] / w * TAU * 5) * 1.5
    lobes = 24 + 34 * noise(w, 1, (11, 1), 6, 3)[0] + 5 * np.abs(np.sin(xx[0] / w * TAU * 8 + noise(w, 1, (5, 1), 2, 2)[0] * 9))
    mask = (yy > top) & (yy < lobes)
    wide = np.concatenate([mask, mask, mask], 1)
    height = rounded(np.pad(wide, ((4, 4), (0, 0))), 13)[4:-4, w:2 * w]
    shade = light(height * 1.25 + noise(w, h, (48, 8), 9, 3) * 5, True, 1.0)
    rgb = ramp(np.clip(shade * 1.05, 0, 1), look["skin"])
    shadow = np.roll(mask, (6, 3), (0, 1)) & ~mask & (yy > 20)
    edge = cv2.dilate((~mask).astype(np.uint8), np.ones((3, 3), np.uint8)).astype(bool) & mask
    rgb[edge] = rgb[edge] * 0.3
    rgb[shadow] = np.array(look["rock"][0]) * 0.8
    save(f"{name}_top", reduce(rgb, 32, mask | shadow))

    # Side wall: the same material rounded off towards the open edge on the left.
    w, h = 32, 192
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    ragged = 3 + noise(h, 1, (9, 1), 8, 3)[0][:, None] * 9
    mask = xx > ragged
    bulge = np.sqrt(np.clip(1 - (1 - np.clip((xx - ragged) / 24, 0, 1)) ** 2, 0, 1)) * 22
    stuff = look["stuff"](size, size, 5)[:h, :w]
    shade = light(np.where(mask, bulge + stuff * 0.6, 0), False, 0.95)
    fade = np.clip((w - xx) / 14, 0, 1)
    rgb = ramp(np.clip(shade * 0.8, 0, 1), look["rock"])
    rgb[(xx < ragged + 1.8) & mask] *= 0.35
    keep = mask & (fade > np.tile(BAYER + 0.47, (h // 4, w // 4)))
    save(f"{name}_side", reduce(rgb, 32, keep))

    # Boulder block with a face carved into it.
    stone = decor_views([(STONE, 0.8)], 96, 96, 48, TAU / 4, colors=40, stone=(look["rock"][1], look["rock"][3]))
    save(f"{name}_cube", stone[0])

    # Jump-through ledge: a gnarled slab with a lit crust on top.
    w, h = 160, 36
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    u = xx[0] / w
    taper = np.clip(np.minimum(u, 1 - u) * 6, 0, 1) ** 0.5
    low = 9 + (12 + 13 * noise(w, 1, (7, 1), 3, 3)[0]) * taper
    up = 5 - noise(w, 1, (6, 1), 5, 2)[0] * 5 * taper
    mask = (yy > up) & (yy < low) & (xx > 1) & (xx < w - 2)
    height = rounded(np.pad(mask, 4), 11)[4:-4, 4:-4]
    shade = np.clip(light(height * 1.3 + look["stuff"](size, size, 5)[:h, :w] * 0.4, False, 1.0), 0, 1)
    skin_line = 10 + 3 * np.sin(xx / w * TAU * 6) + (noise(w, 1, (15, 1), 2, 2)[0] - .5) * 6
    rgb = np.where((yy < skin_line)[..., None], ramp(shade * 1.05, look["skin"]), ramp(shade, look["rock"]))
    rgb[(np.abs(yy - skin_line) < 1) & mask] *= 0.45
    edge = cv2.dilate((~np.pad(mask, 1)).astype(np.uint8), np.ones((3, 3), np.uint8))[1:-1, 1:-1].astype(bool) & mask
    rgb[edge] *= 0.3
    save(f"{name}_ledge", reduce(rgb, 36, mask))


def garden():
    """Jakob's garden: warm soil, a cave behind it and the evening meadow of the title page."""
    soil = [col(26, 12, 18), col(66, 34, 28), col(112, 66, 42), col(160, 104, 62), col(214, 162, 104)]
    grass = [col(14, 36, 18), col(34, 78, 26), col(74, 132, 34), col(140, 190, 60), col(222, 246, 150)]
    size = 192
    near, second, idx = cells(size, size, 34, 12, 1.2)
    tilt = np.random.default_rng(3).random(200)[idx]
    stones = np.where(tilt > 0.55, np.clip((second - near) * 0.8, 0, 9), 0)
    height = roots(size, size, 31) * 0.55 + stones + noise(size, size, (24, 24), 2) * 9
    shade = light(height, True, 1.0)
    rgb = ramp(np.clip(shade * (0.50 + 0.45 * noise(size, size, (3, 3), 5, 3)), 0, 1), soil)
    save("garden_soil", reduce(rgb, 40))

    lumps = np.clip(rounded((cells(64, 64, 22, 8)[1] - cells(64, 64, 22, 8)[0]) > 2.2, 5), 0, 5)
    rgb = ramp(np.clip(light(lumps * 1.5 + noise(64, 64, (16, 16), 4) * 4, True, 1.0) * 1.05, 0, 1), soil[1:] + [col(246, 212, 150)])
    save("garden_loose", reduce(rgb, 24))

    # Dry crust: big pale flakes with deep cracks that hold nothing but a small worm.
    near, second, idx = cells(64, 64, 9, 21)
    crack = second - near
    tilt = np.random.default_rng(8).random(200)[idx]
    flakes = np.clip(crack * 1.3, 0, 5) + tilt * 5 + noise(64, 64, (12, 12), 9) * 3
    crust = [col(30, 18, 30), col(92, 62, 74), col(158, 120, 118), col(214, 182, 164), col(252, 238, 212)]
    rgb = ramp(np.clip(light(flakes, True, 1.0) * 1.1, 0, 1), crust)
    rgb[crack < 1.6] *= 0.22
    save("garden_crust", reduce(rgb, 24))

    # Crumbling rims that hang over the straight edges of the tiles: one strip for walls (cut into
    # eight pieces of 16 pixels), one for ceilings. The outer side is on the left, or below.
    def rim(length, seed):
        yy, xx = np.mgrid[0:length, 0:9].astype(np.float32)
        out = 5 - 5 * noise(length // 16 * 16, 16, (length // 8, 1), seed, 2)[0][:, None]
        inner = 7.5 + 2 * noise(length, 16, (length // 8, 1), seed + 1, 2)[0][:, None]
        mask = (xx >= out) & (xx < inner)
        lumps = noise(length, 16, (length // 6, 2), seed + 2)[:9].T
        lit = 0.30 + 0.75 * lumps + 0.05 * (xx - out)
        art = ramp(np.clip(lit * 0.62, 0, 1), soil)
        art[mask & (xx < out + 1.2)] *= 0.30
        return art, mask

    art, mask = rim(128, 71)
    walls = reduce(art, 24, mask)
    save("garden_wall", np.concatenate([walls[k * 16:k * 16 + 16] for k in range(8)], 1))
    art, mask = rim(192, 75)
    save("garden_ceiling", reduce(art, 24, mask).transpose(1, 0, 2)[::-1])

    w, h = 192, 28
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    up = 6 - noise(w, 1, (24, 1), 3, 2)[0] * 6
    low = 12 + 13 * noise(w, 1, (13, 1), 6, 2)[0]
    mask = (yy > up) & (yy < low)
    wide = np.concatenate([mask, mask, mask], 1)
    body = rounded(np.pad(wide, ((4, 4), (0, 0))), 8)[4:-4, w:2 * w]
    blades = np.sin(xx * TAU / 6 + noise(w, h, (12, 4), 9) * 8) * 1.6
    rgb = ramp(np.clip(light(body * 1.3 + blades, True, 1.0) * 1.05, 0, 1), grass)
    edge = cv2.dilate((~mask).astype(np.uint8), np.ones((3, 3), np.uint8)).astype(bool) & mask
    rgb[edge] *= 0.35
    save("garden_grass", reduce(rgb, 24, mask))

    # Cave: dim boulders and thick roots, darker than anything that can be touched.
    w, h = 640, 360
    cave = [col(14, 9, 20), col(28, 18, 32), col(48, 32, 46), col(76, 54, 62)]
    p = Pen(w, h)
    rnd = np.random.default_rng(6)
    for k in range(11):
        x = (k + rnd.uniform(-.3, .3)) * w / 11
        length = rnd.uniform(70, 230)
        for ox in (-w, 0, w):
            pts = [(x + ox + math.sin(t * 5 + k) * 16 * t, -10 + length * t) for t in np.linspace(0, 1, 9)]
            for a, b, t in zip(pts, pts[1:], np.linspace(1, 0.25, 8)):
                p.line([a, b], (1, 1, 1), 15 * t)
    _, hang = layer(p)
    near, second, _ = cells(w, h, 60, 17, 1.3)
    rock = np.clip((second - near) * 0.7, 0, 14)
    height = rock + noise(w, h, (28, 16), 5) * 10
    rgb = ramp(np.clip(light(height, True, 0.8) * 0.75, 0, 1), cave[:3])
    wide = np.concatenate([hang, hang, hang], 1)
    tube = rounded(wide, 9)[:, w:2 * w]
    lit = ramp(np.clip(light(tube * 1.2 + noise(w, h, (60, 12), 3) * 4, True, 0.9) * 0.9, 0, 1), cave)
    rgb[hang] = lit[hang]
    # Compost dwellers doze in the back of the cave, far too dim to be mistaken for something near.
    size = 130
    dwellers = [(kind, k) for k, kind in enumerate(DECOR["keller"][:4])]
    for x, cell in zip((40, 214, 370, 540), decor_views(dwellers, size, size, 47, 1.0, 1.35)):
        art, m = place(cell, w, h, x, 296 - size)
        rgb[m] = art[m] * (0.30, 0.25, 0.36) + np.array(cave[1]) * 0.55
    save("garden_cave", reduce(rgb, 48))

    # Evening meadow with real hills and clouds.
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    sky = [col(40, 34, 84), col(98, 62, 118), col(190, 104, 118), col(246, 172, 116), col(255, 224, 160)]
    drift = noise(w, h, (3, 5), 19, 5, False)
    rgb = ramp(np.clip(yy / 280 + (drift - .5) * .3, 0, 1), sky)
    n = noise(w, h, (3, 11), 23, 5, False)
    a = (np.clip((n - 0.5) * 5, 0, 1) * 0.7)[..., None]
    rgb = rgb * (1 - a) + ramp(np.clip(light(n * 48, True) * 0.9, 0, 1), [sky[1], sky[3], col(255, 236, 200)]) * a
    sun = np.hypot(xx - 499, yy - 196)
    rgb = np.clip(rgb + np.exp(-(sun / 70) ** 2)[..., None] * np.array([.5, .34, .16]), 0, 1)
    rgb[sun < 30] = np.array([1, .95, .74])
    for k, (base, amp, haze) in enumerate(((226, 46, .55), (250, 34, .25))):
        ridge = base - amp * noise(w, 1, (4 + k, 1), 40 + k, 3)[0]
        m = yy > ridge
        tex = noise(w, h, (40, 24), 50 + k) * 12 + np.minimum(yy - ridge, 40) * 0.4
        body = ramp(np.clip(light(tex, True, 0.9) * 0.85, 0, 1), grass)
        body = body * (1 - haze) + rgb * haze
        rgb[m] = body[m]
    save("garden_meadow", reduce(rgb, 88))


# Ramps of the deadly liquids, from the deep to the lit crest.
LIQUIDS = {
    "slime": [col(12, 34, 18), col(34, 84, 18), col(82, 156, 24), col(164, 226, 48), col(240, 255, 170)],
    "lava": [col(58, 8, 18), col(146, 22, 14), col(232, 84, 14), col(255, 180, 44), col(255, 250, 190)],
    "soup": [col(74, 24, 12), col(156, 70, 12), col(224, 136, 24), col(255, 204, 84), col(255, 250, 206)],
    "mud": [col(20, 16, 12), col(52, 42, 18), col(98, 86, 30), col(158, 152, 58), col(224, 226, 136)],
}


def liquid(stops):
    """Eight frames of a liquid: churning currents, waves on row 16 and bubbles that swell and burst."""
    w, h, phases, fine = 128, 96, 8, 3
    yy, xx = np.mgrid[0:h * fine, 0:w * fine].astype(np.float32) / fine
    currents = noise(w * fine, h * fine, (3, 7), 61, 2)
    cells = []
    for i in range(phases):
        t = i / phases
        line = 16 + 2.2 * np.sin(xx / w * TAU * 2 + t * TAU) + 1.3 * np.sin(xx / w * TAU * 3 - t * TAU + 1)
        depth = yy - line
        churn = 0.5 + 0.5 * np.sin(TAU * (currents * 2.6 + t))
        height = churn ** 2 * 8 + 9 * np.sqrt(np.clip(depth, 0, 7) / 7)
        heat = 0.26 * churn ** 3 + 0.55 * np.exp(-np.clip(depth, 0, 99) / 7) + 0.10
        solid = depth > 0
        for k, (x, size) in enumerate(((18, 6), (52, 4), (79, 7), (110, 5))):
            life = (t + k * 0.29) % 1
            r = size * min(1, life / 0.7)
            if life < 0.8:  # a dome that pushes out of the surface
                d = np.hypot(xx - x, (yy - 17) * 1.1) / max(r, 0.5)
                dome = d < 1
                height = np.where(dome, 20 + 1.6 * r * np.sqrt(np.clip(1 - d ** 2, 0, 1)), height)
                heat = np.where(dome, 0.42 + 0.25 * d ** 4, heat)
                solid |= dome
            else:  # drops of the burst bubble
                q = (life - 0.8) * 5
                for side in (-1, -.3, .4, 1):
                    drop = np.hypot(xx - x - side * 11 * q, yy - 14 + (1.5 - abs(side)) * 14 * q - 13 * q * q) < 1.7
                    heat, solid = np.where(drop, 0.75, heat), solid | drop
        rgb = ramp(np.clip(heat + 0.62 * (light(height * fine, False, 0.9) - 0.42), 0, 1), stops)
        rgb *= 1 - 0.7 * np.clip((depth - 18) / 56, 0, 1)[..., None]
        small = cv2.resize(rgb, (w, h), interpolation=cv2.INTER_AREA)
        cells.append((small[..., ::-1] * 255, cv2.resize(solid.astype(np.float32), (w, h), interpolation=cv2.INTER_AREA) > 0.5))
    return np.concatenate(palette(cells, 28), 1)


def pools():
    save("pools", np.concatenate([liquid(stops) for stops in LIQUIDS.values()], 1))
    water = [col(10, 22, 44), col(20, 58, 92), col(36, 112, 146), col(104, 194, 204), col(226, 252, 246)]
    save("garden_water", liquid(water))


def gullet():
    """Wall of the race tunnel: ribbed, veined flesh with eyes grown into it. Repeats both ways."""
    w, h = 384, 256
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    bend = (noise(w, h, (6, 4), 71, 3) - .5) * 34
    ribs = np.abs(np.sin((yy + bend) * TAU / 128)) ** 0.6 * 17
    near, second, _ = cells(w, h, 70, 72)
    warts = np.clip(9 - near * 0.8, 0, 9)
    height = ribs + warts + noise(w, h, (24, 16), 73) * 13
    flesh = [col(30, 4, 30), col(92, 12, 52), col(168, 34, 76), col(226, 92, 104), col(255, 190, 160)]
    shade = light(height, True, 1.0)
    rgb = ramp(np.clip(shade * (0.62 + 0.55 * noise(w, h, (4, 3), 74, 3)), 0, 1), flesh)
    vein = np.abs(noise(w, h, (7, 5), 75, 3) - .5)
    rgb[vein < 0.012] = rgb[vein < 0.012] * 0.45 + np.array([.16, .06, .34]) * 0.55

    spots = ((58, 52, 21), (176, 118, 27), (300, 60, 17), (104, 196, 15), (330, 190, 24), (236, 214, 12))
    for (x, y, _), cell in zip(spots, prop_views([(WALL_EYE, k % 3, r, 0, FRONT) for k, (_, _, r) in enumerate(spots)], 96, 80, 64)):
        eye, m = place(cell, w, h, x - 48, y - 40)
        rgb[m] = eye[m]
    save("tunnel", reduce(rgb, 56))


def main():
    garden()
    gullet()
    pools()
    for name, look in LOOKS.items():
        far(name, look)
        mid(name, look)
        ground(name, look)


if __name__ == "__main__":
    main()
