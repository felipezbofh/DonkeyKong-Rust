#!/usr/bin/env python3
"""Extract Donkey Kong (1981) arcade sprites, sounds, and optional 8x8 font data.

Reads a standard 15-file MAME `dkong` ROM set from `--rom-dir` (default: `orginal_rom/`)
and reconstructs the asset files expected by this Rust port under `--out-dir`
(default: `assets/`):

  assets/sprites/jump_man.png   (520x56 RGBA)
  assets/sprites/world.png      (256x120 RGBA)
  assets/sprites/kong.png       (514x42 RGBA)
  assets/sprites/title.png      (392x84 RGBA)
  assets/sounds/*.wav           (19 files, 44.1 kHz 16-bit mono PCM)

Zero third-party Python packages are required (standard library only).
"""

from __future__ import annotations

import argparse
import math
import os
import struct
import sys
import wave
import zlib

SR = 44100
CYCLES_PER_SEC = 400_000  # Intel 8035 MCU: 6.000 MHz crystal / 15 cycles

REQUIRED_ROMS: dict[str, int] = {
    "c-2j.bpr": 256,
    "c-2k.bpr": 256,
    "v-5e.bpr": 256,
    "v_5h_b.bin": 2048,
    "v_3pt.bin": 2048,
    "l_4m_b.bin": 2048,
    "l_4n_b.bin": 2048,
    "l_4r_b.bin": 2048,
    "l_4s_b.bin": 2048,
    "c_5et_g.bin": 4096,
    "c_5ct_g.bin": 4096,
    "c_5bt_g.bin": 4096,
    "c_5at_g.bin": 4096,
    "s_3i_b.bin": 2048,
    "s_3j_b.bin": 2048,
}


# ---------------------------------------------------------------------------
# Minimal pure-stdlib RGBA canvas and PNG encoder
# ---------------------------------------------------------------------------

Rgba = tuple[int, int, int, int]


class Canvas:
    """Simple RGBA raster buffer supporting Porter-Duff compositing and PNG export."""

    def __init__(self, width: int, height: int) -> None:
        self.width = width
        self.height = height
        self.buf = bytearray(width * height * 4)

    def put_pixel(self, x: int, y: int, rgba: Rgba) -> None:
        if 0 <= x < self.width and 0 <= y < self.height:
            off = (y * self.width + x) * 4
            self.buf[off : off + 4] = bytes(rgba)

    def get_pixel(self, x: int, y: int) -> Rgba:
        off = (y * self.width + x) * 4
        return (self.buf[off], self.buf[off + 1], self.buf[off + 2], self.buf[off + 3])

    def alpha_composite(self, src: Canvas, dx: int, dy: int) -> None:
        x0 = max(0, dx)
        y0 = max(0, dy)
        x1 = min(self.width, dx + src.width)
        y1 = min(self.height, dy + src.height)
        for y in range(y0, y1):
            sy = y - dy
            for x in range(x0, x1):
                sx = x - dx
                soff = (sy * src.width + sx) * 4
                sa = src.buf[soff + 3]
                if sa == 0:
                    continue
                doff = (y * self.width + x) * 4
                da = self.buf[doff + 3]
                if sa == 255 or da == 0:
                    self.buf[doff : doff + 4] = src.buf[soff : soff + 4]
                else:
                    inv = 255 - sa
                    out_a = sa + (da * inv) // 255
                    if out_a == 0:
                        self.buf[doff : doff + 4] = b"\x00\x00\x00\x00"
                    else:
                        self.buf[doff] = (src.buf[soff] * sa + (self.buf[doff] * da * inv) // 255) // out_a
                        self.buf[doff + 1] = (src.buf[soff + 1] * sa + (self.buf[doff + 1] * da * inv) // 255) // out_a
                        self.buf[doff + 2] = (src.buf[soff + 2] * sa + (self.buf[doff + 2] * da * inv) // 255) // out_a
                        self.buf[doff + 3] = out_a

    def crop(self, x0: int, y0: int, x1: int, y1: int) -> Canvas:
        w = max(0, x1 - x0)
        h = max(0, y1 - y0)
        out = Canvas(w, h)
        for y in range(h):
            sy = y0 + y
            if not (0 <= sy < self.height):
                continue
            for x in range(w):
                sx = x0 + x
                if 0 <= sx < self.width:
                    soff = (sy * self.width + sx) * 4
                    doff = (y * w + x) * 4
                    out.buf[doff : doff + 4] = self.buf[soff : soff + 4]
        return out

    def getbbox(self) -> tuple[int, int, int, int] | None:
        min_x, min_y = self.width, self.height
        max_x, max_y = -1, -1
        for y in range(self.height):
            row_off = y * self.width * 4
            for x in range(self.width):
                if self.buf[row_off + x * 4 + 3] > 0:
                    if x < min_x:
                        min_x = x
                    if y < min_y:
                        min_y = y
                    if x > max_x:
                        max_x = x
                    if y > max_y:
                        max_y = y
        if max_x < 0:
            return None
        return (min_x, min_y, max_x + 1, max_y + 1)

    def tight_crop(self) -> Canvas:
        bb = self.getbbox()
        return self.crop(*bb) if bb else self

    def flip_x(self) -> Canvas:
        out = Canvas(self.width, self.height)
        for y in range(self.height):
            for x in range(self.width):
                out.put_pixel(self.width - 1 - x, y, self.get_pixel(x, y))
        return out

    def save_png(self, path: str) -> None:
        stride = self.width * 4
        raw = bytearray(self.height * (1 + stride))
        for y in range(self.height):
            dst_off = y * (1 + stride)
            src_off = y * stride
            raw[dst_off] = 0  # PNG filter type 0 (None)
            raw[dst_off + 1 : dst_off + 1 + stride] = self.buf[src_off : src_off + stride]

        def chunk(tag: bytes, payload: bytes) -> bytes:
            return (
                struct.pack(">I", len(payload))
                + tag
                + payload
                + struct.pack(">I", zlib.crc32(tag + payload) & 0xFFFFFFFF)
            )

        ihdr = struct.pack(">IIBBBBB", self.width, self.height, 8, 6, 0, 0, 0)
        idat = zlib.compress(bytes(raw), 9)
        png_bytes = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", idat) + chunk(b"IEND", b"")
        with open(path, "wb") as f:
            f.write(png_bytes)


def paste_bottom_center(
    dst: Canvas,
    x: int,
    y: int,
    w: int,
    h: int,
    src: Canvas,
    dx: int = 0,
    dy: int = 0,
    check_bounds: bool = False,
) -> None:
    sc = src.tight_crop()
    if check_bounds and (sc.width > w or sc.height > h):
        raise ValueError(f"Sprite {sc.width}x{sc.height} exceeds slot {w}x{h}")
    px = x + (w - sc.width) // 2 + dx
    py = y + (h - sc.height) + dy
    dst.alpha_composite(sc, px, py)


# ---------------------------------------------------------------------------
# ROM loader & video decoders (PROMs, 8x8 tiles, 16x16 sprites, Z80 layouts)
# ---------------------------------------------------------------------------

def load_roms(rom_dir: str) -> dict[str, bytes]:
    missing: list[str] = []
    roms: dict[str, bytes] = {}
    for name, expected_size in REQUIRED_ROMS.items():
        path = os.path.join(rom_dir, name)
        if not os.path.isfile(path):
            missing.append(name)
            continue
        with open(path, "rb") as f:
            data = f.read()
        if len(data) != expected_size:
            raise ValueError(f"{path}: expected {expected_size} bytes, got {len(data)}")
        roms[name] = data
    if missing:
        raise FileNotFoundError(
            f"Missing ROM file(s) in {rom_dir!r}: {', '.join(missing)}"
        )
    return roms


class VideoDecoder:
    """Decodes Donkey Kong PROM palettes, 8x8 background tiles, and 16x16 sprites."""

    def __init__(self, roms: dict[str, bytes]) -> None:
        c2j, c2k = roms["c-2j.bpr"], roms["c-2k.bpr"]
        self.v5e = roms["v-5e.bpr"]
        self.v5h = roms["v_5h_b.bin"]
        self.v3p = roms["v_3pt.bin"]
        self.l4m = roms["l_4m_b.bin"]
        self.l4n = roms["l_4n_b.bin"]
        self.l4r = roms["l_4r_b.bin"]
        self.l4s = roms["l_4s_b.bin"]
        self.z80 = (
            roms["c_5et_g.bin"]
            + roms["c_5ct_g.bin"]
            + roms["c_5bt_g.bin"]
            + roms["c_5at_g.bin"]
        )

        # Inverted resistor-weighted DAC from PROMs C-2J / C-2K (64 groups x 4 colors)
        def w3(b: int) -> int:
            return ((b >> 2) & 1) * 118 + ((b >> 1) & 1) * 84 + (b & 1) * 53

        def w2(b: int) -> int:
            return ((b >> 1) & 1) * 145 + (b & 1) * 110

        self.palettes: list[list[Rgba]] = []
        for i in range(64):
            group: list[Rgba] = []
            for c in range(4):
                idx = i * 4 + c
                v = ((~c2k[idx]) & 0xF) | (((~c2j[idx]) & 0xF) << 4)
                group.append((w3((v >> 5) & 7), w3((v >> 2) & 7), w2(v & 3), 0 if c == 0 else 255))
            self.palettes.append(group)

    def get_tile_raw(self, tid: int) -> list[list[int]]:
        img = [[0] * 8 for _ in range(8)]
        for y in range(8):
            b0 = self.v5h[tid * 8 + y]
            b1 = self.v3p[tid * 8 + y]
            for x in range(8):
                val = ((b0 >> (7 - x)) & 1) | (((b1 >> (7 - x)) & 1) << 1)
                img[x][7 - y] = val
        return img

    def render_tile(self, tid: int, pal: int, remap: dict[int, Rgba] | None = None) -> Canvas:
        raw = self.get_tile_raw(tid)
        canvas = Canvas(8, 8)
        palette = self.palettes[pal]
        for y in range(8):
            for x in range(8):
                c = raw[y][x]
                canvas.put_pixel(x, y, remap[c] if (remap and c in remap) else palette[c])
        return canvas

    def get_sprite_raw(self, sid: int) -> list[list[int]]:
        img = [[0] * 16 for _ in range(16)]
        for r0, r1, qx in [(self.l4m, self.l4r, 0), (self.l4n, self.l4s, 8)]:
            for byte_i in range(16):
                row = byte_i % 8
                qy = (byte_i // 8) * 8
                b0 = r0[sid * 16 + byte_i]
                b1 = r1[sid * 16 + byte_i]
                for col in range(8):
                    val = ((b0 >> (7 - col)) & 1) | (((b1 >> (7 - col)) & 1) << 1)
                    img[qx + col][15 - (qy + row)] = val
        return img

    def render_sprite(
        self,
        sid: int,
        pal: int,
        flipx: bool = False,
        flipy: bool = False,
        remap: dict[int, Rgba] | None = None,
    ) -> Canvas:
        raw = self.get_sprite_raw(sid)
        canvas = Canvas(16, 16)
        palette = self.palettes[pal]
        for y in range(16):
            sy = 15 - y if flipy else y
            for x in range(16):
                sx = 15 - x if flipx else x
                c = raw[sy][sx]
                canvas.put_pixel(x, y, remap[c] if (remap and c in remap) else palette[c])
        return canvas

    def render_kong_oam(
        self,
        addr: int,
        override_slots: dict[int, tuple[int, int, int, int]] | None = None,
        hide_slots: set[int] | None = None,
    ) -> Canvas:
        canvas = Canvas(256, 256)
        for k in range(10):
            if hide_slots and k in hide_slots:
                continue
            if override_slots and k in override_slots:
                b0, b1, b2, b3 = override_slots[k]
            else:
                off = addr + k * 4
                b0, b1, b2, b3 = self.z80[off], self.z80[off + 1], self.z80[off + 2], self.z80[off + 3]
            sid = b1 & 0x7F
            if sid == 0x70:
                continue
            sp = self.render_sprite(sid, b2 & 0x3F, bool(b1 & 0x80), bool(b2 & 0x80))
            canvas.alpha_composite(sp, b0, b3)
        return canvas.tight_crop()


# ---------------------------------------------------------------------------
# Sprite sheet builders (jump_man.png, world.png, kong.png, title.png)
# ---------------------------------------------------------------------------

def build_jump_man(vid: VideoDecoder) -> Canvas:
    im = Canvas(520, 56)
    luigi_remap: dict[int, Rgba] = {2: (0, 200, 0, 255)}

    for yoff, remap in [(0, None), (26, luigi_remap)]:
        def jm(sid: int, _remap: dict[int, Rgba] | None = remap) -> Canvas:
            return vid.render_sprite(sid, 0x02, remap=_remap)

        paste_bottom_center(im, 2, 10 + yoff, 14, 16, jm(0x00))
        paste_bottom_center(im, 16, 10 + yoff, 17, 16, jm(0x01))
        paste_bottom_center(im, 34, 11 + yoff, 17, 15, jm(0x02))
        paste_bottom_center(im, 52, 11 + yoff, 15, 15, jm(0x04), dx=1)
        paste_bottom_center(im, 70, 13 + yoff, 17, 12, jm(0x05))
        paste_bottom_center(im, 89, 11 + yoff, 17, 15, jm(0x06))
        paste_bottom_center(im, 106, 11 + yoff, 16, 15, jm(0x06))
        paste_bottom_center(im, 122, 10 + yoff, 15, 16, jm(0x03))
        paste_bottom_center(im, 138, 11 + yoff, 18, 15, jm(0x0E))
        paste_bottom_center(im, 156, 10 + yoff, 18, 16, jm(0x0F))
        paste_bottom_center(im, 175, 11 + yoff, 18, 15, jm(0x78))
        paste_bottom_center(im, 193, 10 + yoff, 18, 16, jm(0x79))
        paste_bottom_center(im, 211, 10 + yoff, 18, 16, jm(0x7A))

        for h_xoff, h_pal in [(0, 0x07), (145, 0x01)]:
            h_up = vid.render_sprite(0x1E, h_pal).tight_crop()
            h_dn = vid.render_sprite(0x1F, h_pal).tight_crop()
            for b_sid, bx, bw, dx_up in [(0x08, 229, 12, 2), (0x0A, 275, 13, 3), (0x0C, 323, 15, 4)]:
                body = jm(b_sid).tight_crop()
                cell = Canvas(bw, 26)
                cell.alpha_composite(body, (bw - body.width) // 2, 26 - body.height)
                cell.alpha_composite(h_up, dx_up, 0)
                im.alpha_composite(cell, bx + h_xoff, yoff)

            for b_sid, bx, bw, by in [(0x09, 243, 30, 10), (0x0B, 290, 32, 10), (0x0D, 340, 32, 11)]:
                body = jm(b_sid).tight_crop()
                bh = body.height
                cell = Canvas(bw, bh)
                cell.alpha_composite(body, bw - body.width, bh - body.height)
                hy = max(0, bh - body.height + 5)
                cell.alpha_composite(h_dn, bw - body.width - h_dn.width + 2, hy)
                im.alpha_composite(cell, bx + h_xoff, by + yoff)

    return im


def make_barrel_frames(vid: VideoDecoder, base_sid: int, pal: int) -> list[Canvas]:
    raw = vid.get_sprite_raw(base_sid)
    crop = [[raw[y][x] for x in range(2, 14)] for y in range(3, 13)]
    palette = vid.palettes[pal]
    frames: list[Canvas] = []
    for fx, fy in [(False, False), (True, False), (True, True), (False, True)]:
        f = Canvas(12, 10)
        for y in range(10):
            sy = 9 - y if fy else y
            for x in range(12):
                sx = 11 - x if fx else x
                f.put_pixel(x, y, palette[crop[sy][sx]])
        frames.append(f)
    return frames


def build_world(vid: VideoDecoder) -> Canvas:
    im = Canvas(256, 120)

    # Girders & ladders
    im.alpha_composite(vid.render_tile(0xF0, 0x14), 0, 0)
    im.alpha_composite(vid.render_tile(0xF0, 0x24), 0, 8)
    im.alpha_composite(vid.render_tile(0xF0, 0x34), 0, 16)
    im.alpha_composite(vid.render_tile(0xC0, 0x23), 16, 0)
    im.alpha_composite(vid.render_tile(0xC0, 0x33), 16, 8)
    im.alpha_composite(vid.render_tile(0xC0, 0x13), 16, 16)

    # Barrels (common + blue/wild)
    for idx, f in enumerate(make_barrel_frames(vid, 0x15, 0x0B)):
        im.alpha_composite(f, 26 + idx * 14, 1)
    im.alpha_composite(vid.render_sprite(0x16, 0x0B).tight_crop(), 82, 1)
    im.alpha_composite(vid.render_sprite(0x17, 0x0B).tight_crop(), 100, 1)

    for idx, f in enumerate(make_barrel_frames(vid, 0x19, 0x0C)):
        im.alpha_composite(f, 26 + idx * 14, 13)
    im.alpha_composite(vid.render_sprite(0x1A, 0x0C).tight_crop(), 82, 13)
    im.alpha_composite(vid.render_sprite(0x1B, 0x0C).tight_crop(), 100, 13)

    # Flames, oil can, rivet
    im.alpha_composite(vid.render_sprite(0x42, 0x01), 119, 3)
    im.alpha_composite(vid.render_sprite(0x43, 0x01), 138, 3)
    im.alpha_composite(vid.render_sprite(0x42, 0x0C), 156, 3)
    im.alpha_composite(vid.render_sprite(0x43, 0x0C), 174, 3)
    im.alpha_composite(vid.render_sprite(0x49, 0x0C), 191, 3)
    im.alpha_composite(vid.render_tile(0xB7, 0x34), 209, 9)

    # Barrel stack
    b_stand = vid.render_sprite(0x18, 0x0B).tight_crop()
    for r in range(2):
        for c in range(2):
            im.alpha_composite(b_stand, c * 10, 27 + r * 16)

    # Fireballs, firefoxes, springs, pickups
    im.alpha_composite(vid.render_sprite(0x3D, 0x01), 24, 27)
    im.alpha_composite(vid.render_sprite(0x3E, 0x01), 42, 27)
    im.alpha_composite(vid.render_sprite(0x3D, 0x0C), 24, 45)
    im.alpha_composite(vid.render_sprite(0x3E, 0x0C), 42, 45)
    im.alpha_composite(vid.render_sprite(0x4D, 0x01).tight_crop(), 59, 30)
    im.alpha_composite(vid.render_sprite(0x4E, 0x01).tight_crop(), 58, 75)
    im.alpha_composite(vid.render_sprite(0x4D, 0x0C).tight_crop(), 59, 49)
    im.alpha_composite(vid.render_sprite(0x4E, 0x0C).tight_crop(), 76, 75)
    im.alpha_composite(vid.render_sprite(0x3C, 0x00).tight_crop(), 77, 28)
    im.alpha_composite(vid.render_sprite(0x3B, 0x00).tight_crop(), 95, 27)
    im.alpha_composite(vid.render_sprite(0x1E, 0x07).tight_crop(), 79, 45)
    im.alpha_composite(vid.render_sprite(0x75, 0x0A).tight_crop(), 130, 40)
    im.alpha_composite(vid.render_sprite(0x73, 0x0A).tight_crop(), 110, 47)
    im.alpha_composite(vid.render_sprite(0x74, 0x0A).tight_crop(), 94, 46)

    # Conveyors & wire fence
    im.alpha_composite(vid.render_tile(0xF0, 0x14), 0, 64)
    im.alpha_composite(vid.render_sprite(0x50, 0x00).tight_crop(), 76, 61)
    im.alpha_composite(vid.render_sprite(0x51, 0x00).tight_crop(), 89, 61)
    im.alpha_composite(vid.render_sprite(0x52, 0x00).tight_crop(), 102, 61)
    for r in range(3):
        for c in range(4):
            im.alpha_composite(vid.render_tile(0xFE, 0x14), 136 + c * 8, 59 + r * 8)

    # Hammer blow bursts & hearts
    im.alpha_composite(vid.render_sprite(0x62, 0x0C).tight_crop(), 111, 29)
    im.alpha_composite(vid.render_sprite(0x61, 0x0C).tight_crop(), 120, 27)
    im.alpha_composite(vid.render_sprite(0x60, 0x0C).tight_crop(), 132, 23)
    im.alpha_composite(vid.render_sprite(0x63, 0x0C).tight_crop(), 151, 22)
    im.alpha_composite(vid.render_sprite(0x76, 0x09).tight_crop(), 172, 24)
    im.alpha_composite(vid.render_sprite(0x77, 0x09).tight_crop(), 189, 24)

    # Life icons, wide factory ladders, cement tub
    im.alpha_composite(vid.render_tile(0xFF, 0x02).tight_crop(), 153, 42)
    im.alpha_composite(
        vid.render_tile(0xFF, 0x02, remap={2: (0, 200, 0, 255)}).tight_crop(), 163, 42
    )
    white_remap: dict[int, Rgba] = {
        1: (255, 255, 255, 255),
        2: (255, 255, 255, 255),
        3: (255, 255, 255, 255),
    }
    im.alpha_composite(vid.render_sprite(0x46, 0x01, remap=white_remap).tight_crop(), 2, 74)
    im.alpha_composite(vid.render_sprite(0x46, 0x05).tight_crop(), 13, 74)
    im.alpha_composite(vid.render_sprite(0x46, 0x06).tight_crop(), 24, 74)
    im.alpha_composite(vid.render_sprite(0x4B, 0x05).tight_crop(), 38, 75)

    # Bonus box border/label from Z80 ROM table at 0x384A (6 columns x 3 rows)
    def build_bonus(pal: int) -> Canvas:
        box = Canvas(48, 24)
        idx = 0x384A
        for col in range(6):
            vx = (5 - col) * 8
            for row in range(3):
                tid = vid.z80[idx]
                idx += 1
                if tid != 0x00:
                    box.alpha_composite(vid.render_tile(tid, pal), vx, row * 8)
        return box.tight_crop()

    for pal, bx, by in [(0x24, 174, 42), (0x34, 173, 65), (0x14, 208, 20)]:
        b_im = build_bonus(pal)
        if b_im.width != 43 or b_im.height != 19:
            b_im = b_im.crop(0, 0, min(43, b_im.width), min(19, b_im.height))
        im.alpha_composite(b_im, bx, by)

    # Elevator poles & car
    for py_off in range(0, 32, 8):
        for dx in range(2):
            for dy in range(8):
                im.put_pixel(
                    124 + dx,
                    61 + py_off + dy,
                    (255, 53, 110, 255) if (dy % 2 == 0 or dx == 0) else (180, 0, 0, 255),
                )
                im.put_pixel(
                    130 + dx,
                    61 + py_off + dy,
                    (0, 255, 255, 255) if (dy % 2 == 0 or dx == 0) else (0, 140, 200, 255),
                )
    im.alpha_composite(vid.render_sprite(0x45, 0x0F), 100, 75)

    # Pauline poses (16x16 head + dress sprites)
    p_head = vid.render_sprite(0x10, 0x09).tight_crop()
    for d_sid, px_dst, py_dst, dw, hx in [
        (0x12, 221, 42, 15, 1),
        (0x13, 239, 42, 15, 0),
        (0x11, 221, 69, 16, 1),
    ]:
        dress = vid.render_sprite(d_sid, 0x0A).tight_crop()
        p_cell = Canvas(dw, 22)
        p_cell.alpha_composite(p_head, hx, 0)
        p_cell.alpha_composite(dress, (dw - dress.width) // 2, 9)
        im.alpha_composite(p_cell, px_dst, py_dst)
    im.alpha_composite(vid.render_sprite(0x14, 0x0A).tight_crop(), 239, 71)

    # HELP! normal & flipped text tiles
    for col_rgba, y_row, x0, tids in [
        ((0, 255, 255, 255), 88, 137, [0xDD, 0xDE, 0xDF]),
        ((0, 0, 255, 255), 88, 164, [0xDD, 0xDE, 0xDF]),
        ((255, 255, 255, 255), 88, 190, [0xDD, 0xDE, 0xDF]),
        ((0, 255, 255, 255), 90, 2, [0xED, 0xEE, 0xEF]),
        ((0, 0, 255, 255), 90, 28, [0xED, 0xEE, 0xEF]),
        ((255, 255, 255, 255), 90, 54, [0xED, 0xEE, 0xEF]),
    ]:
        for ti, tid in enumerate(tids):
            im.alpha_composite(
                vid.render_tile(tid, 0x00, remap={3: col_rgba}), x0 + ti * 8, y_row
            )

    # Floating score sprites
    for sid, sx, sy in [
        (0x7B, 20, 64),
        (0x7C, 39, 64),
        (0x7D, 82, 91),
        (0x7E, 220, 2),
        (0x7F, 239, 2),
    ]:
        im.alpha_composite(vid.render_sprite(sid, 0x07).tight_crop(), sx, sy)

    # High-score name mask box + RUB/END glyph labels
    for py in range(102, 118):
        for px in range(0, 50):
            im.put_pixel(px, py, (0, 0, 0, 255))
    strip = Canvas(40, 8)
    for ti, tid in enumerate(range(0x44, 0x49)):
        strip.alpha_composite(
            vid.render_tile(tid, 0x03, remap={3: (0, 255, 0, 255)}), ti * 8, 0
        )
    rub_end = strip.tight_crop()
    im.alpha_composite(rub_end.crop(0, 0, 14, rub_end.height), 54, 102)
    im.alpha_composite(
        rub_end.crop(max(0, rub_end.width - 14), 0, rub_end.width, rub_end.height),
        70,
        102,
    )
    return im


def build_kong(vid: VideoDecoder) -> Canvas:
    im = Canvas(514, 42)
    paste_bottom_center(im, 0, 2, 40, 32, vid.render_kong_oam(0x385C), check_bounds=True)
    paste_bottom_center(im, 42, 2, 46, 32, vid.render_kong_oam(0x39CF), check_bounds=True)
    paste_bottom_center(
        im,
        295,
        4,
        40,
        32,
        vid.render_kong_oam(0x385C, override_slots={4: (0x3B, 0x24, 0x07, 0x40)}),
        check_bounds=True,
    )
    paste_bottom_center(im, 425, 4, 40, 32, vid.render_kong_oam(0x395A), check_bounds=True)
    paste_bottom_center(im, 380, 4, 43, 32, vid.render_kong_oam(0x3982), check_bounds=True)

    k_climb = vid.render_kong_oam(
        0x388C, override_slots={7: (0x62, 0xB5, 0x08, 0x44)}, hide_slots={1, 9}
    )
    k_cp0 = vid.render_kong_oam(0x388C, hide_slots={1, 9})
    k_cp1 = vid.render_kong_oam(
        0x388C, override_slots={0: (0x4E, 0x35, 0x08, 0x41)}, hide_slots={1, 9}
    )
    paste_bottom_center(im, 90, 2, 33, 36, k_climb, check_bounds=True)
    paste_bottom_center(im, 125, 2, 38, 36, k_cp0, check_bounds=True)
    paste_bottom_center(im, 165, 4, 43, 32, k_cp1, check_bounds=True)

    stars = vid.render_sprite(0x39, 0x01).tight_crop()
    k_stun1_body = vid.render_kong_oam(
        0x385C, override_slots={4: (0x3B, 0x24, 0x07, 0x40)}
    )
    k_stun0_body = vid.render_kong_oam(
        0x385C,
        override_slots={4: (0x3B, 0x24, 0x07, 0x40), 7: (0x2F, 0x29, 0x08, 0x42)},
    )
    k_stun2_body = vid.render_kong_oam(
        0x385C,
        override_slots={4: (0x3B, 0x24, 0x07, 0x40), 5: (0x47, 0xA9, 0x08, 0x42)},
    )
    for sx, kbody, star_pos in [
        (338, k_stun0_body, [(0, 0), (24, 3)]),
        (209, k_stun1_body, [(2, 1), (22, 1)]),
        (252, k_stun2_body, [(0, 3), (24, 0)]),
    ]:
        cell = Canvas(40, 38)
        cell.alpha_composite(kbody, (40 - kbody.width) // 2, 38 - kbody.height)
        for spx, spy in star_pos:
            cell.alpha_composite(stars, spx, spy)
        im.alpha_composite(cell, sx, 1)

    both_up = vid.render_kong_oam(
        0x39CF,
        override_slots={
            1: (0x2F, 0xA7, 0x08, 0x50),
            7: (0x2D, 0xA8, 0x08, 0x40),
            5: (0x49, 0x28, 0x08, 0x40),
        },
    )
    paste_bottom_center(im, 466, 4, 46, 32, both_up, check_bounds=True)
    return im


def build_title(vid: VideoDecoder) -> Canvas:
    im = Canvas(392, 84)
    vram = [0x10] * 1024
    i = 0x3D08
    while True:
        cnt = vid.z80[i]
        if cnt == 0:
            break
        addr = vid.z80[i + 1] | (vid.z80[i + 2] << 8)
        i += 3
        for k in range(cnt):
            vram[addr - 0x7400 + k] = 0xB0
    vram[0x74AF - 0x7400] = 0x9F
    vram[0x748F - 0x7400] = 0x9E

    for bank, yoff in [(0x20, 0), (0x30, 42)]:
        full = Canvas(256, 224)
        for off, tid in enumerate(vram):
            if tid != 0x10:
                col, row = off // 32, off % 32
                vx, vy = (31 - col) * 8, row * 8
                pal = bank + (vid.v5e[row // 2] & 0x0F)
                full.alpha_composite(vid.render_tile(tid, pal), vx, vy)
        im.alpha_composite(full.crop(24, 64, 224, 104), 0, yoff)
        im.alpha_composite(full.crop(48, 120, 222, 160), 204, yoff)

    for cy_y, col_rgba in [(62, (0, 255, 255, 255)), (72, (255, 171, 0, 255))]:
        c_full = Canvas(16, 8)
        c_full.alpha_composite(vid.render_tile(0x49, 0x00, remap={3: col_rgba}), 0, 0)
        c_full.alpha_composite(vid.render_tile(0x4A, 0x00, remap={3: col_rgba}), 8, 0)
        im.alpha_composite(c_full.tight_crop(), 380, cy_y)

    return im


def print_rom_font_rows(vid: VideoDecoder) -> None:
    rom_font_map: dict[int, int] = {
        32: 0x10,
        33: 0x38,
        34: 0x3C,
        39: 0x3A,
        44: 0x43,
        45: 0x35,
        46: 0x2B,
        58: 0x2E,
        60: 0x30,
        61: 0x34,
        62: 0x31,
        63: 0xFB,
        109: 0x8B,
    }
    for d in range(10):
        rom_font_map[48 + d] = 0x00 + d
    for c in range(26):
        rom_font_map[65 + c] = 0x11 + c

    print("=== ROM 8x8 Font Glyph Rows (v_5h_b.bin + v_3pt.bin) ===")
    for code in sorted(rom_font_map):
        raw = vid.get_tile_raw(rom_font_map[code])
        rows = []
        for y in range(8):
            byte = 0
            for x in range(8):
                if raw[y][x] != 0:
                    byte |= 1 << (7 - x)
            rows.append(f"0x{byte:02X}")
        print(f"    [{', '.join(rows)}], // {code} {chr(code)!r} (tile 0x{rom_font_map[code]:02x})")


# ---------------------------------------------------------------------------
# Intel 8035 (MCS-48) MCU emulator + DAC/analog audio synthesis
# ---------------------------------------------------------------------------

class MCS48:
    """Minimal cycle-accurate Intel 8035 emulator for Donkey Kong `s_3i_b.bin` / `s_3j_b.bin`."""

    def __init__(self, rom: bytes, sound_latch: int = 0, p2_in: int = 0xFF, t0: int = 1, t1: int = 1) -> None:
        self.rom = rom
        self.ram = [0] * 64
        self.pc = 0
        self.a = 0
        self.psw = 0x08  # sp=0, mb=0, bs=0, f0=0, ac=0, c=0
        self.f1 = 0
        self.t = 0
        self.t_prescaler = 0
        self.timer_en = False
        self.cnt_en = False
        self.tf = False
        self.ien = False
        self.tcntien = False
        self.in_irq = False
        self.p1 = 0xFF
        self.p2 = 0xFF
        self.p2_in = p2_in
        self.t0 = t0
        self.t1 = t1
        self.sound_latch = sound_latch
        self.irq_pending = False
        self.cycles = 0
        self.dac_samples: list[tuple[int, int]] = []

    def reg_idx(self, r: int) -> int:
        bs = (self.psw >> 4) & 1
        return (24 if bs else 0) + (r & 7)

    def fetch(self) -> int:
        b = self.rom[self.pc & 0xFFF]
        self.pc = (self.pc + 1) & 0x7FF
        return b

    def push(self, pc_val: int) -> None:
        sp = self.psw & 7
        addr = 8 + sp * 2
        self.ram[addr] = pc_val & 0xFF
        self.ram[addr + 1] = ((pc_val >> 8) & 0x0F) | (self.psw & 0xF0)
        self.psw = (self.psw & 0xF8) | ((sp + 1) & 7)

    def pop(self, restore_psw: bool = False) -> int:
        sp = (self.psw - 1) & 7
        addr = 8 + sp * 2
        lo = self.ram[addr]
        hi = self.ram[addr + 1]
        if restore_psw:
            self.psw = (hi & 0xF0) | sp
        else:
            self.psw = (self.psw & 0xF8) | sp
        return ((hi & 0x0F) << 8) | lo

    def movx_read(self, addr: int) -> int:
        # P2.6 == 1 -> Z80 active-low sound latch; P2.6 == 0 -> s_3j_b.bin sample ROM pages
        if (self.p2 & 0x40) != 0:
            return (~self.sound_latch) & 0xFF
        rom_off = 0x800 + ((self.p2 & 0x07) << 8) + (addr & 0xFF)
        return self.rom[rom_off]

    def tick_cycles(self, n: int) -> None:
        self.cycles += n
        if self.timer_en:
            self.t_prescaler += n
            while self.t_prescaler >= 32:
                self.t_prescaler -= 32
                self.t = (self.t + 1) & 0xFF
                if self.t == 0:
                    self.tf = True

    def add(self, val: int, carry: int) -> None:
        lo = (self.a & 0x0F) + (val & 0x0F) + carry
        res = self.a + val + carry
        ac = 1 if lo > 0x0F else 0
        c = 1 if res > 0xFF else 0
        self.a = res & 0xFF
        self.psw = (self.psw & 0x3F) | (c << 7) | (ac << 6)

    def step(self) -> None:
        if not self.in_irq:
            if self.ien and self.irq_pending:
                self.irq_pending = False
                self.in_irq = True
                self.push(self.pc)
                self.pc = 0x003
                self.tick_cycles(2)
                return
            if self.tcntien and self.tf:
                self.in_irq = True
                self.push(self.pc)
                self.pc = 0x007
                self.tick_cycles(2)
                return

        pc0 = self.pc
        op = self.fetch()
        cyc = 1

        if op == 0x00:
            pass
        elif op == 0x02:
            cyc = 2
        elif op == 0x03:
            self.add(self.fetch(), 0)
            cyc = 2
        elif op == 0x05:
            self.ien = True
        elif op == 0x07:
            self.a = (self.a - 1) & 0xFF
        elif op == 0x08:
            self.a = (~self.sound_latch) & 0xFF
            cyc = 2
        elif op == 0x09:
            self.a = self.p1
            cyc = 2
        elif op == 0x0A:
            self.a = self.p2 & self.p2_in
            cyc = 2
        elif op == 0x10:
            addr = self.ram[self.reg_idx(0)] & 0x3F
            self.ram[addr] = (self.ram[addr] + 1) & 0xFF
        elif op == 0x11:
            addr = self.ram[self.reg_idx(1)] & 0x3F
            self.ram[addr] = (self.ram[addr] + 1) & 0xFF
        elif op == 0x13:
            self.add(self.fetch(), (self.psw >> 7) & 1)
            cyc = 2
        elif op == 0x15:
            self.ien = False
        elif op == 0x16:
            addr = self.fetch()
            if self.tf:
                self.pc = (pc0 & 0x700) | addr
            self.tf = False
            cyc = 2
        elif op == 0x17:
            self.a = (self.a + 1) & 0xFF
        elif (op & 0xF8) == 0x18:
            idx = self.reg_idx(op & 7)
            self.ram[idx] = (self.ram[idx] + 1) & 0xFF
        elif op == 0x20:
            addr = self.ram[self.reg_idx(0)] & 0x3F
            self.a, self.ram[addr] = self.ram[addr], self.a
        elif op == 0x21:
            addr = self.ram[self.reg_idx(1)] & 0x3F
            self.a, self.ram[addr] = self.ram[addr], self.a
        elif op == 0x23:
            self.a = self.fetch()
            cyc = 2
        elif op == 0x25:
            self.tcntien = True
        elif op == 0x26:  # JNT0 addr
            addr = self.fetch()
            if not self.t0:
                self.pc = (pc0 & 0x700) | addr
            cyc = 2
        elif op == 0x27:
            self.a = 0
        elif (op & 0xF8) == 0x28:
            idx = self.reg_idx(op & 7)
            self.a, self.ram[idx] = self.ram[idx], self.a
        elif op == 0x35:
            self.tcntien = False
        elif op == 0x36:
            addr = self.fetch()
            if self.t0:
                self.pc = (pc0 & 0x700) | addr
            cyc = 2
        elif op == 0x37:
            self.a ^= 0xFF
        elif op == 0x39:
            self.p1 = self.a
            self.dac_samples.append((self.cycles, self.a))
            cyc = 2
        elif op == 0x3A:
            self.p2 = self.a
            cyc = 2
        elif op == 0x42:
            self.a = self.t
        elif op == 0x43:
            self.a |= self.fetch()
            cyc = 2
        elif op == 0x45:
            self.cnt_en = True
            self.timer_en = False
        elif op == 0x46:
            addr = self.fetch()
            if not self.t1:
                self.pc = (pc0 & 0x700) | addr
            cyc = 2
        elif op == 0x47:
            self.a = ((self.a & 0x0F) << 4) | ((self.a >> 4) & 0x0F)
        elif (op & 0xF8) == 0x48:
            self.a |= self.ram[self.reg_idx(op & 7)]
        elif op == 0x53:
            self.a &= self.fetch()
            cyc = 2
        elif op == 0x55:
            self.timer_en = True
            self.cnt_en = False
        elif op == 0x56:
            addr = self.fetch()
            if self.t1:
                self.pc = (pc0 & 0x700) | addr
            cyc = 2
        elif (op & 0xF8) == 0x58:
            self.a &= self.ram[self.reg_idx(op & 7)]
        elif op == 0x60:
            self.add(self.ram[self.ram[self.reg_idx(0)] & 0x3F], 0)
        elif op == 0x61:
            self.add(self.ram[self.ram[self.reg_idx(1)] & 0x3F], 0)
        elif op == 0x62:
            self.t = self.a
        elif op == 0x65:
            self.timer_en = False
            self.cnt_en = False
        elif op == 0x67:
            c = (self.psw >> 7) & 1
            new_c = self.a & 1
            self.a = (self.a >> 1) | (c << 7)
            self.psw = (self.psw & 0x7F) | (new_c << 7)
        elif (op & 0xF8) == 0x68:
            self.add(self.ram[self.reg_idx(op & 7)], 0)
        elif (op & 0xF8) == 0x78:
            self.add(self.ram[self.reg_idx(op & 7)], (self.psw >> 7) & 1)
        elif op == 0x76:
            addr = self.fetch()
            if self.f1:
                self.pc = (pc0 & 0x700) | addr
            cyc = 2
        elif op == 0x77:
            self.a = ((self.a >> 1) | ((self.a & 1) << 7)) & 0xFF
        elif op == 0x80:
            self.a = self.movx_read(self.ram[self.reg_idx(0)])
            cyc = 2
        elif op == 0x81:
            self.a = self.movx_read(self.ram[self.reg_idx(1)])
            cyc = 2
        elif op == 0x83:
            self.pc = self.pop(False)
            cyc = 2
        elif op == 0x85:
            self.psw &= ~0x20
        elif op == 0x89:
            self.p1 |= self.fetch()
            self.dac_samples.append((self.cycles, self.p1))
            cyc = 2
        elif op == 0x8A:
            self.p2 |= self.fetch()
            cyc = 2
        elif op == 0x93:
            self.pc = self.pop(True)
            self.in_irq = False
            cyc = 2
        elif op == 0x95:
            self.psw ^= 0x20
        elif op == 0x96:
            addr = self.fetch()
            if self.a != 0:
                self.pc = (pc0 & 0x700) | addr
            cyc = 2
        elif op == 0x97:
            self.psw &= 0x7F
        elif op == 0x99:
            self.p1 &= self.fetch()
            self.dac_samples.append((self.cycles, self.p1))
            cyc = 2
        elif op == 0x9A:
            self.p2 &= self.fetch()
            cyc = 2
        elif op == 0xA0:
            self.ram[self.ram[self.reg_idx(0)] & 0x3F] = self.a
        elif op == 0xA1:
            self.ram[self.ram[self.reg_idx(1)] & 0x3F] = self.a
        elif op == 0xA3:
            self.a = self.rom[(pc0 & 0x700) | self.a]
            cyc = 2
        elif op == 0xA5:
            self.f1 = 0
        elif op == 0xA7:
            self.psw ^= 0x80
        elif (op & 0xF8) == 0xA8:
            self.ram[self.reg_idx(op & 7)] = self.a
        elif op == 0xB0:
            self.ram[self.ram[self.reg_idx(0)] & 0x3F] = self.fetch()
            cyc = 2
        elif op == 0xB1:
            self.ram[self.ram[self.reg_idx(1)] & 0x3F] = self.fetch()
            cyc = 2
        elif op == 0xB3:
            self.pc = (pc0 & 0x700) | self.rom[(pc0 & 0x700) | self.a]
            cyc = 2
        elif op == 0xB5:
            self.f1 ^= 1
        elif op == 0xB6:
            addr = self.fetch()
            if (self.psw & 0x20) != 0:
                self.pc = (pc0 & 0x700) | addr
            cyc = 2
        elif (op & 0xF8) == 0xB8:
            self.ram[self.reg_idx(op & 7)] = self.fetch()
            cyc = 2
        elif op == 0xC5:
            self.psw &= ~0x10
        elif op == 0xC6:
            addr = self.fetch()
            if self.a == 0:
                self.pc = (pc0 & 0x700) | addr
            cyc = 2
        elif op == 0xC7:
            self.a = self.psw
        elif (op & 0xF8) == 0xC8:
            idx = self.reg_idx(op & 7)
            self.ram[idx] = (self.ram[idx] - 1) & 0xFF
        elif op == 0xD3:
            self.a ^= self.fetch()
            cyc = 2
        elif op == 0xD5:
            self.psw |= 0x10
        elif op == 0xD7:
            self.psw = self.a
        elif (op & 0xF8) == 0xD8:
            self.a ^= self.ram[self.reg_idx(op & 7)]
        elif op == 0xE3:
            self.a = self.rom[0x300 | self.a]
            cyc = 2
        elif op == 0xE6:
            addr = self.fetch()
            if (self.psw & 0x80) == 0:
                self.pc = (pc0 & 0x700) | addr
            cyc = 2
        elif op == 0xE7:
            self.a = ((self.a << 1) | ((self.a >> 7) & 1)) & 0xFF
        elif (op & 0xF8) == 0xE8:
            addr = self.fetch()
            idx = self.reg_idx(op & 7)
            self.ram[idx] = (self.ram[idx] - 1) & 0xFF
            if self.ram[idx] != 0:
                self.pc = (pc0 & 0x700) | addr
            cyc = 2
        elif op == 0xF0:
            self.a = self.ram[self.ram[self.reg_idx(0)] & 0x3F]
        elif op == 0xF1:
            self.a = self.ram[self.ram[self.reg_idx(1)] & 0x3F]
        elif op == 0xF6:
            addr = self.fetch()
            if (self.psw & 0x80) != 0:
                self.pc = (pc0 & 0x700) | addr
            cyc = 2
        elif op == 0xF7:
            c = (self.psw >> 7) & 1
            new_c = (self.a >> 7) & 1
            self.a = ((self.a << 1) | c) & 0xFF
            self.psw = (self.psw & 0x7F) | (new_c << 7)
        elif (op & 0xF8) == 0xF8:
            self.a = self.ram[self.reg_idx(op & 7)]
        elif (op & 0x1F) == 0x04:
            addr = ((op & 0xE0) << 3) | self.fetch()
            self.pc = addr & 0x7FF
            cyc = 2
        elif (op & 0x1F) == 0x14:
            addr = ((op & 0xE0) << 3) | self.fetch()
            self.push(self.pc)
            self.pc = addr & 0x7FF
            cyc = 2
        elif (op & 0x1F) == 0x12:
            addr = self.fetch()
            bit = (op >> 5) & 7
            if (self.a >> bit) & 1:
                self.pc = (pc0 & 0x700) | addr
            cyc = 2
        else:
            raise NotImplementedError(f"Unimplemented 8035 opcode 0x{op:02x} at 0x{pc0:03x}")

        self.tick_cycles(cyc)


def resample_cycles(events: list[tuple[int, int]], c0: int, c1: int) -> list[float]:
    n = max(1, int((c1 - c0) * SR / CYCLES_PER_SEC))
    if not events:
        return [0.0] * n
    out = [0.0] * n
    idx = 0
    cur = float(events[0][1])
    step = CYCLES_PER_SEC / SR
    for i in range(n):
        cyc = c0 + i * step
        while idx + 1 < len(events) and events[idx + 1][0] <= cyc:
            idx += 1
            cur = float(events[idx][1])
        out[i] = cur
    return out


def run_8035(
    snd_rom: bytes,
    cmd: int = 0,
    dur_s: float = 5.0,
    p2_5: bool = False,
    t0: int = 1,
    t1: int = 1,
    irq: bool = False,
) -> list[float]:
    cpu = MCS48(snd_rom, sound_latch=0, p2_in=(0xDF if p2_5 else 0xFF), t0=t0, t1=t1)
    while cpu.cycles < 4000:
        cpu.step()
    cpu.dac_samples.clear()
    c0 = cpu.cycles
    cpu.sound_latch = cmd
    if irq:
        cpu.irq_pending = True
    drop_cyc = c0 + int(0.05 * CYCLES_PER_SEC)
    end_cyc = c0 + int(dur_s * CYCLES_PER_SEC)
    dropped = False
    while cpu.cycles < end_cyc:
        if not dropped and cpu.cycles >= drop_cyc:
            cpu.sound_latch = 0
            cpu.p2_in = 0xFF
            cpu.t0 = 1
            cpu.t1 = 1
            dropped = True
        if cpu.in_irq and cpu.pc == 0x052:
            cpu.in_irq = False
        cpu.step()
    return resample_cycles(cpu.dac_samples, c0, end_cyc)


def highpass_and_normalize(
    samples: list[float],
    target_peak: float = 0.72,
    fc_hz: float = 35.0,
    fade_ms: float = 3.0,
    trim_tail: bool = False,
) -> list[float]:
    if not samples:
        return []
    dt = 1.0 / SR
    rc_hp = 1.0 / (2.0 * math.pi * fc_hz)
    alpha_hp = rc_hp / (rc_hp + dt)
    rc_lp = 1.0 / (2.0 * math.pi * 8500.0)
    alpha_lp = dt / (rc_lp + dt)
    y = [0.0] * len(samples)
    prev_x = samples[0]
    prev_y = 0.0
    lp = 0.0
    for i, x in enumerate(samples):
        hp = alpha_hp * (prev_y + x - prev_x)
        prev_x = x
        prev_y = hp
        lp = lp + alpha_lp * (hp - lp)
        y[i] = lp

    if trim_tail:
        pk_all = max(abs(v) for v in y) or 1.0
        thresh = pk_all * 0.015
        last = len(y) - 1
        while last > int(0.05 * SR) and abs(y[last]) < thresh:
            last -= 1
        y = y[: min(len(y), last + int(0.03 * SR))]

    pk = max(abs(v) for v in y) or 1.0
    scale = target_peak / pk
    y = [v * scale for v in y]

    fade_n = min(len(y) // 4, int(SR * fade_ms / 1000.0))
    for i in range(fade_n):
        w = i / max(1, fade_n)
        y[i] *= w
        y[len(y) - 1 - i] *= w
    return y


def loop_extract(
    snd_rom: bytes,
    cmd: int,
    loop_period_s: float,
    repeats: int = 1,
    target_peak: float = 0.62,
) -> list[float]:
    total_dur = 0.2 + repeats * loop_period_s + 0.3
    cpu = MCS48(snd_rom, sound_latch=0)
    while cpu.cycles < 4000:
        cpu.step()
    cpu.dac_samples.clear()
    c0 = cpu.cycles
    cpu.sound_latch = cmd
    note_starts: list[int] = []
    target_a: int | None = None
    target_r3: int | None = None
    end_cyc = c0 + int(total_dur * CYCLES_PER_SEC)
    while cpu.cycles < end_cyc:
        if cpu.pc == 0x646:
            r3 = cpu.ram[cpu.reg_idx(3)]
            if target_a is None:
                target_a = cpu.a
                target_r3 = r3
            if cpu.a == target_a and r3 == target_r3:
                note_starts.append(cpu.cycles)
        cpu.step()
    if len(note_starts) < repeats + 1:
        raise RuntimeError(f"Not enough loop markers for cmd 0x{cmd:02x}: {len(note_starts)}")

    pcm = resample_cycles(cpu.dac_samples, note_starts[0], note_starts[repeats])
    mean = sum(pcm) / len(pcm)
    pcm = [x - mean for x in pcm]

    dt = 1.0 / SR
    alpha_lp = dt / (1.0 / (2.0 * math.pi * 8500.0) + dt)
    lp = pcm[0]
    for i, x in enumerate(pcm):
        lp += alpha_lp * (x - lp)
        pcm[i] = lp

    pk = max(abs(v) for v in pcm) or 1.0
    pcm = [v * (target_peak / pk) for v in pcm]
    fn = int(SR * 0.002)
    for i in range(fn):
        w = i / fn
        pcm[i] *= w
        pcm[-1 - i] *= w
    return pcm


def synth_discrete_walk() -> list[float]:
    """Model the discrete Z80 0x7D00 damped analog footstep circuit."""
    n_step = int(SR * 0.112)
    out = [0.0] * n_step
    for i in range(int(SR * 0.042)):
        t = i / SR
        f = 240.0 * math.exp(-t * 25.0) + 125.0
        env = math.exp(-t * 95.0) * (1.0 - math.exp(-t * 1400.0))
        sig = math.sin(2 * math.pi * f * t) + 0.35 * math.sin(2 * math.pi * 2.3 * f * t)
        out[i] = sig * env
    pk = max(abs(v) for v in out) or 1.0
    return [v * (0.65 / pk) for v in out]


def synth_discrete_jump() -> list[float]:
    """Model the discrete Z80 0x7D01 op-amp VCO upward chirp (270 -> 790 Hz)."""
    dur = 0.195
    n = int(SR * dur)
    out = [0.0] * n
    phase = 0.0
    for i in range(n):
        t = i / SR
        u = t / dur
        f = 270.0 + 520.0 * (u ** 0.72)
        phase += f / SR
        sq = 1.0 if (phase % 1.0) < 0.45 else -1.0
        wave_s = 0.65 * sq + 0.35 * math.sin(2 * math.pi * phase)
        env = min(1.0, t / 0.004) * math.exp(-u * 1.1) * (1.0 - u ** 6)
        out[i] = wave_s * env
    return highpass_and_normalize(out, target_peak=0.65)


def save_wav(path: str, samples: list[float]) -> None:
    with wave.open(path, "wb") as wf:
        wf.setnchannels(1)
        wf.setsampwidth(2)
        wf.setframerate(SR)
        ints = [max(-32767, min(32767, int(round(s * 32767.0)))) for s in samples]
        wf.writeframes(struct.pack(f"<{len(ints)}h", *ints))


def build_all_sounds(snd_rom: bytes) -> dict[str, list[float]]:
    sounds: dict[str, list[float]] = {
        "music_1.wav": loop_extract(snd_rom, 0x08, 1.15, repeats=2, target_peak=0.62),
        "music_2.wav": loop_extract(snd_rom, 0x0B, 0.49, repeats=4, target_peak=0.62),
        "music_hammer.wav": loop_extract(snd_rom, 0x04, 2.95, repeats=1, target_peak=0.62),
        "countdown.wav": loop_extract(snd_rom, 0x03, 0.49, repeats=1, target_peak=0.62),
        "intro.wav": highpass_and_normalize(run_8035(snd_rom, 0x01, dur_s=5.5), target_peak=0.72, trim_tail=True),
        "how_high.wav": highpass_and_normalize(run_8035(snd_rom, 0x02, dur_s=2.9), target_peak=0.72, trim_tail=True),
        "win_level.wav": highpass_and_normalize(run_8035(snd_rom, 0x07, dur_s=4.0), target_peak=0.72, trim_tail=True),
        "win_1.wav": highpass_and_normalize(run_8035(snd_rom, 0x0E, dur_s=3.4), target_peak=0.72, trim_tail=True),
        "win_2.wav": highpass_and_normalize(run_8035(snd_rom, 0x0C, dur_s=6.8), target_peak=0.72, trim_tail=True),
        "smash.wav": highpass_and_normalize(run_8035(snd_rom, 0x06, dur_s=1.25), target_peak=0.75, trim_tail=True),
        "score.wav": highpass_and_normalize(run_8035(snd_rom, 0x00, dur_s=0.80, t0=0), target_peak=0.72, trim_tail=True),
        "fall.wav": highpass_and_normalize(run_8035(snd_rom, 0x00, dur_s=1.60, t1=0), target_peak=0.72, trim_tail=True),
        "death.wav": highpass_and_normalize(run_8035(snd_rom, 0x00, dur_s=3.15, irq=True), target_peak=0.75, trim_tail=True),
        "oil_light.wav": highpass_and_normalize(run_8035(snd_rom, 0x00, dur_s=0.35, p2_5=True), target_peak=0.75, trim_tail=True),
        "boot.wav": highpass_and_normalize(run_8035(snd_rom, 0x0F, dur_s=0.70), target_peak=0.68, trim_tail=True),
        "run.wav": synth_discrete_walk(),
        "jump.wav": synth_discrete_jump(),
    }

    t1_raw = run_8035(snd_rom, 0x00, dur_s=1.50, t1=0)
    sf_step = 2.8
    t1_fast = [t1_raw[int(i * sf_step)] for i in range(int(len(t1_raw) / sf_step))]
    sounds["spring_fall.wav"] = highpass_and_normalize(t1_fast, target_peak=0.70, trim_tail=True)

    cmd_06_raw = run_8035(snd_rom, 0x06, dur_s=1.05)
    sb_fast = [cmd_06_raw[int(i * 2.5)] for i in range(int(0.32 * SR))]
    sounds["spring_bounce.wav"] = highpass_and_normalize(sb_fast, target_peak=0.70, trim_tail=True)
    return sounds


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Extract Donkey Kong (1981) arcade sprites and audio from local MAME ROMs."
    )
    parser.add_argument(
        "--rom-dir",
        default="orginal_rom",
        help="Directory containing the 15 MAME dkong ROM files (default: orginal_rom)",
    )
    parser.add_argument(
        "--out-dir",
        default="assets",
        help="Root asset output directory receiving sprites/ and sounds/ (default: assets)",
    )
    parser.add_argument(
        "--sprites-only",
        action="store_true",
        help="Only extract sprite PNG sheets",
    )
    parser.add_argument(
        "--sounds-only",
        action="store_true",
        help="Only extract sound WAV files",
    )
    parser.add_argument(
        "--print-font",
        action="store_true",
        help="Print extracted 8x8 tile font rows matching src/assets/fallback.rs",
    )
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv)
    if args.sprites_only and args.sounds_only:
        print("error: --sprites-only and --sounds-only are mutually exclusive", file=sys.stderr)
        return 2

    try:
        roms = load_roms(args.rom_dir)
    except (FileNotFoundError, ValueError) as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 1

    if not args.sounds_only or args.print_font:
        vid = VideoDecoder(roms)
        if not args.sounds_only:
            sprites_dir = os.path.join(args.out_dir, "sprites")
            os.makedirs(sprites_dir, exist_ok=True)
            sheets = {
                "jump_man.png": build_jump_man(vid),
                "world.png": build_world(vid),
                "kong.png": build_kong(vid),
                "title.png": build_title(vid),
            }
            for filename, canvas in sheets.items():
                out_path = os.path.join(sprites_dir, filename)
                canvas.save_png(out_path)
                print(f"wrote {out_path} ({canvas.width}x{canvas.height})")
        if args.print_font:
            print_rom_font_rows(vid)

    if not args.sprites_only:
        sounds_dir = os.path.join(args.out_dir, "sounds")
        os.makedirs(sounds_dir, exist_ok=True)
        snd_rom = roms["s_3i_b.bin"] + roms["s_3j_b.bin"]
        sounds = build_all_sounds(snd_rom)
        for filename, samples in sorted(sounds.items()):
            out_path = os.path.join(sounds_dir, filename)
            save_wav(out_path, samples)
            print(f"wrote {out_path} ({len(samples) / SR:.3f}s)")

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
