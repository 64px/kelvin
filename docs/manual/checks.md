# Checks

Checks runs KiCad's three design checks on the open project: **DRC** for the board, **ERC** for the schematic and **Parity** for the agreement between the two. It opens on the right of the window. The same checks run from the command line, see [Command line](command-line.md#run-checks-and-exports-without-the-app).

## Open Checks

Press `Alt+C`, or choose **Checks** in the title bar. The button shows the number of errors and warnings of the last run. Its tooltip gives the state: **Running**, **Incomplete**, **Cancelled**, **Out of date** or **Not checked yet**. A result is **Out of date** when the design changed after the run.

A segmented control at the top of the panel chooses **DRC**, **ERC** or **Parity**. DRC needs a board and ERC needs a schematic; with the wrong view open the panel says so.

![Checks open on the right after a DRC run: the DRC, ERC and Parity tabs, the error and warning counts, the list of violations and the detail of the selected one.](images/checks-drc.png)

## Run a check

Press **Run DRC** or **Run ERC** at the bottom of the panel. The same commands are **Inspect > Design Rules Checker** in the board editor and **Inspect > Electrical Rules Checker** in the schematic editor, and they are in the command palette. A running check shows its phase and a **Cancel** button. If you edit the design while it runs, Kelvin discards the result and tells you to run it again.

The options button at the bottom right of the panel (**Options, reports, rules and markers**) holds:

| Option | Applies to | What it does |
| --- | --- | --- |
| **Refill all zones before performing DRC** | DRC | Refills zones first, so the result matches the copper that will be fabricated |
| **Test for parity between PCB and schematic** | DRC | Adds the parity test to the DRC run |
| **Report all errors for each track** | DRC | Lists every violation of a track instead of the first |
| **Cross-probe Selected Items** | ERC | Selecting a finding selects its items in the schematic |
| **Center on Cross-probe** | ERC | Also centers the schematic on them |
| **Show all errors** | ERC | Shows all errors |
| **Save report** | Both | Writes the findings to a report file |
| **Delete all markers**, **Delete exclusions too** | Both | Clears the markers of the design |
| **Edit design rules** | DRC | Opens the DRC rule editor |

## Read the results

The panel shows the time of the last check, chips for **errors**, **warnings** and **ignored** findings that you click to show or hide, and a list grouped by rule. For DRC the groups are **Violations**, **Unconnected items**, **Schematic parity** and **Ignored tests**. A finding has a position on the board or the sheet, and the selected finding shows its description, the items involved, its location and, for a clearance or a size, the actual value against the limit.

| To | Do this |
| --- | --- |
| Go to a finding | Select it in the list, then **Zoom to issue**, or `Shift+Enter` in the list |
| Select one of the items in a finding | Click the item in the detail |
| Step through findings | The up and down arrows beside **1 of N**, or the **Next Marker** and **Previous Marker** commands |
| Copy a finding as text | **Copy** |
| Find a finding from anywhere | Type `!` in the search box, see [Search and the command palette](window.md#search-and-the-command-palette) |

## Exclusions and severities

Right-click a finding for its menu, or use the buttons under the selected finding.

| To | Do this |
| --- | --- |
| Exclude a finding | **Exclude** under the finding, or **Exclude this violation** in the menu. An excluded finding is kept as an exclusion and no longer counts |
| Exclude with a note | **Exclude with comment**. **Add comment** and **Edit comment** change the note later |
| Bring an excluded finding back | **Remove exclusion** |
| Exclude or restore every finding of one rule | **Exclude every '<rule>' violation**, **Remove every exclusion of '<rule>'** |
| Exclude several findings | Select them, then **Exclude N violations** or **Remove N exclusions** |
| Change how severe a rule is | **Make '<rule>' an error** or **Make '<rule>' a warning**, or **Ignore '<rule>'**. Ignored rules are listed under **Ignored tests**, and a right-click there changes their severity again |
| Edit all severities | **Edit violation severities**, or **Edit pin-to-pin conflict map** for a pin conflict finding |
| Delete a marker | **Delete marker**, or **Delete all markers** in the options |

An ERC finding about a power pin that no output drives also offers **Add PWR_FLAG to this net**. Severities and exclusions are saved in the project, so KiCad 10 reads them.

## Parity

**Parity** compares the board with the schematic and lists parts, nets and fields that disagree. When they agree, the panel says **The board and the schematic agree on parts, nets and fields.** **Run DRC** with **Test for parity between PCB and schematic** on includes the same test.

## Other inspections

**Inspect > Clearance Resolution** and **Inspect > Constraints Resolution** explain, for the selected items, which clearance or constraint applies. **Compare Footprint with Library** and **Compare Symbol with Library** show how a placed part differs from its library entry. **Inspect > Show Board Statistics** counts the items of the board.

## Checks and agents

A save through the MCP server or `kelvin do --save` is refused when the checks find new errors, changed rules or unchecked files. See [Working with AI](ai.md).
