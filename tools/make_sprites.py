"""Makes all original sprite sheets of RegenwurmJakob and holds the pen for the few drawn ones.

Figures, props and scenery are sculpted (make_sculpts.py), terrain and backdrops come from height
fields (make_scenery.py). Run from the project root:

    pip install cairocffi numpy opencv-python-headless
    python tools/make_sprites.py
"""
import math
from pathlib import Path

import cairocffi as cairo
import cv2
import numpy as np

OUT = Path("assets/sheets")
S = 4
INK = (0.09, 0.05, 0.11)


def mix(a, b, t):
    return tuple(x + (y - x) * t for x, y in zip(a, b))


def dark(col, t=0.5):
    """Shadows drift towards violet and lights towards warm yellow, never to plain grey."""
    return mix(col, (0.14, 0.02, 0.24), t)


def light(col, t=0.45):
    return mix(col, (1.0, 0.97, 0.80), t)


class Pen:
    """A cell to draw on, in sprite pixels."""

    def __init__(self, w, h):
        self.w, self.h = w, h
        self.flat = False  # tiles that repeat must not be shaded as one body
        self.surf = cairo.ImageSurface(cairo.FORMAT_ARGB32, w * S, h * S)
        self.c = cairo.Context(self.surf)
        self.c.scale(S, S)
        self.c.set_line_cap(cairo.LINE_CAP_ROUND)
        self.c.set_line_join(cairo.LINE_JOIN_ROUND)

    def _paint(self, fill, edge, lw):
        if fill:
            self._volume(fill, bool(edge))
        if edge:
            self.c.set_source_rgb(*edge)
            self.c.set_line_width(lw)
            self.c.stroke_preserve()
        self.c.new_path()

    def _volume(self, fill, solid):
        """Fills the current path as a lit, rounded body: light from the upper left."""
        c = self.c
        x0, y0, x1, y1 = c.path_extents()
        w, h = x1 - x0, y1 - y0
        if self.flat or min(w, h) < (4.5 if solid else 9) or max(fill) < 0.2:
            c.set_source_rgb(*fill)
            c.fill_preserve()
            return
        strength = 1.0 if solid else 0.45
        grad = cairo.LinearGradient(x0 + w * 0.2, y0, x0 + w * 0.8, y1)
        for stop, col in ((0, light(fill, 0.30 * strength)), (0.32, fill), (0.62, dark(fill, 0.16 * strength)), (1, dark(fill, 0.46 * strength))):
            grad.add_color_stop_rgb(stop, *col)
        c.set_source(grad)
        c.fill_preserve()
        if not solid:
            return
        path = c.copy_path()

        def crescent(dx, dy, col, alpha):
            c.save()
            c.clip()
            c.rectangle(x0 - w, y0 - h, 3 * w, 3 * h)
            c.translate(dx, dy)
            c.append_path(path)
            c.set_fill_rule(cairo.FILL_RULE_EVEN_ODD)
            c.set_source_rgba(*col, alpha)
            c.fill()
            c.restore()
            c.new_path()
            c.append_path(path)
        d = min(w, h)
        crescent(-d * 0.15, -d * 0.17, dark(fill, 0.62), 0.62)  # core shadow
        crescent(-d * 0.045, -d * 0.05, light(mix(fill, (0.45, 0.55, 1.0), 0.45), 0.2), 0.55)  # cool bounce light
        crescent(d * 0.07, d * 0.08, light(fill, 0.75), 0.75)  # lit rim

    def oval(self, x, y, rx, ry, fill, edge=None, lw=1.4, rot=0.0):
        self.c.save()
        self.c.translate(x, y)
        self.c.rotate(rot)
        self.c.scale(max(rx, 0.01), max(ry, 0.01))
        self.c.arc(0, 0, 1, 0, math.tau)
        self.c.restore()
        self._paint(fill, edge, lw)

    def poly(self, pts, fill, edge=None, lw=1.4):
        self.c.move_to(*pts[0])
        for p in pts[1:]:
            self.c.line_to(*p)
        self.c.close_path()
        self._paint(fill, edge, lw)

    def blob(self, pts, fill, edge=None, lw=1.4):
        """Smooth closed curve through the points."""
        n = len(pts)
        self.c.move_to(*pts[0])
        for i in range(n):
            p0, p1, p2, p3 = (pts[(i + k) % n] for k in (-1, 0, 1, 2))
            a = (p1[0] + (p2[0] - p0[0]) / 6, p1[1] + (p2[1] - p0[1]) / 6)
            b = (p2[0] - (p3[0] - p1[0]) / 6, p2[1] - (p3[1] - p1[1]) / 6)
            self.c.curve_to(*a, *b, *p2)
        self.c.close_path()
        self._paint(fill, edge, lw)

    def line(self, pts, col, lw):
        def stroke(colour, width, off=0.0):
            self.c.move_to(pts[0][0] - off, pts[0][1] - off)
            for p in pts[1:]:
                self.c.line_to(p[0] - off, p[1] - off)
            self.c.set_source_rgb(*colour)
            self.c.set_line_width(width)
            self.c.stroke()
        if lw < 4 or max(col) < 0.2:
            stroke(col, lw)
            return
        stroke(dark(col, 0.5), lw)
        stroke(col, lw * 0.72, lw * 0.10)
        stroke(light(col, 0.55), lw * 0.22, lw * 0.20)

    def raw(self):
        self.surf.flush()
        a = np.frombuffer(self.surf.get_data(), np.uint8).reshape(self.h * S, self.w * S, 4)
        return cv2.resize(a, (self.w, self.h), interpolation=cv2.INTER_AREA)


def finish(frames, colors=28, outline=True):
    colors = max(colors * 2, 48)
    """Hard alpha, shared palette and outline for a list of BGRA frames; joins them."""
    sheet = np.concatenate(frames, axis=1)
    alpha = sheet[..., 3] > 118
    bgr = sheet[..., :3].astype(np.float32)
    bgr = bgr * (255.0 / np.maximum(sheet[..., 3:4], 1))
    px = np.clip(bgr[alpha], 0, 255)
    cv2.setRNGSeed(7)
    crit = (cv2.TERM_CRITERIA_EPS + cv2.TERM_CRITERIA_MAX_ITER, 14, 1.0)
    sample = np.ascontiguousarray(px[:: max(1, len(px) // 24000)], np.float32)
    _, _, centers = cv2.kmeans(sample, colors, None, crit, 2, cv2.KMEANS_PP_CENTERS)
    out = np.zeros(sheet.shape, np.uint8)
    dist = ((px[:, None, :] - centers[None]) ** 2).sum(2).argmin(1)
    out[alpha, :3] = centers[dist].astype(np.uint8)
    out[alpha, 3] = 255
    if outline:
        n, w = len(frames), frames[0].shape[1]
        for i in range(n):
            cell, m = out[:, i * w:(i + 1) * w], alpha[:, i * w:(i + 1) * w].astype(np.uint8)
            ring = cv2.dilate(m, np.array([[0, 1, 0], [1, 1, 1], [0, 1, 0]], np.uint8)) & (1 - m)
            cell[ring > 0] = (28, 13, 23, 255)
    return out


def save(name, img):
    cv2.imwrite(str(OUT / f"{name}.png"), img, [cv2.IMWRITE_PNG_COMPRESSION, 9])
    print(f"{name}: {img.shape[1]}x{img.shape[0]}")


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    import make_scenery

    make_scenery.main()
    import make_effects

    make_effects.main()
    import make_sculpts

    make_sculpts.main()
    import make_cards

    make_cards.main()
