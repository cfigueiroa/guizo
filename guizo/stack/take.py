# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Takes the libraries of crates.txt from a checkout of Open Rattle, or compares them with it.

Each source gets a note that says where it came from. Any other file is data of a test, and
stays as it is. Nothing else is changed here, so `--check` can take the note away and compare every file
with the origin, byte for byte. A change to a file is in EDITS, which this script makes, and the note of the
file says it.

A pull request may go ahead of the origin. ahead.txt names the files that one changed or brought, and `--ahead` writes
such lines, and what the notes of the files say of it. Those files are left out of what is written and compared.

Usage: python3 guizo/stack/take.py CHECKOUT_OF_OPEN_RATTLE [--commit COMMIT] [--check]
       python3 guizo/stack/take.py --commits
       python3 guizo/stack/take.py --ahead NUMBER LOGIN FILE...
"""

from __future__ import annotations

import argparse
import io
import subprocess
import sys
import tarfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
# The files that get a note. The proved text of http's reader is an .rt file.
SOURCES = (".rs", ".rt")
COMMIT = "a0582d826dd6f805ca2345c12ac156852eceab3c"
# The libraries that the origin wrote later than that, each with the commit that it was taken from.
LATER = {"image": "f144776868b4908d77edc4db565615448bd2c98c", "orm": "36cabc6416eb132fd070071e7f00646da05bde2b"}
# Files that stay in the origin. Two are for PostgreSQL, whose client signs in with cryptography and is not here. The
# others are for JPEG: they follow the code of libjpeg and name no licence of it, so a person has to look first.
LEFT_OUT = frozenset({"orm/src/backend/postgres.rs", "orm/src/tests/server.rs", "image/src/jpeg.rs",
                      *(f"image/src/jpeg/{it}.rs" for it in ("color", "dct", "decode", "encode", "entropy", "meta", "tests"))})
# Before a test that needs a panic to be caught, or the words that the test program of `rustc` knows.
ONLY_RUSTC = '#[cfg(panic = "unwind")]\n'
# FILE: what the note says of the change, and the pairs of the text of the origin, which stands there once, and ours.
# Two texts in the place of the first are where a part begins and what stands behind it.
EDITS: dict[str, tuple[str, list[tuple[str | tuple[str, str], str]]]] = {
    "toml/src/tests.rs": (
        "this note was added, and a comment after each address of the example, for leak-scan",
        [
            ('  ip = "10.0.0.1"\n', '  ip = "10.0.0.1" # leakscan:allow private-ipv4\n'),  # leakscan:allow private-ipv4
            ('  ip = "10.0.0.2"\n', '  ip = "10.0.0.2" # leakscan:allow private-ipv4\n'),  # leakscan:allow private-ipv4
            ('Some("10.0.0.1"));\n', 'Some("10.0.0.1")); // leakscan:allow private-ipv4\n'),  # leakscan:allow private-ipv4
        ],
    ),
    "server/src/lib.rs": (
        "this note was added, and what it says of the crate `https`, which is not here",
        [
            ("//! (`Plain` is the socket itself; the `https` crate has TLS). `Transport::accept` runs",
             "//! (`Plain` is the socket itself, and the only one here: there is no TLS). `Transport::accept` runs"),
            ("/// (the `https` crate has TLS).\n", "/// (none is here, so there is no TLS).\n"),
        ],
    ),
    "image/src/lib.rs": (
        "this note was added, and JPEG left out, so a file of that format is `Unsupported`",
        [
            ("//! `image`: PNG and JPEG read and written, and pictures made smaller, in\n", "//! `image`: PNG read and written, and pictures made smaller, in\n"),
            ("//! PNG (`png`) and JPEG (`jpeg`), resampling (`resize`), and turning colours\n", "//! PNG (`png`), resampling (`resize`), and turning colours\n"),
            ("other formats (AVIF, WebP, GIF)", "other formats (JPEG, AVIF, WebP, GIF)"),
            ("//! The properties it keeps, tested in `tests.rs`, `png/tests.rs`,\n//! `jpeg/tests.rs` and `icc/tests.rs`:\n"
             "//! - a picture reads as other decoders read it, exactly: a JPEG as\n//!   libjpeg-turbo, a PNG as Pillow and ImageMagick, checked against fixed\n"
             "//!   files written by other encoders and, in `test.py`, against Pillow on\n//!   random files;\n"
             "//! - what `png::encode` writes reads back as the same pixels, and what\n//!   `jpeg::encode` writes reads back close to them;\n",
             "//! The properties it keeps, tested in `tests.rs`, `png/tests.rs`\n//! and `icc/tests.rs`:\n"
             "//! - a picture reads as Pillow and ImageMagick read it, exactly, checked\n//!   against fixed files written by other encoders;\n"
             "//! - what `png::encode` writes reads back as the same pixels;\n"),
            ("one that uses a part of the format that is not read here (a CMYK JPEG,\n//!   a PNG with a gamma other than sRGB's) is `Unsupported`",
             "one that uses a part of the format that is not read here (a PNG with\n//!   a gamma other than sRGB's), or is a JPEG, is `Unsupported`"),
            ("pub mod jpeg;\n", ""),
            ("/// The formats read and written here.\n", "/// The formats that are known by their first bytes. Only PNG is read and written here.\n"),
            ("/// The picture in `bytes`, PNG or JPEG by its first bytes.\n", "/// The picture in `bytes`, if they are a PNG by the first of them.\n"),
            ("jpeg::decode(bytes).map(|image| (Format::Jpeg, image))", "Err(Error::Unsupported(\"a JPEG\"))"),
        ],
    ),
    "image/src/tests.rs": (
        "this note was added, and the test of what a file is by its first bytes asks that a JPEG is refused",
        [
            ("use crate::{Error, Format, Image, MAX_PIXELS, decode, jpeg, png, resize};\n", "use crate::{Error, Format, Image, MAX_PIXELS, decode, png, resize};\n"),
            ("    let as_jpeg = jpeg::encode(&image, 90).unwrap();\n", "    let as_jpeg = [0xFF, 0xD8, 0xFF, 0xE0];\n"),
            ("    assert!(matches!(decode(&as_jpeg), Ok((Format::Jpeg, read)) if read.width() == 3 && read.height() == 2));\n",
             "    assert!(matches!(decode(&as_jpeg), Err(Error::Unsupported(_))));\n"),
        ],
    ),
    "orm/src/lib.rs": (
        "this note was added, and what it says of `postgres`, which is not here",
        [
            ("queries instead of SQL strings. It works with `db` and `postgres`, and\n", "queries instead of SQL strings. It works with `db`, and\n"),
            ("has to do, with one adapter each for `db` and `postgres` (`backend`). Never\n", "has to do, with an adapter for `db` (`backend`). Never\n"),
        ],
    ),
    "orm/src/backend.rs": (
        "this note was added, and the adapter for `postgres` left out, which is not here",
        [
            ("mod postgres;\n", ""),
            ("/// The error of the database's own client, as it came. To act on one, ask for its type:\n"
             "    /// `error.downcast_ref::<postgres::Error>()`. `db` gives a text and no type.\n",
             "/// The error of the database's own client, as it came. `db` gives a text and no type.\n"),
        ],
    ),
    "orm/src/tests.rs": (
        "this note was added, the tests of the adapter for `postgres` left out, and the one that catches a panic left to `rustc`",
        [
            ("mod server;\n", ""),
            ("#[test]\nfn a_panic_in_a_transaction_rolls_it_back", ONLY_RUSTC + "#[test]\nfn a_panic_in_a_transaction_rolls_it_back"),
        ],
    ),
    "orm/src/tests/suite.rs": (
        "this note was added, what asks a server of PostgreSQL left out, and the two tests that catch a panic or start themselves again left to `rustc`",
        [
            ("impl Idle for postgres::Connection {\n    fn is_idle(&self) -> bool {\n"
             "        self.tx_status() == postgres::TxStatus::Idle\n    }\n}\n\n", ""),
            ("#[test]\nfn a_panic_in_a_transaction_of_the_embedded", ONLY_RUSTC + "#[test]\nfn a_panic_in_a_transaction_of_the_embedded"),
            (("/// A connection to the scratch database that", "/// A panic ends a program built with Rattle"), ""),
            ("#[test]\nfn a_program_that_dies", ONLY_RUSTC + "#[test]\nfn a_program_that_dies"),
            ("            let Some(mut server) = server(\"orm_dies\") else { std::process::abort() };\n"
             "            transaction(&mut server, |server| -> Result<(), Error> {\n"
             "                delete_all(notes::table).execute(server)?;\n"
             "                std::process::abort()\n            })\n", "            std::process::abort()\n"),
            ("        let _ = transaction(&mut db, |db| {\n", "        let _ = transaction(&mut db, |db| -> Result<(), Error> {\n"),
            ("    let mut server = server(\"orm_dies\");\n    if let Some(server) = &mut server {\n"
             "        one_note(server);\n    }\n", ""),
            ("    if let Some(server) = &mut server {\n        is_as_before(server);\n"
             "        server.execute(\"DROP SCHEMA orm_dies CASCADE\", &[]).unwrap();\n    }\n", ""),
        ],
    ),
}
# Tests of `server` that need a panic to be caught, or start their own program again with the words of `rustc`.
SERVER_ONLY_RUSTC = {
    "tests.rs": (
        "a_failure_in_the_first_piece_gives_a_clean_500_not_a_cut_200",
        "a_panicking_handler_closes_the_connection",
        "a_panicking_handler_gets_500",
        "a_streamed_body_that_fails_is_cut_with_no_end_and_the_connection_closes",
        "head_errors_send_no_body",
        "the_server_answers_over_a_real_socket_and_survives_a_panic",
    ),
    "tests/asynch.rs": (
        "a_101_hands_the_socket_over_and_a_switch_that_cannot_be_served_is_refused",
        "a_head_request_gets_no_body_after_a_panicking_handler",
        "a_panicking_handler_gets_500_and_the_server_keeps_serving",
        "a_stop_ends_every_waiting_connection_whatever_their_number",
        "a_streamed_response_gets_the_answer_of_the_thread_mode",
        "switched_connections_have_their_own_limit_and_do_not_count_in_the_connection_limit",
        "two_thousand_idle_connections_and_active_requests_are_served_by_a_fixed_number_of_threads",
    ),
    "tests/h2.rs": (
        "the_server_answers_errors_as_over_http_1",
    ),
    "tests/switch.rs": (
        "a_101_hands_the_socket_over_with_the_bytes_read_past_the_request",
    ),
    "tests/transport.rs": (
        "a_connection_that_fails_to_set_up_is_closed_unanswered_counted_and_leaves_its_place",
    ),
}
EDITS |= {
    f"server/src/{file}": (
        "this note was added, and the tests that catch a panic or start themselves again left to `rustc`",
        [(f"#[test]\nfn {test}(", f"{ONLY_RUSTC}#[test]\nfn {test}(") for test in tests],
    )
    for file, tests in SERVER_ONLY_RUSTC.items()
}
# A test formats the first of these and wants the second, so both have the same note, which names their folder.
ONE_NOTE = {f"ui/src/tests/golden/page.{it}.rs": "ui/src/tests/golden" for it in ("in", "out")}
# A test compares the code of this file with another one, and passes over comments that begin so.
INNER_NOTE = frozenset({"http/src/head.rt"})
# What a crate has beside src/ that its tests read.
BESIDE = {"ui": ["editor"]}
NOTE = """\
// SPDX-License-Identifier: Apache-2.0
//
// From Open Rattle (https://github.com/openrattleorg/rattle), {path}, commit
// {commit}, under Apache-2.0.
// Modified by the Guizo project: {changes}.

"""
ONLY_THE_NOTE = "this note was added, and nothing else changed"
MODIFIED = "Modified by the Guizo project: "
AHEAD = "ahead.txt"


def crates() -> list[str]:
    """The folders that crates.txt names, without those that have a fourth part: a script of their own takes them."""
    lines = (HERE / "crates.txt").read_text(encoding="utf-8").splitlines()
    return [line.split(":")[0] for line in lines if line and not line.startswith("#") and line.count(":") == 2]


def ahead(here: Path = HERE) -> dict[str, str]:
    """The files that are ahead of the origin, each with its pull requests."""
    lines = (here / AHEAD).read_text(encoding="utf-8").splitlines()
    return dict(line.split(": ", 1) for line in lines if line and not line.startswith("#"))


def go_ahead(here: Path, number: int, login: str, names: list[str]) -> None:
    """Writes in ahead.txt, and in the note of each source, that this pull request changed the files or brought them."""
    said, listed = f"pull request {number}, by {login}", ahead(here)
    for name in names:
        if said in listed.get(name, "").split("; "):
            continue
        listed[name] = "; ".join([it for it in [listed.get(name)] if it] + [said])
        if not name.endswith(SOURCES):
            continue
        path = here / name
        text = path.read_bytes().decode("utf-8")
        line = next((it for it in text.split("\n\n")[0].split("\n") if MODIFIED in it), None)
        if line is None:
            text = f"// SPDX-License-Identifier: Apache-2.0\n//\n// Brought to the Guizo project by {said}.\n\n{text}"
        else:
            before = line.removesuffix(".").replace(ONLY_THE_NOTE, "this note was added")
            text = text.replace(line, f"{before}, and {said}, changed it.", 1)
        path.write_bytes(text.encode("utf-8"))
    comments = [line for line in (here / AHEAD).read_text(encoding="utf-8").splitlines() if line.startswith("#")]
    lines = [*comments, *(f"{name}: {listed[name]}" for name in sorted(listed))]
    (here / AHEAD).write_bytes(("\n".join(lines) + "\n").encode("utf-8"))


def folders_of(name: str) -> list[str]:
    return ["src", *BESIDE.get(name, [])]


def commit_of(name: str, commit: str) -> str:
    return LATER.get(name, commit)


def origin(checkout: Path, commit: str, names: list[str]) -> dict[str, bytes]:
    """The files of those crates, each at the commit that it is from, by their path under stack/."""
    found: dict[str, bytes] = {}
    for at in sorted({commit_of(name, commit) for name in names}):
        folders = [f"stack/{name}/{folder}" for name in names if commit_of(name, commit) == at for folder in folders_of(name)]
        done = subprocess.run(["git", "-C", str(checkout), "archive", at, *folders], capture_output=True, check=True)
        with tarfile.open(fileobj=io.BytesIO(done.stdout)) as archive:
            found |= {it.name.removeprefix("stack/"): archive.extractfile(it).read() for it in archive if it.isfile()}
    return {name: data for name, data in found.items() if name not in LEFT_OUT}


def ours(name: str, data: bytes, commit: str) -> bytes:
    """A file of the origin as it is here."""
    changes, edits = EDITS.get(name, (ONLY_THE_NOTE, []))
    for old, new in edits:
        texts = [it.encode("utf-8") for it in ((old,) if isinstance(old, str) else old)]
        for text in texts:
            if data.count(text) != 1:
                raise SystemExit(f"{name} of the origin does not have {text.decode('utf-8')!r} once: look at EDITS")
        begins = data.index(texts[0])
        behind = begins + len(texts[0]) if len(texts) == 1 else data.index(texts[1])
        data = data[:begins] + new.encode("utf-8") + data[behind:]
    if not name.endswith(SOURCES):
        return data
    note = NOTE.format(path=f"stack/{ONE_NOTE.get(name, name)}", commit=commit, changes=changes)
    if name in INNER_NOTE:
        note = note.replace("//", "//!").replace("https://!", "https://")
    return note.encode("utf-8") + data


def differences(files: dict[str, bytes], names: list[str], root: Path = HERE) -> list[str]:
    """Where the folder and what this script would write do not agree. A file that is ahead has to be here, and to
    differ: one that the origin has caught up with leaves the list."""
    here = {path.relative_to(root).as_posix() for name in names for folder in folders_of(name)
            for path in (root / name / folder).rglob("*") if path.is_file()}
    front = ahead(root)
    found = [f"{name} is not in the origin" for name in sorted(here - set(files) - set(front))]
    found += [f"{name} is not here" for name in sorted((set(files) | set(front)) - here)]
    found += [f"{name} is not what the origin has" for name in sorted((here & set(files)) - set(front))
              if (root / name).read_bytes() != files[name]]
    return found + [f"{name} is what the origin has, so {AHEAD} may not name it"
                    for name in sorted(here & set(files) & set(front)) if (root / name).read_bytes() == files[name]]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("checkout", type=Path, nargs="?")
    parser.add_argument("--commit", default=COMMIT, help="a full commit id")
    parser.add_argument("--commits", action="store_true", help="say which commits of the origin this needs")
    parser.add_argument("--check", action="store_true", help="write nothing, and compare")
    parser.add_argument("--ahead", nargs="+", metavar="WORD", help="a number, a login and files: note a pull request in them")
    args = parser.parse_args()
    if args.ahead:
        number, login, *changed = args.ahead
        go_ahead(HERE, int(number), login, changed)
        return 0
    if args.commits:
        print(*sorted({args.commit, *LATER.values()}))
        return 0
    if args.checkout is None:
        parser.error("the checkout of Open Rattle is missing")
    names = crates()
    files = {name: ours(name, data, commit_of(name.split("/")[0], args.commit)) for name, data in origin(args.checkout, args.commit, names).items()}
    if args.check:
        found = differences(files, names)
        print("\n".join(found) or f"{len(files)} files of {len(names)} libraries are those of the origin, but for the "
              f"notes, the edits of {len(EDITS)} file(s) and the {len(ahead())} that are ahead")
        return 1 if found else 0
    front = ahead()
    for name, data in files.items():
        if name in front:
            print(f"{name} is ahead, by {front[name]}: compare it by hand")
            continue
        path = HERE / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    print(f"{len(files)} files of {len(names)} libraries")
    return 0


if __name__ == "__main__":
    sys.exit(main())
