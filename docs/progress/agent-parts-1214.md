# Part libraries and board setup, 14 December 2026

The work is on the local `v02` checkout. Six Sonnet 5.5 High tasks covered package geometry, drawing previews, manufacturing setup, shared impedance profiles, search and context accounting. Integration added paired part creation and registration, ordered pins, the standalone setup request, class preservation and end-to-end checks.

## Part libraries

`kelvin.lib.create` accepts a package and the electrical pins. Use dimensions from the datasheet in mm. Supply every pin number when the pin list follows a different order from the lands. If all numbers are omitted, the order follows populated pads, with the exposed pad last. A mixture is refused. A connector counts across each row from the top left. The BGA example skips B2. The generated drawing includes fabrication geometry, a courtyard and silkscreen.

With an existing library, save through the usual checked edit. On a new project use `register:true` to write a verified pair and the library tables immediately. Run it with `preview:true` first to get a picture without writing. A clean generated pair verifies the symbol and footprint against each other. The person choosing the package still needs to check pitch, pin one, polarity, pad sizes and electrical assignments against the datasheet.

## Setup

Standalone MCP accepts a setup patch in `do`. Start with a clean design. The request can specify a board-house stack, create a class and solve its width in the same edit. A target alone uses the current stack. The reply names the profile, widths, assumptions about planes and any overriding class width. These widths depend on actual materials, reference planes and copper. Confirm the stack with the manufacturer.

With `save:true`, Kelvin compares the rule changes made by the isolated setup call with the full disk-to-live changes from verification. It can save a matching, complete change without another approval call. A script cannot submit this internal comparison. A class-list replacement still follows review. Stale files, unrelated drafts, incomplete coverage and new errors retain the normal save checks. In the attached app or inside a script use `kelvin.setup` with normal review.

Adding a net class used to reset an existing class with priority 19 to 0. The patch keeps the raw values of untouched fields, including unknown metadata, via gap, precision, class order and assignments. The new class follows at 20. A shared profile cannot silently acquire different widths or gaps. The setup helper refuses a profile with manual delay settings. The lower-level solver preserves via delays on an explicit re-solve.

## Measurements

Use the [offline runner](../audit/2026-12-14/README.md#library-packages-setup-and-context-accounting). Both comparisons use the same Kelvin binary on Windows and fresh project directories. The setup control uses a script followed by exact rule approval. The extra refusal experiment on a dirty design is excluded from its traffic total. The library control lists the number, name and type of each QFN pin. The shorter call supplies the names and one common electrical type.

| Request and reply text | Control | New path | Reduction |
| --- | ---: | ---: | ---: |
| Eight-layer board | 9,585 B, two calls | 1,156 B, one call | 87.9% |
| 17-pin QFN with a common pin type | 2,018 B, one call | 1,202 B, one call | 40.4% |

Both inputs use compact JSON. The board request and reply used 345 and 9,240 bytes across the two control calls, then 249 and 907 on the direct path. Counting the earlier exchange once more on the approval turn gives 18,204 and 1,156 cumulative bytes. Both QFN replies were 792 bytes. The shorter pin specification accounts for the entire difference. Mixed electrical types still need individual declarations. The counts exclude images, tool descriptions, system instructions, protocol framing and model text.

The earlier four-pair pilot remains the only measured model comparison here. The accounting tool found eight unique records, skipped eight duplicates and read every file. Both tools passed four tasks. Including cache reads, Kelvin used 1,371,926 tokens and KiCad with its skill used 536,663. These results predate this work. No new paid run was started.

## Windows evidence

Before the history fix the CLI SHA-256 was `5e101b46fe1157fe313c292e07a08ef13ea634b0e26634ec815089d7a95cdae6`. The local evidence folder is `~/kelvin-build/release-exec/flows3-1214`. The final `checked.log` records 32 passes from `parts_setup.py` (SHA-256 `c2380f4b93306f5e54e6017ee28d94edaa5c82a864759e63c9165d08c35f7201`). The first comparison in `verify.log` included random UUIDs and failed. The corrected check ignores only UUID nodes and compares every remaining pin and pad value. The layer tables and stackup trees matched, including all eight copper thicknesses and seven dielectrics.

I inspected `images/QFN.png`, `images/BGA.png`, `images/SOIC.png`, `images/preview.png` and `images/register.png`. The center pad is 17, B2 is absent, SOIC pin 1 sits at the marked end, and the connector numbers run across rows. The connector preview and written pair rendered byte-identical pictures. These are headless MCP drawings.

The first mutation batch failed to compile because removing silkscreen clipping left an untyped vector. The corrected run in `red.log` compiled and failed all 12 new tests under combined deliberate changes. The runner restored the source byte for byte. Nine source checks and the agent text check passed with 4,431 bytes of tool definitions and 1,956 bytes of instructions. The byte limits remain unchanged. All nine accounting tests and the Python lint check passed.

## Windows recovery

The full offline runner exposed two failures in 108 checks. It killed a routing job after a checkpoint, then the next process found the draft but could neither refuse a generic save with the correct explanation nor load the copper. Both calls failed with `History repository is locked`. A focused process-exit test against the original lock reproduced the failure independently of the router.

Windows now closes the history marker with the process. The [compatibility note](../deviations.md#interrupted-windows-checkpoints-release-the-history-lock) describes how this preserves exclusion. Existing stale markers and other platforms keep their previous behavior.

The final Windows CLI has SHA-256 `6e16ab1cc85a3b01e361b3c41c636d44e4105e62c98ab7c2a531b58e4f97174d`. In `lock.log`, the first failure is the deliberate control using the old lock. The corrected CLI passed 108 of 108 checks across 18 workflows, then 32 of 32 package and setup checks with the same byte counts. All five PNGs matched the inspected drawings byte for byte. Three additional forced interruptions passed six checks apiece. `checks.json` and `restart1.log` through `restart3.log` contain the results.

The offline workflow runner excludes disk exhaustion and concurrent discard, internal verification pass counts, and variant or selection tests. The tests do not establish a token or cost advantage over KiCad. No Mac app was rebuilt in this follow-up.

## Final checks

The Windows regression run passed 430 focused tests (91 AX, 7 CLI, 293 engine and 39 plugin). It skipped 35 release tests. Both the process-exit test and the fresh-lock exclusion test passed. The installed-guide runner passed 44 checks, and the library runner passed 34. Together with the 108 workflow and 32 package checks, that gives 218 checks over the real CLI. The separate accounting tests use recorded or synthetic data.

I inspected the existing manual Header3 example in `images/symbol.png` and `images/footprint.png`. Pins 1 through 3 correspond to SIG, GND and VCC. The combined footprint view draws the fabrication reference behind pad 2. The silkscreen reference sits above the pads.

The Windows all-target workspace check, the nine source checks and the agent text check passed on the final snapshot. Windows used the existing Cargo seat after the Blaze install failed TLS verification. Compiler warnings remain, including future compatibility notices for nom 3.2.1 and quick-xml 0.22.0. There is no local target directory. The implementation is uncommitted in a checkout that also contains other work. The evidence folder holds `agent.patch` against the working tree at the start of this follow-up.
