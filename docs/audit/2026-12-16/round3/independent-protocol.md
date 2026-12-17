# Frozen comparison with independently authored hardware tasks

17 December 2026. Written after both sets of 32 dry launches and before starting the first paid trial on this plan.

## What the test can answer

Can a Sonnet 5.5 agent complete the same work with Kelvin at or below a quarter of the token use of a Sonnet 5.5 agent with KiCad and its guide, without giving up correctness? This comparison measures the whole tool and guide experience. It does not isolate the effect of a particular code change.

Four independent task authors supplied 18 cases. All four designs, both routing, both review, both fabrication and both setup cases enter the comparison. Two of three library cases and two of three simulations are drawn without replacement with the operating system's random generator. All seven families appear. The mix gives more weight to design. It is a deliberate challenge set, not a random sample of production work. A task author disclosed some fault categories to the coordinator at 08:11:48 GMT. The Kelvin and grader binaries had finished building at 08:10:01 and 08:10:53. No later edits enter the run. Fresh agents receive only the brief, their own tools and the matching guide. They receive no task author notes, reference solutions or coordinator conversation.

The launcher excludes previously recorded seeds and exact grading expectations from 128 earlier job records and 84 reserved cases. It checks that each pair has the same starting bytes, task requirements and grading reference. It shuffles pair order and balances which agent goes first within each family. Both agents receive the same five sandboxed host tools. Kelvin also exposes its four default MCP tools. Each agent has a separate working directory and copied stock tables. The model is claude-sonnet-5-5, with a USD 6 limit and 1,800 seconds per trial. No participant can write to the other workspace or read its answer.

## Reporting rules

Count the initial result of each of all 32 trials, including failures and overruns. Sum all input, cache creation, cache reads and output reported by the provider, including auxiliary calls. Report the aggregate token ratio, median paired ratio, strict pass count and per-family outcomes. Compare token wins and quarter-target wins separately on pairs where both passed the strict check. Keep the initial score even if a grader problem calls for a second analysis. A cheaper failed task cannot win a pair. If a technical failure prevents completing the comparison, retain the partial records and report the failure. Time includes remote model latency. It is separate from the quiet-machine speed suite.

Read the frozen scores with `sweeps/score.py` and reconcile them using `round3/audit_pairs.py`. Keep raw inputs, answers, prompts and provider transcripts private.

| SHA-256 | Artifact |
| --- | --- |
| `f8ae95962e2772963b97d72023b02fa72d332c089df0f1d6301aedfc790eabdf` | Complete plan, including frozen per-trial guide and prompt hashes |
| `0c72faf75c340168e68953be9f6f2a46c96ad0a3aa918271bd931142a2f231eb` | Pool of 18 input folders, specs and private review baselines |
| `a4a8de276cfa72810da13f9ea592b2a884ac3a3f4073a9c9fd68760e0377b1f6` | Source lock including private references and exclusion inventory |
| `c57fec68957895e24167f697092876c42556b966b3859fdadf64557bd07a9917` | Kelvin, macOS perf |
| `e3ef5297161e41e7a9829e88d76053bffddc7ca37458c732d2231274be5a2867` | Grader and launcher, macOS perf |
