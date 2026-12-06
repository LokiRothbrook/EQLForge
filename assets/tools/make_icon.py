#!/usr/bin/env python3
"""Draws the EQL Forge app icon (assets/app-icon.png, 1024px): a gold anvil on
a dark stone badge with an old-gold rim and a violet forge spark above it.
Bold shapes so it still reads at 16-32px on a taskbar.
Regenerate the platform icons with:  pnpm tauri icon assets/app-icon.png -o src-tauri/icons"""
import math
import os

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

K = 4
S = 1024 * K


def P(x, y):
    return (x * K, y * K)


def lin(h, top, bot):
    t = np.linspace(0, 1, h)[:, None, None]
    return (np.array(top) * (1 - t) + np.array(bot) * t)


def main(out):
    im = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    # badge: dark stone with a faint warm top light
    badge = Image.new("L", (S, S), 0)
    ImageDraw.Draw(badge).rounded_rectangle([P(56, 56), P(968, 968)], 210 * K, fill=255)
    rng = np.random.default_rng(7)
    stone = lin(S, (46, 39, 34), (16, 13, 12)).repeat(S, axis=1)
    noise = rng.normal(0, 1, (S // 16, S // 16))
    noise = np.array(Image.fromarray(((noise * 18) + 128).clip(0, 255).astype(np.uint8)).resize((S, S), Image.BICUBIC), np.float32) - 128
    stone = (stone + noise[..., None] * 0.35).clip(0, 255)
    yy, xx = np.mgrid[0:S, 0:S] / S
    warm = np.exp(-(((xx - 0.5) / 0.42) ** 2 + ((yy - 0.18) / 0.35) ** 2))[..., None] * np.array([26, 18, 10])
    stone = (stone + warm).clip(0, 255)
    layer = Image.fromarray(np.dstack([stone, np.full((S, S), 255)]).astype(np.uint8), "RGBA")
    im.paste(layer, (0, 0), badge)

    # forge glow behind the anvil (violet -> magenta)
    g = Image.new("L", (S, S), 0)
    ImageDraw.Draw(g).ellipse([P(240, 300), P(784, 700)], fill=255)
    g = g.filter(ImageFilter.GaussianBlur(110 * K))
    glow = Image.new("RGBA", (S, S), (168, 85, 255, 0))
    glow.putalpha(g.point(lambda v: int(v * 0.85)))
    clip = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    clip.paste(glow, (0, 0), badge)
    im.alpha_composite(clip)

    # rim: dark gold / bright gold / dark inner line
    d = ImageDraw.Draw(im)
    d.rounded_rectangle([P(56, 56), P(968, 968)], 210 * K, outline=(120, 86, 34, 255), width=34 * K)
    d.rounded_rectangle([P(64, 64), P(960, 960)], 202 * K, outline=(226, 186, 98, 255), width=18 * K)
    d.rounded_rectangle([P(64, 64), P(960, 960)], 202 * K, outline=(250, 226, 160, 255), width=4 * K)
    d.rounded_rectangle([P(90, 90), P(934, 934)], 180 * K, outline=(70, 50, 22, 255), width=6 * K)

    # anvil silhouette
    anvil = [P(170, 520), P(260, 470), P(318, 452), P(808, 452), P(850, 470), P(850, 548), P(728, 572),
             P(676, 640), P(676, 700), P(770, 728), P(770, 800), P(254, 800), P(254, 728), P(348, 700),
             P(348, 640), P(300, 574), P(232, 556)]
    mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(mask).polygon(anvil, fill=255)
    gold = lin(S, (252, 226, 150), (150, 102, 38)).repeat(S, axis=1)
    side = np.clip(1.0 - np.abs(xx - 0.52) * 0.35, 0.85, 1.0)[..., None]
    gold = (gold * side).clip(0, 255)
    goldimg = Image.fromarray(np.dstack([gold, np.full((S, S), 255)]).astype(np.uint8), "RGBA")
    # dark outline under the anvil so it pops on the stone
    shadow = mask.filter(ImageFilter.MaxFilter(1 + 2 * (9 * K // 2)))
    sh = Image.new("RGBA", (S, S), (24, 14, 6, 255))
    im.paste(sh, (0, 0), shadow)
    im.paste(goldimg, (0, 0), mask)
    d = ImageDraw.Draw(im)
    d.line([P(300, 470), P(830, 470)], fill=(255, 244, 205, 255), width=12 * K)          # top face light
    d.polygon([P(348, 640), P(676, 640), P(676, 660), P(348, 660)], fill=(118, 80, 30, 255))  # waist shadow
    d.line([P(254, 728), P(770, 728)], fill=(255, 236, 180, 200), width=6 * K)

    # forge spark: a faceted violet gem with a white glint, plus embers
    cx, cy, r = 512, 300, 92
    gem = [P(cx, cy - r), P(cx + r * 0.78, cy), P(cx, cy + r), P(cx - r * 0.78, cy)]
    gg = Image.new("L", (S, S), 0)
    ImageDraw.Draw(gg).polygon(gem, fill=255)
    halo = gg.filter(ImageFilter.GaussianBlur(40 * K))
    hl = Image.new("RGBA", (S, S), (255, 90, 220, 0))
    hl.putalpha(halo.point(lambda v: int(min(255, v * 1.6))))
    im.alpha_composite(hl)
    d = ImageDraw.Draw(im)
    d.polygon(gem, fill=(150, 60, 245, 255))
    d.polygon([P(cx, cy - r), P(cx + r * 0.78, cy), P(cx, cy)], fill=(206, 150, 255, 255))
    d.polygon([P(cx, cy - r), P(cx - r * 0.78, cy), P(cx, cy)], fill=(176, 100, 255, 255))
    d.polygon([P(cx, cy + r), P(cx - r * 0.78, cy), P(cx, cy)], fill=(110, 36, 200, 255))
    d.polygon(gem, outline=(255, 210, 250, 255), width=6 * K)
    d.ellipse([P(cx - 22, cy - 50), P(cx + 6, cy - 22)], fill=(255, 255, 255, 235))
    for (x, y, rr) in [(380, 250, 14), (650, 236, 11), (700, 330, 9), (330, 352, 8), (602, 160, 8)]:
        d.ellipse([P(x - rr, y - rr), P(x + rr, y + rr)], fill=(255, 170, 240, 255))
        d.ellipse([P(x - rr / 2, y - rr / 2), P(x + rr / 2, y + rr / 2)], fill=(255, 255, 255, 255))

    out_img = im.resize((1024, 1024), Image.LANCZOS)
    out_img.save(out)
    return out_img


if __name__ == "__main__":
    here = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    main(os.path.join(here, "app-icon.png"))
