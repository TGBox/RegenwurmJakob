"""Small paintings for the level select, put together from the finished sheets."""
import cv2
import numpy as np

from make_scenery import reduce
from make_sprites import OUT, save

W, H = 96, 44
Z = 2  # painted twice as big


def sheet(name, frame=0, width=None):
    img = cv2.imread(str(OUT / f"{name}.png"), cv2.IMREAD_UNCHANGED).astype(np.float32) / 255
    return img if width is None else img[:, frame * width:(frame + 1) * width]


def stick(card, img, x, y, scale=1.0, flip=False):
    """Puts a figure on the card; x is its middle and y its lower edge."""
    ys, xs = np.where(img[..., 3] > 0)
    img = img[ys.min():ys.max() + 1, xs.min():xs.max() + 1]
    if flip:
        img = img[:, ::-1]
    img = cv2.resize(img, None, fx=scale, fy=scale, interpolation=cv2.INTER_AREA)
    h, w = img.shape[:2]
    x0, y0 = int(x - w / 2), int(y - h)
    ax, ay = max(0, x0), max(0, y0)
    bx, by = min(card.shape[1], x0 + w), min(card.shape[0], y0 + h)
    part = img[ay - y0:by - y0, ax - x0:bx - x0]
    a = part[..., 3:]
    card[ay:by, ax:bx] = card[ay:by, ax:bx] * (1 - a) + part[..., :3] * a


def world(skin):
    """Sky with its celestial creature above a strip of ground."""
    far = sheet(f"{skin}_far")[..., :3]
    card = cv2.resize(far[10:241, 68:572], (W * Z, H * Z), interpolation=cv2.INTER_AREA)
    top = sheet(f"{skin}_top")
    for x in range(0, W * Z, top.shape[1]):
        part = top[:, :min(top.shape[1], W * Z - x)]
        stick_ground(card, part, x, H * Z - 20)
    return card


def stick_ground(card, img, x, y):
    img = img[:card.shape[0] - y]
    a = img[..., 3:]
    area = card[y:y + img.shape[0], x:x + img.shape[1]]
    area[:] = area * (1 - a) + img[..., :3] * a


def main():
    hero = sheet("hero", 0, 85)
    cards = []
    for skin, name, frame, width in (
        ("schrott", "boss_horst", 0, 196), (None, None, 0, 0), ("amt", "boss_locher", 0, 160), ("rohr", "boss_quietsch", 0, 160),
        ("snot", None, 0, 0), ("suppe", "boss_suppe", 0, 196), ("planet", "mobs", 0, 80), ("ohr", "boss_schmalz", 0, 160), ("keller", "boss_knoll", 0, 196),
    ):
        if skin is None:  # tunnel race
            card = tunnel()
            stick(card, sheet("hero_barrow", 0, 80), 96, 84, 0.95)
            stick(card, sheet("special", 18, 96), 34, 60, 0.6)
            stick(card, sheet("special", 16, 96), 150, 40, 0.5)
        elif skin == "snot":
            card = world("suppe") * np.array([0.5, 1.0, 0.65])
            stick(card, sheet("special", 22, 96), 96, 92, 1.1)
            stick(card, sheet("sepp", 0, 108), 44, 72, 0.6)
            stick(card, sheet("hero", 26, 85), 146, 64, 0.62, True)
        elif skin == "planet":
            card = world(skin)
            stick(card, sheet("special", 5, 96), 130, 80, 0.9, True)
            stick(card, hero, 50, 80, 0.66)
        else:
            card = world(skin)
            stick(card, sheet(name, frame, width), 136, 86, 0.62, True)
            stick(card, hero, 44, 80, 0.66)
        cards.append(card)
    garden = cv2.resize(sheet("garden_cave")[80:311, 60:564, :3], (W * Z, H * Z), interpolation=cv2.INTER_AREA) * 1.3
    stick_ground(garden, sheet("garden_grass"), 0, H * Z - 18)
    stick(garden, sheet("garden_mole", 1, 144), 44, 92, 0.72)
    stick(garden, sheet("garden_mobs", 12, 48), 170, 76, 1.0)
    stick(garden, sheet("garden_worm", 0, 26), 128, 76, 1.3)
    for k in range(4):
        stick(garden, sheet("garden_worm", 2, 26), 118 - k * 8, 78, 0.9)
    stick(garden, sheet("garden_worm", 0, 26), 128, 74, 1.3)
    cards.append(garden)
    small = [cv2.resize(np.clip(c, 0, 1).astype(np.float32), (W, H), interpolation=cv2.INTER_AREA) for c in cards]
    save("cards", reduce(np.concatenate(small, 1)[..., ::-1], 128, dither=0.02))


def tunnel():
    """The gullet seen from inside."""
    wall = sheet("tunnel")[..., :3].astype(np.float32)
    yy, xx = np.mgrid[0:H * Z, 0:W * Z].astype(np.float32)
    dx, dy = (xx - W) / 96, (yy - H) / 44
    r = np.maximum(np.hypot(dx, dy), 0.02)
    u = (np.arctan2(dy, dx) / (2 * np.pi) * 2 % 1) * wall.shape[1]
    v = (0.52 / r * 0.6 % 1) * wall.shape[0]
    img = cv2.remap(wall, u.astype(np.float32), v.astype(np.float32), cv2.INTER_LINEAR, borderMode=cv2.BORDER_WRAP)
    return img * np.clip(r * 1.1, 0, 0.9)[..., None]
