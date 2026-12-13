# U3b Glossary check
Lane: [Kelvin U3 · platform keys, errors and glossary](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A46d6f9cb-dcf5-4c0c-bd60-5a16542223f6)   Model: Astra 6.3 High   Branch: t3/kelvin-0-2-u3c-u3d-u3b   Commits: 4a1c3bb72
Files changed: 8. Largest by lines changed are xtask/src/words.rs (279), xtask/checks/words.txt (95), xtask/src/theme_scan.rs (28), docs/polish/glossary.md (12), xtask/src/dup_fn.rs (6).
Steps done: 1–6 in the repository.   Steps not done: No tracked gate script was found for step 4. The dispatch and the gate lists in docs/briefs/lanes.md and EXECUTION.md include words.
Anchors that had moved or were gone: W4B also exposes say and say_with_action. The modifier budget moved here from U3d.
Lane run deferred to the group results below.
Source evidence: An independent source pass generated 95 distinct entries from this checkout, including 50 identifiers, 39 raw errors, 4 modifier literals, 1 spelling and 1 “Please”. Rustfmt parsed the changed files and git diff --check passed. The Rust gate count is unverified.
Tests added: visible_literals_report_the_glossary_rule_and_source_line pins the exact rules and lines. an_exception_cannot_hide_a_different_literal_or_outlive_its_match pins diagnostics for a stale exception and a new hit. Seen failing in the U-2 mutation run.
Batch checks: Run xtask tests filtered to words::tests. Remove the ellipsis rule and then bypass stale-entry detection separately, see the corresponding test fail, and restore.
Batch gate: Run xtask words on the integration tree. Check for 0 problems and confirm the count. In a throwaway change add text("Output directory") to a scanned source and verify file, line and rule. Remove the change and rerun.
Scenes rendered and judged: none required.
Deviations from the package: Reused the dup-fn literal reader and made its nested comment scan safe for UTF-8. The glossary follows the merged “Open Folder in Finder” and “Open Folder in File Explorer” labels.
Unsure about: The source scan recognizes err, error and e by spelling. It cannot infer types or inspect runtime text. Some helper calls accept internal keys. Reconcile stale entries from other lanes and add words to any external gate runner.

PC d1b2a377f. Removing the ellipsis rule failed visible_literals_report. Bypassing the stale entry check failed an_exception_cannot. Both restored tests passed. The gate rejected “Output directory” at crates/app/src/shell/net_name.rs line 1 as a term violation. Restored words reported 95 allowed and 0 problems.

Merging U1d removed two library option literals. The router moved its existing error conversion from tools/route/autoroute.rs to tools/autoroute_panel.rs. 4f5238de2 removed the two stale entries and followed the remaining call. The glossary list shrinks to 93.

Final words on 73dea5eb1 passed with 93 allowed and 0 problems.

U-2 accepts this package in batch 3.
