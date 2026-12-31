#!/usr/bin/env python3
from itertools import product
import json
from pathlib import Path
import re
from tempfile import TemporaryDirectory
import unittest

from cells import HERE, World, Publication


class Automata(unittest.TestCase):
    def setUp(self):
        self.world = World(HERE / "life.ontog")

    def test_rule(self):
        w = self.world
        for bits in product(".O", repeat=9):
            old = tuple("".join(bits[i:i+3]) for i in range(0, 9, 3))
            result = w.step(old)
            self.assertEqual(w.step(old, reverse=True), result)
            self.assertTrue(w.verify(old, result))
            n = bits.count("O") - int(bits[4] == "O")
            self.assertEqual(result[1][1] == "O", n == 3 or (bits[4] == "O" and n == 2))

    def test_two_generations(self):
        w = self.world
        s = Publication(w.seed)
        old = s.current
        delayed = s.stage()
        delayed.verify(w.step(old.value), w.verify)
        self.assertEqual(w.advance(s).value, (".....", "..O..", "..O..", "..O..", "....."))
        self.assertEqual(w.advance(s).value, old.value)
        with self.assertRaises(ValueError):
            delayed.publish()
        self.assertEqual(s.current.version, 2)
        # Deliberate fault. Use cells already written in this pass as inputs.
        bad = list(w.seed)
        for y in range(5):
            for x in range(5):
                bad[y] = bad[y][:x] + w.step(bad)[y][x] + bad[y][x+1:]
        self.assertEqual("".join(bad).count("O"), 4)
        self.assertFalse(w.verify(w.seed, tuple(bad)))
        self.assertEqual(w.step(("....", ".OO.", ".OO.", "....")), ("....", ".OO.", ".OO.", "...."))

    def test_edit(self):
        w = self.world
        html = (HERE / "life.html").read_text()
        embedded = re.search(r'<script type="application/json" id="module">(.*?)</script>', html, re.S)
        self.assertEqual(json.loads(embedded[1]), w.source)
        with TemporaryDirectory() as directory:
            edited = Path(directory) / "other.ontog"
            edited.write_text(w.source.replace("活格有2个活邻居，下一代为活格。", ""))
            self.assertEqual(World(edited).step(w.seed)[2], ".....")
            edited.write_text(w.source.replace("死格有3", "死格有9"))
            with self.assertRaises(ValueError):
                World(edited)
            edited.write_text(w.source.replace("活格有2", "活格有3"))
            with self.assertRaises(ValueError):
                World(edited)


if __name__ == "__main__":
    unittest.main()
