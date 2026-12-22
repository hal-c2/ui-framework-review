#!/usr/bin/env python3
"""What aggregate3.py keeps of a pass measured again (EARLIER_RESULTS, EARLIER_WHY).

    python3 harness/test_aggregate3.py

Each test runs a copy of the script in a temporary repository of its own, with a two-step session
and made-up reports, so neither this repository's results nor its caveats decide the outcome.
"""
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

SCRIPT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "aggregate3.py")
SESSION = {"steps": [{"name": "open"}, {"name": "down", "repeat": 2}]}


def write(path, value):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        json.dump(value, f)


def earlier_pass(date, load):
    """A pass as an earlier RESULTS.json holds it."""
    return {"label": "made up", "meta": {"date": date}, "load": {"min": load, "max": load, "loaded": False},
            "runtimes": {"app": {"session": {"runs": 1, "load_average": {"values": [load]}}}}}


class EarlierRuns(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.repo = os.path.join(tmp.name, "repo")
        self.results = os.path.join(tmp.name, "results")
        self.out = os.path.join(tmp.name, "out")
        self.earlier = os.path.join(tmp.name, "earlier.json")
        write(os.path.join(self.repo, "harness", "session.json"), SESSION)
        shutil.copy(SCRIPT, os.path.join(self.repo, "harness"))

    def measured(self, name, load):
        run = {"runtime": "app", "outcome": "Ok", "load_average": load}
        write(os.path.join(self.results, f"like-{name}", "session", "round-1", "report.json"),
              {"date": "2026-03-03", "runs": [run]})

    def aggregate(self, **env):
        # The caller's own settings of these would change what the script does.
        clean = {k: v for k, v in os.environ.items()
                 if k not in ("RESULTS", "FROM_RESULTS", "EARLIER_RESULTS", "EARLIER_WHY")}
        return subprocess.run([sys.executable, os.path.join(self.repo, "harness", "aggregate3.py"), self.results, self.out],
                              env={**clean, **env}, capture_output=True, text=True)

    def native(self, **env):
        ran = self.aggregate(**env)
        self.assertEqual(ran.returncode, 0, ran.stderr)
        with open(os.path.join(self.out, "RESULTS.json")) as f:
            return json.load(f)["native"]

    def test_a_pass_measured_again_adds_to_the_runs_the_earlier_file_already_kept(self):
        first = {"why": "the first rerun", **earlier_pass("2026-01-01", 1.0)}
        second = earlier_pass("2026-02-02", 2.0)
        write(self.earlier, {"native": {"sw-4": {**second, "earlier_runs": [first]}}})
        self.measured("sw-4", 3.0)

        sw4 = self.native(EARLIER_RESULTS=self.earlier, EARLIER_WHY="the second rerun")["sw-4"]

        self.assertEqual(sw4["load"]["min"], 3.0)
        # Oldest first, and the pass the earlier file held is one flat entry: not nested, and without
        # the label every run of the pass shares.
        self.assertEqual(sw4["earlier_runs"], [
            first, {"why": "the second rerun", **{k: second[k] for k in ("meta", "load", "runtimes")}}])
        with open(os.path.join(self.out, "results-tables.md")) as f:
            tables = f.read()
        for i, (date, load, why) in enumerate([("2026-01-01", "1.0", "the first rerun"), ("2026-02-02", "2.0", "the second rerun")]):
            self.assertIn(f"({date}, load average {load}-{load}) is kept in RESULTS.json under"
                          f" `native.sw-4.earlier_runs[{i}]`.** {why}", tables)

    def test_only_a_pass_both_files_ran_keeps_an_earlier_run(self):
        write(self.earlier, {"native": {"gpu": {**earlier_pass("2026-01-01", 1.0), "not_recorded": {"why": "no GPU"}},
                                        "sw-own": earlier_pass("2026-01-01", 1.0)}})
        self.measured("gpu", 3.0)
        self.measured("sw-4", 3.0)

        native = self.native(EARLIER_RESULTS=self.earlier, EARLIER_WHY="a rerun")

        self.assertEqual(sorted(native), ["gpu", "sw-4"])
        self.assertNotIn("earlier_runs", native["gpu"])
        self.assertNotIn("earlier_runs", native["sw-4"])

    def test_an_earlier_file_without_a_reason_is_refused_and_nothing_is_written(self):
        write(self.earlier, {"native": {"sw-4": earlier_pass("2026-01-01", 1.0)}})
        self.measured("sw-4", 3.0)
        for name, why in (("unset", {}), ("empty", {"EARLIER_WHY": ""})):
            with self.subTest(name):
                ran = self.aggregate(EARLIER_RESULTS=self.earlier, **why)
                self.assertEqual(ran.returncode, 1)
                self.assertEqual(ran.stderr.strip(), "aggregate3: EARLIER_RESULTS needs EARLIER_WHY")
                self.assertFalse(os.path.exists(self.out))


if __name__ == "__main__":
    unittest.main()
