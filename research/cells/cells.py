#!/usr/bin/env python3
"""Finite boards. The local rule, stencil, seed, exterior and default are OntoG data."""
import argparse
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "lsp/s1"))
from tables import parse_tables
from publication import Publication


class World:
    def __init__(self, path):
        self.source = path.read_text(encoding="utf-8-sig")
        tables = parse_tables(self.source, sentences=True)
        spec = tables["world.schema"].one()
        self.counted, self.exterior, self.fallback = (
            spec[key] for key in ("counted", "outside", "otherwise"))
        self.cells = {r["id"] for r in tables["cell.relation"].records()}
        if (not {self.counted, self.exterior, self.fallback} <= self.cells
                or any(len(c) != 1 for c in self.cells)):
            raise ValueError("invalid alphabet")

        def grid(role):
            rows = tuple(r["row"] for r in tables[spec[role]].records())
            if not rows or not rows[0] or any(len(r) != len(rows[0]) or
                                               not set(r) <= self.cells for r in rows):
                raise ValueError("expected a rectangular grid")
            return rows

        self.seed = grid("seed")
        mask = grid("mask")
        h, w = len(mask), len(mask[0])
        if h % 2 == 0 or w % 2 == 0:
            raise ValueError("mask requires an unambiguous center")
        self.offsets = tuple((y-h//2, x-w//2) for y, row in enumerate(mask)
                             for x, mark in enumerate(row) if mark == self.counted)
        self.rules = {}
        for row in tables[spec["rule"]].records():
            k = row["before"], int(row["neighbors"])
            if k in self.rules or not 0 <= k[1] <= len(self.offsets):
                raise ValueError(f"duplicate or unreachable rule {k}")
            if k[0] not in self.cells or row["after"] not in self.cells:
                raise ValueError(f"unknown state in {k}")
            self.rules[k] = row["after"]

    def local(self, before, neighbors):
        return self.rules.get((before, neighbors), self.fallback)

    def step(self, old, *, reverse=False):
        """Gather neighbors from an immutable snapshot, in either traversal order."""
        h, w = len(old), len(old[0])
        new = [[""] * w for _ in old]
        for i in (reversed(range(h*w)) if reverse else range(h*w)):
            y, x = divmod(i, w)
            count = 0
            for dy, dx in self.offsets:
                r, c = y+dy, x+dx
                value = old[r][c] if 0 <= r < h and 0 <= c < w else self.exterior
                count += value == self.counted
            new[y][x] = self.local(old[y][x], count)
        return tuple(map("".join, new))

    def verify(self, old, candidate):
        """Independently scatter contributions into the cells observing each source."""
        h, w = len(old), len(old[0])
        if len(candidate) != h or any(len(row) != w for row in candidate):
            return False
        base = int(self.exterior == self.counted)
        counts = [[len(self.offsets) * base] * w for _ in old]
        for y, row in enumerate(old):
            for x, cell in enumerate(row):
                delta = int(cell == self.counted) - base
                if delta:
                    for dy, dx in self.offsets:
                        r, c = y-dy, x-dx
                        if 0 <= r < h and 0 <= c < w:
                            counts[r][c] += delta
        return all(candidate[y][x] == self.local(cell, counts[y][x])
                   for y, row in enumerate(old) for x, cell in enumerate(row))

    def advance(self, state):
        proposal = state.stage()
        try:
            proposal.verify(self.step(proposal.base.value), self.verify)
            return proposal.publish()
        except ValueError:
            proposal.discard()
            raise


if __name__ == "__main__":
    cli = argparse.ArgumentParser()
    cli.add_argument("file", nargs="?", type=Path, default=HERE / "life.ontog")
    cli.add_argument("--steps", type=int, default=2)
    args = cli.parse_args()
    try:
        if args.steps < 0:
            raise ValueError("negative step count")
        world = World(args.file)
        state = Publication(world.seed)
        for n in range(args.steps + 1):
            frame = world.advance(state) if n else state.current
            print(f"g{frame.version}", *frame.value, "", sep="\n")
    except (OSError, ValueError, KeyError) as exc:
        cli.error(str(exc))
