#!/usr/bin/env python3
import contextlib
import io
import json
import tempfile
import unittest
from pathlib import Path

import context_cost


def record(arm, seed=7, cost=0.5, scale=1, **changes):
    turns = [{"input": 1 * scale, "cache_write": 20 * scale, "cache_read": 0, "output": 2 * scale},
             {"input": 2 * scale, "cache_write": 0, "cache_read": 100 * scale, "output": 3 * scale}]
    made = {"arm": arm, "family": "route", "variant": "sealed", "seed": seed, "repeat": 0,
            "model": "m", "claude_code": "1", "started_unix": 1000,
            "tokens": {"input": 10 * scale, "cache_write": 20 * scale, "cache_read": 100 * scale,
                       "output": 5 * scale, "total": 135 * scale},
            "cost_usd": cost, "cost_estimated": False, "turns_usage": turns,
            "tool_calls": {"total": 3, "by_tool": {"find": 2, "do": 1}}, "grade": {"pass": True}}
    made.update(changes)
    return made


def runs(*records):
    return [context_cost.parse_run(item) for item in records]


class Traffic(unittest.TestCase):
    def test_each_call_rereads_all_earlier_traffic(self):
        got = context_cost.traffic([{"request_bytes": 1, "reply_bytes": 10},
                                    {"request_bytes": 2, "reply_bytes": 20},
                                    {"request_bytes": 4, "reply_bytes": 40}])
        self.assertEqual(got["new_bytes"], 77)
        self.assertEqual(got["repeated_request_bytes"], 1 + 3)
        self.assertEqual(got["repeated_reply_bytes"], 10 + 30)
        self.assertEqual(got["repeated_bytes"], 44)
        self.assertEqual(got["cumulative_bytes"], 121)
        self.assertEqual(got["largest_reply_bytes"], 40)
        self.assertEqual(got["estimated"]["cumulative_tokens"], 30)

    def test_a_missing_or_negative_size_is_refused(self):
        for bad in ({"request_bytes": 1}, {"request_bytes": 1, "reply_bytes": -1},
                    {"request_bytes": True, "reply_bytes": 1}):
            with self.assertRaises(ValueError):
                context_cost.traffic([bad])


class Usage(unittest.TestCase):
    def test_per_response_usage_is_not_added_to_the_session_total(self):
        group, = context_cost.aggregate(runs(record("kelvin")))
        self.assertEqual(group["tokens"], {"input": 10, "cache_creation": 20, "cache_read": 100,
                                           "output": 5, "total": 135})
        self.assertEqual(group["peak_context_tokens"], 102)
        self.assertEqual(group["calls_by_name"], {"find": 2, "do": 1})

    def test_a_copied_record_counts_once_and_a_second_real_run_counts_twice(self):
        with tempfile.TemporaryDirectory() as folder:
            for name, item in (("a", record("kelvin")), ("results", record("kelvin", grade={"pass": False})),
                               ("b", record("kelvin", started_unix=2000))):
                (Path(folder) / name).mkdir()
                (Path(folder) / name / "run.json").write_text(json.dumps(item))
            loaded, unreadable, duplicates = context_cost.load([folder])
        group, = context_cost.aggregate(loaded)
        self.assertEqual((duplicates, unreadable, group["runs"], group["tokens"]["total"]), (1, [], 2, 270))
        self.assertEqual(group["graded"], 1)

    def test_an_unknown_number_stays_unknown_in_the_total(self):
        missing = record("kelvin", repeat=1)
        del missing["tool_calls"], missing["tokens"]["output"]
        group, = context_cost.aggregate(runs(record("kelvin"), missing))
        self.assertIsNone(group["tool_calls"])
        self.assertIsNone(group["tokens"]["output"])
        self.assertIsNone(group["tokens"]["total"])
        self.assertEqual(group["tokens"]["input"], 20)

    def test_bench_ax_records_group_by_task(self):
        ax = record("kicad", task=4)
        del ax["family"], ax["variant"], ax["seed"]
        group, = context_cost.aggregate(runs(ax))
        self.assertEqual((group["family"], group["task"]), ("bench-ax", "task-4"))


class Comparison(unittest.TestCase):
    def test_pairs_give_the_ratio_of_candidate_to_baseline(self):
        got = context_cost.compare(runs(record("kicad", cost=1.0, scale=4), record("kelvin", cost=0.25)),
                                   "kicad", "kelvin")
        self.assertTrue(got["overall"]["comparable"])
        self.assertEqual(got["overall"]["metrics"]["total"], {"baseline": 540, "candidate": 135, "ratio": 0.25})
        self.assertEqual(got["overall"]["metrics"]["cost_usd"]["ratio"], 0.25)

    def test_bad_data_withholds_every_overall_figure(self):
        good = [record("kicad", seed=1), record("kelvin", seed=1)]
        cases = {
            "need exactly 1": [record("kicad")],
            "2 kelvin runs": [record("kicad"), record("kelvin"), record("kelvin", started_unix=2)],
            "estimated": [record("kicad"), record("kelvin", cost_estimated=True)],
            "missing or zero cost": [record("kicad"), record("kelvin", cost=0.0)],
            "sum of its parts": [record("kicad"), record("kelvin", tokens={**record("x")["tokens"], "total": 270})],
            "exceeds the session total": [record("kicad"),
                                          record("kelvin", turns_usage=[{"cache_read": 101}])],
            "add up": [record("kicad"), record("kelvin", tool_calls={"total": 9, "by_tool": {"do": 1}})],
            "model differs": [record("kicad"), record("kelvin", model="other")],
            "claude_code differs": [record("kicad"), record("kelvin", claude_code=None)],
            "setup or attach": [record("kicad"), record("kelvin", stop="attach_error")],
        }
        for reason, bad in cases.items():
            with self.subTest(reason):
                got = context_cost.compare(runs(*good, *bad), "kicad", "kelvin")
                self.assertFalse(got["overall"]["comparable"])
                self.assertNotIn("metrics", got["overall"])
                rejected, = [task for task in got["tasks"] if not task["comparable"]]
                self.assertNotIn("metrics", rejected)
                self.assertIn(reason, " ".join(rejected["reasons"]))

    def test_an_unreadable_record_blocks_the_overall_figures_and_the_exit_code(self):
        with tempfile.TemporaryDirectory() as folder:
            for name, text in (("a", json.dumps(record("kicad"))), ("b", json.dumps(record("kelvin"))),
                               ("c", "{\"arm\":")):
                (Path(folder) / name).mkdir()
                (Path(folder) / name / "run.json").write_text(text)
            output = io.StringIO()
            with contextlib.redirect_stdout(output):
                code = context_cost.main([folder, "--baseline", "kicad", "--candidate", "kelvin"])
        report = json.loads(output.getvalue())
        self.assertEqual(code, 2)
        self.assertEqual(len(report["unreadable"]), 1)
        self.assertNotIn("metrics", report["comparison"]["overall"])


if __name__ == "__main__":
    unittest.main()
