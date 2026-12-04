#!/usr/bin/env python3
"""Sealwax's icon for Omarchy's icon sets (issue #51; ADR-010 amendment of 2026-12-04).

    python3 tools/make-omarchy-icons.py [contrib/omarchy-icons]

writes <out>/papercraft/ and <out>/arcade/io.github.pixdevsapps.Sealwax.svg.tpl. Omarchy draws
each template in the theme's colours on every theme switch (`omarchy-theme-set-icons`), filling
the {{ icon_* }} roles that `omarchy-theme-icon-palette` derives from the theme. Both draw the
wax seal with its @ in the set's own manner: papercraft as flat pieces with one hard shadow
each, the seal in the main colour's gradient, its pressed middle in shade with a ring of beads,
the @ pale; arcade as a 16 by 16 grid of 28 unit pixels, one path of rectangles per colour.
The seal's uneven rim is a circle pushed out in a few soft lobes, so it reads as poured wax
rather than a disc or a cog."""
import math
import pathlib
import sys

NAME = "io.github.pixdevsapps.Sealwax.svg.tpl"


def f(v):
    """A coordinate to one decimal, without a trailing .0."""
    s = f"{v:.1f}"
    return s[:-2] if s.endswith(".0") else s


def blob(cx, cy, r, lobes):
    """A wax seal's rim: a circle pushed out in soft, uneven lobes, as closed cubic Béziers."""
    n = 72
    pts = []
    for i in range(n):
        t = 2 * math.pi * i / n
        d = sum(a * math.cos(k * t + p) for k, a, p in lobes)
        pts.append((cx + (r + d) * math.cos(t), cy + (r + d) * math.sin(t)))
    # Catmull-Rom through the points.
    out = [f"M{f(pts[0][0])} {f(pts[0][1])}"]
    for i in range(n):
        p0, p1, p2, p3 = pts[i - 1], pts[i], pts[(i + 1) % n], pts[(i + 2) % n]
        c1 = (p1[0] + (p2[0] - p0[0]) / 6, p1[1] + (p2[1] - p0[1]) / 6)
        c2 = (p2[0] - (p3[0] - p1[0]) / 6, p2[1] - (p3[1] - p1[1]) / 6)
        out.append(f"C{f(c1[0])} {f(c1[1])} {f(c2[0])} {f(c2[1])} {f(p2[0])} {f(p2[1])}")
    return "".join(out) + "Z"


# (lobes round the rim, how far they push out, where they start) for the papercraft rim.
LOBES = [(7, 7, 0.5), (5, 4, 2.1), (11, 3, 1.0), (3, 3, 4.0)]


def at_sign(c, ri, ro):
    """A geometric @: the bowl, its stem, and the tail that wraps round as the outer ring."""
    stem = c + ri
    a = math.radians(48)
    ex, ey = c + ro * math.cos(a), c + ro * math.sin(a)
    return (f'M{f(stem)} {f(c - ri - 4)}V{f(c + 8)}'
            f'C{f(stem)} {f(c + ri + 10)} {f(c + ro)} {f(c + ri + 10)} {f(c + ro)} {f(c)}'
            f'A{f(ro)} {f(ro)} 0 1 0 {f(ex)} {f(ey)}'), (c, c, ri)


def papercraft():
    seal = blob(256, 256, 156, LOBES)
    tail, (bx, by, br) = at_sign(256, 30, 78)
    # Drawn bead by bead: Qt's SVG renderer, which Omarchy's shell draws icons with, leaves out
    # the zero-length dashes a dotted stroke would take.
    beads = "\n".join(
        f'      <circle cx="{f(256 + 132 * math.cos(2 * math.pi * i / 40))}" '
        f'cy="{f(256 + 132 * math.sin(2 * math.pi * i / 40))}" r="4"/>' for i in range(40))
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512" viewBox="0 0 512 512">
  <title>Sealwax</title>
  <desc>Sealwax's wax seal in the theme's colors: a seal with a soft uneven rim in the main color, its pressed middle in shade, and a pale @ standing up from it, each piece with a hard shadow.</desc>
  <defs>
    <linearGradient id="main" x1="0" y1="0" x2="1" y2="1">
      <stop stop-color="{{{{ icon_main }}}}"/>
      <stop offset="1" stop-color="{{{{ icon_main_end }}}}"/>
    </linearGradient>
    <path id="seal" d="{seal}"/>
    <g id="at" fill="none" stroke-width="24" stroke-linecap="round" stroke-linejoin="round">
      <circle cx="{bx}" cy="{by}" r="{br}"/>
      <path d="{tail}"/>
    </g>
  </defs>
  <g transform="translate(256 256) scale(1.2) translate(-256 -256)">
    <!-- The seal; one hard shadow, as Hype's slides. -->
    <use href="#seal" fill="{{{{ icon_shadow }}}}" transform="translate(0 8)"/>
    <use href="#seal" fill="url(#main)"/>
    <!-- Where the stamp pressed in, with the ring of beads round it. -->
    <circle cx="256" cy="256" r="114" fill="{{{{ icon_shadow }}}}" opacity=".35"/>
    <g fill="{{{{ icon_shadow }}}}" opacity=".35">
{beads}
    </g>
    <!-- The @ the stamp left standing. -->
    <use href="#at" stroke="{{{{ icon_shadow }}}}" transform="translate(0 6)"/>
    <use href="#at" stroke="{{{{ icon_paper }}}}"/>
  </g>
</svg>
'''


# The arcade seal on its 16 by 16 grid: S its outline, M the wax, P the @.
ARCADE = """
.......SSSS.....
....SSSMMMMS....
..SSMMMMMMMMS...
.SMMMMMMMMMMMS..
SMMMMMPPPPMMMS..
SMMMMPMMMMPMMMS.
SMMMPMMPPPMPMMMS
.SMMPMPMMPMPMMMS
.SMMPMPMMPMPMMMS
.SMMPMMPPPPMMMMS
.SMMMPMMMMMMMMS.
.SMMMMPPPPPMMS..
.SMMMMMMMMMMMS..
..SMMMMMMMMMS...
...SSSSMMMMMS...
.......SSSSS....
"""

ROLES = {"S": "icon_shadow", "M": "icon_main", "P": "icon_paper"}


def arcade():
    rows = [r for r in ARCADE.strip("\n").split("\n")]
    assert len(rows) == 16 and all(len(r) == 16 for r in rows), rows
    paths = []
    for key, role in ROLES.items():
        d = []
        for y, row in enumerate(rows):
            x = 0
            while x < 16:
                if row[x] != key:
                    x += 1
                    continue
                start = x
                while x < 16 and row[x] == key:
                    x += 1
                d.append(f"M{32 + 28 * start} {32 + 28 * y}h{28 * (x - start)}v28h-{28 * (x - start)}z")
        if d:
            paths.append(f'  <path fill="{{{{ {role} }}}}" stroke="{{{{ {role} }}}}" d="{"".join(d)}"/>')
    body = "\n".join(paths)
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512" viewBox="0 0 512 512" shape-rendering="crispEdges">
  <title>Sealwax</title>
  <desc>Sealwax's wax seal in pixels: a seal with a soft uneven rim in the main color, outlined, with a pale @ pressed into it.</desc>
  <!-- A 16 by 16 grid of 28 unit pixels. Each color is one path of rectangles,
       with a hairline stroke of its own so no seam shows between neighbors. -->
{body}
</svg>
'''


def main():
    out = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "contrib/omarchy-icons")
    for name, draw in (("papercraft", papercraft), ("arcade", arcade)):
        (out / name).mkdir(parents=True, exist_ok=True)
        (out / name / NAME).write_text(draw())
        print(out / name / NAME)


if __name__ == "__main__":
    main()
