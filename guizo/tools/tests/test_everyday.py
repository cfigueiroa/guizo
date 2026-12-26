# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

import contextlib
import io
import stat
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from guizo_tools import cli, everyday  # noqa: E402

HEAD = "//! Prints a word.\n// By some-one.\n"


class Files(unittest.TestCase):
    def read(self, name="a_word", **files):
        with tempfile.TemporaryDirectory() as root:
            folder = Path(root) / everyday.FOLDER / name
            folder.mkdir(parents=True)
            for it, text in {"main.rs": HEAD + "fn main() {}\n", "expected.txt": "word\n", **{k.replace("_txt", ".txt").replace("main_rs", "main.rs"): v for k, v in files.items()}}.items():
                if text is not None:
                    (folder / it).write_bytes(text.encode() if isinstance(text, str) else text)
            return everyday.read(Path(root))

    def test_a_program_is_read_with_its_author(self):
        (program,), wrong = self.read(input_txt="in", refused_txt="error: no\n")
        self.assertEqual((program.name, program.does, program.by, program.lines), ("a_word", "Prints a word.", "some-one", 3))
        self.assertEqual((program.expected, program.input, program.refused, wrong), ("word\n", "in", "error: no", []))

    def test_each_mistake_is_told(self):
        for more, said in (
            ({"name": "A-word"}, "small letters"),
            ({"name": "heap"}, "a crate of this name"),
            ({"other_txt": "x"}, "take other.txt out"),
            ({"expected_txt": None}, "expected.txt is missing"),
            ({"expected_txt": ""}, "expected.txt is empty"),
            ({"expected_txt": b"\xff"}, "expected.txt is not UTF-8"),
            ({"expected_txt": "word\r\n"}, "ends of lines of Windows"),
            ({"refused_txt": " \n"}, "refused.txt is empty"),
            ({"main_rs": "fn main() {}\n"}, "begin with two lines"),
            ({"main_rs": HEAD.replace("word.", "word") + "fn main() {}\n"}, "begin with two lines"),
            ({"main_rs": HEAD + "fn main() { unsafe {} }\n"}, "the word unsafe"),
            ({"main_rs": HEAD + "\n" * everyday.MOST_LINES}, f"has {everyday.MOST_LINES + 2} lines"),
        ):
            with self.subTest(said):
                programs, wrong = self.read(**more)
                self.assertEqual(programs, [])
                self.assertEqual(len(wrong), 1, wrong)
                self.assertIn(said, wrong[0])

    def test_the_programs_of_the_repository_can_be_read(self):
        programs, wrong = everyday.read(Path(__file__).resolve().parents[3])
        self.assertEqual(wrong, [])
        self.assertGreater(len(programs), 0)


class Answers(unittest.TestCase):
    def ask(self, refused="", rustc=(True, ""), guizo=(True, ""), printed=("", "")):
        program = everyday.Program("a_word", "Prints a word.", "some-one", 3, "word\n", "", refused)
        with mock.patch.object(everyday, "built", side_effect=[rustc, guizo]), mock.patch.object(everyday, "ran", side_effect=printed):
            return everyday.ask(Path("/r"), program, "rustc", "guizo", Path("/w"))

    def test_a_program_that_both_take(self):
        self.assertEqual(self.ask(), ("proved safe", []))

    def test_what_rustc_refuses_or_runs_in_another_way_is_not_asked(self):
        for more, said in (({"rustc": (False, "E0308")}, "E0308"), ({"printed": ["printed nothing"]}, "built with rustc, it printed nothing")):
            answer, (problem,) = self.ask(**more)
            self.assertEqual(answer, "not asked")
            self.assertIn(said, problem)

    def test_a_refusal_has_to_be_the_one_that_the_folder_tells(self):
        self.assertEqual(self.ask("no such name", guizo=(False, "error: no such name here")), ("refused", []))
        self.assertIn("other words", self.ask("no such name", guizo=(False, "error: else"))[1][0])
        self.assertIn("That is a find", self.ask(guizo=(False, "error: else"))[1][0])

    def test_one_line_of_a_refusal_is_named_and_it_has_no_path(self):
        said = "guizo: it looks\nerror: `T` has no order\n  --> /somewhere/main.rs:7:11"
        self.assertIn("refused.txt with this one line:\nerror: `T` has no order\n\nAll that", self.ask(guizo=(False, said))[1][0])
        self.assertIn("with this one line:\nit ended\n\n", self.ask(guizo=(False, "no more\nit ended"))[1][0])

    def test_a_refusal_that_is_gone_has_to_go(self):
        self.assertEqual(self.ask("no such name"), ("proved safe", ["Guizo takes it now. Take refused.txt out"]))

    def test_a_difference_after_rustc_was_right_is_a_fault_of_guizo(self):
        self.assertIn("the fault is of Guizo", self.ask(printed=["", "ended with 1"])[1][0])

    def test_the_table_has_who_wrote_it(self):
        program = everyday.Program("a_word", "Prints a word.", "some-one", 3, "word\n", "", "")
        self.assertIn("| `a_word` | Prints a word. | some-one | proved safe | yes |\n", everyday.markdown([(program, "proved safe", [])]))


@unittest.skipIf(sys.platform == "win32", "it runs scripts of a shell")
class Runs(unittest.TestCase):
    def run_script(self, body, given="", expected="word\n"):
        with tempfile.TemporaryDirectory() as folder:
            script = Path(folder) / "program"
            script.write_text(f"#!/bin/sh\n{body}\n", encoding="utf-8")
            script.chmod(script.stat().st_mode | stat.S_IXUSR)
            return everyday.ran(script, given, expected)

    def test_what_a_program_reads_and_prints(self):
        self.assertEqual(self.run_script("cat", "word\n"), "")
        self.assertIn("ended with 3, and said: oh", self.run_script("echo oh >&2; exit 3"))
        with mock.patch.object(everyday, "SECONDS_TO_RUN", 0.2):
            self.assertIn("did not end", self.run_script("exec sleep 5"))

    def test_what_a_compiler_says_is_kept(self):
        self.assertEqual(everyday.built(["sh", "-c", "echo out; echo err >&2; exit 1"]), (False, "out\nerr"))
        self.assertEqual(everyday.built(["true"]), (True, ""))


class Differences(unittest.TestCase):
    def test_the_first_line_that_differs_is_named(self):
        self.assertEqual(everyday.differs("a\nb\n", "a\nb\n"), "")
        self.assertEqual(everyday.differs("a\nx\n", "a\nb\n"), "printed as line 2 'x', and expected.txt has 'b'")
        self.assertEqual(everyday.differs("a", "a\nb"), "printed as line 2 nothing more, and expected.txt has 'b'")

    def test_the_end_of_the_last_line_is_told_in_words(self):
        self.assertIn("with 1 end(s) of line after it, and expected.txt has 0", everyday.differs("a\nb\n", "a\nb"))
        self.assertIn("with 1 end(s) of line after it, and expected.txt has 2", everyday.differs("a\n", "a\n\n"))


class Writes(unittest.TestCase):
    """`rustc` is played by this Python: what it would build is a program that is there already."""

    def write(self, printed=b"word\n", code=0, good=True, main=True, given=None):
        with tempfile.TemporaryDirectory() as root:
            folder = Path(root) / "a_word"
            folder.mkdir()
            if main:
                (folder / "main.rs").write_text(HEAD, encoding="utf-8")
            if given is not None:
                (folder / "input.txt").write_bytes(given)
            done = mock.Mock(returncode=code, stdout=printed, stderr=b"oh")
            with mock.patch.object(everyday, "built", return_value=(good, "E0308")), mock.patch.object(everyday.subprocess, "run", return_value=done) as run:
                wrong = everyday.write(folder, "rustc", Path(root))
            self.read = run.call_args.kwargs["input"] if run.called else None
            there = folder / "expected.txt"
            return wrong, there.read_bytes() if there.exists() else None

    def test_what_the_program_prints_is_written_as_it_is(self):
        self.assertEqual(self.write(given=b"in\n"), ([], b"word\n"))
        self.assertEqual(self.read, b"in\n")
        self.assertEqual(self.write(b"no end"), ([], b"no end"))
        self.assertEqual(self.read, b"")

    def test_nothing_is_written_when_something_is_wrong(self):
        for more, said in (({"main": False}, "there is no"), ({"good": False}, "E0308"), ({"code": 3}, "ended with 3, and said: oh")):
            with self.subTest(said):
                wrong, there = self.write(**more)
                self.assertIn(said, wrong[0])
                self.assertIsNone(there)


class Commands(unittest.TestCase):
    def ask(self, *arguments):
        said = io.StringIO()
        with contextlib.redirect_stderr(said), contextlib.redirect_stdout(said):
            code = cli.main(["everyday", *arguments])
        return code, said.getvalue()

    def test_a_compiler_that_is_not_there_yet(self):
        for guizo in ("", "no-such-guizo"):
            code, said = self.ask("--rustc", sys.executable, "--guizo", guizo)
            self.assertEqual(code, 1)
            self.assertIn("wait until `guizo version` answers", said)

    def test_a_file_is_written_for_a_named_program_alone(self):
        code, said = self.ask("--rustc", sys.executable, "--write")
        self.assertEqual(code, 1)
        self.assertIn("needs the name", said)


if __name__ == "__main__":
    unittest.main()
