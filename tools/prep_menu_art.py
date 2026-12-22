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


def build_vu_assets():
    """Habillage des VU-mètres : panneau verre/métal, LED arrondie et ligne de crête."""
    # --- LED (blanche, teintée dans le jeu) ---
    S = 4
    W, H = 512 * S, 24 * S
    glow = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    gd = ImageDraw.Draw(glow)
    gd.rounded_rectangle([10 * S, 3 * S, W - 10 * S, H - 3 * S], radius=9 * S, fill=(255, 255, 255, 130))
    glow = glow.filter(ImageFilter.GaussianBlur(4 * S))
    core_mask = Image.new("L", (W, H), 0)
    md = ImageDraw.Draw(core_mask)
    md.rounded_rectangle([16 * S, 6 * S, W - 16 * S, H - 6 * S], radius=6 * S, fill=255)
    arr = np.zeros((H, W, 4), dtype=np.float32)
    yy = np.linspace(-1, 1, H, dtype=np.float32)[:, None]
    bright = 0.62 + 0.38 * np.exp(-(yy * 2.3) ** 2)
    arr[..., :3] = 255.0 * bright[..., None]
    arr[..., 3] = np.asarray(core_mask, dtype=np.float32) * 1.0
    core = Image.fromarray(np.clip(arr, 0, 255).astype(np.uint8), "RGBA")
    led = Image.alpha_composite(glow, core).resize((512, 24), Image.LANCZOS)
    led.save(os.path.join(UI, "vu_led.png"))

    # --- Ligne de crête lumineuse ---
    W, H = 512, 20
    S = 4
    Wb, Hb = W * S, H * S
    layer = Image.new("RGBA", (Wb, Hb), (0, 0, 0, 0))
    ld = ImageDraw.Draw(layer)
    ld.rounded_rectangle([8 * S, Hb // 2 - 5 * S, Wb - 8 * S, Hb // 2 + 5 * S], radius=5 * S, fill=(255, 255, 255, 230))
    ld.rounded_rectangle([16 * S, Hb // 2 - 2 * S, Wb - 16 * S, Hb // 2 + 2 * S], radius=2 * S, fill=(255, 255, 255, 255))
    glow = layer.filter(ImageFilter.GaussianBlur(5 * S))
    peak = Image.alpha_composite(glow, layer).resize((W, H), Image.LANCZOS)
    peak.save(os.path.join(UI, "vu_peak.png"))

    # --- Panneau VU (640x320, verre sombre + cadres cyan + graduations colorées) ---
    W, H = 640 * 2, 320 * 2
    panel = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    # halo cyan extérieur
    halo = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    hd = ImageDraw.Draw(halo)
    hd.rounded_rectangle([18, 18, W - 18, H - 18], radius=48, outline=(60, 185, 255, 180), width=10)
    halo = halo.filter(ImageFilter.GaussianBlur(14))
    panel = Image.alpha_composite(panel, halo)

    # corps en dégradé vertical dans un masque arrondi
    body_mask = Image.new("L", (W, H), 0)
    bmd = ImageDraw.Draw(body_mask)
    bmd.rounded_rectangle([14, 14, W - 14, H - 14], radius=44, fill=255)
    grad = np.zeros((H, W, 4), dtype=np.float32)
    t = np.linspace(0.0, 1.0, H, dtype=np.float32)[:, None]
    grad[..., 0] = 10 * (1 - t) + 3 * t
    grad[..., 1] = 21 * (1 - t) + 7 * t
    grad[..., 2] = 44 * (1 - t) + 17 * t
    grad[..., 3] = 246
    body = Image.fromarray(np.clip(grad, 0, 255).astype(np.uint8), "RGBA")
    body.putalpha(body_mask)
    panel = Image.alpha_composite(panel, body)

    d = ImageDraw.Draw(panel, "RGBA")
    # reflet diagonal en haut
    sheen = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    sd = ImageDraw.Draw(sheen)
    sd.polygon([(40, 22), (W * 0.58, 22), (W * 0.38, H * 0.46), (30, H * 0.46)], fill=(130, 210, 255, 26))
    sheen = sheen.filter(ImageFilter.GaussianBlur(26))
    sheen.putalpha(Image.composite(sheen.getchannel("A"), Image.new("L", (W, H), 0), body_mask))
    panel = Image.alpha_composite(panel, sheen)
    d = ImageDraw.Draw(panel, "RGBA")

    # bordures métal/cyan + liseré interne
    d.rounded_rectangle([18, 18, W - 18, H - 18], radius=42, outline=(86, 205, 255, 235), width=4)
    d.rounded_rectangle([30, 30, W - 30, H - 30], radius=34, outline=(170, 238, 255, 105), width=2)
    # coins renforcés
    corner = (200, 248, 255, 245)
    for sx, sy in [(1, 1), (-1, 1), (1, -1), (-1, -1)]:
        cx = 30 if sx > 0 else W - 30
        cy = 30 if sy > 0 else H - 30
        d.line([(cx, cy + sy * 46), (cx, cy), (cx + sx * 58, cy)], fill=corner, width=5, joint="curve")
        d.line([(cx + sx * 12, cy + sy * 30), (cx + sx * 12, cy + sy * 12), (cx + sx * 30, cy + sy * 12)], fill=(90, 215, 255, 170), width=2)

    # logement central des LED
    x0, x1 = int(W * 0.235), int(W * 0.765)
    y0, y1 = int(H * 0.10), int(H * 0.90)
    d.rounded_rectangle([x0, y0, x1, y1], radius=18, fill=(1, 3, 9, 170), outline=(60, 130, 175, 150), width=3)
    d.rounded_rectangle([x0 + 8, y0 + 8, x1 - 8, y1 - 8], radius=12, outline=(35, 80, 110, 110), width=2)

    # graduations latérales colorées (12 niveaux)
    colors = [(30, 235, 125), (30, 235, 125), (30, 235, 125), (30, 235, 125), (30, 235, 125), (30, 235, 125),
              (250, 220, 55), (250, 220, 55), (250, 220, 55),
              (255, 120, 40), (255, 120, 40),
              (255, 60, 75)]
    for i in range(12):
        f = (i + 0.5) / 12.0
        yy = int(y1 - f * (y1 - y0))
        c = colors[i]
        long = (i % 3 == 0) or i == 11
        ln = 34 if long else 22
        d.line([(x0 - 10, yy), (x0 - 10 - ln, yy)], fill=c + (190,), width=3)
        d.line([(x1 + 10, yy), (x1 + 10 + ln, yy)], fill=c + (190,), width=3)
        if long:
            d.ellipse([x0 - 12 - ln - 5, yy - 4, x0 - 12 - ln + 3, yy + 4], fill=c + (210,))
            d.ellipse([x1 + 12 + ln - 3, yy - 4, x1 + 12 + ln + 5, yy + 4], fill=c + (210,))
    # petits taquets haut/bas et LED témoin centrale
    d.line([(W * 0.30, 48), (W * 0.70, 48)], fill=(120, 225, 255, 90), width=2)
    d.line([(W * 0.30, H - 48), (W * 0.70, H - 48)], fill=(120, 225, 255, 70), width=2)
    for cx in (W * 0.46, W * 0.50, W * 0.54):
        r = 4 if cx == W * 0.50 else 2
        d.ellipse([cx - r, 56 - r, cx + r, 56 + r], fill=(140, 240, 255, 170))

    panel = panel.resize((640, 320), Image.LANCZOS)
    path = os.path.join(UI, "vu_panel.png")
    panel.save(path)
    print("[ui] VU panel + LED + peak ->", UI)



def build_idiot_squad_logo():
    """Logo IDIOT-SQUAD : drapeau pirate (tête de mort et os croisés) + texte néon pixel."""
    from PIL import ImageFont

    S = 2
    W, H = 1200, 360
    Ws, Hs = W * S, H * S
    img = Image.new("RGBA", (Ws, Hs), (0, 0, 0, 0))

    # ---------- Drapeau pirate ----------
    x0, x1 = 58, 330
    top, bottom = [], []
    for k in range(41):
        u = k / 40.0
        x = x0 + u * (x1 - x0)
        wt = 8 * math.sin(u * 7.2 + 0.4) + 4 * math.sin(u * 15.0)
        wb = 12 * math.sin(u * 6.4 + 1.15) + 5 * math.sin(u * 13.0 + 0.6)
        top.append((x, 42 + wt - 12 * u))
        bottom.append((x - 10 * math.sin(u * 4.0), 214 + wb - 16 * u))
    right = [
        (x1 - 2, 47), (x1 - 20, 82), (x1 + 4, 112),
        (x1 - 16, 148), (x1 + 2, 185), (x1 - 8, 206),
    ]
    poly = [(px * S, py * S) for px, py in top + right + bottom[::-1]]
    fmask = Image.new("L", (Ws, Hs), 0)
    ImageDraw.Draw(fmask).polygon(poly, fill=255)
    yy = np.linspace(0.0, 1.0, Hs, dtype=np.float32)[:, None]
    xx = np.linspace(0.0, 1.0, Ws, dtype=np.float32)[None, :]
    fold = 0.5 + 0.5 * np.sin(xx * 23.0 + yy * 5.5)
    fabric = np.zeros((Hs, Ws, 4), dtype=np.uint8)
    fabric[..., 0] = np.clip(12 + 34 * fold + 16 * (1 - yy), 0, 255)
    fabric[..., 1] = np.clip(8 + 22 * fold + 10 * (1 - yy), 0, 255)
    fabric[..., 2] = np.clip(28 + 64 * fold + 28 * (1 - yy), 0, 255)
    fabric[..., 3] = np.asarray(fmask, dtype=np.uint8)
    img = Image.alpha_composite(img, Image.fromarray(fabric, "RGBA"))

    # Liseré doré du drapeau
    trim = Image.new("RGBA", (Ws, Hs), (0, 0, 0, 0))
    td = ImageDraw.Draw(trim)
    td.line([(px * S, py * S) for px, py in top], fill=(236, 188, 82, 220), width=2 * S, joint="curve")
    td.line([(px * S, py * S) for px, py in bottom], fill=(170, 120, 48, 190), width=2 * S, joint="curve")
    img = Image.alpha_composite(img, trim)

    # Tête de mort et os croisés
    skull = Image.new("RGBA", (Ws, Hs), (0, 0, 0, 0))
    sd = ImageDraw.Draw(skull)
    ivory = (238, 242, 254, 255)
    dark = (10, 8, 24, 255)
    for ax, ay, bx, by in [(140, 184, 246, 84), (246, 184, 140, 84)]:
        sd.line([(ax * S, ay * S), (bx * S, by * S)], fill=ivory, width=14 * S)
        for px, py in ((ax, ay), (bx, by)):
            sd.ellipse([(px - 10) * S, (py - 10) * S, (px + 10) * S, (py + 10) * S], fill=ivory)
            sd.ellipse([(px - 13) * S, (py - 5) * S, (px + 1) * S, (py + 7) * S], fill=ivory)
            sd.ellipse([(px - 1) * S, (py - 5) * S, (px + 13) * S, (py + 7) * S], fill=ivory)
    # crâne
    sd.ellipse([154 * S, 76 * S, 242 * S, 160 * S], fill=ivory)
    sd.rounded_rectangle([171 * S, 136 * S, 225 * S, 192 * S], radius=12 * S, fill=ivory)
    sd.ellipse([168 * S, 108 * S, 192 * S, 136 * S], fill=dark)
    sd.ellipse([204 * S, 108 * S, 228 * S, 136 * S], fill=dark)
    sd.polygon([(198 * S, 132 * S), (189 * S, 154 * S), (207 * S, 154 * S)], fill=dark)
    sd.line([(176 * S, 171 * S), (220 * S, 171 * S)], fill=dark, width=4 * S)
    for tx in (181, 190, 199, 208, 217):
        sd.line([(tx * S, 171 * S), (tx * S, 190 * S)], fill=dark, width=3 * S)
    # petit reflet sur le crâne
    sd.arc([164 * S, 86 * S, 232 * S, 148 * S], 200, 320, fill=(255, 255, 255, 200), width=3 * S)
    # halo rouge/cyan derrière le crâne
    halo = skull.filter(ImageFilter.GaussianBlur(7 * S))
    ha = np.asarray(halo).astype(np.float32)
    ha[..., 0] = 160
    ha[..., 1] = 210
    ha[..., 2] = 255
    ha[..., 3] *= 0.42 * (np.asarray(fmask).astype(np.float32) / 255.0)
    img = Image.alpha_composite(img, Image.fromarray(np.clip(ha, 0, 255).astype(np.uint8), "RGBA"))
    img = Image.alpha_composite(img, skull)

    # Mât doré
    pole = Image.new("RGBA", (Ws, Hs), (0, 0, 0, 0))
    pd = ImageDraw.Draw(pole)
    pd.rounded_rectangle([42 * S, 26 * S, 60 * S, 342 * S], radius=8 * S, fill=(138, 88, 30, 255))
    pd.rounded_rectangle([45 * S, 30 * S, 52 * S, 340 * S], radius=4 * S, fill=(232, 182, 86, 255))
    pd.rounded_rectangle([54 * S, 30 * S, 58 * S, 340 * S], radius=2 * S, fill=(92, 56, 20, 255))
    for y in (118, 226, 306):
        pd.rounded_rectangle([40 * S, (y - 7) * S, 62 * S, (y + 7) * S], radius=4 * S, fill=(255, 210, 110, 255))
        pd.line([(42 * S, (y - 2) * S), (60 * S, (y - 2) * S)], fill=(255, 248, 210, 255), width=2 * S)
    pd.ellipse([35 * S, 12 * S, 67 * S, 44 * S], fill=(255, 198, 74, 255))
    pd.ellipse([42 * S, 18 * S, 55 * S, 31 * S], fill=(255, 248, 205, 255))
    pd.ellipse([50 * S, 26 * S, 62 * S, 38 * S], fill=(176, 112, 32, 255))
    img = Image.alpha_composite(img, pole)

    # ---------- Texte IDIOT-SQUAD ----------
    text = "IDIOT-SQUAD"
    target_x = 336
    max_w = 1176 - target_x
    font_path = os.path.join(ROOT, "assets", "fonts", "PressStart2P-Regular.ttf")
    size = 80
    while size > 24:
        font = ImageFont.truetype(font_path, size * S)
        if font.getlength(text) / S <= max_w:
            break
        size -= 1
    tx = target_x * S
    ty = 164 * S
    mask = Image.new("L", (Ws, Hs), 0)
    ImageDraw.Draw(mask).text((tx, ty), text, font=font, fill=255, anchor="lm")

    # Halo néon cyan / rose décalé
    glow = Image.new("RGBA", (Ws, Hs), (0, 0, 0, 0))
    for color, off, blur, alpha in [
        ((0, 224, 255, 255), -4, 5.0, 0.55),
        ((255, 44, 196, 255), 4, 5.5, 0.55),
        ((255, 206, 96, 255), 0, 8.0, 0.35),
    ]:
        m = Image.new("L", (Ws, Hs), 0)
        ImageDraw.Draw(m).text((tx + off * S, ty), text, font=font, fill=255, anchor="lm")
        m = m.filter(ImageFilter.GaussianBlur(blur * S)).point(lambda p: int(p * alpha))
        layer = Image.new("RGBA", (Ws, Hs), color)
        layer.putalpha(m)
        glow = Image.alpha_composite(glow, layer)
    img = Image.alpha_composite(img, glow)

    # Ombre extrudée + contour sombre
    outline = Image.new("RGBA", (Ws, Hs), (0, 0, 0, 0))
    od = ImageDraw.Draw(outline)
    for d in range(6, 0, -1):
        od.text(
            (tx + d * 0.9 * S, ty + d * 0.9 * S), text, font=font,
            fill=(38, 12, 72, 255), anchor="lm", stroke_width=5 * S, stroke_fill=(38, 12, 72, 255),
        )
    od.text(
        (tx, ty), text, font=font, fill=(10, 6, 24, 255), anchor="lm",
        stroke_width=6 * S, stroke_fill=(10, 6, 24, 255),
    )
    img = Image.alpha_composite(img, outline)

    # Remplissage dégradé or / orange / rose
    arr = np.zeros((Hs, Ws, 4), dtype=np.uint8)
    y0 = (164 - size * 0.60) * S
    y1 = (164 + size * 0.60) * S
    tt = np.clip((np.arange(Hs, dtype=np.float32) - y0) / max(y1 - y0, 1.0), 0.0, 1.0)
    stops = [
        (0.00, (255, 252, 214)), (0.28, (255, 226, 92)),
        (0.56, (255, 154, 46)), (0.82, (255, 82, 130)), (1.00, (204, 58, 204)),
    ]
    pos = np.array([s[0] for s in stops], dtype=np.float32)
    cols = np.array([s[1] for s in stops], dtype=np.float32)
    rgb = np.stack([np.interp(tt, pos, cols[:, k]) for k in range(3)], axis=-1)
    arr[..., :3] = np.clip(rgb, 0, 255).astype(np.uint8)[:, None, :]
    arr[..., 3] = np.asarray(mask, dtype=np.uint8)
    grad_img = Image.fromarray(arr, "RGBA")
    img = Image.alpha_composite(img, grad_img)

    # Reflet supérieur du texte
    hi_mask = Image.new("L", (Ws, Hs), 0)
    ImageDraw.Draw(hi_mask).text((tx, ty - 2 * S), text, font=font, fill=255, anchor="lm")
    hi_arr = np.asarray(hi_mask).astype(np.float32)
    text_arr = np.asarray(mask).astype(np.float32)
    yy_idx = np.arange(Hs, dtype=np.float32)[:, None]
    top_grad = np.clip(1.0 - (yy_idx - (164 - size * 0.28) * S) / (size * 0.34 * S), 0.0, 1.0)
    hi_arr = hi_arr * text_arr / 255.0 * top_grad * 0.55
    hi = np.zeros((Hs, Ws, 4), dtype=np.uint8)
    hi[..., :3] = 255
    hi[..., 3] = np.clip(hi_arr, 0, 255).astype(np.uint8)
    img = Image.alpha_composite(img, Image.fromarray(hi, "RGBA"))

    # Étoiles scintillantes
    stars = ImageDraw.Draw(img)
    for sx, sy, sr, col in [
        (360, 70, 11, (255, 244, 170, 245)), (610, 52, 8, (150, 240, 255, 235)),
        (880, 64, 10, (255, 170, 235, 240)), (1140, 92, 8, (255, 232, 150, 235)),
        (470, 276, 8, (160, 240, 255, 220)), (760, 292, 10, (255, 220, 120, 235)),
        (1060, 278, 9, (255, 150, 225, 230)), (1030, 48, 7, (255, 255, 255, 230)),
    ]:
        pts = []
        for a in range(8):
            ang = a * math.pi / 4.0
            rad = sr if a % 2 == 0 else sr * 0.30
            pts.append(((sx + math.cos(ang) * rad) * S, (sy + math.sin(ang) * rad) * S))
        stars.polygon(pts, fill=col)

    out = img.resize((W, H), Image.LANCZOS)
    path = os.path.join(UI, "idiot_squad_logo.png")
    out.save(path)
    print("[ui] logo IDIOT-SQUAD + drapeau pirate ->", path)


def build_buttons():
    make_button("btn_main.png", 1400, 140, hover=False, main=True)
    make_button("btn_main_hover.png", 1400, 140, hover=True, main=True)
    make_button("btn_small.png", 1240, 200, hover=False, main=False)
    make_button("btn_small_hover.png", 1240, 200, hover=True, main=False)


if __name__ == "__main__":
    build_background()
    build_buttons()
    build_vectorball()
    build_vu_assets()
    build_idiot_squad_logo()
