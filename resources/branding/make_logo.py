"""Vulkan app icon v2: a bold V (also a terminal-prompt chevron) in lava colours, with an ember.

Usage: python3 -I make_logo.py <out_png_512> <out_ico> [<out_png_1024_preview>]
"""
import sys
import math
from PIL import Image, ImageDraw, ImageFilter

S = 2048


def vgrad(size, stops):
    """Vertical multi-stop gradient. stops = [(t, (r,g,b,a)), ...] with t in 0..1."""
    w, h = size
    col = Image.new("RGBA", (1, h))
    px = col.load()
    for y in range(h):
        t = y / (h - 1)
        for i in range(len(stops) - 1):
            t0, c0 = stops[i]
            t1, c1 = stops[i + 1]
            if t0 <= t <= t1:
                k = (t - t0) / (t1 - t0) if t1 > t0 else 0
                px[0, y] = tuple(int(c0[j] + (c1[j] - c0[j]) * k) for j in range(4))
                break
    return col.resize(size, Image.NEAREST)


def squircle_mask(size, radius):
    m = Image.new("L", size, 0)
    ImageDraw.Draw(m).rounded_rectangle([0, 0, size[0] - 1, size[1] - 1], radius, fill=255)
    return m


def thick_polyline_mask(points, width):
    """Round-capped, round-joined thick polyline as an L mask."""
    m = Image.new("L", (S, S), 0)
    d = ImageDraw.Draw(m)
    d.line(points, fill=255, width=width, joint="curve")
    r = width / 2
    for (x, y) in points:
        d.ellipse([x - r, y - r, x + r, y + r], fill=255)
    return m


def tint(mask, color):
    layer = Image.new("RGBA", (S, S), color)
    layer.putalpha(mask)
    return layer


def blur(layer, radius):
    return layer.filter(ImageFilter.GaussianBlur(radius))


# ---- background ---------------------------------------------------------------------
img = vgrad((S, S), [(0.0, (34, 20, 62, 255)), (0.55, (18, 11, 36, 255)), (1.0, (9, 6, 18, 255))])

# soft warm light rising from behind the V
halo = Image.new("RGBA", (S, S), (0, 0, 0, 0))
ImageDraw.Draw(halo).ellipse([330, 520, 1718, 1760], fill=(255, 92, 40, 120))
img = Image.alpha_composite(img, blur(halo, 220))

# ---- the V -------------------------------------------------------------------------------
W = 262  # stroke width
left_top, bottom, right_top = (500, 690), (1024, 1500), (1548, 690)
v_pts = [left_top, bottom, right_top]
v_mask = thick_polyline_mask(v_pts, W)

# outer glow
img = Image.alpha_composite(img, blur(tint(v_mask, (255, 96, 40, 230)), 70))

# body: lava gradient (amber -> orange -> red -> magenta)
body = vgrad((S, S), [
    (0.00, (255, 214, 102, 255)),
    (0.38, (255, 150, 52, 255)),
    (0.60, (255, 84, 44, 255)),
    (1.00, (196, 30, 94, 255)),
])
body.putalpha(v_mask)
img = Image.alpha_composite(img, body)

# inner highlight: thinner V riding the upper edge of each stroke gives it volume
hl_mask = thick_polyline_mask([(left_top[0] - 8, left_top[1] - 6), (bottom[0], bottom[1] - 50), (right_top[0] + 8, right_top[1] - 6)], 66)
hl_mask = Image.composite(hl_mask, Image.new("L", (S, S), 0), v_mask)  # keep inside the V
hl = vgrad((S, S), [(0.0, (255, 246, 200, 210)), (0.6, (255, 200, 120, 90)), (1.0, (255, 160, 90, 0))])
hl.putalpha(Image.eval(hl_mask, lambda v: v))
hl_a = hl.getchannel("A")
hl_mask_soft = hl_mask.filter(ImageFilter.GaussianBlur(10))
hl.putalpha(Image.composite(hl_a, Image.new("L", (S, S), 0), hl_mask_soft))
img = Image.alpha_composite(img, hl)

# ---- ember above the V (cursor / volcanic spark) -------------------------------------------
ex, ey, er = 1024, 430, 92
ember = Image.new("RGBA", (S, S), (0, 0, 0, 0))
ImageDraw.Draw(ember).ellipse([ex - er, ey - er, ex + er, ey + er], fill=(255, 196, 92, 255))
img = Image.alpha_composite(img, blur(ember, 54))
core = Image.new("RGBA", (S, S), (0, 0, 0, 0))
ImageDraw.Draw(core).ellipse([ex - er, ey - er, ex + er, ey + er], fill=(255, 236, 170, 255))
img = Image.alpha_composite(img, core)

# two smaller sparks
for (x, y, r, c) in [(800, 520, 34, (255, 170, 80, 255)), (1250, 500, 27, (255, 150, 70, 255))]:
    sp = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    ImageDraw.Draw(sp).ellipse([x - r, y - r, x + r, y + r], fill=c)
    img = Image.alpha_composite(img, blur(sp, 22))
    img = Image.alpha_composite(img, sp)

# ---- squircle clip + hairline border ---------------------------------------------------------
R = 470
mask = squircle_mask((S, S), R)
out = Image.new("RGBA", (S, S), (0, 0, 0, 0))
out.paste(img, (0, 0), mask)
border = Image.new("RGBA", (S, S), (0, 0, 0, 0))
ImageDraw.Draw(border).rounded_rectangle([5, 5, S - 6, S - 6], R - 5, outline=(255, 255, 255, 34), width=8)
out = Image.alpha_composite(out, border)

out.resize((512, 512), Image.LANCZOS).save(sys.argv[1], optimize=True)
out.save(sys.argv[2], format="ICO", sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
if len(sys.argv) > 3:
    out.resize((1024, 1024), Image.LANCZOS).save(sys.argv[3], optimize=True)
print("ok")
