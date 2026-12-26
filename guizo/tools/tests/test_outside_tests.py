# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from guizo_tools import outside_tests  # noqa: E402


def one(name, answer="shows", first_release="shows", found="C≠X", **more):
    """One item as faults.py of TwinRattle writes it."""
    return {"id": name, "answer": answer, "expected": "C≠X", "found": found, "first_release": first_release, "says": "It | differs",
            "line": 7, "compiler": {"ends": "status 1"}, "rustc": {"ends": "status 0"}, **more}


class Faults(unittest.TestCase):
    def read(self, *items):
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            (folder / "facts.tsv").write_text("case\tfaults\n", encoding="utf-8")
            (folder / "faults.json").write_text(json.dumps({"items": items}), encoding="utf-8")
            return outside_tests.record([folder])

    def test_what_is_gone_and_what_is_new(self):
        made = self.read(one("A"), one("B", "as rustc", found=None), one("C", first_release="doesn't"), one("D", "as rustc", "doesn't", None))
        found = made["cases"]["faults"]["found"]
        self.assertEqual((found["asked"], found["showed_in_the_base"], found["shows_here"]), (4, 2, 2))
        self.assertEqual((found["gone"], found["new"]), (["B"], ["C"]))
        self.assertEqual(outside_tests.problems(made), ["C shows here, and did not in the base"])

    def test_another_difference_than_the_expected_one_is_not_the_fault(self):
        found = self.read(one("A", "refused", found="C-refuses"))["cases"]["faults"]["found"]["each"][0]
        self.assertEqual((found["found"], found["answer"], found["shows"]), ("C-refuses", "refused", False))

    def test_a_file_without_faults_is_an_error(self):
        with self.assertRaises(ValueError):
            self.read()


def verdicts(new, proved):
    return {"new": {"verdict": new}, "proved": {"verdict": proved}}


class Kernels(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        (self.folder / "campaign").mkdir()
        (self.folder / "facts.tsv").write_text("case\tkernels\nseed\t1\n", encoding="utf-8")

    def left(self, fixtures, mutants):
        rows = [{"file": file, "kernel": kernel, "verdict": verdict, "expect": expect}
                for file, expect, *both in fixtures for kernel, verdict in zip(("new", "proved"), both, strict=True)]
        (self.folder / "baseline.jsonl").write_text("".join(json.dumps(it) + "\n" for it in rows), encoding="utf-8")
        rows = [{"id": str(place), "area": "core", "res": verdicts(*both)} for place, both in enumerate(mutants)]
        (self.folder / "campaign/runs.jsonl").write_text("".join(json.dumps(it) + "\n" for it in rows), encoding="utf-8")
        made = outside_tests.record([self.folder])
        return made["cases"]["kernels"]["found"], outside_tests.problems(made)

    def test_kernels_that_agree(self):
        on_purpose = "accept/core/UsersNameUnderPrimTwin.core.antt"
        found, wrong = self.left([("a", "accept", "accept", "accept"), (on_purpose, "accept", "reject", "reject")],
                                 [("accept", "accept"), ("reject", "reject"), ("reject", "limit")])
        self.assertEqual(wrong, [])
        self.assertEqual((found["mutants"], found["mutants_accepted"], found["mutants_rejected"]), (3, 1, 1))
        self.assertEqual(found["mutants_undecided"], ["2"])

    def test_kernels_that_do_not(self):
        _, wrong = self.left([("a", "reject", "accept", "reject")], [("accept", "reject")])
        self.assertEqual(wrong, ["the kernels do not agree on the fixture a", "the kernels do not agree on the mutant 0",
                                 "antt-core does not say of a what the fixture says"])

    def test_a_kernel_that_was_not_asked(self):
        with self.assertRaises(ValueError):
            self.left([], [("accept", "accept")])
        with self.assertRaises(ValueError):
            self.left([("a", "accept", "accept", "accept")], [])


class Speed(unittest.TestCase):
    def read(self, text):
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            (folder / "facts.tsv").write_text("case\tspeed\n", encoding="utf-8")
            (folder / "times.txt").write_text(text, encoding="utf-8")
            return outside_tests.record([folder])

    LINE = "matmul RESULT label={} lang=x variant=naive n=256 reps=5 threads=1 min_ms={} median_ms=9.0 checksum={}\n"

    def test_the_spread_of_the_processes(self):
        made = self.read("".join(self.LINE.format("guizo", took, 5) for took in (3.0, 1.0, 2.0)) + self.LINE.format("rust", 4.0, 5))
        ours, theirs = made["cases"]["speed"]["found"]["times"]
        self.assertEqual((ours["least_ms"], ours["median_ms"], ours["most_ms"], ours["processes"]), (1.0, 2.0, 3.0, 3))
        self.assertEqual(theirs["with"], "rust")
        self.assertEqual(outside_tests.problems(made), [])
        self.assertIn("| matmul | 256 | naive | 1 | guizo | 3 | 1.00 ms | 2.00 ms | 3.00 ms |", outside_tests.markdown(made))

    def test_two_results_are_a_problem(self):
        made = self.read(self.LINE.format("guizo", 1.0, 5) + self.LINE.format("rust", 1.0, 6))
        self.assertEqual(outside_tests.problems(made), ["matmul with n = 256 gave 2 results"])

    def test_no_time_is_an_error(self):
        for text in ("", "matmul something else\n"):
            with self.subTest(text=text), self.assertRaises(ValueError):
                self.read(text)


class TheRecord(unittest.TestCase):
    def made(self, **shows):
        each = [{"id": name, "shows": shown, "showed_in_the_base": True, "says": "It | differs"} for name, shown in shows.items()]
        found = {"asked": len(each), "showed_in_the_base": len(each), "shows_here": sum(shows.values()), "gone": [], "new": [], "each": each}
        return {"cases": {"faults": {"facts": {"version": "v1"}, "found": found}}}

    def test_a_fault_that_comes_back(self):
        old, new = self.made(A=False, B=True), self.made(A=True, B=False)
        self.assertEqual(outside_tests.back_again(new, old), ["A shows, and the record says that it did not"])
        self.assertEqual(outside_tests.back_again(old, old), [])
        self.assertEqual(outside_tests.back_again({"cases": {}}, old), [])

    def test_a_fault_that_the_base_did_not_show_is_a_problem(self):
        made = self.made(A=True)
        made["cases"]["faults"]["found"]["new"] = ["A"]
        self.assertEqual(outside_tests.problems(made), ["A shows here, and did not in the base"])

    def test_the_table_of_the_faults(self):
        self.assertIn("| A | shows | no | It \\| differs |", outside_tests.markdown(self.made(A=False)))

    def test_a_case_that_is_not_known_or_given_twice(self):
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            (folder / "facts.tsv").write_text("case\tother\n", encoding="utf-8")
            with self.assertRaises(ValueError):
                outside_tests.record([folder])
            (folder / "facts.tsv").write_text("case\tfaults\n", encoding="utf-8")
            (folder / "faults.json").write_text(json.dumps({"items": [one("A")]}), encoding="utf-8")
            self.assertEqual(outside_tests.record([folder], {"databaseId": 7, "other": 1})["run"]["databaseId"], 7)
            with self.assertRaises(ValueError):
                outside_tests.record([folder, folder])


if __name__ == "__main__":
    unittest.main()
