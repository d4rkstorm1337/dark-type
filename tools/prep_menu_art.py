#!/usr/bin/env python3
"""Prépare l'écran d'accueil : fond DARK-TYPE retouché + boutons style « PRESS START TO PLAY »."""
import os
import random
import math
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
UI = os.path.join(ROOT, "assets", "ui")
os.makedirs(UI, exist_ok=True)
SRC = os.path.join(UI, "menu_source.jpg")

rng = np.random.default_rng(1337)
random.seed(1337)


def harmonic_patch(arr, x0, x1, y0, y1, iterations=900):
    from scipy.ndimage import gaussian_filter
    out = arr.copy()
    # Initialisation par interpolation horizontale
    L = out[y0:y1, x0 - 1 : x0]
    R = out[y0:y1, x1 : x1 + 1]
    t = np.linspace(0, 1, x1 - x0)[None, :, None]
    out[y0:y1, x0:x1] = L * (1 - t) + R * t
    # Diffusion harmonique : les bords restent les pixels d'origine -> aucune couture
    for _ in range(iterations):
        up = out[y0 - 1 : y1 - 1, x0:x1]
        down = out[y0 + 1 : y1 + 1, x0:x1]
        left = out[y0:y1, x0 - 1 : x1 - 1]
        right = out[y0:y1, x0 + 1 : x1 + 1]
        out[y0:y1, x0:x1] = 0.25 * (up + down + left + right)
    # Nuages subtils pour éviter l'aspect trop lisse
    h, w = y1 - y0, x1 - x0
    clouds = gaussian_filter(rng.normal(size=(h, w)).astype(np.float32), sigma=13.0)
    clouds = clouds / (np.max(np.abs(clouds)) + 1e-6)
    out[y0:y1, x0:x1, 0] += clouds * 16 + 3
    out[y0:y1, x0:x1, 1] += clouds * 12 + 4
    out[y0:y1, x0:x1, 2] += clouds * 22 + 8
    out[y0:y1, x0:x1] *= 0.90
    grain = rng.normal(0, 3.0, (h, w, 1)).astype(np.float32)
    out[y0:y1, x0:x1] += grain
    return np.clip(out, 0, 255)


def build_background():
    img = Image.open(SRC).convert("RGB")
    arr = np.asarray(img).astype(np.float32)
    # Zone de l'ancien bouton "PRESS START TO PLAY" + sous-menu
    arr = harmonic_patch(arr, 400, 940, 580, 742)
    img = Image.fromarray(np.clip(arr, 0, 255).astype(np.uint8), "RGB")
    # Étoiles ajoutées dans la zone reconstruite
    d = ImageDraw.Draw(img, "RGBA")
    for _ in range(110):
        x = random.randint(410, 930)
        y = random.randint(588, 736)
        b = random.randint(120, 255)
        tint = random.choice([(b, b, b), (b, b, 255), (210, 235, 255), (255, 225, 210)])
        if random.random() < 0.12:
            r = 1.4
            d.ellipse([x - r, y - r, x + r, y + r], fill=tint + (230,))
        else:
            d.point((x, y), fill=tint + (random.randint(140, 240),))
    # Léger halo bleu derrière le futur bouton pour la lisibilité
    glow = Image.new("RGBA", img.size, (0, 0, 0, 0))
    gd = ImageDraw.Draw(glow)
    gd.ellipse([430, 590, 915, 750], fill=(4, 12, 28, 120))
    glow = glow.filter(ImageFilter.GaussianBlur(38))
    img = Image.alpha_composite(img.convert("RGBA"), glow).convert("RGB")
    # Upscale 1920x1080 pour un affichage plus net
    img = img.resize((1920, 1080), Image.LANCZOS)
    out = os.path.join(UI, "menu_bg.png")
    img.save(out, optimize=True)
    print("[ui] fond ->", out, img.size)


def hex_points(w, h, scale=1.0, dy=0.0, dx=0.0):
    cx, cy = w * 0.5, h * 0.5
    base = [
        (0.070, 0.085),
        (0.930, 0.085),
        (0.998, 0.500),
        (0.930, 0.915),
        (0.070, 0.915),
        (0.002, 0.500),
    ]
    pts = []
    for x, y in base:
        px = cx + (x * w - cx) * scale + dx
        py = cy + (y * h - cy) * scale + dy
        pts.append((px, py))
    return pts


def make_button(name, w, h, hover, main):
    S = 2
    W, H = w * S, h * S
    base = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    outer = hex_points(W, H, 0.94)
    inner = hex_points(W, H, 0.86)
    accent = hex_points(W, H, 0.985)

    # Halo
    if hover:
        glow_col = (90, 225, 255, 220)
        fill_top = (16, 52, 82, 246)
        fill_bot = (7, 28, 50, 250)
        border_col = (205, 251, 255, 255)
        border_w = 4 * S
        soft_col = (120, 235, 255, 210)
    else:
        glow_col = (35, 175, 235, 135)
        fill_top = (9, 26, 46, 236)
        fill_bot = (4, 13, 27, 246)
        border_col = (104, 229, 255, 255)
        border_w = 3 * S
        soft_col = (80, 190, 235, 130)
    glow = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    gd = ImageDraw.Draw(glow)
    gd.line(outer + [outer[0]], fill=glow_col, width=10 * S, joint="curve")
    glow = glow.filter(ImageFilter.GaussianBlur(6 * S))
    base = Image.alpha_composite(base, glow)

    # Remplissage dégradé dans le masque hexagonal
    mask = Image.new("L", (W, H), 0)
    md = ImageDraw.Draw(mask)
    md.polygon(outer, fill=255)
    arr = np.zeros((H, W, 4), dtype=np.float32)
    for y in range(H):
        t = y / max(1, H - 1)
        col = [fill_top[i] * (1 - t) + fill_bot[i] * t for i in range(4)]
        arr[y, :, :] = col
    # légers reflets horizontaux
    if hover:
        arr[H // 5 : H // 5 + max(2, H // 14), :, 0] += 10
        arr[H // 5 : H // 5 + max(2, H // 14), :, 1] += 28
        arr[H // 5 : H // 5 + max(2, H // 14), :, 2] += 36
    fill = Image.fromarray(np.clip(arr, 0, 255).astype(np.uint8), "RGBA")
    fill.putalpha(mask)
    base = Image.alpha_composite(base, fill)

    draw = ImageDraw.Draw(base, "RGBA")
    # Contour principal + liseré intérieur
    draw.line(outer + [outer[0]], fill=border_col, width=border_w, joint="curve")
    draw.line(inner + [inner[0]], fill=soft_col, width=max(1, int(1.2 * S)))
    # Lignes d'accent horizontales dans les pointes
    mid = H * 0.5
    draw.line([(W * 0.025, mid), (W * 0.095, mid)], fill=border_col, width=2 * S)
    draw.line([(W * 0.975, mid), (W * 0.905, mid)], fill=border_col, width=2 * S)
    # Chevrons latéraux
    for side in (-1, 1):
        cx = W * 0.055 if side < 0 else W * 0.945
        sgn = 1 if side < 0 else -1
        for off in (0.0, 0.016 * W):
            x1 = cx + sgn * off
            draw.line(
                [(x1 + sgn * 0.02 * W, H * 0.34), (x1, mid), (x1 + sgn * 0.02 * W, H * 0.66)],
                fill=soft_col,
                width=max(1, S),
                joint="curve",
            )
    # Rails haut/bas lumineux
    draw.line([(W * 0.12, H * 0.135), (W * 0.88, H * 0.135)], fill=(210, 250, 255, 70), width=max(1, S))
    draw.line([(W * 0.12, H * 0.865), (W * 0.88, H * 0.865)], fill=(120, 220, 250, 45), width=max(1, S))
    # Petits taquets décoratifs près des coins
    for x in (0.10, 0.90):
        for y in (0.135, 0.865):
            cx, cy = W * x, H * y
            draw.line([(cx - 10 * S, cy), (cx + 10 * S, cy)], fill=(190, 245, 255, 150), width=max(1, S))
    # Ticks lumineux à l'intérieur des pointes
    for side in (-1, 1):
        px = W * (0.038 if side < 0 else 0.962)
        col = (190, 248, 255, 220) if hover else (110, 220, 250, 190)
        draw.polygon(
            [(px - 6 * S, mid), (px, mid - 6 * S), (px + 6 * S, mid), (px, mid + 6 * S)],
            fill=col,
        )
    # Fine trame de balayage
    scan = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    sd = ImageDraw.Draw(scan)
    for y in range(0, H, 4 * S):
        sd.line([(0, y), (W, y)], fill=(150, 230, 255, 10 if not hover else 16), width=1)
    scan.putalpha(Image.composite(scan.getchannel("A"), Image.new("L", (W, H), 0), mask))
    base = Image.alpha_composite(base, scan)

    # Downsample
    final = base.resize((w, h), Image.LANCZOS)
    path = os.path.join(UI, name)
    final.save(path)
    print("[ui] bouton ->", path, final.size)


def build_vectorball():
    """Boule vectorielle ombrée (blanche, teintée à l'affichage) avec halo additif."""
    S = 128
    img = np.zeros((S, S, 4), dtype=np.uint8)
    c = S * 0.5
    R = S * 0.36
    lx, ly, lz = -0.45, -0.55, 0.70
    ln = math.sqrt(lx * lx + ly * ly + lz * lz)
    lx, ly, lz = lx / ln, ly / ln, lz / ln
    for y in range(S):
        for x in range(S):
            dx = (x + 0.5 - c) / R
            dy = (y + 0.5 - c) / R
            rr = math.sqrt(dx * dx + dy * dy)
            if rr <= 1.0:
                nz = math.sqrt(max(0.0, 1.0 - rr * rr))
                diff = max(0.0, dx * lx + dy * ly + nz * lz)
                rim = (1.0 - nz) ** 2 * 0.45
                spec = max(0.0, dx * -0.35 + dy * -0.45 + nz * 0.82) ** 28 * 0.95
                val = min(1.0, 0.16 + 0.95 * diff + rim + spec)
                img[y, x] = (int(255 * val), int(255 * val), int(255 * val), 255)
            else:
                g = math.exp(-(rr - 1.0) * 5.2) * 0.38
                img[y, x] = (255, 255, 255, int(255 * g))
    path = os.path.join(UI, "vectorball.png")
    Image.fromarray(img, "RGBA").save(path)
    print("[ui] vectorball ->", path)


def build_buttons():
    make_button("btn_main.png", 1400, 140, hover=False, main=True)
    make_button("btn_main_hover.png", 1400, 140, hover=True, main=True)
    make_button("btn_small.png", 1240, 200, hover=False, main=False)
    make_button("btn_small_hover.png", 1240, 200, hover=True, main=False)


if __name__ == "__main__":
    build_background()
    build_buttons()
    build_vectorball()
