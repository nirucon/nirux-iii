#!/usr/bin/env python3
"""Helpers for writing chamber files from Python (a development tool)."""
import random


class Map:
    def __init__(self, w, h, fill='.', seed=1):
        self.w, self.h = w, h
        self.g = [[fill] * w for _ in range(h)]
        for x in range(w):
            self.g[0][x] = self.g[h - 1][x] = 'W'
        for y in range(h):
            self.g[y][0] = self.g[y][w - 1] = 'W'
        self.r = random.Random(seed)

    def put(self, x, y, lines):
        if isinstance(lines, str):
            lines = [lines]
        for dy, line in enumerate(lines):
            for dx, c in enumerate(line):
                if c != '?':
                    assert 0 < x + dx < self.w - 1 and 0 < y + dy < self.h - 1, (x + dx, y + dy, line)
                    self.g[y + dy][x + dx] = c

    def rect(self, x, y, w, h, c):
        for yy in range(y, y + h):
            for xx in range(x, x + w):
                self.g[yy][xx] = c

    def box(self, x, y, w, h, c):
        for xx in range(x, x + w):
            self.g[y][xx] = self.g[y + h - 1][xx] = c
        for yy in range(y, y + h):
            self.g[yy][x] = self.g[yy][x + w - 1] = c

    def scatter(self, c, n, x0=1, y0=1, x1=None, y1=None, on='.'):
        x1 = x1 or self.w - 2
        y1 = y1 or self.h - 2
        k = 0
        while k < n:
            x, y = self.r.randint(x0, x1), self.r.randint(y0, y1)
            if self.g[y][x] == on:
                self.g[y][x] = c
                k += 1

    def rows(self):
        return [''.join(r) for r in self.g]


def write(n, head, rows):
    if isinstance(rows, Map):
        rows = rows.rows()
    w = len(rows[0])
    for i, r in enumerate(rows):
        assert len(r) == w, f"chamber {n} row {i} has {len(r)} not {w}: {r!r}"
    txt = "# NIRUX III chamber\n" + head.strip() + f"\nsize: {w}x{len(rows)}\nmap:\n" + "\n".join(rows) + "\n"
    open(f"assets/chambers/{n:02}.txt", "w").write(txt)
    bits = sum(r.count('*') for r in rows)
    d = sum(r.count('d') + r.count('D') for r in rows)
    print(f"chamber {n}: {w}x{len(rows)} bits {bits} daemons {d}")
