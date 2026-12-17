#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Reflects the real UI: dark premium wall, neon-yellow lambe-lambe posters
pasted at angles with tape, huge typography.
"""
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
NEON = (245, 255, 0)
INK = (17, 17, 0)
CREAM = (254, 252, 232)


def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    p = f"/usr/share/fonts/truetype/dejavu/{name}"
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()


def poster(w, h, bg, lines, angle):
    img = Image.new("RGBA", (w, h), bg + (255,))
    d = ImageDraw.Draw(img)
    y = 26
    for text, size, color in lines:
        d.text((28, y), text, font=font(size, True), fill=color)
        y += size + 16
    # tape strip
    d.rectangle([w // 2 - 55, -2, w // 2 + 55, 24], fill=(254, 249, 195, 170))
    return img.rotate(angle, expand=True, resample=Image.BICUBIC)


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (10, 10, 5))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(10 + y // 60, 10 + y // 60, 5))
    d.ellipse([-220, -260, 460, 300], fill=NEON + (46,))
    d.ellipse([860, 460, 1380, 940], fill=NEON + (34,))
    # brick hints
    for row in range(0, H, 64):
        d.line([(0, row), (W, row)], fill=(255, 255, 255, 14), width=2)
    # top bar
    d.rounded_rectangle([48, 32, 520, 88], 28, fill=(255, 255, 255, 16),
                        outline=NEON + (110,), width=2)
    d.text((72, 46), "ARA 1339 · Poetry Studio", font=font(25, True), fill=CREAM)
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 32, x + 60, 88], 28,
                            fill=NEON if i == 0 else (255, 255, 255, 20))
        d.text((x + 15, 48), lab, font=font(20, True), fill=INK if i == 0 else CREAM)
    # lambe-lambe posters (hero)
    slide = int(26 * t)
    p1 = poster(560, 250, NEON, [("POETRY", 86, INK), ("ON THE WALL", 52, INK)], 3)
    img.paste(p1, (40, 118 - slide // 2), p1)
    p2 = poster(430, 150, INK, [("trains that", 40, NEON), ("never arrive", 40, NEON)], -2.5)
    img.paste(p2, (430 + slide, 330), p2)
    p3 = poster(400, 110, CREAM, [("sonnet, broken", 34, INK), ("on purpose", 34, INK)], 1.5)
    img.paste(p3, (90, 470 + slide // 3), p3)
    d = ImageDraw.Draw(img, "RGBA")
    # side stat cards
    cards = [("RHYME SCHEME", "AABB"), ("RHYTHM", "93 / 100"), ("SEED 1339", "13 verses · 14 days")]
    for i, (lab, val) in enumerate(cards):
        y = 130 + i * 128
        d.rounded_rectangle([880, y, 1152, y + 108], 24, fill=(255, 255, 255, 15),
                            outline=NEON + (90,), width=2)
        d.text((906, y + 16), lab, font=font(18, True), fill=NEON)
        d.text((906, y + 44), val, font=font(34 if i < 2 else 25, True), fill=CREAM)
    # verse syllable bars
    verses = [("A", 7), ("A", 8), ("B", 8), ("B", 8)]
    d.text((560, 520), "syllables per verse", font=font(20, True), fill=NEON)
    for i, (letter, syl) in enumerate(verses):
        y = 556 + i * 44
        d.rounded_rectangle([560, y, 596, y + 32], 8, fill=NEON)
        d.text((570, y + 4), letter, font=font(20, True), fill=INK)
        w = int(syl * 34 * (0.55 + 0.45 * t))
        d.rounded_rectangle([612, y + 4, 612 + w, y + 28], 10, fill=NEON)
        d.text((622 + w, y + 4), str(syl), font=font(20, True), fill=CREAM)
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.8).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
