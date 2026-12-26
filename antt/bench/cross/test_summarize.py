#!/usr/bin/env python3
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

"""Regression tests for the benchmark summary's baseline handling."""

import contextlib
import io
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import summarize


class SummaryTests(unittest.TestCase):
    def summary(self, rows):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "runs.tsv"
            lines = ["system\tcase\trep\twall_s\tuser_s\tsys_s\tmaxrss_kb\texit\tload1\tdetail"]
            lines.extend(
                f"antt\t{case}\t1\t{wall}\t0\t0\t2048\t{code}\t0\tresult"
                for case, wall, code in rows
            )
            path.write_text("\n".join(lines) + "\n", encoding="utf-8")
            output = io.StringIO()
            with patch.object(sys, "argv", ["summarize.py", str(path)]):
                with contextlib.redirect_stdout(output):
                    summarize.main()
            return output.getvalue()

    def test_failed_baseline(self):
        output = self.summary([("base", 0.5, 1), ("big", 2.0, 0)])
        self.assertIn("| base | failed (exit 1) |", output)
        self.assertIn("| big | no baseline [2.00–2.00] n=1 |", output)
        self.assertIn("| big | 2 |", output)  # RSS does not depend on the baseline.

    def test_missing_baseline(self):
        output = self.summary([("big", 2.0, 0)])
        self.assertIn("| big | no baseline [2.00–2.00] n=1 |", output)

    def test_successful_and_zero_baselines(self):
        for baseline in (0.5, 0.0):
            with self.subTest(baseline=baseline):
                output = self.summary([("base", baseline, 0), ("big", 2.0, 0)])
                self.assertIn(f"| big | {2.0 - baseline:.3f} [2.00–2.00] n=1 |", output)
                self.assertIn(f"| base | {baseline:.3f}", output)

    def test_partially_failed_baseline_uses_successful_runs(self):
        output = self.summary([("base", 0.5, 0), ("base", 9.0, 1), ("big", 2.0, 0)])
        self.assertIn("| big | 1.500 [2.00–2.00] n=1 |", output)

    def test_prefixed_cases_require_their_own_baseline(self):
        for baseline_rows in ([], [("antt_base", 0.5, 124)]):
            with self.subTest(baseline_rows=baseline_rows):
                output = self.summary([("base", 0.25, 0)] + baseline_rows + [("antt_nf_1000", 2.0, 0)])
                self.assertIn("| antt_nf_1000 | no baseline [2.00–2.00] n=1 |", output)

    def test_case_failures_remain_visible(self):
        output = self.summary([("big", 2.0, 0), ("big", 9.0, 124), ("failed", 1.0, 1)])
        self.assertIn("| big | no baseline [2.00–2.00] n=1 (1× timeout) |", output)
        self.assertIn("| failed | failed (exit 1) |", output)


if __name__ == "__main__":
    unittest.main()
