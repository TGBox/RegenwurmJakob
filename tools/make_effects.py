"""Shots, explosions, particles and the title lettering."""
import math

import cairocffi as cairo
import cv2
import numpy as np

import make_scenery as sc
from make_sculpts import CLOD, POTATO, ROCKET, SOUP, SPORES, palette, prop_views, turns
from make_sprites import INK, Pen, finish, save

TAU = math.tau


def star(p, x, y, r, r2, n, col, turn=0.0, edge=None, lw=1.4):
    pts = []
    for i in range(n * 2):
        a = i / (n * 2) * TAU + turn
        q = r if i % 2 == 0 else r2
        pts.append((x + math.cos(a) * q, y + math.sin(a) * q))
    p.poly(pts, col, edge, lw)


FIRE = [(.16, .07, .16), (.36, .09, .12), (.84, .20, .06), (1, .55, .08), (1, .88, .36), (1, 1, .92)]
PLASMA = [(.03, .16, .34), (.05, .44, .55), (.16, .82, .62), (.60, 1, .72), (.94, 1, .92), (1, 1, 1)]
EMBER = [(.24, .03, .08), (.55, .07, .05), (.90, .28, .05), (1, .62, .12), (1, .92, .52), (1, 1, .92)]
CELL, FINE = 48, 144


def picture(rgb, solid):
    """Shrinks a finely painted cell into the form that `palette` takes."""
    small = cv2.resize(rgb.astype(np.float32), (CELL, CELL), interpolation=cv2.INTER_AREA)
    return small[..., ::-1] * 255, cv2.resize(solid.astype(np.float32), (CELL, CELL), interpolation=cv2.INTER_AREA) > 0.5


def field():
    y, x = np.mgrid[0:FINE, 0:FINE].astype(np.float32) * (CELL / FINE) - CELL / 2
    return x, y


def explosion(t):
    """Boiling fireball that cools down to smoke and tears apart, t from 0 to 1."""
    x, y = field()
    boil = sc.noise(FINE, FINE, (5, 5), 81, 5)
    size = 12 + 14 * t ** 0.6
    away = np.hypot(x, y)
    body = 1 - away / size - np.clip(away - 18, 0, 9) * 0.3 + (boil - 0.5) * (0.9 + 1.5 * t) - max(0, t - 0.45) * 1.1
    lumps = sc.light(boil * 34, True, 1.0)
    heat = np.clip(body * 1.5 + 0.62 - 0.95 * t, 0, 1) * (1 - 0.35 * t) + 0.30 * (lumps - 0.5)
    return picture(np.clip(sc.ramp(np.clip(heat, 0, 1), FIRE) + 0.42 * t * lumps[..., None] * np.array([.8, .7, .85]), 0, 1), body > 0)


def comet(i, r, stops):
    """Glowing ball that flies to the right and drags licking flames behind it."""
    x, y = field()
    turbulence = np.roll(sc.noise(FINE, FINE, (6, 9), 83, 4), -i * FINE // 4, 1) - 0.5
    back = np.clip(-x / 25, 0, 1)
    width = r * (1 - back ** 1.3) + 0.01
    across = np.abs(y + turbulence * 16 * back) / width
    ball = 1 - np.hypot(np.maximum(x, 0) / r, across)
    body = ball + turbulence * (0.35 + 1.1 * back)
    return picture(sc.ramp(np.clip(body * 1.25 + 0.12 - 0.25 * back, 0, 1), stops), (body > 0) & (x > -24))


def dust(i):
    """White puff that the game tints; it thins out over three frames."""
    x, y = field()
    curl = sc.noise(FINE, FINE, (4, 4), 90 + i, 4)
    body = 1 - np.hypot(x, y * 1.15) / (13 + i) + (curl - 0.5) * 1.5 - i * 0.14
    shade = 0.62 + 0.42 * sc.light(curl * 30 + np.clip(body, 0, .5) * 30, True, 1.0)
    return picture(np.clip(shade, 0, 1)[..., None].repeat(3, 2), body > 0)


def effects():
    fire = [explosion(i / 5) for i in range(6)]  # 0-5
    for r, stops in ((8, PLASMA), (12, FIRE), (10, EMBER)):  # 6-9 plasma, 10-13 mega plasma, 14-17 fireball
        fire += [comet(i, r, stops) for i in range(4)]
    # 18-19 toothpaste rocket, 20-23 wobbling blob of soup
    shots = prop_views([*turns(ROCKET, 0, 2, 0, .25), *turns(SOUP, 0, 4, 0, .9)], CELL, CELL, 48)
    p = Pen(CELL, CELL)  # 24 star, white so that the game can tint it
    star(p, 24, 24, 13, 5.5, 5, (1, 1, 1), -TAU / 4, INK, 2)
    drop = Pen(CELL, CELL)  # 28 drop
    drop.blob([(24, 14), (31, 26), (24, 34), (17, 26)], (1, 1, 1), INK, 2)
    marks = np.split(finish([p.raw(), drop.raw()], 16), 2, 1)
    puffs = [np.dstack([rgb, m * 255]).astype(np.uint8) for rgb, m in map(dust, range(3))]  # 25-27
    # 29-32 puff of spores, 33 thrown potato with shoots, 34-35 clods of earth
    thrown = prop_views([*turns(SPORES, 0, 4, 0, .9), (POTATO, 0, 0, 0, 1.1), (CLOD, 0, 0, 0, 1.2), (CLOD, 1, 0, 0, 1.2)], CELL, CELL, 48)
    save("effects", np.concatenate([*palette(fire, 72), *shots, marks[0], *puffs, marks[1], *thrown], 1))


def lettering():
    """Bulging letters that jump around on an arc, lit like the terrain."""
    w, h, q = 420, 124, 4
    surf = cairo.ImageSurface(cairo.FORMAT_A8, w * q, h * q)
    c = cairo.Context(surf)
    c.scale(q, q)
    c.select_font_face("Poppins", cairo.FONT_SLANT_NORMAL, cairo.FONT_WEIGHT_BOLD)
    c.set_line_join(cairo.LINE_JOIN_ROUND)
    for text, size, base, arc, gap in (("REGENWURM", 50, 56, 10, -2.5), ("JAKOB", 72, 114, -6, -2)):
        c.set_font_size(size)
        widths = [c.text_extents(ch)[4] + gap for ch in text]
        x = (w - sum(widths)) / 2
        for i, (ch, adv) in enumerate(zip(text, widths)):
            u = (x + adv / 2 - w / 2) / (w / 2)
            c.save()
            c.translate(x + adv / 2, base + arc * u * u + (-3 if i % 2 else 2))
            c.rotate(u * arc / 60 + (0.05 if i % 2 else -0.05))
            k = 1.08 if i % 3 == 0 else 1.0
            c.scale(k, k * 1.06)
            c.move_to(-adv / 2, 0)
            c.text_path(ch)
            c.set_line_width(3.2)
            c.stroke_preserve()
            c.fill()
            c.restore()
            x += adv
    surf.flush()
    raw = np.frombuffer(surf.get_data(), np.uint8).reshape(h * q, surf.get_stride())[:, :w * q]
    mask = cv2.resize(raw, (w, h), interpolation=cv2.INTER_AREA) > 120
    height = sc.rounded(np.pad(mask, 6), 10)[6:-6, 6:-6]
    height = height * 1.25 + sc.noise(w, h, (50, 15), 4) * 3
    # Segments like on a worm.
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    height -= np.clip(np.cos((yy + np.sin(xx / 14) * 2) * TAU / 11) - 0.72, 0, 1) * 6
    shade = np.clip(sc.light(height, False, 1.0), 0, 1)
    warm = np.clip(yy / h, 0, 1)[..., None]
    top = sc.ramp(shade, [sc.col(74, 14, 34), sc.col(176, 56, 44), sc.col(240, 126, 74), sc.col(255, 206, 150), sc.col(255, 250, 226)])
    low = sc.ramp(shade, [sc.col(96, 30, 8), sc.col(206, 92, 12), sc.col(252, 176, 28), sc.col(255, 228, 96), sc.col(255, 255, 220)])
    rgb = top * (1 - warm) + low * warm
    m8 = mask.astype(np.uint8)
    ink = cv2.dilate(m8, cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (7, 7))).astype(bool)
    glow = cv2.dilate(m8, cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (11, 11))).astype(bool)
    drop = np.roll(ink, (4, 3), (0, 1))
    out = np.zeros_like(rgb)
    out[glow] = sc.col(150, 214, 40)
    out[drop] = sc.col(30, 8, 34)
    out[ink] = INK
    out[mask] = rgb[mask]
    save("logo", sc.reduce(out, 48, glow | drop))


def main():
    effects()
    lettering()
