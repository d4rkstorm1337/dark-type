#!/usr/bin/env python3
"""Génère les textures procédurales (panneaux de coque, roche) utilisées par Blender."""
import os
import random
import math
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "assets", "textures")
os.makedirs(OUT, exist_ok=True)
S = 512


def fbm(shape, seed=0, octaves=5, base=4.0):
    rng = np.random.default_rng(seed)
    h, w = shape
    acc = np.zeros(shape, dtype=np.float32)
    amp = 0.5
    norm = 0.0
    for o in range(octaves):
        n = int(base * (2 ** o))
        g = rng.random((n + 1, n + 1)).astype(np.float32)
        ys = np.linspace(0, n, h, endpoint=False)
        xs = np.linspace(0, n, w, endpoint=False)
        y0 = ys.astype(int)
        x0 = xs.astype(int)
        fy = (ys - y0)[:, None]
        fx = (xs - x0)[None, :]
        fy = fy * fy * (3 - 2 * fy)
        fx = fx * fx * (3 - 2 * fx)
        a = g[np.ix_(y0, x0)]
        b = g[np.ix_(y0, x0 + 1)]
        c = g[np.ix_(y0 + 1, x0)]
        d = g[np.ix_(y0 + 1, x0 + 1)]
        val = (a * (1 - fx) + b * fx) * (1 - fy) + (c * (1 - fx) + d * fx) * fy
        acc += val * amp
        norm += amp
        amp *= 0.5
    return acc / norm


def panel_texture(name, base, seam, hi, accent=None, seed=1, vents=True):
    rng = random.Random(seed)
    arr = np.zeros((S, S, 3), dtype=np.float32)
    arr[:] = base
    # subtle brushed noise
    noise = fbm((S, S), seed=seed, octaves=4, base=3.0)
    arr += (noise[..., None] - 0.5) * 26.0
    img = Image.fromarray(np.clip(arr, 0, 255).astype(np.uint8), "RGB")
    d = ImageDraw.Draw(img, "RGBA")

    # Découpage en panneaux (lignes de seam - échelle 512, répétable sur les bords)
    xs = [0, 128, 256, 384, 512]
    zs = [0, 170, 340, 512]
    # variation légère de teinte par panneau
    for i in range(len(xs) - 1):
        for j in range(len(zs) - 1):
            v = rng.uniform(-14, 14)
            col = tuple(int(np.clip(c + v, 0, 255)) for c in base)
            d.rectangle([xs[i], zs[j], xs[i + 1], zs[j + 1]], fill=col + (150,))

    def wrap_line(x1, y1, x2, y2, col, width=2):
        for dx in (-S, 0, S):
            for dy in (-S, 0, S):
                d.line([x1 + dx, y1 + dy, x2 + dx, y2 + dy], fill=col, width=width)

    def wrap_rect(x1, y1, x2, y2, col):
        for dx in (-S, 0, S):
            for dy in (-S, 0, S):
                d.rectangle([x1 + dx, y1 + dy, x2 + dx, y2 + dy], outline=col, width=3)

    # seams + liserés clairs
    for x in xs:
        wrap_line(x, 0, x, S, seam + (255,), 3)
        wrap_line(x + 3, 0, x + 3, S, hi + (120,), 1)
    for y in zs:
        wrap_line(0, y, S, y, seam + (255,), 3)
        wrap_line(0, y + 3, S, y + 3, hi + (120,), 1)

    # Panneaux internes aléatoires
    for _ in range(14):
        x = rng.choice(xs[:-1]) + rng.choice([0, 0, 64])
        y = rng.randrange(0, S, 20)
        w = rng.choice([32, 48, 64])
        h = rng.choice([24, 32, 48, 64])
        wrap_rect(x + 4, y + 4, x + w, y + h, seam + (200,))

    # Rivets le long des seams
    for x in xs:
        for y in range(14, S, 26):
            for dx in (-8, 8):
                for dxw in (-S, 0, S):
                    px, py = x + dx + dxw, y
                    d.ellipse([px - 2, py - 2, px + 2, py + 2], fill=seam + (255,))
                    d.ellipse([px - 2, py - 3, px + 1, py], fill=hi + (190,))
    for y in zs:
        for x in range(14, S, 26):
            for dy in (-8, 8):
                for dyw in (-S, 0, S):
                    px, py = x, y + dy + dyw
                    d.ellipse([px - 2, py - 2, px + 2, py + 2], fill=seam + (255,))
                    d.ellipse([px - 2, py - 3, px + 1, py], fill=hi + (190,))

    # Grilles / ouies
    if vents:
        for vx, vy in [(150, 190), (310, 60), (420, 380)]:
            d.rectangle([vx, vy, vx + 52, vy + 28], fill=tuple(max(0, c - 45) for c in base) + (255,), outline=seam + (255,), width=2)
            for k in range(5):
                d.rectangle([vx + 5, vy + 4 + k * 4, vx + 47, vy + 6 + k * 4], fill=seam + (255,))

    # Lignes de sécurité / marquages accent
    if accent is not None:
        d.rectangle([130, 410, 190, 424], fill=accent + (255,))
        d.rectangle([330, 100, 352, 160], fill=accent + (230,))
        for k in range(6):
            d.polygon([(400 + k * 8, 250), (406 + k * 8, 250), (396 + k * 8, 268), (390 + k * 8, 268)], fill=accent + (220,))
        d.rectangle([60, 60, 100, 70], fill=accent + (200,))

    # Petites stencils techniques
    for _ in range(10):
        x = rng.randrange(8, S - 50)
        y = rng.randrange(8, S - 16)
        col = rng.choice([seam, hi])
        d.rectangle([x, y, x + rng.choice([8, 12, 20]), y + 3], fill=col + (220,))
        if rng.random() < 0.5:
            d.rectangle([x, y + 6, x + rng.choice([5, 8]), y + 8], fill=col + (200,))

    # Rayures / usure
    for _ in range(26):
        x = rng.randrange(S)
        y = rng.randrange(S)
        ln = rng.randrange(6, 28)
        ang = rng.uniform(0, math.tau)
        x2 = x + math.cos(ang) * ln
        y2 = y + math.sin(ang) * ln
        wrap_line(x, y, x2, y2, hi + (rng.randrange(40, 110),), 1)

    # Micro-impuretés et grain
    arr = np.array(img).astype(np.float32)
    rngn = np.random.default_rng(seed + 99)
    arr += rngn.normal(0, 4.0, arr.shape)
    img = Image.fromarray(np.clip(arr, 0, 255).astype(np.uint8), "RGB")
    img = img.filter(ImageFilter.SMOOTH)
    img.save(os.path.join(OUT, name))


def rock_texture():
    rng = np.random.default_rng(7)
    n1 = fbm((S, S), seed=3, octaves=5, base=4.0)
    n2 = fbm((S, S), seed=9, octaves=4, base=9.0)
    crack = np.abs(fbm((S, S), seed=21, octaves=4, base=5.0) - 0.5)
    crack = np.clip(1.0 - crack * 9.0, 0, 1) ** 3
    base = np.array([92.0, 78.0, 68.0])
    light = np.array([150.0, 130.0, 114.0])
    dark = np.array([38.0, 32.0, 30.0])
    t = np.clip((n1 * 0.7 + n2 * 0.5) * 1.2 - 0.15, 0, 1)[..., None]
    arr = dark * (1 - t) + (base * (1 - n2[..., None] * 0.5) + light * (n2[..., None] * 0.5)) * t
    arr *= (1.0 - 0.55 * crack[..., None])
    arr += rng.normal(0, 6.0, arr.shape)
    img = Image.fromarray(np.clip(arr, 0, 255).astype(np.uint8), "RGB")
    # cratères
    d = ImageDraw.Draw(img, "RGBA")
    r = random.Random(11)
    for _ in range(22):
        cx, cy = r.randrange(S), r.randrange(S)
        rad = r.randrange(5, 26)
        for dx in (-S, 0, S):
            for dy in (-S, 0, S):
                d.ellipse([cx + dx - rad, cy + dy - rad, cx + dx + rad, cy + dy + rad], outline=(25, 20, 18, 130), width=2)
                d.ellipse([cx + dx - rad + 3, cy + dy - rad + 3, cx + dx + rad - 3, cy + dy + rad - 3], fill=(120, 105, 92, 22))
    img.save(os.path.join(OUT, "rock.png"))


if __name__ == "__main__":
    panel_texture(
        "hull_white.png",
        base=(206, 212, 226),
        seam=(122, 132, 152),
        hi=(250, 252, 255),
        accent=(200, 38, 34),
        seed=1,
    )
    panel_texture(
        "hull_dark.png",
        base=(38, 44, 60),
        seam=(14, 17, 27),
        hi=(86, 96, 122),
        accent=(220, 150, 40),
        seed=2,
    )
    panel_texture(
        "hull_red.png",
        base=(168, 34, 28),
        seam=(72, 10, 9),
        hi=(245, 112, 86),
        accent=(232, 222, 200),
        seed=3,
        vents=False,
    )
    panel_texture(
        "hull_enemy.png",
        base=(82, 58, 122),
        seam=(32, 20, 54),
        hi=(150, 118, 200),
        accent=(245, 118, 32),
        seed=4,
    )
    panel_texture(
        "hull_boss.png",
        base=(60, 61, 78),
        seam=(23, 24, 34),
        hi=(112, 114, 140),
        accent=(206, 140, 44),
        seed=5,
    )
    panel_texture(
        "hull_gold.png",
        base=(178, 124, 52),
        seam=(82, 52, 16),
        hi=(252, 214, 132),
        accent=(44, 30, 15),
        seed=6,
        vents=False,
    )
    rock_texture()
    print("textures ok ->", OUT)
