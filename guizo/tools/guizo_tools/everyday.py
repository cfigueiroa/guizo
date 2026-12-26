# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""The everyday programs: ordinary Rust, written by whoever wants to, in guizo/everyday.

Each one is built twice, with rustc and with the compiler that Guizo publishes, and both have to print what the folder
says. Guizo writes its program only after it proved that it is safe. A program that Guizo refuses is as welcome as one
that it takes: it has a file with the words of the refusal, and the day that Guizo takes it, that file has to go.
"""

from __future__ import annotations

import re
import subprocess
from dataclasses import dataclass
from pathlib import Path

FOLDER = "guizo/everyday"
FILES = {"main.rs", "expected.txt", "input.txt", "refused.txt"}
MOST_LINES = 400
EDITION = "2024"
SECONDS_TO_BUILD = 900
SECONDS_TO_RUN = 10
# The compiler takes no program of one of these names: they are those of the crates of its library.
TAKEN = {"access", "alloc", "arena", "bump", "core", "global", "heap", "os", "std"}


@dataclass(frozen=True)
class Program:
    name: str
    does: str
    by: str
    lines: int
    expected: str
    input: str
    refused: str  # what Guizo says when it refuses the program, or nothing


def read_one(folder: Path) -> tuple[Program | None, list[str]]:
    """A program, or what is wrong with its folder, each in words that say what to do."""
    name, wrong = folder.name, []
    if not re.fullmatch(r"[a-z][a-z0-9_]*", name):
        wrong.append("the name of the folder has to be of small letters, digits and _, such as text_table")
    if name in TAKEN:
        wrong.append("the library of the language has a crate of this name. Give the folder another one")
    there = {it.name for it in folder.iterdir()}
    wrong += [f"take {it} out: a program has main.rs, expected.txt and, where it needs them, input.txt and refused.txt" for it in sorted(there - FILES)]
    wrong += [f"{it} is missing" for it in ("main.rs", "expected.txt") if it not in there]
    if wrong:
        return None, wrong
    texts = {}
    for it in sorted(there):
        try:
            texts[it] = (folder / it).read_bytes().decode("utf-8")
        except UnicodeDecodeError:
            return None, [f"{it} is not UTF-8"]
        if "\r" in texts[it]:
            wrong.append(f"{it} has the ends of lines of Windows. Save it with those of Linux")
    code = texts["main.rs"]
    head = re.match(r"//! (?P<does>[A-Z].*\.)\n// By (?P<by>[A-Za-z0-9-]+)\.\n", code)
    if head is None:
        wrong.append("main.rs has to begin with two lines: `//! What the program does, in a sentence.` and `// By YOUR-NAME-ON-THE-FORGE.`")
    if re.search(r"\bunsafe\b", code):
        wrong.append("main.rs has the word unsafe. These programs do without it")
    if (lines := code.count("\n")) > MOST_LINES:
        wrong.append(f"main.rs has {lines} lines, and {MOST_LINES} are the most")
    if not texts["expected.txt"]:
        wrong.append("expected.txt is empty. A program that prints nothing shows nothing")
    if "refused.txt" in texts and not texts["refused.txt"].strip():
        wrong.append("refused.txt is empty. It has the words that Guizo refuses the program with")
    if wrong or head is None:
        return None, wrong
    return Program(name, head["does"], head["by"], lines, texts["expected.txt"], texts.get("input.txt", ""), texts.get("refused.txt", "").strip()), []


def read(root: Path) -> tuple[list[Program], list[str]]:
    """Every program, in the order of the names, and what is wrong."""
    programs, wrong = [], []
    for folder in sorted(it for it in (root / FOLDER).iterdir() if it.is_dir()):
        program, errors = read_one(folder)
        wrong += [f"{FOLDER}/{folder.name}: {it}" for it in errors]
        if program:
            programs.append(program)
    return programs, wrong


def ran(program: Path, given: str, expected: str) -> str:
    """Runs a program, and says what is wrong with what it did, or nothing."""
    try:
        done = subprocess.run([str(program)], input=given.encode(), capture_output=True, timeout=SECONDS_TO_RUN)
    except subprocess.TimeoutExpired:
        return f"did not end in {SECONDS_TO_RUN} seconds"
    if done.returncode:
        return f"ended with {done.returncode}, and said: {done.stderr.decode('utf-8', 'replace').strip()[-500:]}"
    return differs(done.stdout.decode("utf-8", "replace"), expected)


def differs(printed: str, expected: str) -> str:
    """The first line on which the two differ, in words, or nothing."""
    if printed == expected:
        return ""
    if printed.rstrip("\n") == expected.rstrip("\n"):
        mine, theirs = (len(it) - len(it.rstrip("\n")) for it in (printed, expected))
        return (f"printed the right text with {mine} end(s) of line after it, and expected.txt has {theirs}. "
                "The command `everyday --write` makes that file as the program prints it")
    mine, theirs = printed.split("\n"), expected.split("\n")
    at = next((k for k, (a, b) in enumerate(zip(mine, theirs)) if a != b), min(len(mine), len(theirs)))

    def line(them: list[str]) -> str:
        return repr(them[at]) if at < len(them) else "nothing more"

    return f"printed as line {at + 1} {line(mine)}, and expected.txt has {line(theirs)}"


def write(folder: Path, rustc: str, work: Path) -> list[str]:
    """Writes what a program prints, built with rustc, into its expected.txt. Gives what is wrong."""
    if not (folder / "main.rs").is_file():
        return [f"there is no {FOLDER}/{folder.name}/main.rs"]
    given, program = folder / "input.txt", work / f"{folder.name}-rustc"
    good, said = built(with_rustc(rustc, program, folder / "main.rs"))
    if not good:
        return [f"{folder.name}: rustc refuses it, so it is not a program of Rust yet:\n{said[-3000:]}"]
    try:
        done = subprocess.run([str(program)], input=given.read_bytes() if given.is_file() else b"", capture_output=True, timeout=SECONDS_TO_RUN)
    except subprocess.TimeoutExpired:
        return [f"{folder.name}: did not end in {SECONDS_TO_RUN} seconds"]
    if done.returncode:
        return [f"{folder.name}: ended with {done.returncode}, and said: {done.stderr.decode('utf-8', 'replace').strip()[-500:]}"]
    (folder / "expected.txt").write_bytes(done.stdout)
    return []


def with_rustc(rustc: str, program: Path, source: Path) -> list[str]:
    return [rustc, "--edition", EDITION, "-C", "overflow-checks=on", "-o", str(program), str(source)]


def built(command: list[str]) -> tuple[bool, str]:
    try:
        done = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=SECONDS_TO_BUILD)
    except subprocess.TimeoutExpired:
        return False, f"no answer in {SECONDS_TO_BUILD} seconds"
    return done.returncode == 0, done.stdout.decode("utf-8", "replace").strip()


def ask(root: Path, program: Program, rustc: str, guizo: str, work: Path) -> tuple[str, list[str]]:
    """What Guizo made of a program, and what is wrong."""
    source = root / FOLDER / program.name / "main.rs"
    theirs, ours = work / f"{program.name}-rustc", work / f"{program.name}-guizo"
    good, said = built(with_rustc(rustc, theirs, source))
    if not good:
        return "not asked", [f"rustc refuses it, so it is not a program of Rust yet:\n{said[-3000:]}"]
    if problem := ran(theirs, program.input, program.expected):
        return "not asked", [f"built with rustc, it {problem}"]
    good, said = built([guizo, "prove", "--name", program.name, "-o", str(ours), str(source)])
    if not good:
        if program.refused and program.refused in said:
            return "refused", []
        if program.refused:
            return "refused", [f"Guizo refuses it with other words than refused.txt has:\n{said[-3000:]}"]
        lines = said.split("\n")
        why = next((line for line in lines if line.startswith("error")), lines[-1])
        return "refused", [
            "Guizo refuses it, though rustc takes it. That is a find, and as good as a program that passes. "
            f"Leave the program as it is, and make {FOLDER}/{program.name}/refused.txt with this one line:\n{why}\n\nAll that Guizo said:\n{said[-3000:]}"
        ]
    if program.refused:
        return "proved safe", ["Guizo takes it now. Take refused.txt out"]
    if problem := ran(ours, program.input, program.expected):
        return "proved safe", [f"built with Guizo, it {problem}. Built with rustc it is right, so the fault is of Guizo and not yours. Say so in the pull request"]
    return "proved safe", []


def markdown(answers: list[tuple[Program, str, list[str]]]) -> str:
    rows = "".join(f"| `{it.name}` | {it.does} | {it.by} | {answer} | {'no' if wrong else 'yes'} |\n" for it, answer, wrong in answers)
    return f"### The everyday programs\n\n| Program | What it does | By | Guizo | As expected |\n|---|---|---|---|---|\n{rows}"
