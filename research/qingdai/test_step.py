#!/usr/bin/env python3
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from run import HERE, Publication, Program, solve


class Heat(unittest.TestCase):
    def test_generations(self):
        p = Program(HERE / "qingdai.ontog")
        s = Publication({"west": 28, "east": 12})
        for a, b in [(24,16), (22,18), (21,19)]:
            before = s.current
            row = p.advance(s)
            self.assertEqual(s.current.value, {"west": a, "east": b})
            self.assertIsNot(s.current, before)
            self.assertEqual(row["zh"], f"西格 {before.value['west']} → {a}，东格 {before.value['east']} → {b}。")
            self.assertEqual(row["en"], f"West {before.value['west']} → {a}, east {before.value['east']} → {b}.")
        last = s.current
        with self.assertRaisesRegex(ValueError, "non-integral"):
            p.advance(s)
        self.assertIs(s.current, last)
        self.assertEqual(p.project(s.current.value, ()), {})
        with self.assertRaisesRegex(ValueError, "insufficient"):
            solve(p.clauses(p.rule), {})

    def test_crosscheck(self):
        program = Program(HERE / "qingdai.ontog")
        for a in range(1, 65):
            for b in range(1, 65):
                s = Publication({"west": a, "east": b})
                if a > b and (a-b) % 4 == 0:
                    program.advance(s)
                    self.assertEqual(s.current.value, {"west": (3*a+b)//4, "east": (a+3*b)//4})
                else:
                    with self.assertRaises(ValueError):
                        program.advance(s)
                    self.assertEqual(s.current.version, 0)

    def test_changed_law(self):
        with TemporaryDirectory() as d:
            path = Path(d) / "model.ontog"
            path.with_name("numbers.ontog").write_bytes((HERE / "numbers.ontog").read_bytes())
            code = (HERE / "qingdai.ontog").read_text()
            path.write_text(code.replace("\n    4\n", "\n    8\n"))
            s = Publication({"west": 28, "east": 12})
            Program(path).advance(s)
            self.assertEqual(s.current.value, {"west":26, "east":14})
            path.write_text(code.replace("{n:east} 与 {n:transfer}", "{n:west} 与 {n:transfer}")
                            .replace("{n:east} + {n:transfer}", "{n:west} + {n:transfer}"))
            old = s.current
            with self.assertRaisesRegex(ValueError, "conflict at total"):
                Program(path).advance(s)
            self.assertIs(s.current, old)


if __name__ == "__main__":
    unittest.main()
