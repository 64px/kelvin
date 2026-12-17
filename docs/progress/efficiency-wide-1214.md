# Agent review and evidence retrieval, 14 December 2026

The [last four pairs](finish-pilot-1214.md) passed on both sides. Design review accounted for 18 of Kelvin’s 19 extra calls. The session asked for DRC three times. It also made five render requests and had to correct a document lookup and a side argument. Each extra turn carried earlier replies forward.

## What changed in the local build

- `return kelvin.inspect()` combines the project summary, live DRC with all track errors, schematic parity where available, ERC and board review. It shows measured examples, unchecked areas and the scope of each check. Zones use the existing fill. A review can still need a refill or inspection of the geometry.
- `return kelvin.brief(summary, details)` works for arbitrary scripts. In the same project, use the returned ID in `do {job:"r1", select:"/parts/0"}` to read a specific value. Pointers address the original snapshot. A later edit needs a new check. A session keeps eight results. Brief details over 256 KiB are explicitly omitted. Ordinary results keep their existing retention limit.
- `items` can infer a document from a unique ID or an editor-specific item kind. Ambiguous IDs require a document. `kelvin.properties("C1")` resolves the part before checking read access.
- `render` accepts front and back for a board. Both views use the same coordinates, looking from the front. The before-and-after strip honors `size`. The default strip stays at 1,000 pixels.
- `kelvin.fab.check({folder:"fab",compact:true})` lists flagged files and summarizes the rest. Both modes check truncation, reader errors, skipped files, missing outlines, used technical layers and drill sizes. A deliberately partial set may fail. Check board preflight, folder and ZIP status separately.
- The installed skill opens with common operations. Full examples live in `kelvin-workflows.md` alongside the type reference. The installer checks for changed content, preserves previous guides and supports repeat installation.

## Evidence

The previous executable refused the board side and the project-wide board text query on the mixer. It interpreted C1 as a hexadecimal ID. The [offline replay](../audit/2026-12-14/inspection.py) uses scratch copies. The benchmark tasks, paid agents and grader are unchanged.

I inspected the two mixer pictures at 476 × 480 px. The board outline and through holes align. The back shows the four channels and their traces. Use a crop for pad labels. The saved pictures are in `~/kelvin-build/release-exec/efficiency-wide/wide-front.png` and `wide-back.png`.

The Windows integration run passed 44 installed-guide checks, 34 library checks, 32 parts and setup checks and 24 finishing checks. The finishing fixture retained 237 original copper items and its keepout. Five local connections were added. J1.A12 remained blocked and the result reported it. The test verified 14 BOM groups and 17 package files and refused a substituted BOM.

The mixer, PIC programmer and StickHub replays checked file hashes, read a single result from each snapshot, refused an unknown path and retrieved one part without repeating a 36 KB unrelated value. The final mixer summary occupied 3,812 bytes, including live parity, 28 board errors and four schematic errors. The first clearance finding took another 552 bytes. A separate read of the width violation identified the 0.05 mm track and its 0.30 mm minimum. The design review still requires judgment.

On the damaged video package the final standard reply used 6,280 bytes and the compact reply used 471. Both flagged the empty back silkscreen. The installed guide entry shrank from 21,438 bytes to 2,820. Reading the entire companion file still incurs its full cost. Byte counts include text formatting and can vary with timing metadata.

The full agent-interface library suite passed 156 tests with one release-only ray tracing test ignored before the final sizing and lookup changes. With those changes the targeted run passed 18 agent-interface, 20 engine and 26 plugin tests. Intentionally disabling related behaviors caused 19 failures including the 480 px request returning a 1,000 px image. These counts overlap. The Windows workspace check passed with warnings, including future compatibility warnings for nom 3.2.1 and quick-xml 0.22.0.

The hidden-silkscreen test needed a separate run. Disabling the visible-text filter together with layer identification masked the defect. Removing only the visibility guard failed the test. Restoring the guard passed it.

I shortened the instructions shared by all jobs after finding the first draft increased the baseline. The previous tool list and instructions used 4,473 and 2,083 bytes. The new ones use 4,467 and 2,065. Most of the measured reduction comes when an agent opens the guide or requests a compact report.

## Final Windows checks, 15 December

The legacy save test exposed a regression. After a refusal, a repeated rule change could point to a retrieval tool the client lacked. Both legacy interfaces now return the complete list on every refusal and still require approval. The same test failed before the fix and passed afterward. The final run passed 50 agent-interface tests and nine CLI tests. The locked workspace check covered all targets.

The [offline workflow runner](../audit/2026-12-14/workflows.py) passed 108 checks across 18 scenarios with zero failures. All 12 paraphrases ranked the intended operation first. Three cases remain outside this run.

- Publication during disk exhaustion or a concurrent discard.
- The number of internal engine passes per verification request, which MCP does not expose.
- Variant and selection behavior, which the StickHub fixture and headless session cannot exercise together.

The final run passed all ten source and agent-text checks. All 24 finishing checks passed again, including rejection of stale approval, a short circuit, unsaved delivery and a substituted BOM. The inspection replay passed on all three designs and the damaged fabrication folder.

The build is local to the Windows test seat. No new paid comparison ran. Smaller replies and successful scripted workflows do not establish how many calls a model will choose to make.
