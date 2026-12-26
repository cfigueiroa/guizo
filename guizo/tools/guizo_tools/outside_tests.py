# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""What tests that other projects wrote say of Guizo.

guizo/ci/outside-tests.sh takes each project at a fixed commit and runs one of three cases:

faults   TwinRattle has a small program for each fault of the front end that the base documents, and a script that builds
         them with the published compiler and with rustc. This reads which of the faults still show.
kernels  rattle-specgap changes proof terms at random and asks both kernels of AnTT about each. This reads what it left.
speed    rattle-bench has the same programs in several languages. This reads the lines that they print.
"""

from __future__ import annotations

import json
import statistics
from collections import Counter
from collections.abc import Iterable
from pathlib import Path

SCHEMA = 1
RUN_JSON_FIELDS = "databaseId,url,headSha,headBranch,event,createdAt,conclusion,workflowName"
# The two fixtures that antt-core refuses on purpose, though `antt check` accepts them: its input may not declare a name
# under `Prim`.
REFUSED_ON_PURPOSE = {
    "accept/core/OwnConstructorNamedPrimTwin.core.antt",
    "accept/core/UsersNameUnderPrimTwin.core.antt",
}
DECIDED = {"accept", "reject"}


# ---- faults

def faults(printed: Path) -> dict:
    """What `scripts/faults.py` of TwinRattle wrote. It builds each program with the compiler and with rustc, and says
    `shows` if they differ in the way that the base documents. Its other answers, such as `refused`, are no fault."""
    listed = [{
        "id": it["id"],
        "says": it["says"],
        "line": it["line"],
        "expected": it["expected"],
        "found": it["found"],
        "answer": it["answer"],
        "shows": it["answer"] == "shows",
        "showed_in_the_base": it["first_release"] == "shows",
        "compiler": it["compiler"],
        "rustc": it["rustc"],
    } for it in json.loads(printed.read_text(encoding="utf-8"))["items"]]
    if not listed:
        raise ValueError(f"{printed} has no fault")
    return {
        "asked": len(listed),
        "showed_in_the_base": sum(it["showed_in_the_base"] for it in listed),
        "shows_here": sum(it["shows"] for it in listed),
        "gone": [it["id"] for it in listed if it["showed_in_the_base"] and not it["shows"]],
        "new": [it["id"] for it in listed if it["shows"] and not it["showed_in_the_base"]],
        "each": listed,
    }


# ---- kernels

def rows(path: Path) -> list[dict]:
    return [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines() if line]


def split(verdicts: Iterable[str]) -> str:
    """`same`, or `apart` where one kernel accepts what the other rejects, or `undecided` where one gave no verdict."""
    seen = set(verdicts)
    if not seen <= DECIDED:
        return "undecided"
    return "apart" if len(seen) > 1 else "same"


def kernels(baseline: Path, mutants: Path) -> dict:
    by_file: dict[str, dict[str, dict]] = {}
    for row in rows(baseline):
        by_file.setdefault(row["file"], {})[row["kernel"]] = row
    if not by_file or any(set(it) != {"new", "proved"} for it in by_file.values()):
        raise ValueError("the baseline has to have each fixture under both kernels")
    changed = rows(mutants)
    if not changed or any(set(it["res"]) != {"new", "proved"} for it in changed):
        raise ValueError("the campaign has to have each mutant under both kernels")
    ends = {file: split(it["verdict"] for it in both.values()) for file, both in by_file.items()}
    ends_of_mutants = {it["id"]: split(them["verdict"] for them in it["res"].values()) for it in changed}
    return {
        "fixtures": len(by_file),
        "fixtures_apart": sorted(file for file, end in ends.items() if end == "apart"),
        "fixtures_undecided": sorted(file for file, end in ends.items() if end == "undecided"),
        "not_as_the_fixture_says": sorted(file for file, both in by_file.items() if any(it["verdict"] != it["expect"] for it in both.values())),
        "mutants": len(changed),
        "mutants_accepted": sum(all(them["verdict"] == "accept" for them in it["res"].values()) for it in changed),
        "mutants_rejected": sum(all(them["verdict"] == "reject" for them in it["res"].values()) for it in changed),
        "mutants_apart": sorted(it for it, end in ends_of_mutants.items() if end == "apart"),
        "mutants_undecided": sorted(it for it, end in ends_of_mutants.items() if end == "undecided"),
        "areas": dict(sorted(Counter(it["area"] for it in changed).items())),
    }


# ---- speed

def speed(printed: Path) -> dict:
    """The lines `RESULT name=value ...`, one for each process. A time is that of the fastest repetition in a process, and
    what stands here is the least, the median and the greatest of the processes."""
    groups: dict[tuple, list[float]] = {}
    sums: dict[tuple, set[str]] = {}
    for line in printed.read_text(encoding="utf-8").splitlines():
        words = line.split()
        if len(words) < 3 or words[1] != "RESULT":
            raise ValueError(f"the line {line!r} is not `KERNEL RESULT name=value ...`")
        said = dict(word.split("=", 1) for word in words[2:])
        about = (words[0], int(said["n"]))
        groups.setdefault((*about, said["variant"], int(said["threads"]), said["label"]), []).append(float(said["min_ms"]))
        sums.setdefault(about, set()).add(said["checksum"])
    if not groups:
        raise ValueError("no program printed a time")
    return {
        "checksums": [{"kernel": kernel, "n": n, "found": sorted(found)} for (kernel, n), found in sorted(sums.items())],
        "times": [{"kernel": kernel, "n": n, "variant": variant, "threads": threads, "with": label, "processes": len(took),
                   "least_ms": min(took), "median_ms": statistics.median(took), "most_ms": max(took)}
                  for (kernel, n, variant, threads, label), took in sorted(groups.items())],
    }


# ---- the record

def facts(folder: Path) -> dict[str, str]:
    found = {}
    for line in (folder / "facts.tsv").read_text(encoding="utf-8").splitlines():
        name, tab, value = line.partition("\t")
        if not tab:
            raise ValueError(f"{folder}/facts.tsv: the line {line!r} is not NAME<tab>VALUE")
        found[name] = value
    return found


def read_case(folder: Path) -> dict:
    about = facts(folder)
    match name := about.pop("case", None):
        case "faults":
            found = faults(folder / "faults.json")
        case "kernels":
            found = kernels(folder / "baseline.jsonl", folder / "campaign/runs.jsonl")
        case "speed":
            found = speed(folder / "times.txt")
        case _:
            raise ValueError(f"{folder}/facts.tsv names no case that is known: {name}")
    return {"facts": about, "found": found}


def record(folders: list[Path], run: dict | None = None) -> dict:
    cases = {}
    for folder in folders:
        name = facts(folder).get("case", "")
        if name in cases:
            raise ValueError(f"the case {name} was given more than once")
        cases[name] = read_case(folder)
    made: dict = {"schema": SCHEMA, "what": "tests that other projects wrote, run on Guizo", "label": "MEASURED"}
    if run is not None:
        made["run"] = {name: run.get(name) for name in RUN_JSON_FIELDS.split(",")}
    return made | {"cases": dict(sorted(cases.items()))}


def problems(made: dict) -> list[str]:
    """What must not be in any run, whatever an earlier one found."""
    found = []
    for name, case in made["cases"].items():
        it = case["found"]
        if name == "faults":
            found += [f"{fault} shows here, and did not in the base" for fault in it["new"]]
        elif name == "kernels":
            found += [f"the kernels do not agree on the fixture {file}" for file in it["fixtures_apart"]]
            found += [f"the kernels do not agree on the mutant {mutant}" for mutant in it["mutants_apart"]]
            found += [f"antt-core does not say of {file} what the fixture says" for file in it["not_as_the_fixture_says"] if file not in REFUSED_ON_PURPOSE]
        else:
            found += [f"{entry['kernel']} with n = {entry['n']} gave {len(entry['found'])} results" for entry in it["checksums"] if len(entry["found"]) != 1]
    return found


def back_again(new: dict, old: dict) -> list[str]:
    """The faults that the record says are gone, and that show now."""
    if "faults" not in new["cases"] or "faults" not in old["cases"]:
        return []
    shows = {it["id"] for it in new["cases"]["faults"]["found"]["each"] if it["shows"]}
    then = {it["id"] for it in old["cases"]["faults"]["found"]["each"] if it["shows"]}
    return [f"{it} shows, and the record says that it did not" for it in sorted(shows - then)]


def markdown(made: dict) -> str:
    out = []
    for name, case in made["cases"].items():
        it = case["found"]
        out += [f"### Tests of other projects: {name}", "", "| Fact | Value |", "|---|---|"]
        out += [f"| {key} | `{value}` |" for key, value in case["facts"].items()] + [""]
        if name == "faults":
            out += [f"Of {it['asked']} programs, each for a fault that the base documents, {it['showed_in_the_base']} showed it with the compiler of the base, "
                    f"and {it['shows_here']} show it here.", "", "| Item | In the base | Here | What the base says |", "|---|---|---|---|"]
            out += [f"| {one['id']} | {'shows' if one['showed_in_the_base'] else 'no'} | {'shows' if one['shows'] else 'no'} | {cell(one['says'])} |" for one in it["each"]]
        elif name == "kernels":
            out += [f"{it['fixtures']} fixtures: the kernels are apart on {len(it['fixtures_apart'])}. {it['mutants']} mutants, of which both accept {it['mutants_accepted']} "
                    f"and both reject {it['mutants_rejected']}: they are apart on {len(it['mutants_apart'])}, and one of them gave no verdict on {len(it['mutants_undecided'])}."]
        else:
            out += ["| Program | n | Variant | Threads | With | Processes | Least | Median | Most |", "|---|--:|---|--:|---|--:|--:|--:|--:|"]
            out += [f"| {row['kernel']} | {row['n']} | {row['variant']} | {row['threads']} | {row['with']} | {row['processes']} | {row['least_ms']:.2f} ms | "
                    f"{row['median_ms']:.2f} ms | {row['most_ms']:.2f} ms |" for row in it["times"]]
        out.append("")
    return "\n".join(out)


def cell(text: str) -> str:
    """The beginning of a text, as a cell of a table has it."""
    text = " ".join(text.split()).replace("|", "\\|")
    return text if len(text) <= 160 else text[:157] + "..."
