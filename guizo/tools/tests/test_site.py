# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Tests of the site: guizo/site/build.py, and the pages that it writes.

The site is built once into a temporary folder, with a stand-in for the two checkers, since no compiler
runs here. The pages are then read as a browser and a search engine would read them. What needs a
browser is tested by guizo/site/test/e2e.mjs, in the workflow that publishes the site.
"""

from __future__ import annotations

import copy
import gzip
import html
import io
import json
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest
from contextlib import contextmanager, redirect_stderr, redirect_stdout
from html.parser import HTMLParser
from pathlib import Path
from unittest import mock
from urllib.parse import urljoin

ROOT = Path(__file__).resolve().parents[3]
SITE = ROOT / "guizo/site"
sys.path.insert(0, str(SITE))

import build  # noqa: E402
import changes  # noqa: E402
import preview  # noqa: E402
import programs  # noqa: E402
from guizo_tools import corrections, everyday, records  # noqa: E402
from preview import ANSWERS, stand_in  # noqa: E402
from wording import Unfit  # noqa: E402

HERE = "https://guizo-lang.org/"
# These have no closing tag in HTML.
VOID = {"meta", "link", "input", "br", "img", "hr", "source", "wbr"}


class Page(HTMLParser):
    """A page as it was written: its elements, their nesting and its title."""

    def __init__(self, text: str):
        super().__init__()
        self.open: list[str] = []
        self.open_live: list[bool] = []
        self.in_live_region: dict[str, bool] = {}
        self.unclosed: list[str] = []
        self.elements: list[tuple[str, dict[str, str]]] = []
        self.title = ""
        self.feed(text)
        self.close()
        self.unclosed += self.open

    def handle_starttag(self, tag, attrs):
        attributes = {key: value or "" for key, value in attrs}
        self.elements.append((tag, attributes))
        live = (any(self.open_live) or attributes.get("aria-live") in ("polite", "assertive")
                or attributes.get("role") in ("alert", "log", "status"))
        if "id" in attributes:
            self.in_live_region[attributes["id"]] = live
        if tag not in VOID:
            self.open.append(tag)
            self.open_live.append(live)

    def handle_startendtag(self, tag, attrs):
        self.elements.append((tag, {key: value or "" for key, value in attrs}))

    def handle_endtag(self, tag):
        if self.open and self.open[-1] == tag:
            self.open.pop()
            self.open_live.pop()
        else:
            self.unclosed.append(f"{'/'.join(self.open)} at </{tag}>")

    def handle_data(self, data):
        if self.open == ["html", "head", "title"]:
            self.title += data

    def values(self, attribute: str, *tags: str) -> list[str]:
        return [attrs[attribute] for tag, attrs in self.elements if attribute in attrs and (not tags or tag in tags)]

    def meta(self, name: str) -> str:
        return next(attrs["content"] for tag, attrs in self.elements if tag == "meta" and name in (attrs.get("name"), attrs.get("property")))


def headings(path: Path) -> set[str]:
    """The anchors that the forge gives to the headings of a document."""
    titles = re.findall(r"^#{1,6} +(.*?) *#*$", path.read_text(encoding="utf-8"), re.M)
    return {re.sub(r"[^\w\- ]", "", title.lower()).replace(" ", "-") for title in titles}


class Pages(unittest.TestCase):
    """The site that the sources give today."""

    @classmethod
    def setUpClass(cls) -> None:
        temporary = tempfile.TemporaryDirectory()
        cls.addClassCleanup(temporary.cleanup)
        folder = Path(temporary.name)
        cls.output = folder / "site"
        cls.output.mkdir()
        build.build(cls.output, build.Checkers(stand_in(folder / "checkers")), ANSWERS, "d" * 40, "8", "2026-12-23")
        cls.pages = {path.relative_to(cls.output).as_posix(): Page(path.read_text(encoding="utf-8")) for path in sorted(cls.output.rglob("*.html"))}

    def test_the_pages_are_there(self) -> None:
        self.assertEqual(sorted(self.pages), ["404.html", "card.html", "changelog/index.html", "check/index.html", "evidence/index.html", "faults/index.html", "index.html", "install/index.html", "licenses/index.html", "programs/index.html"])

    def test_who_finds_a_vulnerability_reads_where_to_report_it(self) -> None:
        said = [line.split(": ", 1) for line in (self.output / ".well-known/security.txt").read_text(encoding="utf-8").splitlines()]
        self.assertEqual([value for field, value in said if field == "Contact"], [f"{build.FORGE}/security/advisories/new", "mailto:security@guizo-lang.org"])
        self.assertIn(["Canonical", HERE + ".well-known/security.txt"], said)
        # Built on 2026-12-23, and to be read for less than a year.
        self.assertIn(["Expires", "2027-12-22T00:00:00Z"], said)

    def test_the_editor_says_how_to_leave_it(self) -> None:
        page = self.pages["check/index.html"]
        described = page.values("aria-describedby", "textarea")
        self.assertEqual(len(described), 1)
        self.assertTrue(described[0])
        self.assertIn(described[0], page.values("id"))
        self.assertIn("Press Escape, then Tab, to leave the editor", (self.output / "check/index.html").read_text(encoding="utf-8"))

    def test_the_progress_is_in_no_live_region(self) -> None:
        home = self.pages["index.html"].in_live_region
        self.assertFalse(home["ask-note"])
        self.assertTrue(home["says-base"])
        self.assertTrue(home["says-guizo"])
        check = self.pages["check/index.html"].in_live_region
        for name in ("progress", "summary", "other-summary"):
            self.assertFalse(check[name])

    def test_the_note_and_final_answers_are_live(self) -> None:
        check = self.pages["check/index.html"]
        for name in ("note", "guizo-announcement", "base-announcement"):
            self.assertTrue(check.in_live_region.get(name, False), name)
            attrs = next(attrs for _, attrs in check.elements if attrs.get("id") == name)
            self.assertNotIn("hidden", attrs)

    def test_every_slider_has_a_label(self) -> None:
        home = self.pages["index.html"]
        labels = set(home.values("for", "label"))
        sliders = [attrs for tag, attrs in home.elements if tag == "input" and attrs.get("type") == "range"]
        self.assertTrue(sliders)
        for slider in sliders:
            with self.subTest(slider=slider.get("name")):
                self.assertTrue(slider.get("aria-label", "").strip() or slider.get("id") in labels)

    def test_every_element_is_closed(self) -> None:
        for name, page in self.pages.items():
            with self.subTest(page=name):
                self.assertEqual(page.unclosed, [])

    def test_no_id_is_given_twice(self) -> None:
        for name, page in self.pages.items():
            with self.subTest(page=name):
                ids = page.values("id")
                self.assertEqual(sorted(it for it in set(ids) if ids.count(it) > 1), [])

    def test_copy_buttons_name_their_text(self) -> None:
        for name, page in self.pages.items():
            with self.subTest(page=name):
                for target in page.values("data-copy", "button"):
                    self.assertIn(target, page.values("id"))
        install = self.pages["install/index.html"]
        commands = [attrs for tag, attrs in install.elements
                    if tag == "pre" and "code" in attrs.get("class", "").split()
                    and "said" not in attrs.get("class", "").split()]
        self.assertTrue(commands)
        self.assertCountEqual([attrs.get("id") for attrs in commands], install.values("data-copy", "button"))

    def test_every_link_leads_somewhere(self) -> None:
        for name, page in self.pages.items():
            with self.subTest(page=name):
                for link in page.values("href") + page.values("src"):
                    whole = urljoin(HERE + name, link)
                    if not whole.startswith(HERE):
                        self.assertRegex(whole, r"^https://", f"{name}: {link}")
                        continue
                    path, _, anchor = whole.removeprefix(HERE).partition("#")
                    path = path + "index.html" if path == "" or path.endswith("/") else path
                    self.assertTrue((self.output / path).is_file(), f"{name}: {link}")
                    # (a page with proofs reads the anchor itself: it names one of its tabs)
                    if anchor and path != "check/index.html":
                        self.assertIn(anchor, self.pages[path].values("id"), f"{name}: {link}")

    def test_every_link_of_the_page_of_the_repository_leads_somewhere(self) -> None:
        written = (ROOT / ".github/README.md").read_text(encoding="utf-8")
        links = set(re.findall(rf'[("]({re.escape(HERE)}[^)"]*)[)"]', written))
        self.assertGreater(len(links), 5)
        for link in sorted(links):
            with self.subTest(link):
                path, _, anchor = link.removeprefix(HERE).partition("#")
                if path.endswith(".svg"):
                    self.assertTrue((self.output / path).is_file())
                    continue
                page = self.pages[f"{path}index.html"]
                if anchor:
                    self.assertIn(anchor, page.values("id"))

    def test_a_link_to_a_tab_of_the_checker_names_one(self) -> None:
        tabs = re.findall(r'\{ id: "([\w-]+)"', (SITE / "js/check.js").read_text(encoding="utf-8"))
        asked = {link.partition("#")[2] for page in self.pages.values() for link in page.values("href") if "check/#" in link}
        self.assertEqual(asked, {"two-plus-signs"})
        self.assertLessEqual(asked, set(tabs))

    def test_every_file_of_the_repository_that_a_page_names_is_there(self) -> None:
        for name, page in self.pages.items():
            with self.subTest(page=name):
                for link in page.values("href"):
                    if found := re.fullmatch(re.escape(build.FORGE) + r"/(?:blob|tree)/main/([^#]+)(?:#(.+))?", link):
                        self.assertTrue((ROOT / found[1]).exists(), f"{name}: {link}")
                        if found[2]:
                            self.assertIn(found[2], headings(ROOT / found[1]), f"{name}: {link}")

    def test_nothing_is_loaded_from_another_site(self) -> None:
        for name, page in self.pages.items():
            with self.subTest(page=name):
                loaded = page.values("src") + [attrs["href"] for tag, attrs in page.elements if tag == "link" and attrs.get("rel") != "canonical"]
                for link in loaded:
                    self.assertTrue(urljoin(HERE + name, link).startswith(HERE), f"{name}: {link}")
                self.assertEqual([tag for tag, _ in page.elements if tag in ("iframe", "object", "embed", "style")], [])
                self.assertIn("default-src 'none'", next(attrs["content"] for _, attrs in page.elements if attrs.get("http-equiv") == "Content-Security-Policy"))
        for file in [*self.output.glob("js/*.js"), self.output / "site.css"]:
            with self.subTest(file=file.name):
                code = re.sub(r"/\*.*?\*/|^\s*//.*$", "", file.read_text(encoding="utf-8"), flags=re.S | re.M)
                self.assertNotIn("://", code)

    def test_every_page_says_what_it_is(self) -> None:
        titles, abouts = [], []
        for name, page in self.pages.items():
            with self.subTest(page=name):
                self.assertEqual(next(attrs["lang"] for tag, attrs in page.elements if tag == "html"), "en")
                self.assertEqual(sum(tag == "h1" for tag, _ in page.elements), 1)
                titles.append(page.title)
                abouts.append(page.meta("description"))
                self.assertEqual(page.meta("og:title"), page.title)
                self.assertEqual(page.meta("og:image"), HERE + "card.png")
                self.assertTrue(page.meta("og:image:alt").strip())
                hidden = any(attrs.get("name") == "robots" for _, attrs in page.elements)
                self.assertEqual(hidden, name in ("404.html", "card.html"))
                if not hidden:
                    self.assertTrue(50 <= len(abouts[-1]) <= 200, f"{name}: {len(abouts[-1])} characters")
                    self.assertEqual(page.values("href", "link")[0], HERE + name.removesuffix("index.html"))
        self.assertEqual((len(set(titles)), len(set(abouts))), (len(titles), len(abouts)))

    def test_no_name_is_left_without_its_value(self) -> None:
        for path in self.output.rglob("*"):
            if path.suffix in (".html", ".txt", ".xml") and "licenses" not in path.parts:
                with self.subTest(file=path.name):
                    self.assertNotIn("{{", path.read_text(encoding="utf-8"))

    def test_the_first_link_of_the_page_for_a_missing_address_leads_to_its_message(self) -> None:
        text = (self.output / "404.html").read_text(encoding="utf-8")
        self.assertIn('<a class="skip" href="#content">', text)
        content = re.search(r'<main [^>]*id="content"[^>]*>(.*?)</main>', text, re.S)
        self.assertIsNotNone(content)
        self.assertIn("<h1>Nothing at this address</h1>", content[1])
        self.assertIn("The page may have moved.", content[1])

    def test_the_rattle_has_a_segment_for_every_five_faults(self) -> None:
        listed = [it["id"] for it in build.faults()]
        for name, prefix in {"index.html": "faults/#", "faults/index.html": "#", "404.html": HERE + "faults/#"}.items():
            with self.subTest(page=name):
                segments = [attrs["href"] for tag, attrs in self.pages[name].elements if tag == "a" and "segment" in attrs.get("class", "")]
                # (the root of the rattle is drawn first, and it is the newest)
                self.assertEqual(segments, [prefix + it for it in reversed(listed[::5])])
        entries = [(attrs["id"], attrs["data-segment"]) for tag, attrs in self.pages["faults/index.html"].elements if tag == "article"]
        self.assertEqual(entries, [(it, listed[at // 5 * 5]) for at, it in enumerate(listed)])

    def test_the_pictures_of_the_page_of_the_repository_are_on_the_site(self) -> None:
        """They count the corrections, and are drawn again with each build."""
        self.assertEqual({it.name: it.read_text(encoding="utf-8") for it in (self.output / "readme").iterdir()}, build.banner.pictures())

    def test_the_page_of_the_evidence_says_how_large_each_trusted_part_is(self) -> None:
        text = (self.output / "evidence/index.html").read_text(encoding="utf-8")
        rows = re.findall(r'<tr><th scope="row">(.+?)</th><td>(Yes|No)</td><td>([\d,]+)</td><td>([\d,]+)</td></tr>', text)
        parts, together = build.trusted_base.parts(ROOT)
        self.assertEqual([(trusted == "Yes", files, lines) for _, trusted, files, lines in rows], [(it.trusted, f"{it.files:,}", f"{it.lines:,}") for it in [*parts, together]])

    def test_the_page_of_the_faults_lists_every_one(self) -> None:
        text = (self.output / "faults/index.html").read_text(encoding="utf-8")
        found = re.findall(r'<details class="names">\n<summary>(.*?)</summary>(.*?)</details>', text, re.S)
        self.assertEqual(len(found), 1)
        summary, names = found[0]
        rows = re.findall(r'<li value="(\d+)"><a href="#([^"]+)">(.+?)</a></li>', names)
        entries = re.findall(r'<article id="([^"]+)"[^>]*><h2>(.+?)</h2>', text)
        self.assertEqual(rows, [(str(number), *entry) for number, entry in enumerate(entries, 1)])
        self.assertEqual(len(rows), len(build.faults()))
        self.assertIn(build.in_words(len(rows)), summary)
        self.assertLess(text.index("</details>"), text.index("<article "))

    def test_the_statement_of_the_first_page_is_the_file_that_the_checkers_read(self) -> None:
        claim = (SITE / "demo/Main.antt").read_text(encoding="utf-8")
        shown = re.findall(r'<pre class="code" id="claim"[^>]*>(.*?)</pre>', (self.output / "index.html").read_text(encoding="utf-8"), re.S)
        self.assertEqual([html.unescape(re.sub(r"</?[bi]>", "", it)) + "\n" for it in shown], [claim])
        kept = re.findall(r'<template id="claim-text">(.*?)</template>', (self.output / "check/index.html").read_text(encoding="utf-8"), re.S)
        self.assertEqual([html.unescape(it) for it in kept], [claim])

    def test_the_index_of_the_checkers_names_their_files(self) -> None:
        index = json.loads((self.output / "checker/index.json").read_text(encoding="utf-8"))
        for name in ("base", "guizo"):
            with self.subTest(checker=name):
                module = (self.output / "checker" / index[name]["module"]).read_bytes()
                self.assertEqual((gzip.decompress(module), len(module)), (name.encode(), index[name]["bytes"]))
                sources = json.loads((self.output / "checker" / index[name]["sources"]).read_text(encoding="utf-8"))
                self.assertEqual(sources["lib/src/Nat.antt"], f"-- the library of {name}\n")
                self.assertIn("docs/primer/src/Toy.antt", sources)

    def test_a_preview_says_that_it_is_one(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            output = Path(folder) / "site"
            with redirect_stdout(io.StringIO()):
                self.assertEqual(preview.main([str(output)]), 0)
            written = {path.relative_to(output).as_posix(): path.read_text(encoding="utf-8") for path in output.rglob("*.html")}
        self.assertEqual(sorted(written), sorted(self.pages))
        for name, text in written.items():
            with self.subTest(page=name):
                page = Page(text)
                self.assertEqual(page.unclosed, [])
                self.assertEqual((text.count(build.PREVIEW), page.meta("robots")), (1, "noindex"))
                self.assertNotIn(build.PREVIEW, (self.output / name).read_text(encoding="utf-8"))
        self.assertNotIn("robots", [attrs.get("name") for _, attrs in self.pages["index.html"].elements])

    def test_a_preview_is_not_written_over_a_folder(self) -> None:
        with redirect_stderr(io.StringIO()) as said, self.assertRaises(SystemExit) as end:
            preview.main([str(self.output)])
        self.assertEqual(end.exception.code, 2)
        self.assertIn("is there already", said.getvalue())

    def test_two_builds_give_the_same_bytes(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            again = Path(folder) / "site"
            again.mkdir()
            build.build(again, build.Checkers(stand_in(Path(folder) / "checkers")), ANSWERS, "d" * 40, "8", "2026-12-23")
            for path in sorted(it for it in self.output.rglob("*") if it.is_file()):
                name = path.relative_to(self.output)
                self.assertEqual((again / name).read_bytes(), path.read_bytes(), name)


class Build(unittest.TestCase):
    """The build of the compiler that the site offers."""

    def setUp(self) -> None:
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        for path in ("guizo/toolchain/released.toml", "guizo/toolchain/install.sh", "guizo/toolchain/README.md"):
            (self.root / path).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / path, self.root / path)
        (self.root / "guizo/measurements").mkdir()
        offered = tomllib.loads((ROOT / "guizo/toolchain/released.toml").read_text(encoding="utf-8"))
        name = offered["record"]
        self.again = self.root / "guizo/measurements" / offered["built_again"]
        shutil.copyfile(ROOT / "guizo/measurements" / offered["built_again"], self.again)
        self.record = json.loads((ROOT / "guizo/measurements" / name).read_text(encoding="utf-8"))
        self.write = lambda: (self.root / "guizo/measurements" / name).write_text(json.dumps(self.record), encoding="utf-8")
        self.write()

    def test_the_script_asks_for_what_the_record_names(self) -> None:
        script, said = build.released(self.root)
        self.assertNotRegex(script, r"@[A-Z0-9_]+@")
        self.assertIn(f"\nversion={self.record['build_info']['version']}\n", script)
        self.assertEqual(script.count(self.record["files"][0]["sha256"]), 1)
        self.assertIn(self.record["build_info"]["version"], said["version"])

    def test_what_checks_the_signature_names_the_repository_that_signed(self) -> None:
        """The forge keeps a signed statement under the name that the repository had, so nothing may write that name by hand."""
        self.record["build_info"]["packed_by"] = "https://github.com/before/its-name/actions/runs/7"
        self.write()
        script, said = build.released(self.root)
        self.assertEqual((said["signed_by"], said["signed_in"]), ("before", "before/its-name"))
        self.assertEqual(script.count("https://github.com/before/its-name/releases/download/$version/"), 1)
        page = (ROOT / "guizo/site/pages/install.html").read_text(encoding="utf-8")
        self.assertIn("gh attestation verify {{archive}} --owner {{signed_by}} --signer-workflow {{signed_in}}/.github/workflows/toolchain.yml\n", page)
        self.record["build_info"]["packed_by"] = "//actions/runs/"
        self.write()
        with self.assertRaisesRegex(build.Unfit, "does not say which repository packed the build"):
            build.released(self.root)

    def test_a_record_without_an_archive(self) -> None:
        self.record["files"] = [it for it in self.record["files"] if not it["file"].endswith(".tar.gz") or "recorded" in it["file"]]
        self.write()
        with self.assertRaisesRegex(build.Unfit, "does not have both archives"):
            build.released(self.root)

    def test_a_second_build_that_gave_another_compiler(self) -> None:
        again = json.loads(self.again.read_text(encoding="utf-8"))
        same_run = {**again, "run": {**again["run"], "databaseId": int(self.record["build_info"]["compiler_built_by"].rpartition("/")[2])}}
        other_file = {**again, "halves": [it for it in again["halves"] if it["half"] != "with"]}
        for name, wrong in (("the same run", same_run), ("another file", other_file)):
            self.again.write_text(json.dumps(wrong), encoding="utf-8")
            with self.subTest(name), self.assertRaisesRegex(build.Unfit, "not of a second build"):
                build.released(self.root)

    def test_the_commands_are_those_of_the_page_of_the_toolchain(self) -> None:
        _, said = build.released(self.root)
        self.assertEqual(said["install_command"], f"curl -fsSL {build.ADDRESS}install.sh | sh")
        self.assertIn("guizo prove installments", said["break_commands"].splitlines())
        self.assertIn("guizo new change", said["write_commands"].splitlines())
        page = self.root / "guizo/toolchain/README.md"
        text = page.read_text(encoding="utf-8")
        for old, new, error in (
            ("## See a proof fail", "## A proof that fails", "no commands under See a proof fail"),
            (build.ADDRESS, "https://example.org/", "does not install from"),
        ):
            page.write_text(text.replace(old, new), encoding="utf-8")
            with self.subTest(old), self.assertRaisesRegex(build.Unfit, error):
                build.released(self.root)

    def test_the_seconds_are_the_least_and_the_greatest_of_all_systems(self) -> None:
        for system, seconds in zip(self.record["tried"], (7, 3, 12, 5), strict=True):
            system["commands"] = [{"command": "page-use", "seconds": seconds}, {"command": "check", "seconds": 2}, {"command": "own-short", "seconds": 2}, {"command": "run", "seconds": 99}]
        self.write()
        _, said = build.released(self.root)
        self.assertEqual((said["prove_seconds"], said["check_seconds"]), ("3 to 12", "2"))

    def test_a_script_that_lost_a_mark(self) -> None:
        script = self.root / "guizo/toolchain/install.sh"
        script.write_text(script.read_text(encoding="utf-8").replace("@SHA256_GZ@", ""), encoding="utf-8")
        with self.assertRaisesRegex(build.Unfit, "@SHA256_GZ@ 0 times"):
            build.released(self.root)


@contextmanager
def alone():
    """A stand-in for what the site reads outside guizo/: the history, the ways that upstream's record leaves open, the
    sizes of the trusted parts, the changelog and SECURITY.md. The tests that the mutation gate runs need it, because the
    gate copies guizo/ alone."""
    def days(root: Path) -> dict[str, str]:
        return {it["id"]: "2026-12-23" for it in build.load(root / corrections.REGISTRY)["correction"]}

    history = mock.patch.multiple(corrections, days=days, within=lambda root, commit: ["one"], open_ways=lambda root: ["R1"])
    contact = mock.patch.object(build, "security_contact", lambda day_built: "")
    sizes = mock.patch.object(build, "base_rows", lambda: "")
    with history, contact, sizes, mock.patch.multiple(changes, page=lambda: "", contents=lambda: ""):
        yield


class Contact(unittest.TestCase):
    def test_a_policy_without_an_address(self) -> None:
        with tempfile.TemporaryDirectory() as folder, mock.patch.object(build, "ROOT", Path(folder)):
            (Path(folder) / "SECURITY.md").write_text("Report it through the forge.\n", encoding="utf-8")
            with self.assertRaisesRegex(build.Unfit, "does not say to what address"):
                build.security_contact("2026-12-23")


class Refusals(unittest.TestCase):
    """Two sources that do not say the same stop the build."""

    def setUp(self) -> None:
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.folder = Path(temporary.name)
        self.checkers = stand_in(self.folder / "checkers")
        self.enterContext(alone())

    def rewrite(self, name: str, **values) -> None:
        path = self.checkers / name / "comparison.json"
        compared = json.loads(path.read_text(encoding="utf-8"))
        for key, value in values.items():
            compared[key] |= value
        path.write_text(json.dumps(compared), encoding="utf-8")

    def refuse(self, words: str, answers: dict = ANSWERS) -> None:
        output = self.folder / "site"
        output.mkdir(exist_ok=True)
        with self.assertRaisesRegex(build.Unfit, words):
            build.build(output, build.Checkers(self.checkers), answers, "d" * 40, "", "2026-12-23")

    def test_a_module_that_answers_otherwise(self) -> None:
        self.rewrite("guizo", all={"different_answer": 1})
        self.refuse("does not answer as the native checker")

    def test_a_module_that_accepts_what_is_false(self) -> None:
        self.rewrite("base", all={"accepted_though_it_must_be_rejected": 1})
        self.refuse("does not answer as the native checker")

    def test_the_comparison_of_another_module(self) -> None:
        self.rewrite("guizo", facts={"module_sha256": "another"})
        self.refuse("the comparison is of another module")

    def test_a_base_of_another_commit(self) -> None:
        path = self.checkers / "base/facts.json"
        path.write_text(json.dumps(json.loads(path.read_text(encoding="utf-8")) | {"commit": "e" * 40}), encoding="utf-8")
        self.refuse("not of the base's commit")

    def test_two_checkers_that_agree(self) -> None:
        for name, code in (("base", 1), ("guizo", 0)):
            with self.subTest(changed=name):
                answers = copy.deepcopy(ANSWERS)
                answers[name]["code"] = code
                self.refuse("do not disagree", answers)


class Sources(unittest.TestCase):
    """What the site says of the faults and of the evidence, against what the repository declares and recorded."""

    def setUp(self) -> None:
        self.listed = {name: build.load(SITE / name) for name in ("faults.toml", "evidence.toml")}
        self.registry = build.load(ROOT / corrections.REGISTRY)
        self.listed["corrections.toml"] = self.registry
        self.addCleanup(setattr, build, "load", build.load)
        own = build.load
        build.load = lambda path: self.listed[path.name] if path.name in self.listed else own(path)

    def test_as_they_are_they_fit(self) -> None:
        self.assertEqual(len(build.faults()), len(self.listed["faults.toml"]["fault"]) + len(self.registry["correction"]))
        self.assertEqual(len(build.evidence()), len(self.listed["evidence.toml"]["evidence"]))

    def test_a_correction_that_the_site_does_not_tell(self) -> None:
        del self.listed["faults.toml"]["fault"][0]
        with alone(), self.assertRaisesRegex(build.Unfit, "do not name the same files"):
            build.faults()

    def test_a_correction_is_told_by_the_registry_alone(self) -> None:
        told = {it["id"]: it for it in build.faults()}
        for entry in self.registry["correction"]:
            it = told[entry.get("anchor", entry["id"])]
            self.assertEqual((it["name"], it["where"], it["base"], it["guizo"]), tuple(entry[key] for key in ("title", "part", "base", "here")))
            made_here = f"https://github.com/guizo-lang/guizo/commit/{entry['commit']}"
            self.assertIn(f"[The correction]({entry['from'][0] if entry['from'] else made_here})", it["credit"])
            self.assertRegex(it["date"], r"^2026-\d\d-\d\d$")
            self.assertRegex(it["test"], "^Without the correction .* fails?\\. With it .* pass(es)?\\.$")

    def test_a_correction_that_nothing_shows(self) -> None:
        self.registry["correction"][-1]["id"] = "never-measured"
        with self.assertRaisesRegex(build.Unfit, "no record in guizo/measurements shows the correction never-measured"):
            build.faults()

    def test_two_faults_at_one_address(self) -> None:
        self.registry["correction"][-1]["anchor"] = self.listed["faults.toml"]["fault"][0]["id"]
        with self.assertRaisesRegex(build.Unfit, "the same address on the page"):
            build.faults()

    def test_where_a_fault_is_written_down(self) -> None:
        base = f"https://github.com/anthropics/rattle/blob/{build.BASE_COMMIT}"
        for fault, link in {
            "Fault R9 of upstream's record (a/b-c.md:20), a member of a class.": ("Fault R9 of upstream's record", f"{base}/a/b-c.md?plain=1#L20"),
            "A part of fault E2 of upstream's record (a.md:3).": ("A part of fault E2 of upstream's record", f"{base}/a.md?plain=1#L3"),
            "In the base's own list of known faults: a/b.md, line 7: x.": ("On the base's own list of known faults", f"{base}/a/b.md?plain=1#L7"),
            "In the base's own list of known faults: a/b.md, lines 7 and 9.": ("On the base's own list of known faults", f"{base}/a/b.md?plain=1#L7"),
            "Upstream issue 12: x.": ("Upstream issue 12", "https://github.com/anthropics/rattle/issues/12"),
            "Upstream pull request 13 by x.": ("Upstream pull request 13", "https://github.com/anthropics/rattle/pull/13"),
            "Issue 14 of this repository.": ("Issue 14 of Guizo", "https://github.com/guizo-lang/guizo/issues/14"),
            "In the base's own list of what differs from Rust: a/b.md, line 7 there.": ("On the base's own list of what differs from Rust", f"{base}/a/b.md?plain=1#L7"),
            f"Fault E9 of the record of A Fork (a-fork/rattle {'c' * 40}:a/b.md:8), which x.": ("Fault E9 of the record of A Fork", f"https://github.com/a-fork/rattle/blob/{'c' * 40}/a/b.md?plain=1#L8"),
            f"In the list of A Fork (a-fork/rattle {'c' * 40}:a.md:8) of x.": ("On the list of A Fork", f"https://github.com/a-fork/rattle/blob/{'c' * 40}/a.md?plain=1#L8"),
            f"The commit that corrected it in A Fork (a-fork/rattle {'c' * 40}).": ("The commit that corrected it in A Fork", f"https://github.com/a-fork/rattle/commit/{'c' * 40}"),
        }.items():
            with self.subTest(fault=fault):
                self.assertEqual(build.written_down(fault), link)
        with self.assertRaisesRegex(build.Unfit, "in a form that the site knows: A line is lost"):
            build.written_down("A line is lost.")

    def test_a_fault_that_was_not_corrected(self) -> None:
        self.listed["faults.toml"]["fault"][0]["files"].append("antt/LICENSE")
        with self.assertRaisesRegex(build.Unfit, "do not name the same files"):
            build.faults()

    def test_a_file_that_two_faults_claim(self) -> None:
        first, second = self.listed["faults.toml"]["fault"][:2]
        second["files"].append(first["files"][0])
        with self.assertRaisesRegex(build.Unfit, "names a file twice"):
            build.faults()

    def test_a_fault_that_nothing_shows(self) -> None:
        for key in ("run", "script"):
            self.listed["faults.toml"]["fault"][0].pop(key, None)
        with self.assertRaisesRegex(build.Unfit, "neither the run nor the script"):
            build.faults()

    def test_a_run_without_a_record(self) -> None:
        self.listed["faults.toml"]["fault"][0]["run"] = 12345
        with self.assertRaisesRegex(build.Unfit, "no record of the run 12345"):
            build.faults()

    def test_an_entry_without_runs_has_those_of_its_records(self) -> None:
        kept = {"id": "a", "name": "A", "label": "MEASURED", "text": "It is {{corrections}}, or {{corrections:words}}, of {{version}}."}
        name, record = records.newest(ROOT, "corrections")
        self.listed["evidence.toml"]["evidence"] = [kept | {"records": [{"newest": "corrections"}]}]
        [told] = build.evidence()
        count = f"{len(build.faults()):,}"
        self.assertEqual((told["records"], told["runs"], told["date"]), ([name], [record["run"]["databaseId"]], record["run"]["createdAt"][:10]))
        self.assertEqual(told["text"], f"It is {count}, or {count}, of {build.released()[1]['version']}.")

    def test_an_entry_whose_records_are_not_there(self) -> None:
        for wanted, said in (({"newest": "none"}, "has no record of the kind none"), ("none-run-1.json", "none-run-1.json"), ({"oldest": "corrections"}, "cannot be chosen by oldest")):
            self.listed["evidence.toml"]["evidence"] = [{"id": "lost", "text": "", "records": [wanted]}]
            with self.subTest(wanted), self.assertRaisesRegex(build.Unfit, f"^lost: .*{said}"):
                build.evidence()

    def test_a_record_that_does_not_name_the_run(self) -> None:
        self.listed["evidence.toml"]["evidence"][0]["runs"] = [12345]
        with alone(), self.assertRaisesRegex(build.Unfit, "no record of it names the run 12345"):
            build.evidence()


class Demos(unittest.TestCase):
    """The programs of the first page: their code is the one of the tree, and their mistakes are those of the last run."""

    @classmethod
    def setUpClass(cls) -> None:
        cls.demos = programs.demos()

    def test_the_code_is_the_one_of_the_tree(self) -> None:
        self.assertEqual([it.id for it in self.demos], ["cent", "limit", "save", "message"])
        for demo in self.demos:
            with self.subTest(demo=demo.id):
                rows = re.findall(r'<div class="in-\d+"( data-only="\d")?[^>]*><code>(.*?)</code></div>', programs.listing(demo))
                shown = "\n".join(html.unescape(re.sub(r"</?[bi]>", "", code)) for added, code in rows if not added)
                self.assertIn(shown + "\n", (ROOT / demo.file).read_text(encoding="utf-8"))

    def test_every_mistake_has_its_lines_on_the_page(self) -> None:
        for demo in self.demos:
            text = programs.listing(demo)
            for k, it in enumerate(demo.mistakes, 1):
                with self.subTest(mistake=it.file):
                    diff = (ROOT / it.file).read_text(encoding="utf-8")
                    self.assertEqual(text.count(f'data-only="{k}"'), len(re.findall(r"^\+(?!\+\+ )", diff, re.M)))
                    self.assertEqual(len(re.findall(rf'data-not="[\d ]*{k}[\d ]*"', text)), len(re.findall(r"^-(?!-- )", diff, re.M)))

    def test_a_diff_that_does_not_apply_is_an_error(self) -> None:
        diff = "A mistake: x.\n\n--- a/x\n+++ b/x\n@@ -2,2 +2,2 @@\n b\n-c\n+d\n"
        self.assertEqual(programs.changes(diff, ["a", "", "b", "c", "e"], "x"), (frozenset({4}), {5: ("d",)}))
        for lines in (["a", "b", "x"], []):
            with self.assertRaisesRegex(Unfit, "does not apply"):
                programs.changes(diff, lines, "x")
        with self.assertRaisesRegex(Unfit, "changes nothing"):
            programs.changes("A mistake: x.\n", ["a"], "x")

    def test_a_mistake_that_the_last_run_does_not_have_is_an_error(self) -> None:
        with self.assertRaisesRegex(Unfit, "does not have"):
            programs.refusal(ROOT, "programs", "guizo/programs/time_limit/mistakes/none.diff")
        with self.assertRaisesRegex(Unfit, "is not the mistake"):
            programs.refusal(ROOT, "installments", "guizo/examples/installments/harmless.diff")


class Programs(unittest.TestCase):
    def test_every_program_and_every_mistake_is_told(self) -> None:
        listed = programs.groups()
        named = [it for group in listed for names, _, _ in group.rows for it in names]
        self.assertEqual(sorted(named), sorted(it.parent.parent.name for it in ROOT.glob("guizo/programs/*/src/main.rt")))
        # No program here uses the library for version numbers, so its mistakes are not on the page.
        told = [it for it in records.newest(ROOT, "programs")[1]["mistakes"] if not it["file"].startswith("guizo/programs/versions/")]
        self.assertEqual(sum(it.refused for it in listed), len(told))

    def test_every_everyday_program_has_the_name_of_who_wrote_it(self) -> None:
        listed, _ = everyday.read(ROOT)
        page = programs.by_everyone()
        self.assertEqual(page.count("<li "), len(listed))
        for it in listed:
            self.assertIn(f'">{it.by}</a></p><h2><code>{it.name}</code>', page)

    def test_an_everyday_program_that_cannot_be_read_is_an_error(self) -> None:
        with tempfile.TemporaryDirectory() as place:
            Path(place, "guizo/everyday/empty").mkdir(parents=True)
            with self.assertRaisesRegex(Unfit, "main.rs is missing"):
                programs.by_everyone(Path(place))

    def test_the_examples_have_the_code_and_every_mistake(self) -> None:
        told = programs.texts()
        for demo in programs.demos():
            text = told[f"{demo.id}.txt"]
            self.assertIn("\n".join(demo.lines), text)
            for it in demo.mistakes:
                self.assertIn(it.said, text)


class Changes(unittest.TestCase):
    def test_every_line_of_the_changelog_is_on_the_page(self) -> None:
        text = changes.lists.changelog(ROOT)
        page = changes.page()
        self.assertEqual(page.count("<li>"), len(re.findall(r"^ *- ", text, re.M)))
        self.assertEqual(page.count("<article"), len(re.findall(r"^## ", text, re.M)))
        self.assertEqual((page.count("<ul>"), page.count("<li>")), (page.count("</ul>"), page.count("</li>")))

    def test_a_line_of_another_kind_is_an_error(self) -> None:
        with tempfile.TemporaryDirectory() as place:
            for line in ("```sh", "| a | b |", "#### Deeper", "    - too far in"):
                Path(place, "CHANGELOG.md").write_text(f"# Changelog\n\n## Unreleased\n\n{line}\n", encoding="utf-8")
                with self.subTest(line=line), self.assertRaises(Unfit):
                    changes.page(Path(place))

    def test_a_link_of_the_tree_goes_to_the_forge(self) -> None:
        self.assertEqual(changes.addressed("[a](guizo/x.md#b) <https://a.org/>"), f"[a]({build.FORGE}/blob/main/guizo/x.md#b) [https://a.org/](https://a.org/)")
        self.assertEqual(changes.addressed("[a](../tools/x.py) [b](y)", "guizo/programs"), f"[a]({build.FORGE}/blob/main/guizo/tools/x.py) [b]({build.FORGE}/tree/main/guizo/programs/y)")


class Patch(unittest.TestCase):
    """The checker of the site is built from a copy of antt/ with a patch. When a correction changes a
    line that the patch holds on to, this says so here, and not only in the workflow of the site, which
    no merge waits for."""

    @unittest.skipUnless(shutil.which("patch"), "there is no `patch` on this machine")
    def test_it_applies_to_the_checker_as_it_is(self) -> None:
        patch = (SITE / "checker/antt-wasm32.patch").read_bytes().replace(b"\r\n", b"\n")
        names = re.findall(r"^diff --git a/(\S+) b/\S+$", patch.decode(), re.M)
        self.assertGreater(len(names), 10)
        with tempfile.TemporaryDirectory() as temporary:
            for name in names:
                if (ROOT / name).is_file():
                    place = Path(temporary) / name
                    place.parent.mkdir(parents=True, exist_ok=True)
                    place.write_bytes((ROOT / name).read_bytes().replace(b"\r\n", b"\n"))
            done = subprocess.run(
                ["patch", "-d", temporary, "-p1", "--fuzz=0", "--dry-run", "--binary"],
                input=patch, capture_output=True, check=False,
            )
        self.assertEqual(done.returncode, 0, (done.stdout + done.stderr).decode(errors="replace"))


class Text(unittest.TestCase):
    def test_code_links_and_apostrophes(self) -> None:
        self.assertEqual(build.prose("The base's `a < b's` is <so>"), "The base\u2019s <code>a &lt; b&#x27;s</code> is &lt;so&gt;")
        self.assertEqual(build.prose("See [x & y](https://example.org/a)."), 'See <a href="https://example.org/a">x &amp; y</a>.')

    def test_numbers_and_days(self) -> None:
        self.assertEqual([build.in_words(it) for it in (0, 9, 20, 21, 4471)], ["zero", "nine", "twenty", "21", "4,471"])
        self.assertEqual(build.day("2026-12-03"), "3 December 2026")

    def test_the_keywords_are_marked_and_nothing_is_lost(self) -> None:
        code = "mod «package» where\n  use package.std.Nat use zero -- <mod>\n"
        painted = build.painted(code, "antt")
        self.assertEqual(painted, "<b>mod</b> «package» <b>where</b>\n  <b>use</b> package.std.Nat <b>use</b> zero <i>-- &lt;mod&gt;</i>\n")
        self.assertEqual(html.unescape(re.sub(r"</?[bi]>", "", painted)), code)

    def test_a_name_without_a_value_is_an_error(self) -> None:
        with self.assertRaisesRegex(build.Unfit, "home.html asks for count"):
            build.fill("{{count}}", {}, "home.html")
        with self.assertRaisesRegex(build.Unfit, "home.html asks for count:words"):
            build.fill("{{count:words}}", {"count": "9"}, "home.html")
        self.assertEqual(build.fill("{{count}} or {{count:words}}", {"count": "9", "count:words": "nine"}, "home.html"), "9 or nine")

    def test_the_command_does_not_write_into_a_folder_that_is_there(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            with redirect_stderr(io.StringIO()) as said, self.assertRaises(SystemExit):
                build.main([folder, "--checkers", folder, "--answers", folder])
            self.assertIn("is there already", said.getvalue())
            self.assertEqual(list(Path(folder).iterdir()), [])


if __name__ == "__main__":
    unittest.main()
