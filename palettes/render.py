#!/usr/bin/env python3
"""Render a palette JSON as a swatch sheet PNG. Standard library only.

    python3 palettes/render.py palettes/dusk-salvage.json

The sheet is one row per ramp (dark to light), each colour drawn as a block with
its name and hex, then the same ramps as gradients twice: once snapped to the
nearest step, once dithered with a 4x4 Bayer matrix. The dither pass is the
honest test of a ramp: if six steps and a dither cannot hold a surface, the
ramp is too short, and you can see it before painting anything.

Luminance is computed here from the hex and never read from the file. A palette
carries one number per colour, so an authored one would be a second source of
truth waiting to disagree.
"""

import argparse
import json
import struct
import zlib

# 5x7 glyphs, one string per row, '#' is ink.
FONT = {
    "A": ".###. #...# #...# ##### #...# #...# #...#",
    "B": "####. #...# #...# ####. #...# #...# ####.",
    "C": ".###. #...# #.... #.... #.... #...# .###.",
    "D": "####. #...# #...# #...# #...# #...# ####.",
    "E": "##### #.... #.... ####. #.... #.... #####",
    "F": "##### #.... #.... ####. #.... #.... #....",
    "G": ".###. #...# #.... #.### #...# #...# .####",
    "H": "#...# #...# #...# ##### #...# #...# #...#",
    "I": "##### ..#.. ..#.. ..#.. ..#.. ..#.. #####",
    "J": "..### ...#. ...#. ...#. ...#. #..#. .##..",
    "K": "#...# #..#. #.#.. ##... #.#.. #..#. #...#",
    "L": "#.... #.... #.... #.... #.... #.... #####",
    "M": "#...# ##.## #.#.# #.#.# #...# #...# #...#",
    "N": "#...# #...# ##..# #.#.# #..## #...# #...#",
    "O": ".###. #...# #...# #...# #...# #...# .###.",
    "P": "####. #...# #...# ####. #.... #.... #....",
    "Q": ".###. #...# #...# #...# #.#.# #..#. .##.#",
    "R": "####. #...# #...# ####. #.#.. #..#. #...#",
    "S": ".#### #.... #.... .###. ....# ....# ####.",
    "T": "##### ..#.. ..#.. ..#.. ..#.. ..#.. ..#..",
    "U": "#...# #...# #...# #...# #...# #...# .###.",
    "V": "#...# #...# #...# #...# #...# .#.#. ..#..",
    "W": "#...# #...# #...# #.#.# #.#.# ##.## #...#",
    "X": "#...# #...# .#.#. ..#.. .#.#. #...# #...#",
    "Y": "#...# #...# .#.#. ..#.. ..#.. ..#.. ..#..",
    "Z": "##### ....# ...#. ..#.. .#... #.... #####",
    "0": ".###. #...# #..## #.#.# ##..# #...# .###.",
    "1": "..#.. .##.. ..#.. ..#.. ..#.. ..#.. .###.",
    "2": ".###. #...# ....# ...#. ..#.. .#... #####",
    "3": "##### ...#. ..#.. ...#. ....# #...# .###.",
    "4": "...#. ..##. .#.#. #..#. ##### ...#. ...#.",
    "5": "##### #.... ####. ....# ....# #...# .###.",
    "6": "..##. .#... #.... ####. #...# #...# .###.",
    "7": "##### ....# ...#. ..#.. .#... .#... .#...",
    "8": ".###. #...# #...# .###. #...# #...# .###.",
    "9": ".###. #...# #...# .#### ....# ...#. .##..",
    "-": "..... ..... ..... ##### ..... ..... .....",
    "_": "..... ..... ..... ..... ..... ..... #####",
    "#": ".#.#. .#.#. ##### .#.#. ##### .#.#. .#.#.",
    ".": "..... ..... ..... ..... ..... .##.. .##..",
    "+": "..... ..#.. ..#.. ##### ..#.. ..#.. .....",
    " ": "..... ..... ..... ..... ..... ..... .....",
}

BAYER = [
    [0, 8, 2, 10],
    [12, 4, 14, 6],
    [3, 11, 1, 9],
    [15, 7, 13, 5],
]


def srgb_to_linear(c):
    c = c / 255.0
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def hex_to_rgb(value):
    value = value.lstrip("#")
    return tuple(int(value[i : i + 2], 16) for i in (0, 2, 4))


def lightness(hex_value):
    """CIE L* 1976, normalised to 0..1."""
    r, g, b = (srgb_to_linear(c) for c in hex_to_rgb(hex_value))
    y = 0.2126 * r + 0.7152 * g + 0.0722 * b
    e = 216 / 24389
    f = y ** (1 / 3) if y > e else (841 / 108) * y + 16 / 116
    return (116 * f - 16) / 100


class Sheet:
    def __init__(self, width, height, background=(11, 14, 20)):
        self.width = width
        self.height = height
        self.rows = [bytearray(background * width) for _ in range(height)]

    def rect(self, x, y, w, h, rgb):
        ink = bytes(rgb)
        for row in range(max(0, y), min(self.height, y + h)):
            start = max(0, x) * 3
            end = min(self.width, x + w) * 3
            if end > start:
                self.rows[row][start:end] = ink * ((end - start) // 3)

    def pixel(self, x, y, rgb):
        if 0 <= x < self.width and 0 <= y < self.height:
            i = x * 3
            self.rows[y][i : i + 3] = bytes(rgb)

    def text(self, x, y, value, scale=1, rgb=(232, 226, 214)):
        cx = x
        for char in value.upper():
            glyph = FONT.get(char, FONT[" "]).split(" ")
            for row, bits in enumerate(glyph):
                for col, bit in enumerate(bits):
                    if bit == "#":
                        self.rect(cx + col * scale, y + row * scale, scale, scale, rgb)
            cx += 6 * scale

    def png(self):
        raw = b"".join(b"\x00" + bytes(row) for row in self.rows)

        def chunk(tag, data):
            body = struct.pack(">I", len(data)) + tag + data
            return body + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

        header = struct.pack(">IIBBBBB", self.width, self.height, 8, 2, 0, 0, 0)
        return (
            b"\x89PNG\r\n\x1a\n"
            + chunk(b"IHDR", header)
            + chunk(b"IDAT", zlib.compress(raw, 9))
            + chunk(b"IEND", b"")
        )


def text_width(value, scale=1):
    return len(value) * 6 * scale


def render(palette, destination):
    ramps = palette["ramps"]
    colours = {c["name"]: c for c in palette["colours"]}
    ink = (232, 226, 214)
    dim = (140, 151, 166)
    dark = (11, 14, 20)

    margin = 28
    label_w = 120
    cell_w, cell_h, cell_gap = 152, 88, 6
    strip_gap, band_h = 8, 30
    grid_w = 6 * cell_w + 5 * cell_gap
    width = margin * 2 + label_w + grid_w
    header_h = 96
    dither_title_h = 52
    height = (
        header_h
        + len(ramps) * (cell_h + 10)
        + dither_title_h
        + len(ramps) * (band_h * 2 + strip_gap + 12)
        + 48
    )

    sheet = Sheet(width, height, dark)

    # Title block.
    sheet.text(margin, 26, palette["name"].replace("-", " "), 3, ink)
    unique = len(palette["colours"])
    subtitle = f"{len(ramps)} RAMPS  {unique} COLOURS  {palette.get('status', '')}"
    sheet.text(margin, 60, subtitle, 2, dim)
    note = palette.get("note", "")
    if note:
        sheet.text(margin, 78, note.upper()[:150], 1, dim)

    # Swatch grid.
    y = header_h
    for ramp_name, names in ramps.items():
        sheet.text(margin, y + 20, ramp_name, 2, ink)
        first = lightness(colours[names[0]]["hex"])
        last = lightness(colours[names[-1]]["hex"])
        sheet.text(margin, y + 44, f"L {first:.2f}", 1, dim)
        sheet.text(margin, y + 58, f"L {last:.2f}", 1, dim)

        for column, name in enumerate(names):
            colour = colours[name]
            rgb = hex_to_rgb(colour["hex"])
            x = margin + label_w + column * (cell_w + cell_gap)
            sheet.rect(x, y, cell_w, cell_h, rgb)
            light = lightness(colour["hex"])
            text_rgb = dark if light > 0.55 else ink
            label = name.replace("_", " ")
            sheet.text(x + 8, y + 16, label, 2, text_rgb)
            sheet.text(x + 8, y + 40, colour["hex"].upper(), 1, text_rgb)
            if colour.get("note"):
                sheet.text(x + 8, y + 58, colour["note"].upper()[:24], 1, text_rgb)
        y += cell_h + 10

    # Gradients, snapped and dithered.
    y += 8
    sheet.text(margin, y, "SIX STEPS, PLAIN AND DITHERED", 2, ink)
    sheet.text(
        margin,
        y + 26,
        "TOP SNAPPED TO THE NEAREST RUNG, BOTTOM A 4X4 BAYER BETWEEN ADJACENT RUNGS",
        1,
        dim,
    )
    y += dither_title_h

    strip_w = grid_w
    for ramp_name, names in ramps.items():
        sheet.text(margin, y + 8, ramp_name, 2, ink)

        rgbs = [hex_to_rgb(colours[n]["hex"]) for n in names]
        for x in range(strip_w):
            t = x / (strip_w - 1)
            position = t * (len(rgbs) - 1)
            index = min(int(position), len(rgbs) - 2)
            fraction = position - index

            # Snapped to the nearest rung.
            nearest = index + (1 if fraction >= 0.5 else 0)
            sheet.rect(margin + label_w + x, y, 1, band_h, rgbs[nearest])

            # Ordered 4x4 dither between adjacent rungs.
            threshold = (BAYER[(y // 2) % 4][(x // 2) % 4] + 0.5) / 16
            mixed = index + 1 if fraction > threshold else index
            sheet.rect(margin + label_w + x, y + band_h + 6, 1, band_h, rgbs[mixed])
        y += band_h * 2 + strip_gap + 12

    sheet.text(margin, height - 34, "generated by palettes/render.py", 1, dim)

    with open(destination, "wb") as handle:
        handle.write(sheet.png())
    return width, height


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("palette", help="palette JSON to render")
    parser.add_argument("-o", "--out", help="PNG destination (default: beside the JSON)")
    args = parser.parse_args()

    with open(args.palette) as handle:
        palette = json.load(handle)

    destination = args.out or args.palette.rsplit(".", 1)[0] + ".png"
    width, height = render(palette, destination)
    names = [n for names in palette["ramps"].values() for n in names]
    print(f"{destination} {width}x{height}")
    print(f"{len(palette['ramps'])} ramps, {len(palette['colours'])} colours, {len(names)} ramp slots")
    for ramp, refs in palette["ramps"].items():
        steps = [lightness({c['name']: c for c in palette['colours']}[r]["hex"]) for r in refs]
        ordered = all(a < b for a, b in zip(steps, steps[1:]))
        print(f"  {ramp:<8} {'ordered' if ordered else 'NOT ORDERED'}  " + " ".join(f"{s:.2f}" for s in steps))


if __name__ == "__main__":
    main()
