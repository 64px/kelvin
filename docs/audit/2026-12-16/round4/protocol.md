# A balanced comparison with a previous version

This protocol was written before the draw. It covers 28 matched assignments on seven kinds of electronics work. A separate version comparison shares 14 of the assignments. The primary question is whether an agent can produce a correct result with less total model usage. The stretch goal is a quarter of the KiCad total on assignments that both finish correctly.

## What the sample can show

Seven separate authors each prepare five original cases for one workflow. The workflows are design, routing, review, project setup, library creation, fabrication checks and simulation. Each author receives a fresh context, the case format, access to the relevant grader and instructions to avoid product implementations, prior tasks and answers. They may use the KiCad stock data and the frozen grading program to test their cases. They return counts and validation status. The developers do not read the new prompts, files or solutions while preparing the evaluated build.

This is a deliberately constructed sample of gradable engineering tasks. Randomization covers selection within each group, the order of tasks, the order of tools, and the assignments for the previous version. The seven authors use the same model family as the solvers. The available graders, the use of stock libraries, the author instructions, the sandbox and the time allowance all limit generalization to other engineering work.

## Draw and isolation

1. Freeze the Kelvin and grading binaries before reading the private pool. Record the pool hash and all 35 case hashes. Verify that no task repeats a grading expectation in the prior exclusion list. The list covers 160 previous job records and 102 reserved cases, including 18 from the previous independent pool. This detects exact reuse and cannot rule out conceptual similarity.
2. Shuffle each pool with the operating system random generator. Draw four of five without replacement. Shuffle the combined list. For each workflow, run Kelvin first on two assignments and KiCad first on two. Never discard a draw because of its results.
3. Draw one assignment of each order per workflow for a third run using the December 13 Kelvin source at commit `12f23811626b3e11afa978a9d8508f4f78cd5993`. Put the older build before one pair and after the other by a separate random draw. Use the same prompt, files, model, grader and permissions for both Kelvin builds. Each ships its own tools, descriptions and installed guide. This measures their combined effect. It cannot isolate any particular code change.
4. Freeze the plan, launcher, agent executable, tools, guide and prompt fingerprints and both build hashes. Check 70 dry launches before spending. Use one fresh Claude Sonnet 5.5 session per attempt with the same USD 6 ceiling and 1,800-second limit. Every session gets the same five restricted host tools and the installed guide for its toolchain. Kelvin also gets the four default MCP tools. The KiCad sessions get KiCad's own command line and stock libraries. Each session has a private work folder. Deny outside writes, other workspaces, network access by tools and signals to processes outside the sandbox.
5. Run once per selected case and tool. Record every attempt, including timeouts, safety stops, refusals and failures. No replacement tasks, retries or changes to the frozen programs. If infrastructure stops the run, report the interruption and any missing pairs. Never substitute a rerun for an observation.

## Scoring fixed before launch

Report the ordinary pass and strict pass counts, including all attempts. Check the initial grade against its stored copy. Show any subsequent grading correction separately. Include total recorded usage and a count of incomplete provider receipts. Never count an incomplete answer as an efficiency win for being cheap.

For each comparison, the primary efficiency set consists of pairs where both pass the strict grader and both have complete final receipts. Sum input, cache creation, cache reads and output once, including auxiliary models. Divide Kelvin's total by the comparator's total on exactly these pairs. Also show the median of individual ratios, the count of lower totals, the number at or below one quarter, and results by workflow. Keep failures and partial counts in a separate all-assignment view. Report response count, tool calls and errors, cost, output tokens and elapsed time independently. Elapsed time here includes network and model latency. The quiet-machine runtime benchmark is separate.

For robustness, show how the ratio changes on leaving out each workflow and use an exact two-sided paired sign test for wins and losses, excluding ties. Report uncertainty and sample size even if the aggregate meets the goal. A few expensive tasks can dominate the sum. The results describe these runs only.

The shared launcher is `tools/ax/paired.py`. The original audits in `round3` validate the 56 main trials. A second check verifies the draw, the schedule and each earlier-build receipt against the matching current-build case. Raw prompts, inputs, answers and transcripts stay outside the repository.

## Additional checks on design quality

Before the draw, a case author found that a hand-written package can meet the grader's structural checks. The grader tests for drawn features, drill hits and table coverage. It cannot establish that every submitted plot came from the final saved board. A reference that passes that check demonstrates the grader accepts a solution. It gives no manufacturing assurance.

Keep the original grades. For every design attempt in all three arms, make a separate private copy and ask KiCad to check the saved board both before and after a refill. Compare the submitted copper, outline and drill geometry with fresh KiCad exports of the board. Use the same raster pitch of 5 µm for both sides and the existing 0.5 µm drill tolerance. Report missing work, files that cannot be compared, settings differences and geometric discrepancies separately. A match at this resolution does not establish electrical function or manufacturability. This check cannot select or remove trials from the token comparison.
