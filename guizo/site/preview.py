# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Builds a preview of the site into a folder, without the two checkers.

Usage: python3 guizo/site/preview.py OUTPUT

The pages are those of build.py, for someone who changes a style or a sentence and wants to see it. A stand-in
takes the place of the checkers, so they do not answer, and what the pages say was measured of them is invented.
Each page says so, and asks not to be indexed. The tests of the site use the same stand-in.
"""

from __future__ import annotations

import argparse
import gzip
import json
import sys
import tempfile
from datetime import date
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import build  # noqa: E402
from wording import Unfit  # noqa: E402

ANSWERS = {
    "run": 7,
    "date": "2026-12-23",
    "base": {"code": 0, "printed": "Main.antt: 2 declaration(s) admitted"},
    "guizo": {"code": 1, "printed": "Main.antt:12:9: TypeMismatch\n  computed as far as they go, the two types are `5 = 4` and `5 = 5`"},
}


def stand_in(folder: Path) -> Path:
    """A folder with what the build reads of the two checkers, each with a module that is not one."""
    for name, commit in (("base", build.BASE_COMMIT), ("guizo", "c" * 40)):
        for path, text in {
            "sources/lib/antt-project.json": "{}\n",
            "sources/lib/src/Nat.antt": f"-- the library of {name}\n",
            "sources/docs/primer/src/Toy.antt": "-- the primer\n",
            "licenses/crates/one.txt": "a license\n",
            "licenses/index.json": json.dumps({"listed": [{"path": "crates/one.txt", "label": "one 1.0 (MIT)"}]}),
        }.items():
            place = folder / name / path
            place.parent.mkdir(parents=True, exist_ok=True)
            place.write_text(text, encoding="utf-8", newline="\n")
        facts = {"commit": commit, "module_sha256": name * 8}
        counts = {"files": 4471, "same": 4466, "no_answer": 5, "different_answer": 0, "must_be_rejected": 1884, "accepted_though_it_must_be_rejected": 0}
        (folder / name / "antt.wasm.gz").write_bytes(gzip.compress(name.encode(), mtime=0))
        (folder / name / "facts.json").write_text(json.dumps(facts), encoding="utf-8")
        (folder / name / "comparison.json").write_text(json.dumps({"facts": facts, "all": counts}), encoding="utf-8")
    return folder


def main(arguments: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("output", type=Path)
    output = parser.parse_args(arguments).output
    if output.exists():
        parser.error(f"{output} is there already")
    with tempfile.TemporaryDirectory() as folder:
        try:
            build.build(output, build.Checkers(stand_in(Path(folder))), ANSWERS, "main", "", date.today().isoformat(), preview=True)
        except Unfit as why:
            print(f"site: not built: {why}", file=sys.stderr)
            return 1
    print(f"site: a preview is in {output}. To see it: python3 -m http.server -d {output}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
