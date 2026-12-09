# Friction research: what hardware designers do by hand every time, and what Kelvin should do for them

Written 2026-12-09 by the friction scout of the release audit. Read-only research; nothing in any repository was edited, nothing was built or run.

## How this was made

- Web: 74 pages and API results read with `curl` and the public Discourse, GitLab, GitHub and Algolia APIs (the brief forbids sub-agents and the direct page tool was not available). 7 more were seen only as search summaries and 13 only as titles in listings, marked as such. Section 8 lists every one with what it gave, and the reads that failed. Reddit refused automated reads (see section 9), so no Reddit quote appears; the owner's own contact stands in for that voice.
- KiCad baseline: KiCad 10.0.8. Claims about what KiCad 10 has were checked against the release posts for 8, 9 and 10 and against the DRC and ERC lists in `~/kelvin-ref/kicad` (`pcbnew/drc/drc_item.cpp`, `pcbnew/drc/drc_rule.h`, `eeschema/erc/erc_item.cpp`). KiCad 11 is in development (due about February 2027 per the forum thread) and is named as such where a feature is only there.
- Kelvin baseline: the frozen tree `~/Honey/kelvin-wt/audit` (commit `98a8c364c`, branch `v02`), the command inventory (1,135 commands: 1,073 WORKS, 48 PARTIAL, 2 STUB), and `~/kelvin-build/audit/known-open.md`. "Kelvin today" cites a file and a command. Where I did not trace a path through the app I say so.
- Scores are my judgement: frequency (how often a working designer does it), pain (how much it costs or how badly it goes wrong), feasibility (how safe and small the fix is). Feasibility and the size of the work are scored on the gap that remains in Kelvin, so a chore that Kelvin already covers well still ranks if the people who do it by hand do it often and it hurts. Where the only evidence is a forum title or a single post I say so.

## What stood out

1. The biggest repeated work is not drawing. It is hand-off: the same 5 to 10 fab and assembler conversions on every order. JLCPCB's own KiCad 10 guide (dated 2026-11-10) still tells the user to rename columns by hand or install a plugin.
2. Kelvin already did the hard half of the fab chain (bundle, rotation table, stock and price on import, panelizer, preflight sheet). The gaps are at the edges: the fab's rules are not applied when the board is created, the gate is not on every export path, silkscreen is nobody's job, and a part number is never proposed for an existing line.
3. The strongest trust signal in the sources is "show me first". People accept automation that previews, that is undoable, and that leaves their placed work alone. They reject automation that silently changes it.

## 1. Ranked list of chores

63 chores, ordered by score, highest first. The score is on the remaining gap (see the preface). Evidence quotes are exact and short; a quote marked 'vendor' is the vendor's own claim. Where only a title or an upvote count supports a point, the line says so.

### FRIC-01 Rename and reorder BOM and CPL columns for each fab
- Stage: fab outputs and ordering
- Who and how often: Anyone ordering assembly; every order, and again after every small re-export.
- Today in KiCad: Export BOM from the Symbol Fields Table (add an LCSC field first: 3 steps), export CPL from File > Fabrication Outputs, then rename 5 CPL headers and 4 BOM headers in a spreadsheet (JLCPCB), per order.
- Evidence: "I've been having to change them by hand." <https://forum.kicad.info/t/change-column-names-in-cpl-output/36381> | "every time I catch a small change" <https://forum.kicad.info/t/change-column-names-in-cpl-output/36381> | "the very convoluted and non intuitive BOM process KiCAD has" <https://forum.kicad.info/t/jlcpcb-bom-and-pick-and-place/19016> | "By default the table has no column for the JLCPCB/LCSC part number." <https://jlcpcb.com/help/article/how-to-generate-the-bom-and-centroid-file-from-kicad> | "KiCad writes headers Ref, PosX, PosY, Rot, Side, which you then rename" <https://jlcpcb.com/help/article/how-to-generate-the-bom-and-centroid-file-from-kicad> | GitLab #15255 (11 upvotes, open since 2023) asks for configurable placement-file columns <https://gitlab.com/kicad/code/kicad/-/issues/15255>
- Kelvin today: Does it for JLCPCB, PCBWay and OSH Park: `crates/ax/src/fab.rs` `kelvin pcb fab --preset`, `crates/engine/src/fab/assembly.rs` writes `<stem>-<house>-bom.csv` and `-cpl.csv` with `assembly_checks` in `fab/checks.rs` (not annotated, duplicates, missing part numbers). Nothing for AISLER or a custom EMS format.
- Proposal: Make the column set a named export profile (JLCPCB, PCBWay, AISLER, 'EMS custom') editable once per user and remembered per project, so a contract manufacturer's template is learned from one sample file the user drops in (the agent maps their header names to fields). One command re-exports after every layout change. Trigger: fab bundle. Seen: the written file names and a column diff against the sample. Never: guess a column that has no source field; leave it blank and say so.
- Doer: both (profile is deterministic; header mapping from a sample file is a good agent job with a deterministic validator)
- Size: S to M, crates/engine (fab), crates/ax
- Score: 5 x 5 x 5 = 125

### FRIC-02 Run ERC, DRC, parity and zone refill before every export, and notice when they are stale
- Stage: checks
- Who and how often: Everyone, every fab export.
- Today in KiCad: Press B (refill), Inspect > DRC with refill ticked, Inspect > ERC, schematic parity check, then Plot. 4 to 6 steps, and nothing stops a plot with stale zones.
- Evidence: "forgot to refresh, “B”, the area before I sent it off to production" (hours cutting tracks with a scalpel) <https://forum.kicad.info/t/last-mistakes-you-made-on-a-pcb-you-had-fabbed/7885> | "This has been a huge problem at my company" (asks for a setting that blocks export without a fresh DRC) <https://forum.kicad.info/t/last-mistakes-you-made-on-a-pcb-you-had-fabbed/7885> | OSH Park: "we do not re-fill zones for uploaded .kicad_pcb files" <https://docs.oshpark.com/design-tools/kicad/> | "Passing your ECAD tool’s ERC (Electrical Rules Check) and DRC (Design Rule Check) is necessary, but does not guarantee a successful PCB" <https://jak-services.github.io/en/pcb-design-rules.html> | "ERC - I have never even tried to run it." <https://forum.kicad.info/t/pcb-design-review-checklist-before-fabrication/67579>
- Kelvin today: Does it inside the fab bundle: `fab/bundle.rs` refills zones in memory (`check_zones`), runs DRC under project and house rules, and fails the sheet on errors (exit code 5). The ordinary Plot and Gerber dialogs and the jobset runner do not carry the gate. I did not verify what KiCad 10 does at plot time; the forum story above is from the KiCad 5 era.
- Proposal: Make 'ready to fab' a project state: Kelvin tracks the board's last-checked hash, shows a status chip (Checked / Stale since last edit), and any export (plot, drill, BOM, STEP, jobset) on a stale board runs the checks first, in the background, and shows the result before writing. One notice, no dialog when clean. Undo: not applicable (read-only), zone refill is one undo step. Never: auto-fix DRC errors; never let 'excluded' markers hide an error from the gate without listing them.
- Doer: deterministic
- Size: M, crates/engine (checks), crates/app (status chip), crates/ax
- Score: 5 x 5 x 4 = 100

### FRIC-03 Produce the right file set, names and zip for the chosen fab
- Stage: fab outputs and ordering
- Who and how often: Everyone who orders; every order and every re-order after a change.
- Today in KiCad: Plot dialog (choose ~12 layers, tick protel names or not, X2, subtract mask), Generate Drill Files (format, map, units), then zip by hand, check that Edge.Cuts is in, upload. About 6 steps with 20+ settings, and a different set per fab.
- Evidence: PCBWay: "Now you can place order directly by PCBWay Plugin for KiCad" (the manual path is a Plot window, a drill window, a BOM and a pos export) <https://www.pcbway.com/helpcenter/generate_gerber/How_to_Export_Gerber__BOM__and_Pick_and_Place_Files_in_KiCad_9_0.html> | OSH Park: "We detect KiCad's output filenames automatically, so it's not necessary to rename them." and accepts .kicad_pcb directly <https://docs.oshpark.com/design-tools/kicad/> | "They twice rejected an order due to “a missing drill file”, even though the board did not have a single drill hole in it." <https://forum.kicad.info/t/pos-file-component-rotation/23242> | KiBot (768 stars): "generate the fabrication and documentation files for your KiCad projects easily, repeatable, and most of all, scriptably" <https://github.com/INTI-CMNB/KiBot> | "each required different data formats" (an engineer who built CI for several EMS) <https://news.ycombinator.com/item?id=35922207>
- Kelvin today: Does it for three houses: `kelvin pcb fab BOARD --preset jlcpcb|pcbway|oshpark` (`crates/ax/src/fab.rs`, `engine/src/fab/bundle.rs`): Gerbers and drill zipped with house naming (`House::upload_name`), BOM, CPL, preflight sheet, report. No AISLER preset. The command inventory has no menu entry for it; the v0.2 notes name it as a built-in plugin ('fab bundle') and a CLI command, and I did not trace the app path.
- Proposal: File > Order a board, with the fab chosen once per project. It builds the folder and zip, opens the preflight sheet and puts the files on the clipboard or in a reveal-in-Finder window; nothing is uploaded. Add AISLER (its push plugin exports BOM and pick and place and uses MPN fields, so the preset needs an MPN column). Seen: the sheet and a green or red line. Never: send a file anywhere without the user pressing a button that says where.
- Doer: deterministic
- Size: M, crates/engine (fab), crates/ax, crates/app
- Score: 5 x 4 x 5 = 100

### FRIC-04 Start every board with the fab's design rules, stackup and mask settings
- Stage: board setup and stackup
- Who and how often: Everyone, every new board.
- Today in KiCad: Open Board Setup, find the fab's capability page, copy min track, clearance, via drill and diameter, annular ring, hole to hole, edge clearance, mask expansion into 6 to 10 fields, build or recall the stackup (about 15 minutes the first time, then copy from an old project, which has no copy command).
- Evidence: "KiCad requires that you manually set the design rules in PCBNew when you start a new board layout." <https://docs.oshpark.com/design-tools/kicad/> | "Run DRC with fabricator-specific rules (not your EDA default)" <https://dev.to/abc_8b09c7009ee0029b85665/pcb-dfm-check-12-point-verification-before-ordering-with-failure-rates-from-200-monthly-reviews-1n9f> | "not changing KiCad's default solder mask clearance of 7.87 mil, even though I set my trace clearance to 6 mil" <https://forum.kicad.info/t/last-mistakes-you-made-on-a-pcb-you-had-fabbed/7885> | GitLab #13268 (10 upvotes): "import view presets from other projects"; #7597 (11): global default settings <https://gitlab.com/kicad/code/kicad/-/issues/13268>
- Kelvin today: Part. `fab/house_rules.rs` and `house.rs` hold per-fab limits that the preflight sheet reads, and `board_stackup.apply_preset` (`ax/src/stackup.rs`) applies house stackups. The limits are not written into the new board's constraints or net classes, so live DRC uses KiCad defaults until the fab bundle runs.
- Proposal: When a board is created or the user picks 'Fabricate with: JLCPCB 2 layer 1.6 mm', Kelvin writes the fab's minimums into Board Setup (constraints, via sizes, mask expansion, the stackup) and records the choice in the project. The choice is the only question and has a default (JLCPCB 2 layer, the most common). Seen: a one-line notice "Rules set from JLCPCB 2-layer 1 oz; change under Board Setup". Undo: one step. Never: tighten a rule the user has set below the fab's limit without a warning; set rules on an existing board silently.
- Doer: deterministic
- Size: M, crates/engine (fab, project), crates/app (new project)
- Score: 5 x 4 x 5 = 100

### FRIC-05 Put a JLCPCB/LCSC or MPN number on every BOM line
- Stage: parts and libraries
- Who and how often: Anyone using JLCPCB or AISLER assembly; every part, every board.
- Today in KiCad: Add a field to every symbol (open Symbol Fields Table, add column, type or paste per row, about 1 minute per distinct part), search the assembler's parts site in a browser for each value and footprint, copy the C-number back.
- Evidence: "Adding a custom "part_number" field to every component is a bit of a pain." <https://forum.kicad.info/t/how-to-assigning-real-part-numbers-to-components/35512> | "AISLER will only auto-assign a part on a 100% MPN match." <https://community.aisler.net/t/kicad/88> | "most of time is spent sourcing parts, not designing the PCB" <https://news.ycombinator.com/item?id=50085553> | plugin kicad-jlcpcb-tools (2,186 stars) exists to "assign parts directly to the footprints" <https://github.com/Bouni/kicad-jlcpcb-tools> | "the jlc/LCSC db does include stock and price and the basic/extended flag." <https://news.ycombinator.com/item?id=50085553>
- Kelvin today: Part. `kelvin lib import C2040` and `kelvin lib search` (`crates/ax/src/parts.rs`, `engine/src/parts/jlc.rs`) fetch a part with stock, price and basic or extended class. `assembly_checks` warns "N without a LCSC part number". Nothing proposes a number for an existing BOM line.
- Proposal: Trigger: opening the BOM drawer or running the fab bundle, when lines lack a number. For each unnumbered resistor, capacitor or LED line, Kelvin proposes the in-stock basic part that matches value, tolerance and footprint, shows price and stock, and fills a field on accept. Exact-match lines (same MPN) fill silently with a one-line notice. Undo: one undo step, field only. Never: change a value or footprint to fit a part, or pick an extended part when a basic one matches without saying the price delta.
- Doer: both (matching passives is deterministic; choosing among ICs is an agent job with the stock data as input)
- Size: M, crates/engine (parts), crates/ax, crates/app
- Score: 5 x 4 x 4 = 80

### FRIC-06 Know what 'Update PCB from Schematic' will do before it does it
- Stage: schematic capture
- Who and how often: Everyone, every schematic change (many times per board).
- Today in KiCad: Press F8, read three tick boxes, press Update, discover deleted tracks or a connector that jumped, undo, try again. About 4 steps per cycle, repeated.
- Evidence: GitLab #7272 (13 upvotes): "fine-grained "dry run" preview of what will happen, with the option to disable (ignore) individual actions" <https://gitlab.com/kicad/code/kicad/-/issues/7272> | "The whole thing is a big mess, I'm not even trying to understand it." <https://forum.kicad.info/t/footprint-associations-update-pcb-from-schematic/55877> | "refuse to just stay in place" <https://forum.kicad.info/t/how-is-pcbnew-supposed-to-handle-footprints-with-update-pcb-from-schematic/30539>
- Kelvin today: Part. `kelvin pcb update BOARD --dry-run` exists (`crates/ax/src/update.rs`, usage line `kelvin pcb update`), and the v0.2 notes say the split view "offers each schematic change to the board" (`docs/release/0.2.0-notes.md`). Whether each change can be declined individually in the app was not traced.
- Proposal: Make the split view's change list the only path: every schematic edit produces a pending line on the board side (new footprint, removed footprint, net change, value/field change, footprint swap), applied by default for additions and net changes, held for removals and footprint swaps with one key to accept all. Seen: a count chip on the board tab. Undo: one step per accepted batch. Never: delete a footprint or track without a visible line the user could have declined.
- Doer: deterministic
- Size: M, crates/app (split view), crates/engine
- Score: 5 x 4 x 4 = 80

### FRIC-07 Tidy silkscreen: reference text size, position, overlap with pads, polarity marks, visible after assembly
- Stage: silkscreen and documentation
- Who and how often: Everyone, every board, the last hour of layout.
- Today in KiCad: Select all reference designators, set size and thickness (Edit Text & Graphics, 6 fields), then drag each of N labels off pads and out from under parts, flip bottom-side text, repeat after every placement change. Typically 20 to 200 labels per board.
- Evidence: "I forgot to enable the reference designators when I plotted the silkscreen layer on Gerber ... AFTER my final review of Gerbers" <https://forum.kicad.info/t/last-mistakes-you-made-on-a-pcb-you-had-fabbed/7885> | JLCPCB: "The Minimum Distance Between Pad and Silkscreen is 0.15mm." <https://jlcpcb.com/capabilities/pcb-capabilities> | "Silkscreen overlapping SMD pads causes solder adhesion failures. Minimum 3-mil clearance." (12% failure rate, vendor blog) <https://dev.to/abc_8b09c7009ee0029b85665/pcb-dfm-check-12-point-verification-before-ordering-with-failure-rates-from-200-monthly-reviews-1n9f> | "Ensure silkscreen markings remain visible after assembly" <https://jak-services.github.io/en/pcb-design-rules.html> | "Ensure polarity, pin-1, and orientation markings are visible after assembly." <https://jak-services.github.io/en/pcb-design-rules.html>
- Kelvin today: Nothing. No command in `~/kelvin-build/audit/command-inventory.md` tidies footprint text on the board; `item.autoplace_fields` is the schematic field placer. KiCad's DRC (silk over copper, silk clearance, text height) is ported but only reports.
- Proposal: A 'Tidy silkscreen' action on a board or a selection: set reference text to the project's one size and weight, move each label to the nearest free spot outside pads and courtyards (four sides, then diagonal, then give up and list it), keep the label on the same side as its part, never move a label the user placed by hand (locked or marked 'pinned' by moving it once). Preview: ghost labels and a diff list. The first run is an offer when DRC reports silk-over-pad; after that Kelvin runs it quietly on a new footprint when it is placed. Undo: one step. Never: change text content, move a label the user dragged, hide a label to satisfy a rule.
- Doer: deterministic (agent only for the final judgement on crowded boards)
- Size: M, crates/engine (pcb), crates/app
- Score: 5 x 4 x 4 = 80

### FRIC-08 Fix pick-and-place rotation and offset per part for the assembler
- Stage: fab outputs and ordering
- Who and how often: Anyone ordering assembly from JLCPCB (most hobby and small-run boards); every board that has SMD parts, every revision.
- Today in KiCad: KiCad writes Ref, PosX, PosY, Rot, Side. About 4 manual steps per order: export the .pos CSV, rename the five headers, upload, open the assembler's 3D previewer, then nudge each wrong part by hand and re-export. The rotation is not a fixed transform, so it is repeated after every layout change.
- Evidence: "not possible to get rotation right for JLCPCB" <https://forum.kicad.info/t/bom-and-pnp-files-compatibility-nightmare/26091> | "SOT-23: rotated 180 (good luck catching THAT with a SOT-23-6)" <https://forum.kicad.info/t/pos-file-component-rotation/23242> | "you get what you're given, which isn't what JLC wants" <https://forum.kicad.info/t/fabrication-toolkit-not-compatible-with-jlcone-required-bom/72131> | plugin Fabrication Toolkit, 717 GitHub stars: "The rotation of components in KiCad Footprints does not always match the orientation in the JLC library" <https://github.com/bennymeg/Fabrication-Toolkit> | plugin kicad-jlcpcb-tools, 2,186 stars: "JLCPCB seems to need corrected rotation information." <https://github.com/Bouni/kicad-jlcpcb-tools> | JLCPCB's own KiCad 10 guide, updated 2026-11-10: "some slight formatting is required to make it compatible with JLCPCB" <https://jlcpcb.com/help/article/how-to-generate-the-bom-and-centroid-file-from-kicad>
- Kelvin today: Part. `crates/engine/src/fab/rotations.rs` holds 51 regex rows copied from Fabrication Toolkit (`jlc_rotations.csv`), applied by `fab/assembly.rs` (`ROTATION_KEYS`, `OFFSET_KEYS`) inside `kelvin pcb fab --preset jlcpcb`. It is the same table the plugin has, so it carries the plugin's gaps. No per-LCSC-part correction, no previewer check, and KNOWN-114 in `~/kelvin-build/audit/known-open.md` says no order was ever placed with a house.
- Proposal: Trigger: the fab bundle or the BOM drawer. Keep the 51-row table as the default, add a per-part correction keyed by LCSC number and by the footprint that the user fixed once, and store a user's fix in the project (a field on the footprint, as the plugin does) and in a shared table the user can sync. The preflight sheet already renders every layer; add a top and bottom render of the CPL with pin-1 marks from the CPL numbers so a wrong part is visible without uploading. The user sees: one list line, "3 parts rotated for JLCPCB, 1 unknown (U4, SOT-23-6)" with a one-key accept or a flip control. Undo: the correction lives in a column, never in the board. Never: change the board's real footprint rotation to suit an assembler.
- Doer: both (deterministic table and render; an agent can read the assembler's part image or the datasheet tape orientation to propose the unknown ones, a person confirms)
- Size: M, crates/engine (fab), crates/ax (fab.rs), crates/app (bom drawer)
- Score: 5 x 5 x 3 = 75

### FRIC-09 Check a footprint against the datasheet land pattern and pinout
- Stage: parts and libraries
- Who and how often: Everyone; every non-stock part, every board; skipped under time pressure.
- Today in KiCad: Open the datasheet, find the land pattern page, measure pad size, pitch, courtyard and pin 1 in the footprint editor against the drawing (about 10 minutes per part), then check each symbol pin number against the pin table.
- Evidence: "You are doing a good thing by double checking every footprint before you use it" <https://forum.kicad.info/t/how-to-confirm-the-footprint-from-mouser-digikey-with-datasheet/46558> | "The bad footprint had the D and S switched." (MOSFET footprints, two variants in one project) <https://forum.kicad.info/t/last-mistakes-you-made-on-a-pcb-you-had-fabbed/7885> | "I keep forgetting to check lead diameters. Generic footprints often need adjustment or are just wrong." <https://forum.kicad.info/t/last-mistakes-you-made-on-a-pcb-you-had-fabbed/7885> | "Getting Narrow vs Wide SOIC is another popular error" <https://forum.kicad.info/t/last-mistakes-you-made-on-a-pcb-you-had-fabbed/7885> | "Create footprints from datasheets and verify pad sizes, keepouts, and courtyard areas." <https://jak-services.github.io/en/pcb-design-rules.html>
- Kelvin today: Part. `crates/engine/src/parts/datasheet/` reads a datasheet PDF into a part spec (pin table page, land pattern page, package family) and `parts/create/` builds IPC land patterns (`kelvin lib create-part --spec`). It is used to create a part, not to audit an existing placed footprint against its datasheet.
- Proposal: Trigger: a footprint or symbol with a datasheet link is placed or a footprint changes. Kelvin reads the linked PDF, compares pin count, pin names, pitch, pad size and body size against the footprint and symbol, and shows only mismatches as a review item on the part ('pad 3 is 0.30 mm wide, datasheet says 0.40'). Silent when it matches; a quiet 'could not read this datasheet' state otherwise. Never: edit the footprint; never claim a match when the PDF could not be parsed.
- Doer: both (extraction is deterministic where the PDF has text; an agent handles scanned or odd tables and every result needs the evidence page shown)
- Size: L, crates/engine (parts/datasheet, library), crates/ax
- Score: 5 x 5 x 3 = 75

### FRIC-10 Get one new part into the schematic with symbol, footprint and 3D model in one step
- Stage: parts and libraries
- Who and how often: Everyone, every new part that is not in the stock libraries (several per board).
- Today in KiCad: SnapMagic desktop route: 8 listed steps plus a KiCad restart, and "the 3D models are not integrated with the footprint". Ultra Librarian by hand: download, unzip, add the symbol library, add the footprint folder in Manage Footprint Libraries, place, update, fix the nickname:name field, about 8 steps. EasyEDA/LCSC: pip install into KiCad's own Python once, run the CLI with --full, add both libraries to the tables, 5 steps per part.
- Evidence: "By far the most frustrating thing for me using the program is the process of importing new parts into the Parts Library." <https://forum.kicad.info/t/importing-parts-is-a-pain/53300> | "Error: Cannot add new symbol J2 due to missing footprint TSW-105-07-G-D." <https://forum.kicad.info/t/help-importing-part-from-ultra-librarian/21847> | SnapMagic: "Unfortunately, the 3D models are not integrated with the footprint" <https://support.snapmagic.com/en/articles/5612390-how-to-add-libraries-on-kicad-using-snapeda-desktop-app> | easyeda2kicad (1,800 stars): "pip install easyeda2kicad" into KiCad's bundled Python <https://github.com/uPesy/easyeda2kicad.py> | "most of time is spent sourcing parts, not designing the PCB" <https://news.ycombinator.com/item?id=50085553> | KiCad 8 imports full EasyEDA projects and libraries, fixed in KiCad 8 <https://www.kicad.org/blog/2024/02/Version-8.0.0-Released/>
- Kelvin today: Does it for LCSC: `kelvin lib import C2040` (crates/ax/src/parts.rs; engine `parts::import::import_part`) writes symbol, footprint and model into a project library `kelvin-parts`, snaps pads to KLC rules (`parts/klc.rs`) and verifies (`parts/check.rs`). The app form is `part.import` through the palette. No Digikey, Mouser, manufacturer ZIP or SnapMagic ZIP drop.
- Proposal: One entry point, three inputs: an LCSC number (done), a URL or MPN typed in the palette, or a ZIP/folder dropped on the window (SnapMagic, Ultra Librarian, manufacturer). Kelvin detects the format, imports, runs the KLC and datasheet check, adds to the project library and offers 'place it'. Shows a before/after of anything it fixed. Undo: the library write is reversible (new files only). Never: overwrite a library part with the same name without showing the diff.
- Doer: both (format detect and import deterministic; MPN to source is an agent job)
- Size: L, crates/engine (parts, library), crates/ax, crates/app
- Score: 5 x 5 x 3 = 75

### FRIC-11 Assign footprints to dozens of generic passives
- Stage: footprint assignment
- Who and how often: Everyone; every board; 20 to 400 parts.
- Today in KiCad: Open CvPcb or Assign Footprints, filter, select a group, double-click a footprint, repeat per distinct value or place the first part and copy it.
- Evidence: "If I want to make a PCB with many similar parts ... I often place the first resistor on the schematic, assign a footprint, and all the other resistors are copies from the first" <https://forum.kicad.info/t/automatic-assignment-of-footprint-and-3d-model/24497> | "it is repeated a few times each year, and there are multiple attempts of implementing it" (a database-driven assignment) <https://forum.kicad.info/t/automatic-assignment-of-footprint-and-3d-model/24497>
- Kelvin today: Does part of it: `symbol.assign_footprints`, `symbol.auto_assign_footprints` (CMD-1026, 1027); design-specific defaults (a project 'house style': 0402 resistors) are not found.
- Proposal: A project default for each passive family (R, C, L, LED) that is used when the symbol is placed, learned from the user's first placement and then reused. One notice at first use, silent after. Never change an assigned footprint.
- Doer: deterministic
- Size: S, crates/engine, crates/app
- Score: 5 x 3 x 5 = 75

### FRIC-12 Fill MPN, manufacturer, datasheet and description on every part
- Stage: parts and libraries
- Who and how often: Everyone who orders parts or assembly; every part, every board.
- Today in KiCad: Add custom fields in the Symbol Fields Table (3 steps), then type or paste per row; library symbols rarely carry them.
- Evidence: "Adding a custom "part_number" field to every component is a bit of a pain." <https://forum.kicad.info/t/how-to-assigning-real-part-numbers-to-components/35512> | "KiBoM" and a custom LCSC field: "The BOM generation script for JLCPCB then reads and outputs this field." <https://forum.kicad.info/t/how-to-assigning-real-part-numbers-to-components/35512> | GitLab #15255: assembler "cannot distinguish" parts "except via the designator" without extra fields <https://gitlab.com/kicad/code/kicad/-/issues/15255> | "I've begun testing KiCad AI tools ... capable of downloading and interpreting datasheets" <https://forum.kicad.info/t/how-do-you-guys-usually-handle-ic-shortages-ecos-without-missing-dumb-pin-differences/71925>
- Kelvin today: Part. `kelvin lib import` fills fields from the LCSC record (MPN, manufacturer, description) when a part is imported; `fab/assembly.rs` reads many field aliases (`MPN_KEYS`, `MANUFACTURER_KEYS`). No bulk fill for existing parts.
- Proposal: On any BOM line that has an LCSC or MPN number but no manufacturer, description or datasheet, fill them from the part record and show the count. Silent when exact, listed when ambiguous. Never overwrite a field the user typed.
- Doer: deterministic (with agent for ambiguous matches)
- Size: S, crates/engine (parts), crates/app
- Score: 5 x 3 x 5 = 75

### FRIC-13 Add PWR_FLAG to silence 'Input Power pin not driven'
- Stage: annotation and ERC
- Who and how often: Everyone, every board with a connector, regulator or battery on a power net.
- Today in KiCad: Run ERC, read 'Input Power pin not driven by any Output Power pins', place a PWR_FLAG symbol on the net (3 steps: add power symbol, choose PWR_FLAG, wire), run ERC again. Repeated for each rail.
- Evidence: "I often found myself to have these errors. I understand what it means but not how I can get rid of it" <https://forum.kicad.info/t/power-pin-not-driven/38363> | "That symbol is just a power output pin which says to ERC “look, I know none of my symbols on this net seem like a power output, but I promise I'm driving the power input with something”" <https://forum.kicad.info/t/power-pin-not-driven/38363> | KiCad 10 added ERC/DRC "fix actions" for 25 errors, none for power-pin-not-driven (list in the post-V9 thread) <https://forum.kicad.info/t/post-v9-new-features-and-development-news/58848>
- Kelvin today: Nothing in the editor. `crates/engine/src/ax/review/rails.rs` reads `PWR_FLAG` for the agent review only; ERC is a port with KiCad's exact behaviour.
- Proposal: ERC marker gets a one-key action 'Mark rail as driven externally' that places the flag at the connector, jumper or regulator pin on that net, chosen from which parts touch the net. When a net is touched by a connector pin that is power-type passive and nothing else drives it, Kelvin offers it as a suggestion, never silently. Undo: one step. Never: place a flag on a net that has a driver and a real conflict; hide a genuine 'two outputs shorted' error.
- Doer: deterministic
- Size: S, crates/engine (erc), crates/app (marker action)
- Score: 5 x 3 x 5 = 75

### FRIC-14 Cut a release: tag, stamp, export every output, archive
- Stage: revisions and version control
- Who and how often: Teams and anyone with more than one revision; every release.
- Today in KiCad: Run each export by hand (Gerbers, drill, BOM, CPL, PDF, STEP, renders), name the folder with the revision, zip, commit and tag. 10 to 15 steps; teams write a Makefile or CI to avoid it.
- Evidence: KiBot (768 stars): "easily, repeatable, and most of all, scriptably" <https://github.com/INTI-CMNB/KiBot> | "I, too, set up CI/CD from Schematics/PCB data to device documentation PDFs, 3D models for mechanical integration, and packages for several of our EMS" <https://news.ycombinator.com/item?id=35922207> | 3devo: "put minimal version information in the repository itself"; the workflow builds release outputs and diffs <https://github.com/INTI-CMNB/KiBot/discussions/453> | KiCad 9 added jobsets (fixed in KiCad 9: predefined output jobs, runnable from CLI and GUI) <https://www.kicad.org/blog/2025/02/Version-9.0.0-Released/>
- Kelvin today: Part. Jobsets exist (CMD-0245 to 0246, `engine/src/jobs/jobset.rs`, `ax/src/cli/jobset_run.rs`), and `kelvin pcb fab` bundles fab files. No one command that tags, stamps, exports fab, docs, STEP and diffs together.
- Proposal: `Release` as one action: choose revision name; Kelvin runs the gate (see the pre-fab gate chore FRIC-02), writes fab package for the chosen house, schematic PDF, board renders, STEP/GLB, a diff since the last tag and a one-page summary, stamps the revision, commits and tags. Seen: a release folder and a green line. Never: push, or overwrite an existing tag.
- Doer: deterministic
- Size: M, crates/engine (jobs, vcs), crates/ax, crates/app
- Score: 4 x 4 x 4 = 64

### FRIC-15 Rough-place all parts from the schematic structure
- Stage: placement
- Who and how often: Anyone starting layout; every board, once or twice.
- Today in KiCad: After Update PCB, all footprints land in a heap. Drag each group, 50 to 300 parts, into rough areas by eye using cross-probe, about 1 to 3 hours.
- Evidence: forum: "Apply common PCB layout for hierarchical schematic?" (title) <https://forum.kicad.info/t/apply-common-pcb-layout-for-hierarchical-schematic/29074> | "I had to keep existing footprints when doing the update so I could properly swap in and place the footprints." <https://forum.kicad.info/t/how-is-pcbnew-supposed-to-handle-footprints-with-update-pcb-from-schematic/30539> | Flux: "Copilot tackles the repetitive task of routing your board" (vendor claim, low and medium density boards) <https://flux.ai/p/blog/introducing-ai-auto-layout> | HN: "the typical auto router opinion of aesthetics is “lol.”" <https://news.ycombinator.com/item?id=43499992>
- Kelvin today: Part. `board.autoplace_offboard`, `board.autoplace_selected`, `board.place_footprints`, `board_item.pack_footprints` exist (CMD-0734, 0735, 0762), the old KiCad autoplacer. No grouping by sheet or net and no use of the schematic's structure.
- Proposal: A 'Lay out by sheet' action: one cluster per hierarchical sheet, strongly connected parts adjacent, connectors on the edge the user names, results as a movable group (so the user drags clusters, not parts). The result is a suggestion with a preview. Never: move anything after the user has placed it; never run as part of Update.
- Doer: both (clustering is deterministic; edge assignment and cluster order are agent-suited)
- Size: L, crates/engine, crates/app
- Score: 5 x 4 x 3 = 60

### FRIC-16 Pick track widths for current and default via sizes per net class
- Stage: routing
- Who and how often: Everyone with power rails; every board.
- Today in KiCad: Use the calculator in a browser tab, type widths into net classes, set via sizes in Board Setup, change them on the board per class (6 to 10 fields).
- Evidence: "many mistakes before fabrication happen simply because small checks are missed during review. Things like incorrect trace width for current" <https://forum.kicad.info/t/pcb-design-review-checklist-before-fabrication/67579> | "Verify that the minimum trace widths for all current-carrying nets are sufficient for the expected current." <https://jak-services.github.io/en/pcb-design-rules.html> | GitLab #19115 (15 upvotes): "selectable default for vias" <https://gitlab.com/kicad/code/kicad/-/issues/19115>
- Kelvin today: Nothing for current. Impedance widths exist (`ax/src/stackup.rs`). Net classes can be set (`netclass.assign`, `net_classes.set`).
- Proposal: Net classes get a current field. Kelvin sets the minimum width from IPC-2221 (copper weight, rise) and flags a track narrower than the class current at the end of a route, as a review finding, never a block. Seen: one line in the Checks panel, the class page shows the number.
- Doer: deterministic
- Size: M, crates/engine, crates/app
- Score: 5 x 3 x 4 = 60

### FRIC-17 Walk through hundreds of DRC markers
- Stage: checks
- Who and how often: Everyone; every DRC run; worse on dense boards.
- Today in KiCad: Click each marker, decide to fix or exclude, repeat; no grouping by cause until KiCad 10's fix actions.
- Evidence: GitLab #21770 (7 upvotes): "Group ERC and DRC Errors and Warnings by Type / Rule" <https://gitlab.com/kicad/code/kicad/-/issues/21770> | GitLab #14428 (8 upvotes): "Ability to select multiple violations for exclusion in PCB DRC tool" <https://gitlab.com/kicad/code/kicad/-/issues/14428> | KiCad 10: "Lots of ERC and DRC errors now have fix actions" (fixed in KiCad 10 for 25 error types) <https://forum.kicad.info/t/post-v9-new-features-and-development-news/58848> | GitLab #15770: "Feature Request: Continuous DRC" <https://gitlab.com/kicad/code/kicad/-/issues/15770>
- Kelvin today: Part. DRC panel with exclusions (CMD-0012, `drc.exclude`, `drc.set_severity`); grouping and bulk exclude were not traced.
- Proposal: Group by rule, show the one fix per group (e.g. move all labels off pads), keep exclusions with a reason. Never: exclude without a note.
- Doer: deterministic
- Size: M, crates/app (checks)
- Score: 5 x 3 x 4 = 60

### FRIC-18 Re-open the plotted Gerbers to check them
- Stage: checks
- Who and how often: Careful engineers; every order.
- Today in KiCad: Open Gerbview, load all files, toggle layers one at a time, compare with the board, 5 steps, 5 to 10 minutes.
- Evidence: "Export Gerber files and reimport into a viewer (catches export errors)" <https://dev.to/abc_8b09c7009ee0029b85665/pcb-dfm-check-12-point-verification-before-ordering-with-failure-rates-from-200-monthly-reviews-1n9f> | "I forgot to enable the reference designators when I plotted the silkscreen layer ... AFTER my final review of Gerbers" <https://forum.kicad.info/t/last-mistakes-you-made-on-a-pcb-you-had-fabbed/7885> | Altium: "Missing or thin solder mask between pads ... can be spotted by simply turning on your solder mask layer during a final review" <https://resources.altium.com/p/pcb-design-review-checklist-gets-you-manufacturing-quickly>
- Kelvin today: Does it: the preflight sheet in `kelvin pcb fab` renders every produced layer from the Gerber files (`crates/engine/src/fab/preflight.rs`), with top and bottom composites. The picture is only as good as the checks that precede it; there is no reference-designator-present check.
- Proposal: Add three automated comparisons to the sheet: reference text exists on silkscreen for each placed part, outline closed and within the fab's range (done), drill count equals the board's. A diff image between the board and the plotted result flags missing layers.
- Doer: deterministic
- Size: S, crates/engine (fab/preflight)
- Score: 5 x 3 x 4 = 60

### FRIC-19 Upload the files and get a quote
- Stage: fab outputs and ordering
- Who and how often: Everyone who orders; every order.
- Today in KiCad: Open the fab's site, upload zip, wait for the viewer, tick 8 to 15 options (layers, thickness, finish, colour, quantity), upload BOM and CPL, confirm part matches.
- Evidence: "EasyEDA Pro will generate a Gerber file upload server based on the currently opened PCB. After the upload is successful, click the Confirm button ... to open the order page of JLC" <https://prodocs.easyeda.com/en/pcb/order-order-pcb> | "Now you can place order directly by PCBWay Plugin for KiCad" <https://www.pcbway.com/helpcenter/generate_gerber/How_to_Export_Gerber__BOM__and_Pick_and_Place_Files_in_KiCad_9_0.html> | AISLER Push: "After upload (a few seconds), you can place your order in under one minute." <https://community.aisler.net/t/kicad/88> | "I tried it, it took several weeks of emailing back and forth." (JLCPCB API key) <https://news.ycombinator.com/item?id=50085553>
- Kelvin today: Nothing. Kelvin writes files only (`kelvin pcb fab`); `crates/ax` has no network order path, and the product rules (no outbound data without consent) point away from one.
- Proposal: Not an upload. Write an 'order sheet' beside the zip: the options the fab's form asks for, filled from the board (layers, thickness, finish, min via, impedance, copper weight, size, quantity guess), and a copy button per field, so the browser form is a paste. The same sheet is the preflight page. Never upload unasked; never store credentials.
- Doer: deterministic
- Size: S, crates/engine (fab)
- Score: 5 x 3 x 4 = 60

### FRIC-20 Review the design against datasheets: strap pins, ESD, ratings, power budget
- Stage: checks
- Who and how often: Careful engineers and teams; every board before layout and before fab.
- Today in KiCad: Read each datasheet's typical application, compare with the schematic, tick a 40+ line checklist, per board.
- Evidence: "Check that all configuration, mode-select, and address pins are set to a defined logic level using pull-ups or pull-downs according to the datasheet." <https://jak-services.github.io/en/pcb-design-rules.html> | "Most engineers spend over 30% of their time performing design reviews." (vendor claim) <https://flux.ai/p/blog/ai-design-reviews> | "I did not want the AI itself deciding that a PCB was correct. KiCad does the verification." <https://forum.kicad.info/t/kicad-agentic-mcp-an-ai-assistant-that-edits-your-board-through-kicads-own-api-and-lets-kicad-decide-whether-the-result-is-good/71403> | "A hallucination could be a much more expensive problem than someone simply making a basic mistake that someone might otherwise catch" <https://news.ycombinator.com/item?id=35732042>
- Kelvin today: Part. The `check` tool has a review with 5 checks (power, decoupling, crystal, pairs, thermal) (`engine/src/ax/review/mod.rs` `CHECKS`) and review pins. No datasheet-driven checks of strap pins, ESD or ratings.
- Proposal: A review run is an agent job with deterministic receipts: for each IC, the agent reads the datasheet's reference circuit, produces candidate findings, and every finding must cite a page, a pin and a net; Kelvin verifies the net facts and drops findings it cannot verify. Seen: review pins on the schematic. Never: report a finding without a source page; never edit.
- Doer: agent (with deterministic verification of net facts)
- Size: L, crates/engine (ax/review), crates/ax
- Score: 4 x 5 x 3 = 60

### FRIC-21 Draw a missing symbol and footprint from a datasheet
- Stage: parts and libraries
- Who and how often: Anyone with a part the libraries and distributors lack; one to five per board.
- Today in KiCad: Open the symbol editor, create pins one at a time or with the pin table, draw the body; open the footprint editor, create pads, set sizes from the land pattern page, set courtyard, silk and fab layers, attach a 3D model: typically 30 to 90 minutes.
- Evidence: "I spent an entire day fiddling with menus and settings to finally fix these issues." (a footprint from a forum, holes too tight, mask engulfing pads) <https://forum.kicad.info/t/importing-parts-is-a-pain/53300> | "Create footprints from datasheets and verify pad sizes, keepouts, and courtyard areas." <https://jak-services.github.io/en/pcb-design-rules.html> | KiCad Parts Manager (new, Oct 2026): "Review of existing-component matches before supplementing or replacing selected information." <https://forum.kicad.info/t/kicad-parts-manager-free-local-component-selection-and-library-import-tool-windows-beta/71998>
- Kelvin today: Does it: `kelvin lib create-part --spec part.json` with IPC land patterns (`engine/src/parts/create/`), and the datasheet reader (`parts/datasheet`) fills the spec from a PDF; verification in `parts/check.rs`.
- Proposal: In the app, dropping a datasheet PDF opens a draft part: pins, land pattern and body from the document with the page marked, a preview of the footprint on a ruler, and a 'looks right' button that writes the library files. Never: write a part whose pin table did not read cleanly.
- Doer: both
- Size: M, crates/app, crates/engine
- Score: 4 x 5 x 3 = 60

### FRIC-22 Make the BOM and CPL unambiguous for the assembler (tolerance, voltage, dielectric, package)
- Stage: fab outputs and ordering
- Who and how often: Anyone using a contract manufacturer; every order.
- Today in KiCad: Edit the BOM Value column by hand ('100nF 50V X7R'), re-add after each export; the CPL carries only value and package.
- Evidence: "They can only be identified as 0402 47k and 0603 47k in the P&P and cannot be distinguished from each other except via the designator." <https://gitlab.com/kicad/code/kicad/-/issues/15255> | "I have finally wrapped my head around the very convoluted and non intuitive BOM process KiCAD has" <https://forum.kicad.info/t/jlcpcb-bom-and-pick-and-place/19016> | JLCPCB BOM needs "Comment (e.g. 10k, 470uF)" and a part number <https://jlcpcb.com/help/article/how-to-generate-the-bom-and-centroid-file-from-kicad>
- Kelvin today: Part. `fab/assembly.rs` writes a BOM from fields; no tolerance/voltage synthesis.
- Proposal: Build the BOM 'Comment' from value plus the fields that make it unique (tolerance, voltage, dielectric, power) when two lines would otherwise read the same, and warn when two different parts share a value and package. Seen: a one-line notice at export.
- Doer: deterministic
- Size: S, crates/engine (fab)
- Score: 4 x 3 x 5 = 60

### FRIC-23 Maintain the plugin zoo: install, update, fix after each release
- Stage: reuse in the next project
- Who and how often: Everyone using JLC, IBOM, KiKit, stitching, easyeda2kicad plugins; each KiCad release.
- Today in KiCad: Add a custom repository, install from file, install Python packages into KiCad's own Python, fix breakage after an upgrade.
- Evidence: "it didn't work in KiCad 10 because it used some legacy APIs" <https://forum.kicad.info/t/via-stitching-in-kicad-v10/68443> | Fabrication Toolkit (717 stars): install "the ZIP file via “Install from File”"; JLCPCB tools README lists separate install commands for Windows cmd, PowerShell, Linux and macOS <https://github.com/Bouni/kicad-jlcpcb-tools> | easyeda2kicad (1,800 stars): installs into KiCad's bundled Python by a long macOS path <https://github.com/uPesy/easyeda2kicad.py>
- Kelvin today: Does it by shipping built-ins: stitching, part import, fab bundle, IBOM, open in Blender, panelizer (v0.2 notes); plugin host in `crates/plugins`.
- Proposal: Keep built-ins as the answer to the six most-used chores and test them on each release. Never: auto-update a plugin that has write access without a diff.
- Doer: deterministic
- Size: S, crates/plugins
- Score: 4 x 3 x 5 = 60

### FRIC-24 Review what changed since the last revision
- Stage: revisions and version control
- Who and how often: Teams and solo engineers; every revision and every merge.
- Today in KiCad: Open two versions side by side or print both, compare by eye, or run text diffs on s-expressions that cascade.
- Evidence: "Even simple changes lead to a cascade of changes in the file, which git can't merge sensibly." (2016) <https://forum.kicad.info/t/kicad-version-control-and-merging/1975> | GitLab #22842 (24 upvotes, 2026): "Add means to quickly review Variants diffs" <https://gitlab.com/kicad/code/kicad/-/issues/22842> | KiCad 11 development: "Diff and Merge support has made it to the main KiCad branch" (not in KiCad 10) <https://forum.kicad.info/t/post-v10-new-features-and-development-news/66611> | 3devo: "the workflow can generate diffs from one release to the next" <https://github.com/INTI-CMNB/KiBot/discussions/453>
- Kelvin today: Does it: `kelvin pcb diff` and `kelvin sch diff` (`crates/ax/src/diff.rs`), Review Changes in the app, 3-way board merge (`crates/engine/src/vcs/pcb_merge.rs`), review pins (`engine/src/ax/review/pins.rs`). KNOWN-113 lists weak points.
- Proposal: Run the diff automatically at each save-as-revision and at fab export, and attach the diff summary (parts added, nets changed, rules changed) to the release folder. Never: hide changes in a review that the user did not make (generated geometry from teardrops or fills is shown as such).
- Doer: deterministic
- Size: S to M, crates/ax, crates/app
- Score: 4 x 3 x 5 = 60

### FRIC-25 Carry net classes, text variables, view presets and defaults from the last project
- Stage: new project
- Who and how often: Everyone with a house style; every new project.
- Today in KiCad: Open an old project, copy values by eye into Board Setup and Schematic Setup, copy net classes, copy view presets.
- Evidence: GitLab #13268 (10 upvotes): "Feature request: import view presets from other projects" <https://gitlab.com/kicad/code/kicad/-/issues/13268> | GitLab #7597 (11 upvotes): "Eeschema: Implement user changeable, global default settings for objects" <https://gitlab.com/kicad/code/kicad/-/issues/7597> | "I had to manually copy my colour and hotkey preferences json files from 9.0 to 10.0." <https://forum.kicad.info/t/v10-windows-no-symbol-libraries-found/67890>
- Kelvin today: Part. Project templates exist (`engine/src/project/template.rs`); a 'start from project X's setup' flow was not found.
- Proposal: New project from 'my last board' copies setup (rules, classes, text variables, layers, view presets) without the layout. Never: copy a title block with the old revision.
- Doer: deterministic
- Size: S, crates/engine (project)
- Score: 4 x 3 x 5 = 60

### FRIC-26 Reuse a proven circuit (regulator, USB, crystal) in the next project
- Stage: reuse in the next project
- Who and how often: Everyone with two or more boards; each new project.
- Today in KiCad: Copy and paste between projects and fix net names, designators and footprints by hand, or use design blocks (KiCad 9, 10) and edit labels.
- Evidence: "plenty of copy pasting bits of schematics to duplicate common functionality" <https://news.ycombinator.com/item?id=39263854> | forum: "Design Blocks - How to auto-increment custom net labels/names with each new design block usage?" (title, 2026) <https://forum.kicad.info/t/design-blocks-how-to-auto-increment-custom-net-labels-names-with-each-new-design-block-usage/72040> | KiCad 9 and 10: schematic and PCB design blocks (fixed in KiCad 9/10) <https://www.kicad.org/blog/2026/03/Version-10.0.0-Released/>
- Kelvin today: Does it: `design_block.*` (place, save, update, 12 commands). Label auto-increment was not found.
- Proposal: A shared block library per user, a block remembers its checked parameters (regulator output voltage, feedback resistors), net labels are made unique on place by a rule, and a block carries its parts' MPNs so the BOM follows. Never: change a placed instance when the block library changes; offer 'update from block' as a diff.
- Doer: deterministic (agent can compose blocks from an intent)
- Size: M, crates/engine (design_block), crates/app
- Score: 4 x 4 x 3 = 48

### FRIC-27 Pick a part that is in stock, cheap and a library standard (basic parts)
- Stage: parts and libraries
- Who and how often: Anyone building with JLCPCB or similar; every part, every board; again on every stock change.
- Today in KiCad: Search the assembler's catalogue per part in a browser, compare basic and extended and stock, copy the number, come back, repeat until the BOM cost is acceptable.
- Evidence: "Claude helped me cut my BOM costs on JLCPCB/LCSC significantly by suggesting cheaper versions of the parts I was already using." <https://news.ycombinator.com/item?id=50085553> | Altium BOM Portal: "alternative supplier parts" with a "Confidence" rating from electrical and physical equivalency (vendor docs) <https://www.altium.com/documentation/altium-365/bom-portal/sourced-manufacturer-supplier-data> | kicad-jlcpcb-tools (2,186 stars): "Compare price and stock availability using compact indicators and hover details." <https://github.com/Bouni/kicad-jlcpcb-tools> | yaqwsx/jlcparts (855 stars): "Better parametric search for components available for JLC PCB assembly" <https://api.github.com/repos/ (stars read 2026-12-09)>
- Kelvin today: Part. Search and import show stock, price and basic/extended (`ax/src/parts.rs` `stock_line`). No roll-up of BOM cost and no substitution suggestion on an existing line.
- Proposal: In the BOM drawer: a cost and availability column per line, a total, and for any line that is out of stock or extended-and-expensive, a one-key 'swap for' with the closest equivalent that shares footprint and pinout. The swap writes a field only. Seen: a coloured chip per line. Never: change a footprint, value or pin mapping.
- Doer: both (equivalence rules deterministic; the agent chooses for ICs and explains)
- Size: L, crates/engine (parts), crates/app, crates/ax
- Score: 4 x 4 x 3 = 48

### FRIC-28 Catch acid traps, copper imbalance and via aspect ratio
- Stage: checks
- Who and how often: Everyone sending to a fab; every board.
- Today in KiCad: Read the fab's capability page and compare by eye; or wait for the fab's own review (JLCPCB offers a free DFM review).
- Evidence: "Acid Trap Geometry (Failure rate: 22%)", "Copper Balance Across Layers (Failure rate: 20%)", "Via Aspect Ratio (Failure rate: 15%)" (vendor blog numbers, AtlasPCB) <https://dev.to/abc_8b09c7009ee0029b85665/pcb-dfm-check-12-point-verification-before-ordering-with-failure-rates-from-200-monthly-reviews-1n9f> | "Over 60% have at least one DFM issue that would cause order rejection or yield reduction." (same vendor, own claim) <https://dev.to/abc_8b09c7009ee0029b85665/pcb-dfm-check-12-point-verification-before-ordering-with-failure-rates-from-200-monthly-reviews-1n9f> | Altium: "those drill bits must obey the aspect ratio limitations imposed by the fabrication house" <https://resources.altium.com/p/pcb-design-review-checklist-gets-you-manufacturing-quickly>
- Kelvin today: Not found in the preflight (KNOWN-114 lists what it does not check). KiCad 10.0.8 source (`pcbnew/drc/drc_rule.h`): has `track_angle` (tracks only) and `copper_sliver`, so acute-angle acid traps are partly covered for tracks; no via aspect-ratio, copper-balance or pour-angle constraint exists.
- Proposal: Add three checks to the preflight, each marked 'advice' with the numbers: copper density per layer pair, acute copper angles, via aspect ratio against the fab's table. Never: block a bundle on advice-level rows.
- Doer: deterministic
- Size: M, crates/engine (fab/checks)
- Score: 4 x 3 x 4 = 48

### FRIC-29 Rename a net everywhere
- Stage: schematic capture
- Who and how often: Everyone, many times per board.
- Today in KiCad: Edit one label, hunt for matching labels on other sheets and in the PCB, rename each by hand.
- Evidence: GitLab #5151 (16 upvotes): "you click on refactor and the tool does it for you" <https://gitlab.com/kicad/code/kicad/-/issues/5151> | "Putting one one on every wire of a large schematic seems really messy" <https://forum.kicad.info/t/less-messy-way-to-name-nets/10191>
- Kelvin today: Unknown whether the app has net-wide rename; `board.*` and `label.*` commands exist (no `net.rename` found in the inventory).
- Proposal: Editing a label offers 'rename this net everywhere' as the default; Kelvin shows the sheets and the PCB net classes it touches. Never: rename a net that has an ambiguous match without a list.
- Doer: deterministic
- Size: M, crates/engine (sch)
- Score: 4 x 3 x 4 = 48

### FRIC-30 Add and label test points and programming pads
- Stage: placement
- Who and how often: Everyone building firmware or debugging; every board.
- Today in KiCad: Place a test point footprint per rail and per signal, give it a label, check it is reachable and on one side. About 3 steps per point.
- Evidence: "Things like ... forgetting test points." <https://forum.kicad.info/t/pcb-design-review-checklist-before-fabrication/67579> | "Verify that programmable devices include accessible programming headers or test pads" <https://jak-services.github.io/en/pcb-design-rules.html> | "Solder in place, and label it “TP0” if you wish." (a test point added by hand after a DRC miss) <https://forum.kicad.info/t/last-mistakes-you-made-on-a-pcb-you-had-fabbed/7885>
- Kelvin today: Nothing found for test points as a feature; `crates/engine/src/fab/panel/features.rs` places panel fiducials and tooling holes only. The 3D classifier knows test points (`render/src/model3d/synth/classify.rs`).
- Proposal: A review check, not an auto-placer: for each power rail, reset, and programming net (SWD, JTAG, UART, I2C names) that has no pad, header or test point, list it as 'no probe access' with a one-key 'add test point at net end'. Never place without being asked.
- Doer: both (nets from names and rails are deterministic; which signals matter is an agent call)
- Size: M, crates/engine (ax/review), crates/app
- Score: 4 x 3 x 4 = 48

### FRIC-31 Work out track widths for controlled impedance from the fab's stackup
- Stage: board setup and stackup
- Who and how often: Anyone with USB, Ethernet, DDR, RF; every controlled-impedance board.
- Today in KiCad: Look up the fab's stackup, enter dielectric thickness and Dk into the calculator, solve width and gap for each layer and each pair (about 5 steps per layer), type widths into net classes, and repeat if the stackup changes.
- Evidence: plugin kicad-jlcpcb-tools: "It can be somewhat time consuming and repetative to update this file each time your layout changes" (JLC controlled-impedance workbook) <https://github.com/Bouni/kicad-jlcpcb-tools> | GitLab #11158 (25 upvotes): "Feature request: Better support for impedance matching" <https://gitlab.com/kicad/code/kicad/-/issues/11158> | "Impedance Stackup Feasibility (Failure rate: 8%)" (vendor blog) <https://dev.to/abc_8b09c7009ee0029b85665/pcb-dfm-check-12-point-verification-before-ordering-with-failure-rates-from-200-monthly-reviews-1n9f> | Altium: "Check impedance-controlled traces against the approved stackup" <https://resources.altium.com/p/pcb-design-review-checklist-gets-you-manufacturing-quickly>
- Kelvin today: Does most of it. `kelvin pcb stackup --list`, `--preset ID`, `--target CLASS=OHMS[d]` (`crates/ax/src/stackup.rs`) compute widths per layer from KiCad's transmission-line calculator at 1 GHz and bind net classes to tuning profiles, so routing takes the width per layer. KNOWN-114 notes the widths were not compared with the houses' own calculators. No JLC impedance workbook export.
- Proposal: Treat impedance as a net-class property: 'USB_D+/D- = 90 ohm differential' and the board follows the house stackup. Show a mismatch notice if the user's own track width differs from the computed width by more than the house tolerance (JLCPCB lists +-10%). Add the workbook export that JLCPCB asks for. Never: change a width on tracks the user routed by hand; only set the class and flag the difference.
- Doer: deterministic
- Size: M, crates/engine (fab/stackup), crates/ax
- Score: 3 x 4 x 4 = 48

### FRIC-32 Put each decoupling capacitor next to its power pin
- Stage: placement
- Who and how often: Everyone with ICs; every IC, every board.
- Today in KiCad: For each IC power pin, find the matching capacitor in the footprint list, drag it next to the pin, rotate so the ground pad faces the plane, route short stubs. About 4 steps per pin, 10 to 50 pins per board.
- Evidence: "Ensure each decoupling capacitor has its own dedicated, shortest-possible, low-inductance connection" <https://jak-services.github.io/en/pcb-design-rules.html> | "Things like incorrect trace width for current, missing decoupling capacitors, connector orientation issues, or forgetting test points." <https://forum.kicad.info/t/pcb-design-review-checklist-before-fabrication/67579>
- Kelvin today: Part. The review check `decoupling` (`crates/engine/src/ax/review/mod.rs`, 'a capacitor from that rail to ground within 6.35 mm') reports; it does not move parts. `board.autoplace_selected` exists (KiCad's old autoplacer).
- Proposal: Offer, never do silently: a 'Pull in' suggestion on a review finding that moves the capacitor to the nearest free spot beside the pin, oriented ground-side to the plane, as a ghost with accept or skip. The user's hand-placed parts are never moved unless that single part is the finding's subject. Never: move a part that is locked or was dragged in this session.
- Doer: both (candidate positions deterministic; the agent explains the ones it cannot place)
- Size: M, crates/engine (ax/review), crates/app
- Score: 5 x 3 x 3 = 45

### FRIC-33 Compare pinout and ratings when a part goes out of stock
- Stage: parts and libraries
- Who and how often: Anyone doing a respin or ECO; every shortage.
- Today in KiCad: Open two datasheets side by side, compare pin by pin, supply range, quiescent current, package; ~30 minutes per swap.
- Evidence: "two PDFs, open side-by-side, checking every parameter by hand including (especially) the footprint." <https://forum.kicad.info/t/how-do-you-guys-usually-handle-ic-shortages-ecos-without-missing-dumb-pin-differences/71925> | "Same SOT-23 footprint on paper, but pin 2 and 3 were swapped" (Oct 2026) <https://forum.kicad.info/t/how-do-you-guys-usually-handle-ic-shortages-ecos-without-missing-dumb-pin-differences/71925> | "I've begun testing KiCad AI tools and I think it would be easy for many of these to detect problems like this." <https://forum.kicad.info/t/how-do-you-guys-usually-handle-ic-shortages-ecos-without-missing-dumb-pin-differences/71925> | Altium BOM Portal "Confidence" rating (vendor docs) <https://www.altium.com/documentation/altium-365/bom-portal/sourced-manufacturer-supplier-data>
- Kelvin today: Part. `kelvin pcb diff` and `kelvin sch diff` show the changes after a swap; the datasheet reader (`parts/datasheet`) extracts pin tables. No side-by-side pin and rating comparison.
- Proposal: Select a part, ask 'replace with ...': Kelvin lists pin-by-pin differences from both datasheets with page references, flags swapped pins, ratings that differ, and footprint mismatches, and applies the swap only on accept. Never: apply a swap that moves a pin.
- Doer: agent (datasheet reading) with deterministic validators (pin count, names)
- Size: L, crates/ax (agent), crates/engine (parts)
- Score: 3 x 5 x 3 = 45

### FRIC-34 Set up library and settings after each KiCad upgrade
- Stage: new project
- Who and how often: Everyone; every major release (yearly).
- Today in KiCad: Reinstall, re-import settings, hotkeys and colours, re-add plugins, fix library tables.
- Evidence: "I then found of course that I had to manually copy my colour and hotkey preferences json files from 9.0 to 10.0." <https://forum.kicad.info/t/v10-windows-no-symbol-libraries-found/67890> | "I used the kicad-action-scripts ... it didn't work in KiCad 10 because it used some legacy APIs" <https://forum.kicad.info/t/via-stitching-in-kicad-v10/68443>
- Kelvin today: Does it: the start wizard imports KiCad settings and libraries; known issues in `~/kelvin-build/audit/kicad-veteran.md` (VET-01: the KiCad keymap preset is forgotten on launch).
- Proposal: Finish the migration: carry hotkeys, colours, library tables and plugin list in one preview, and remember the key preset. Never: write into the user's KiCad folder.
- Doer: deterministic
- Size: S, crates/app (start_wizard)
- Score: 3 x 3 x 5 = 45

### FRIC-35 Get the BOM and CPL to open without errors (no ref**, no UTF-16, no unannotated parts)
- Stage: fab outputs and ordering
- Who and how often: New users; one or two orders until it clicks.
- Today in KiCad: Find the odd reference in the CPL, fix the footprint in the library, re-export, re-upload.
- Evidence: "the cpl file shows ref** in the designator section when things like c1, c2, c3 should appear" (15,705 views) <https://forum.kicad.info/t/hello-i-am-having-problems-with-bom-and-cpl-files-for-jlcpcb/47187> | "Somehow got switched from UTF-8 to UTF-16… this was causing Chinese characters." <https://forum.kicad.info/t/bom-and-pnp-files-compatibility-nightmare/26091> | forum: "How to avoid references with Fabrication-Toolkit" (title) <https://forum.kicad.info/t/how-to-avoid-references-with-fabrication-toolkit/55422>
- Kelvin today: Does it: `assembly_checks` fails 'Reference designators ... not annotated' and warns on duplicates, writes UTF-8 (`UTF8_MARK` in `fab/assembly.rs`).
- Proposal: Keep the check; make it fix-in-place (jump to the part).
- Doer: deterministic
- Size: S, crates/engine (fab)
- Score: 3 x 3 x 5 = 45

### FRIC-36 Verify ground vias and return paths
- Stage: checks
- Who and how often: Careful engineers; every mixed-signal or high-speed board.
- Today in KiCad: Hunt for GND pins without a via, and connectors without return vias, by eye.
- Evidence: "Verify that all ground pins of components have at least one direct via connection to the ground plane" <https://jak-services.github.io/en/pcb-design-rules.html> | "Ensure the ground plane includes sufficient current-return vias near connectors, power entry points, and major load or return locations." <https://jak-services.github.io/en/pcb-design-rules.html>
- Kelvin today: Part. Pours checks exist for thermals; no ground-via check found.
- Proposal: A review check, and a one-key 'add via' on each finding. Never: add vias on pads that are fine-pitch without clearance preview.
- Doer: deterministic
- Size: S, crates/engine (ax/review)
- Score: 3 x 3 x 5 = 45

### FRIC-37 Check the fab's solder-mask minimums and the mask expansion against copper gaps
- Stage: checks
- Who and how often: Everyone; every board; the failure shows up after assembly.
- Today in KiCad: Turn on the mask layer in the 3D or Gerber view and look at every pad and trace by eye, then compare with the fab's mask-dam minimum read off its capability page. KiCad 10.0.8's DRC has `solder_mask_bridge` (DRCE_SOLDERMASK_BRIDGE) and a mask sliver constraint (SOLDER_MASK_SLIVER_CONSTRAINT), so the short in the 2017 story is caught today; the fab-specific minimum and the default expansion are not set from the fab.
- Evidence: "not changing KiCad's default solder mask clearance of 7.87 mil, even though I set my trace clearance to 6 mil ... This ended up creating a short circuit" <https://forum.kicad.info/t/last-mistakes-you-made-on-a-pcb-you-had-fabbed/7885> | "Missing or thin solder mask between pads ... can be spotted by simply turning on your solder mask layer during a final review" <https://resources.altium.com/p/pcb-design-review-checklist-gets-you-manufacturing-quickly> | "Solder Mask Dam Width (Failure rate: 28%)" (vendor blog) <https://dev.to/abc_8b09c7009ee0029b85665/pcb-dfm-check-12-point-verification-before-ordering-with-failure-rates-from-200-monthly-reviews-1n9f>
- Kelvin today: Part. The DRC port reports mask bridges and slivers under the project's rules. `fab/checks.rs` has no mask-dam or mask-expansion row against a house (not in KNOWN-114's list either, so it was likely never considered).
- Proposal: A preflight row: mask expansion plus pad size against the smallest copper gap and the fab's mask-dam minimum (JLCPCB LDI 3 mil in the vendor blog; check the fab page before shipping the number). The fab preset also writes the mask expansion in Board Setup (see the chore on fab rules at board creation FRIC-04). Never: change the mask settings of an existing board.
- Doer: deterministic
- Size: S, crates/engine (fab/checks)
- Score: 3 x 3 x 5 = 45

### FRIC-38 Attach a 3D model to every footprint
- Stage: parts and libraries
- Who and how often: Mechanical-minded designers and anyone exporting STEP; every board.
- Today in KiCad: Open footprint properties > 3D models > browse, set offset and rotation until it sits on the pads; per footprint.
- Evidence: KiCad 10: "starting with KiCad version 10 we are shipping STEP files only" <https://www.kicad.org/blog/2026/03/Version-10.0.0-Released/> | KiCad 11 development: "Show placeholder 3D models for footprints that have missing / unloadable 3D model files." <https://forum.kicad.info/t/post-v10-new-features-and-development-news/66611> | SnapMagic: 3D models "are not integrated with the footprint" <https://support.snapmagic.com/en/articles/5612390-how-to-add-libraries-on-kicad-using-snapeda-desktop-app>
- Kelvin today: Does it: `kelvin pcb models BOARD --fetch` (`ax/src/models.rs`), 'a button that fetches the missing models' and stand-in bodies (v0.2 notes), `board.auto_migrate_3d_models`.
- Proposal: Run the fetch silently on open when the project's network setting allows, report 'N of M footprints have models, K stand-ins' in the status bar. Never: attach a model that the footprint's courtyard does not agree with.
- Doer: deterministic
- Size: S, crates/ax
- Score: 3 x 3 x 5 = 45

### FRIC-39 Panelize with fiducials, tabs, rails and the fab's rules
- Stage: fab outputs and ordering
- Who and how often: Anyone with assembly or small boards; every panel.
- Today in KiCad: Append the board N times, draw rails, V-score or mouse-bite tabs, add fiducials and tooling holes, redo whenever the board changes.
- Evidence: KiKit (2,086 stars): "labour-intensive, error-prone and whenever, you change the board, you have to do it again." <https://github.com/yaqwsx/KiKit> | "simple panels are quite easy, anything else gets tedious very quickly." <https://forum.kicad.info/t/panelization-in-kicad/258> | "since I'm doing it dozens of times" (asks for a KiKit option) <https://forum.kicad.info/t/kikit-panelization-avoid-solder-mask-on-the-frame-tabs/62006>
- Kelvin today: Does it: `engine/src/fab/panel/` (tabs, rails, fiducials, V-score, checks against house limits, `MOST_BOARDS: 100`). Kelvin built-in plugin 'panelizer' (v0.2 notes).
- Proposal: Keep. Add: panel is a derived output from the board, rebuilt on release, with the fab's tab rules. Never: edit the source board.
- Doer: deterministic
- Size: S, crates/engine (fab/panel)
- Score: 3 x 3 x 5 = 45

### FRIC-40 Keep project libraries self-contained so the project opens anywhere
- Stage: new project
- Who and how often: Everyone sharing a project, every machine move.
- Today in KiCad: Add libraries to project tables, copy symbols into a project library, keep paths relative; after an upgrade, repair missing libraries.
- Evidence: "The trick is to use just one schematic symbol and footprint library each with your project." <https://hackaday.com/2017/05/18/kicad-best-practises-library-management> | "Library ‘4xxx’ ... not found." after upgrade (V10 packed and unpacked libraries) <https://forum.kicad.info/t/v10-windows-no-symbol-libraries-found/67890> | KiCad 9: embedded files ("fully self-contained KiCad files"; fixed in KiCad 9 for fonts, models, datasheets) <https://www.kicad.org/blog/2025/02/Version-9.0.0-Released/>
- Kelvin today: Part. Imported parts land in a project library `kelvin-parts`; `board.set_embedded_files` and embedded files exist (CMD list). A 'make this project self-contained' action was not found.
- Proposal: On 'Share' or zip, a check: every symbol, footprint and model used is either in a project library or embedded, otherwise copy it in and list it. Never: modify the global library.
- Doer: deterministic
- Size: S, crates/engine (project)
- Score: 3 x 3 x 5 = 45

### FRIC-41 Export schematic PDF, board images and 3D views for the repository and the assembler
- Stage: silkscreen and documentation
- Who and how often: Everyone who shares a board; every revision.
- Today in KiCad: Print schematic to PDF (set options), plot board views, render 3D with the right camera, save into the docs folder: 4 to 8 steps.
- Evidence: PcbDraw (1,466 stars): "Convert your KiCAD board into a nicely looking 2D drawing suitable for pinout diagrams" <https://api.github.com/repos/ (stars read 2026-12-09)> | "documentation outputs (schematics, images, 3D views, etc.)" <https://github.com/INTI-CMNB/KiBot/discussions/453> | "device documentation PDFs, 3D models for mechanical integration" <https://news.ycombinator.com/item?id=35922207>
- Kelvin today: Does most: `kelvin pcb export glb/pcb3d`, `kelvin render`, studio captures (`crates/ax/src/cli/pcb_studio.rs`), `kelvin pcb plot`. Not scheduled; no one-button docs folder.
- Proposal: A 'docs' recipe in the release action: schematic PDF per sheet, top and bottom renders at fixed angles, assembly drawing with reference designators, written next to the board and updated on each release. Never: change the user's colour theme in the exports.
- Doer: deterministic
- Size: S, crates/ax
- Score: 4 x 2 x 5 = 40

### FRIC-42 Keep sheet pins and hierarchical labels in sync
- Stage: schematic capture
- Who and how often: Anyone with hierarchical sheets; every hierarchy edit.
- Today in KiCad: Add a hierarchical label inside, add a matching sheet pin outside, check names; delete both when removing.
- Evidence: GitLab #9602 (9 upvotes): "Add Hierarchical pins manually and import pins from main sheet" <https://gitlab.com/kicad/code/kicad/-/issues/9602> | forum: "Linking between hierarchical sheets" (16 posts; title only) <https://forum.kicad.info/t/linking-between-hierarchical-sheets/51500>
- Kelvin today: Does it: `sheet.add_labels`, `sheet.sync_pin`, `sheet.cleanup_pins`, `sheet.autoplace_pins` (inventory).
- Proposal: On adding a hierarchical label, offer 'add pin to the parent sheet' as the default and place it. Never: delete a pin on the parent without a notice.
- Doer: deterministic
- Size: S, crates/app
- Score: 4 x 2 x 5 = 40

### FRIC-43 Make an interactive assembly guide for hand soldering
- Stage: bring-up and rework
- Who and how often: Anyone hand-assembling a prototype; every prototype.
- Today in KiCad: Run the plugin, set fields, open the HTML, check the part highlight.
- Evidence: Interactive HTML BOM (4,683 stars): "particularly useful when hand-soldering a prototype" <https://github.com/openscopeproject/InteractiveHtmlBom> | "Last Mistake was to get the orientation of this LED’s in the belt wrong." <https://forum.kicad.info/t/last-mistakes-you-made-on-a-pcb-you-had-fabbed/7885>
- Kelvin today: Does it: `kelvin pcb ibom BOARD` (`crates/ax/src/ibom.rs`, `engine/src/fab/ibom/`).
- Proposal: Include in the release recipe. Never: modify the board.
- Doer: deterministic
- Size: S, crates/ax
- Score: 4 x 2 x 5 = 40

### FRIC-44 Reuse the same output recipe across boards
- Stage: reuse in the next project
- Who and how often: Anyone with several boards; every project.
- Today in KiCad: Build a jobset in each project, or copy the file, fix paths and variants, rerun after each edit; reload PCB.
- Evidence: KiCad 9: "Independent jobset files are reusable as users may want to create output pipelines that they can apply across their projects for consistency." <https://www.kicad.org/blog/2025/02/Version-9.0.0-Released/> | GitLab #20162 (8 upvotes): "Jobset: Reload PCB from file" <https://gitlab.com/kicad/code/kicad/-/issues/20162> | GitLab #22849: "Jobset: Export each per Variant with and without variant subdirectory" <https://gitlab.com/api/v4/projects/kicad%2Fcode%2Fkicad/issues?order_by=popularity&sort=desc>
- Kelvin today: Does it: jobsets (CMD-0245, 0246, `Project manager jobset: Run all` CMD-1127); the jobset editor row 1126 'Save' is UNSURE in the inventory.
- Proposal: A recipe library (Fab JLCPCB, Docs, Release) that the new project copies without editing; a recipe is parameterized by the fab and revision. Never: run a recipe that writes outside the project.
- Doer: deterministic
- Size: S, crates/app (project_manager)
- Score: 4 x 2 x 5 = 40

### FRIC-45 Place mounting holes, fiducials and a clean board outline
- Stage: placement
- Who and how often: Everyone, every board.
- Today in KiCad: Add a mounting hole footprint, set the position numerically, repeat 3 or 4 times; draw the outline with Edge.Cuts arcs and lines, fillet corners by hand.
- Evidence: forum: "Is This the Correct Method for Mounting Hole Placement?" (title) <https://forum.kicad.info/t/is-this-the-correct-method-for-mounting-hole-placement/54136> | forum: "Can't figure out mounting holes, doesn't seem to work right" (title) <https://forum.kicad.info/t/cant-figure-out-mounting-holes-doesnt-seem-to-work-right/65798> | JLCPCB: "Min. Non-plated holes 0.50mm" <https://jlcpcb.com/capabilities/pcb-capabilities>
- Kelvin today: Part. Generic draw tools and `board_item.fillet_lines` exist. Panels get fiducials (`fab/panel`); single boards get none.
- Proposal: A 'Board frame' helper: pick a size and corner radius, Kelvin draws a closed Edge.Cuts rectangle with rounded corners and offers 4 mounting holes at fab-safe offsets (checked against the fab's hole-to-edge rule). Never: change an existing outline.
- Doer: deterministic
- Size: S, crates/engine, crates/app
- Score: 4 x 2 x 5 = 40

### FRIC-46 Check thermal reliefs, copper islands and slivers
- Stage: pours
- Who and how often: Everyone with pours; every board.
- Today in KiCad: Look for pads that float or fuse to planes, orphaned copper, and thin slivers by eye after refill.
- Evidence: "Thermal reliefs: Missing or unnecessary thermal reliefs might be present on some pads because there is a setting override in the PCB layout" <https://resources.altium.com/p/pcb-design-review-checklist-gets-you-manufacturing-quickly> | "Thermal Relief Connectivity (Failure rate: 10%)" (vendor blog) <https://dev.to/abc_8b09c7009ee0029b85665/pcb-dfm-check-12-point-verification-before-ordering-with-failure-rates-from-200-monthly-reviews-1n9f> | "Pads connected to large copper planes without thermal reliefs cannot be soldered reliably." <https://dev.to/abc_8b09c7009ee0029b85665/pcb-dfm-check-12-point-verification-before-ordering-with-failure-rates-from-200-monthly-reviews-1n9f>
- Kelvin today: Does it: review check `thermal` (IPC-2221A 9.1.3, one finding per pour).
- Proposal: Keep. Add a visual: highlight pads that are solid-connected on THT parts.
- Doer: deterministic
- Size: S, crates/engine (ax/review)
- Score: 4 x 2 x 5 = 40

### FRIC-47 Put the revision, date and commit on the board and the schematic
- Stage: silkscreen and documentation
- Who and how often: Everyone shipping revisions; every release.
- Today in KiCad: Edit the title block on each sheet, edit a silkscreen text on the board, remember to change both, and set a text variable.
- Evidence: 3devo: "put no version numbers in the kicad files themselves" so that manual exports read 'dev' <https://github.com/INTI-CMNB/KiBot/discussions/453> | GitLab #24373 (9 upvotes, 2026): "${VARIANT} Text variable not resolving in jobset output file names" <https://gitlab.com/api/v4/projects/kicad%2Fcode%2Fkicad/issues?order_by=popularity&sort=desc> | "Clear and consistent identification helps ensure everyone is working from the same version" <https://jak-services.github.io/en/pcb-design-rules.html>
- Kelvin today: Part. `board.set_title_block`, `text_variables.set`, `schematic.set_page_settings`. No commit hash or auto-revision variable found in `crates/engine/src/pcb/text_vars.rs`.
- Proposal: Built-in variables `${REVISION}`, `${DATE}`, `${COMMIT}` resolved at release time and shown as 'dev' in the editor; a silkscreen text that uses them is stamped by the release action. Never: edit a text the user typed literally.
- Doer: deterministic
- Size: S, crates/engine
- Score: 4 x 2 x 5 = 40

### FRIC-48 Length-match and skew-match by hand with meander tools
- Stage: routing
- Who and how often: Anyone with DDR, RGMII, parallel buses; per bus per revision.
- Today in KiCad: Select the net, press the tuning hotkey, drag a meander, check the length in the status bar, repeat per net (3 to 6 steps per net), redo after each reroute.
- Evidence: forum thread "KIWI Length Matching plugin works for you?" (plugin as workaround; title only) <https://forum.kicad.info/t/kiwi-length-matching-plugin-works-for-you/57268> | KiCad 10: "Time-domain tuning" and "support for Tuning Profiles" (fixed in KiCad 10: rules in time, not only length) <https://www.kicad.org/blog/2026/03/Version-10.0.0-Released/> | Kelvin's own v0.2 notes: "Skew matching. Kelvin does not lengthen nets to match each other." (docs/release/0.2.0-notes.md in the audit tree) <~/Honey/kelvin-wt/audit/docs/release/0.2.0-notes.md>
- Kelvin today: Part. Tune commands are ported (CMD-0479 to 0481) and the autorouter adds tuning patterns to nets with a length rule (`docs/release/0.2.0-notes.md`). Skew matching between nets is explicitly not done.
- Proposal: Make tuning a rule outcome: a net group with 'match within 0.1 mm' gets tuned to the longest member after routing, as one reviewable batch; the tracks that were already there stay as they were. Seen: a list of nets with before and after lengths. Undo: one step. Never: touch a net the user has routed by hand without showing it.
- Doer: deterministic
- Size: L, crates/engine (router), crates/app
- Score: 3 x 4 x 3 = 36

### FRIC-49 Name differential pairs and bind them to classes
- Stage: schematic capture
- Who and how often: Anyone with USB, Ethernet, LVDS; every pair, every board.
- Today in KiCad: Name nets with _P/_N suffixes (case-sensitive per tool), create net class, add pattern, set width and gap, then define pair in routing settings.
- Evidence: GitLab #4581 (23 upvotes): "Explicit differential pair definition in schematic" <https://gitlab.com/kicad/code/kicad/-/issues/4581> | GitLab #15836 (25 upvotes): "Bus member naming, allow postfix to support differential pairs" <https://gitlab.com/kicad/code/kicad/-/issues/15836>
- Kelvin today: Part. `kelvin pcb stackup --target 90d` binds a net class to an impedance; pair detection for the review check (`ax/review/signals.rs` `interface_of`) reads names.
- Proposal: Pick a net, say 'this is a differential pair at 90 ohm', and Kelvin names the partner, sets the class, width, gap and tuning profile. Never: rename a net without showing the list.
- Doer: deterministic
- Size: M, crates/engine, crates/app
- Score: 3 x 3 x 4 = 36

### FRIC-50 Replace a footprint without losing its place
- Stage: footprint assignment
- Who and how often: Everyone changing a part late; several times per board.
- Today in KiCad: Change Footprints dialog, then fix origin or orientation differences between libraries by hand, then re-route.
- Evidence: KiCad 11 development: "match pad positions" option because "the new footprint has the origin in a different position (e.g. pin 1 vs body centre) or has a different zero-orientation convention" (not in KiCad 10) <https://forum.kicad.info/t/post-v10-new-features-and-development-news/66611> | GitLab #5073 (8 upvotes): "add options to override/reconstruct footprint reference anchor" <https://gitlab.com/kicad/code/kicad/-/issues/5073>
- Kelvin today: Part. `board.exchange_footprints` and `footprint.recombine_pad`; no 'match pad positions' found.
- Proposal: Swap with pad matching: keep connected pads where they were, show the shift. Never: apply a swap that moves a connected pad more than a tolerance without a preview.
- Doer: deterministic
- Size: M, crates/engine
- Score: 3 x 3 x 4 = 36

### FRIC-51 Repeat one channel or sheet layout across identical channels
- Stage: placement
- Who and how often: Anyone with 2 to 16 identical channels (ADCs, LEDs, drivers); per board, repeated after edits.
- Today in KiCad: Lay out one sheet, place anchor footprints for every copy, select the anchor in the source, run the plugin, pick level, pick sheets, pick 3 tick boxes, delete old copies, OK: 9 listed steps, redone after each edit to the source.
- Evidence: Replicate Layout (138 stars): 9-step procedure incl. "Select whether you want to delete already laid out tracks/zones/text (this is useful when updating an already replicated layout)." <https://github.com/MitjaNemec/ReplicateLayout> | forum: "Replicate layout doesn't works with bus in hierarchical schematic" (title) <https://forum.kicad.info/t/replicate-layout-doesnt-works-with-bus-in-hierarchical-schematic/36349> | forum: "Replicating nested hierarchical Layout" (title) <https://forum.kicad.info/t/replicating-nested-hierarchical-layout/64971> | KiCad 9 added multi-channel design support (fixed in KiCad 9, still dialog-driven) <https://www.kicad.org/blog/2025/02/Version-9.0.0-Released/> | Atopile HN: "plenty of copy pasting bits of schematics to duplicate common functionality" <https://news.ycombinator.com/item?id=39263854>
- Kelvin today: Does it as ported KiCad: Repeat Layout (CMD-0688, `board.repeat_layout`, `pcbnew.Multichannel.repeatLayout`) and `board.repeat_sheet`.
- Proposal: Keep the command; add the follow-up: when the source channel changes, the copies show a pending 'update copies' item rather than diverging silently, with a diff of what would move. Never: overwrite a copy that the user has edited without listing the edits.
- Doer: deterministic
- Size: M, crates/app, crates/engine
- Score: 3 x 3 x 4 = 36

### FRIC-52 Produce BOM and CPL per variant
- Stage: fab outputs and ordering
- Who and how often: Anyone shipping 2+ assembly options; every variant, every revision.
- Today in KiCad: Export each variant separately, change DNP or fields, rename outputs, repeat; fabrication plugins did not support variants at first.
- Evidence: "On KiCad 10 boards with named design variants, compare and edit variants side by side and generate separate fabrication outputs." (plugin README) <https://github.com/Bouni/kicad-jlcpcb-tools> | forum: "JLCPCB Fabrication Toolkit and design variants issue" (title) <https://forum.kicad.info/t/jlcpcb-fabrication-toolkit-and-design-variants-issue/67972> | GitLab #23040 (14 upvotes): "A way to set Variant globally in a jobset" <https://gitlab.com/kicad/code/kicad/-/issues/23040> | KiCad 10: variants (fixed in KiCad 10) <https://www.kicad.org/blog/2026/03/Version-10.0.0-Released/>
- Kelvin today: Part. `variant.*` commands (CMD-1068 to 1075) and jobs carry a variant (`engine/src/jobs/params.rs`); whether `kelvin pcb fab` iterates variants was not traced.
- Proposal: Fab bundle has a 'for each variant' option producing one folder per variant, with a diff of what differs. Never: apply a variant's DNP to the base.
- Doer: deterministic
- Size: S, crates/engine (fab)
- Score: 3 x 3 x 4 = 36

### FRIC-53 Add ground stitching vias and keep the plugin working across releases
- Stage: pours
- Who and how often: Anyone with RF, USB, high-speed or EMC concerns; every such board.
- Today in KiCad: Install a stitching plugin, open its dialog, pick net, pitch, margin, run, then check clearances, then rerun after layout changes. After a KiCad major release the plugin may stop working.
- Evidence: "I used the kicad-action-scripts to generate stitching vias ... it didn't work in KiCad 10 because it used some legacy APIs" <https://forum.kicad.info/t/via-stitching-in-kicad-v10/68443> | "I think this feature should become a built-in feature, since it's a commonly used tool and most EDAs has built-in via stitching support." <https://forum.kicad.info/t/via-stitching-in-kicad-v10/68443> | GitLab #2082 (lp:#1731763) "Via Stitching" still open; KiCad 11 development has stitching merged (not in KiCad 10) <https://forum.kicad.info/t/post-v10-new-features-and-development-news/66611>
- Kelvin today: Does it: `kelvin pcb stitch BOARD --net NAME [--along edge|zone] [--spacing MM] [--offset MM]` and `board.stitch_vias` (`crates/ax/src/stitch.rs`, `engine/src/fab/stitch/`).
- Proposal: Keep the tool, add the 'it stays right' part: a stitching rule on the zone that re-evaluates when the board outline or the zone changes and proposes the diff, instead of a one-shot command. Never: add vias on a pour the user has not named; delete vias the user placed.
- Doer: deterministic
- Size: M, crates/engine (fab/stitch)
- Score: 3 x 3 x 4 = 36

### FRIC-54 Keep DNP and exclude flags consistent between BOM, CPL and fab
- Stage: fab outputs and ordering
- Who and how often: Anyone with optional parts; every board with DNP.
- Today in KiCad: Set 'Do not populate' on symbols and 'exclude from position file' on footprints, check both outputs.
- Evidence: Fabrication Toolkit: "Exclude DNP components from BOM"; "Select 'Exclude from board' or 'Exclude from BOM' in the symbol's attributes property" <https://github.com/bennymeg/Fabrication-Toolkit> | forum: "JLCPCB Fabrication Toolkit and design variants issue" (title) <https://forum.kicad.info/t/jlcpcb-fabrication-toolkit-and-design-variants-issue/67972>
- Kelvin today: Does it: `assembly_checks` rows 'Not populated', 'Not in the placement file', 'Left out of assembly'.
- Proposal: One DNP switch on the part drives both BOM and CPL, with the existing check as the guard. Never: drop a part with pads from the placement file silently.
- Doer: deterministic
- Size: S, crates/engine (fab)
- Score: 3 x 2 x 5 = 30

### FRIC-55 Write the fab notes and stackup table the fab reads
- Stage: silkscreen and documentation
- Who and how often: Anyone sending a controlled board; every such board.
- Today in KiCad: Add a text block with finish, thickness, copper weight, impedance, plus a stackup table; check it against what you set in Board Setup.
- Evidence: "Open your fab drawing and confirm it matches actual design intent" <https://dev.to/abc_8b09c7009ee0029b85665/pcb-dfm-check-12-point-verification-before-ordering-with-failure-rates-from-200-monthly-reviews-1n9f> | "Surface finish compatibility: Check fine-pitch pads, edge contacts, and other exposed copper features against the selected surface finish." <https://resources.altium.com/p/pcb-design-review-checklist-gets-you-manufacturing-quickly>
- Kelvin today: Part. `board.add_stackup_table`, `board.add_board_characteristics` exist (CMD-0582, 0722).
- Proposal: A 'Fab notes' item generated from Board Setup and the chosen fab, updated on save. Never: write a note that contradicts Board Setup.
- Doer: deterministic
- Size: S, crates/engine
- Score: 3 x 2 x 5 = 30

### FRIC-56 Renumber sheets and re-annotate in a consistent order
- Stage: annotation and ERC
- Who and how often: Anyone with 2+ sheets; every revision that adds a sheet.
- Today in KiCad: Edit page number per sheet one by one; reannotate whole sheet by sheet.
- Evidence: GitLab #16005 (12 upvotes): "the page number associated with a given hierarchical sheet can be edited, one sheet at a time" <https://gitlab.com/kicad/code/kicad/-/issues/16005> | GitLab #2403 (26 upvotes): "Allow more flexibility in annotation (reference designator) styles" <https://gitlab.com/kicad/code/kicad/-/issues/2403> | forum: "Sheet annotation does not start at first number" (title) <https://forum.kicad.info/t/sheet-annotation-does-not-start-at-first-number/61417>
- Kelvin today: Part. `schematic.annotate`, `board.reannotate`, Geographical Reannotate (CMD-0274), `sheet.set_page_number`; no global renumber.
- Proposal: Offer 'order sheets' once on opening the hierarchy tree and keep sheet numbers in tree order thereafter. Annotation never changes a designator already on a board without an explicit action. Never: reannotate a released design.
- Doer: deterministic
- Size: S, crates/engine (sch)
- Score: 3 x 2 x 5 = 30

### FRIC-57 Initialise version control, ignore files and history for every project
- Stage: revisions and version control
- Who and how often: Anyone with git; every new project.
- Today in KiCad: Run git init, write a .gitignore for backups, caches, fp-info-cache; commit; tag releases.
- Evidence: "Shifting left works for electronics just as well as it does for software." <https://news.ycombinator.com/item?id=35922207> | GitLab #16233 (8 upvotes): "Git Version Control: support switching to commits and tags" <https://gitlab.com/api/v4/projects/kicad%2Fcode%2Fkicad/issues?order_by=popularity&sort=desc>
- Kelvin today: Does it: `crates/engine/src/vcs/init.rs`, `.gitignore` template (`project/template.rs`), Local History (CMD-0460), branches, 3-way merge.
- Proposal: Keep it; add a 'tag this revision' that also stores the fab package and the preflight sheet. Never: push anywhere without being told.
- Doer: deterministic
- Size: S, crates/engine (vcs)
- Score: 3 x 2 x 5 = 30

### FRIC-58 Remember to add teardrops at the end
- Stage: pours
- Who and how often: Anyone making boards with small vias or rigid-flex; every board.
- Today in KiCad: Open Edit Teardrops, tick targets, apply to the board; redo after routing changes. 3 steps, and bugs in 10.0.7 reported.
- Evidence: "KICAD6.99-Finally added the teardrop feature (non - plugins)" (forum, 2022; fixed in KiCad 7) <https://forum.kicad.info/t/kicad6-99-finally-added-the-teardrop-feature-non-plugins-cont/36270> | "V10.0.7, wont apply teardrops" (forum thread, 2026, 9 posts) <https://forum.kicad.info/t/v10-0-7-wont-apply-teardrops/72212>
- Kelvin today: Does it as ported KiCad: `board.edit_teardrops` (CMD-0744), `teardrops.set` defaults (CMD-1060).
- Proposal: Treat as a project setting: teardrops on for vias and pads by default for 4+ layer or fine-pitch fab presets, regenerated when the layout changes, shown as generated geometry, never stored as hand-editable tracks. Never: add teardrops to a board the user has not opted into.
- Doer: deterministic
- Size: S, crates/engine
- Score: 3 x 2 x 5 = 30

### FRIC-59 Snap imported or old boards onto the grid
- Stage: placement
- Who and how often: Anyone migrating from Altium, Eagle or an older KiCad; each import.
- Today in KiCad: Select all footprints, set a grid, there is no snap command: move each by hand or run a script (KiCad 10 has importers for Allegro and PADS, which produce off-grid parts).
- Evidence: GitLab #17200 (32 upvotes): "PCB Editor: add option to align footprints to grid"; imports "extremely off grid" <https://gitlab.com/kicad/code/kicad/-/issues/17200> | KiCad 10: "KiCad 10 can now import designs from Allegro, PADS, and gEDA" (fixed: import, not grid cleanup) <https://www.kicad.org/blog/2026/03/Version-10.0.0-Released/>
- Kelvin today: Likely does: `item.align_to_grid` appears in the command inventory (`~/kelvin-build/audit/command-inventory.md`); whether it moves footprints by anchor or pad centre was not traced.
- Proposal: After any import (Altium, Eagle, PADS), show one line 'Footprints are off the 0.5 mm grid: snap anchors? (Undo restores)' with a preview of how far the parts move. Never: snap without telling the user, because snapping moves pads relative to routed tracks.
- Doer: deterministic
- Size: S, crates/engine
- Score: 2 x 3 x 5 = 30

### FRIC-60 Check board-to-board connector orientation and pin-1
- Stage: checks
- Who and how often: Anyone with multiple boards; every mating pair.
- Today in KiCad: Hold two board drawings up to each other; mirror in your head.
- Evidence: "My last mistake was reversing the power and ground of a daughter board connecting to a main board." <https://forum.kicad.info/t/last-mistakes-you-made-on-a-pcb-you-had-fabbed/7885> | "Ensure diodes, electrolytic capacitors, connectors, ICs, and LEDs have unambiguous orientation marks" <https://jak-services.github.io/en/pcb-design-rules.html>
- Kelvin today: Not found.
- Proposal: In the multi-board file (see the multi-board chore FRIC-62) show mated connector pairs with the mirrored pinout side by side. Never: guess a mating.
- Doer: deterministic
- Size: M, crates/engine
- Score: 2 x 4 x 3 = 24

### FRIC-61 Fan out BGA and fine-pitch parts
- Stage: routing
- Who and how often: Anyone with BGA or QFN; each such part.
- Today in KiCad: Place vias per ball, drag, shift. 15 to 100 balls per part, by hand.
- Evidence: GitLab #9568 (17 upvotes): "Automatic BGA Fanout" <https://gitlab.com/kicad/code/kicad/-/issues/9568> | "Common culprit: via arrays near dense BGA breakout routing." (drill-to-copper clearance, 32% of reviewed designs, vendor blog) <https://dev.to/abc_8b09c7009ee0029b85665/pcb-dfm-check-12-point-verification-before-ordering-with-failure-rates-from-200-monthly-reviews-1n9f>
- Kelvin today: Part. The autorouter (`board.autoroute`) routes open connections; no dedicated fanout command found.
- Proposal: A 'Fan out part' action with the fab's via rules; preview as ghost, accept as one undo step. Never: use a via size under the fab's minimum.
- Doer: deterministic
- Size: L, crates/engine (router)
- Score: 2 x 4 x 3 = 24

### FRIC-62 Keep several boards that share parts and connectors in sync
- Stage: reuse in the next project
- Who and how often: Anyone building a product with 2+ boards; every system.
- Today in KiCad: Open each project separately, keep connector pinouts in step by hand.
- Evidence: GitLab #15272 (36 upvotes): "[Feature Request] Master project for multiple boards" <https://gitlab.com/kicad/code/kicad/-/issues/15272> | GitLab #2355 (54 upvotes): "Multi project and multi document interface (MDI)" <https://gitlab.com/api/v4/projects/kicad%2Fcode%2Fkicad/issues?order_by=popularity&sort=desc> | KiKit: "multi-board project in KiCAD" <https://github.com/yaqwsx/KiKit>
- Kelvin today: Part. Projects open in tabs and a split view shows schematic and board (v0.2 notes); no cross-board connector check.
- Proposal: A 'system' file listing boards and their mating connectors; Kelvin checks that mated connectors have matching pinouts, and shows changes in one board as a note on the other. Never: edit the other board.
- Doer: deterministic
- Size: L, crates/engine (project), crates/app
- Score: 2 x 4 x 3 = 24

### FRIC-63 Prepare a bring-up sheet: rails, expected voltages, probe points, programming pins
- Stage: bring-up and rework
- Who and how often: Everyone with a fresh prototype; every first board.
- Today in KiCad: Re-read the schematic to list rails and test points, write expected voltages in a notebook, find pins on the board while probing.
- Evidence: IBOM: "particularly useful when hand-soldering a prototype" <https://github.com/openscopeproject/InteractiveHtmlBom> | "naturally the SPI pin out differs from what I had on the board" (a part swap found at bring-up, KiCad 5 era) <https://forum.kicad.info/t/last-mistakes-you-made-on-a-pcb-you-had-fabbed/7885>
- Kelvin today: Part. Rail detection and nominal voltages exist for review (`engine/src/ax/review/rails.rs` `volts_of`). No output.
- Proposal: A one-page bring-up sheet: rails with expected voltage and the part that makes it, reset and programming nets with test point or pad location, I2C addresses. Evidence for this item is thin (a gap I inferred from the review module). Never: invent a voltage; mark unknown as unknown.
- Doer: both
- Size: M, crates/engine (ax/review), crates/ax
- Score: 2 x 3 x 4 = 24

## 2. The twenty to ship first

Best value for effort, in the order I would build them. Sizes and scores are from section 1.

| # | Chore | Size | Score | Why now |
|---|---|---|---|---|
| 1 | FRIC-01 Rename and reorder BOM and CPL columns for each fab | S to M | 125 | The fab path exists for three houses; an editable export profile plus AISLER and a learn-from-sample EMS profile finishes it for little code. |
| 2 | FRIC-02 Run ERC, DRC, parity and zone refill before every export, and notice when they are stale | M | 100 | The costliest mistakes (stale zones, skipped DRC) happen on exports that bypass the fab bundle; one status chip closes it. |
| 3 | FRIC-04 Start every board with the fab's design rules, stackup and mask settings | M | 100 | Rules and stackup per fab already live in `fab/house.rs`; writing them at board creation removes 6 to 10 fields. |
| 4 | FRIC-13 Add PWR_FLAG to silence 'Input Power pin not driven' | S | 75 | Everyone hits it; the fix is mechanical; a small change in the ERC marker action. |
| 5 | FRIC-07 Tidy silkscreen: reference text size, position, overlap with pads, polarity marks, visible after assembly | M | 80 | An hour on every board with no tool in KiCad or Kelvin; deterministic placement with a preview. |
| 6 | FRIC-05 Put a JLCPCB/LCSC or MPN number on every BOM line | M | 80 | Data and import exist; proposing a number for existing lines is the missing step and saves minutes per line. |
| 7 | FRIC-08 Fix pick-and-place rotation and offset per part for the assembler | M | 75 | The commonest cause of a wrong assembly order; the table exists, a render check and a per-part fix make it trustworthy. |
| 8 | FRIC-06 Know what 'Update PCB from Schematic' will do before it does it | M | 80 | The split view already offers changes; make it the only path, with removals held. |
| 9 | FRIC-12 Fill MPN, manufacturer, datasheet and description on every part | S | 75 | Fills MPN, manufacturer and description from the record already fetched; no new network surface. |
| 10 | FRIC-11 Assign footprints to dozens of generic passives | S | 75 | A small project-default rule removes hundreds of assignments; safe because it only acts at placement. |
| 11 | FRIC-37 Check the fab's solder-mask minimums and the mask expansion against copper gaps | S | 45 | One preflight row on data the DRC already has; adds the fab's mask minimum and catches the 2017-style short earlier. |
| 12 | FRIC-22 Make the BOM and CPL unambiguous for the assembler (tolerance, voltage, dielectric, package) | S | 60 | Prevents the 0402 47k 1% versus NTC mix-up in KiCad issue 15255; a few lines in `fab/assembly.rs`. |
| 13 | FRIC-19 Upload the files and get a quote | S | 60 | An order sheet read from the board is cheap and carries no upload risk. |
| 14 | FRIC-47 Put the revision, date and commit on the board and the schematic | S | 40 | Three variables and a release hook; ends the hand-edited title block. |
| 15 | FRIC-25 Carry net classes, text variables, view presets and defaults from the last project | S | 60 | Copy setup from the last board; removes a repeated 15 minutes. |
| 16 | FRIC-14 Cut a release: tag, stamp, export every output, archive | M | 64 | Composes pieces that exist (gate, fab bundle, diff, renders, tag) into one action; what teams script in CI. |
| 17 | FRIC-30 Add and label test points and programming pads | M | 48 | A review check on nets Kelvin already classifies; offers a fix, never places. |
| 18 | FRIC-28 Catch acid traps, copper imbalance and via aspect ratio | M | 48 | Three advice rows (copper balance, aspect ratio, pour angles) that nobody has; ships as advice. |
| 19 | FRIC-16 Pick track widths for current and default via sizes per net class | M | 60 | IPC-2221 width per class current; one finding type that fills a gap the forum checklists name. |
| 20 | FRIC-10 Get one new part into the schematic with symbol, footprint and 3D model in one step | L | 75 | The drop target (ZIP, URL, MPN) is the biggest convenience win on the list but needs a reader per format; build the readers after the cheaper items. |

Build order logic: items 1 to 11 change a default or add one row or one action on code that exists (fab, parts, review, ERC); 12 to 15 are small; 16 to 20 compose or extend. None needs a new dependency. Item 20 is the only one that needs new readers per format.

## 3. "Default is already right"

Each row is a KiCad dialog or step that should not need to be opened in the common case. "Goes away" means the user is not asked; the setting stays reachable.

| # | KiCad step or dialog | What replaces it | Rule that must hold | Related chore |
|---|---|---|---|---|
| 1 | Board Setup > Design Rules > Constraints, Pre-defined Sizes and Solder Mask/Paste (6 to 10 fields copied from a fab page) | One choice at board creation, "Fabricate with JLCPCB 2 layer", default JLCPCB 2 layer 1.6 mm 1 oz. The fab's limits become the board's constraints and the mask expansion. | Never lower a rule the user raised; show one notice. | FRIC-04 |
| 2 | File > Plot dialog (about 12 layer ticks, protel names, X2, subtract mask) and Generate Drill Files dialog (format, units, zeros, map) | The fab bundle, which already picks them per house (`House::gerber_job`, `House::drill_job` in `crates/engine/src/fab/house.rs`). Plot and Drill stay for people who want them. | The bundle names the file set it wrote. | FRIC-03 |
| 3 | Fabrication Outputs > Component Placement dialog (units, format, side, SMD only, exclude DNP, one file) | CPL written in the assembler's format with its column names and rotation fixes. | Corrections are shown, not hidden. | FRIC-01, FRIC-08 |
| 4 | Symbol Fields Table > Export tab (format preset, delimiter, column order, group by) and the spreadsheet rename step | An export profile per assembler, remembered per project. | A column with no source stays empty and is reported. | FRIC-01 |
| 5 | Press B (Fill All Zones) before DRC and before plot; the DRC dialog's "refill zones" tick | A status chip and an automatic refresh in the background before any export. | Refill is one undo step; DRC markers never hide an error. | FRIC-02 |
| 6 | Update PCB from Schematic's three tick boxes (re-link footprints, delete extra footprints, replace footprints) | A list of pending lines on the board with additions applied and removals held. | Never delete a footprint or track that was not listed. | FRIC-06 |
| 7 | Assign Footprints (CvPcb) for each passive | A per-project default per family (R, C, L, LED), used at placement. | A footprint the user chose is never replaced. | FRIC-11 |
| 8 | Preferences > Manage Symbol Libraries and Manage Footprint Libraries, and Plugins > install from file, when adding one part | Drop the part ZIP or type the number; the project library takes it. | New files only, never overwrites a library part silently. | FRIC-10 |
| 9 | Footprint Properties > 3D Models > browse and offset | Fetch on open, stand-in body when missing (already built). | Never attach a model that disagrees with the courtyard. | FRIC-38 |
| 10 | Placing a PWR_FLAG symbol | A one-key action on the ERC marker. | Offered, not automatic; never on a net with a real driver conflict. | FRIC-13 |
| 11 | Edit Teardrops and Edit Text & Graphics Properties (silkscreen size and thickness) | Per-fab defaults: reference text size, teardrops on for vias in 4+ layer presets. | Only on boards that opted in. | FRIC-07, FRIC-58 |
| 12 | Title block fields and revision text on every sheet and on the board | `${REVISION}`, `${DATE}`, `${COMMIT}` resolved at release. | A literal the user typed is never replaced. | FRIC-47 |
| 13 | Net Classes dialog for each power rail and each pair | Classes proposed from rails (power-in pins, power symbols; `rails.rs`) and pair names, accepted with one key. | Proposal only; never rename a net. | FRIC-49, FRIC-16 |
| 14 | The stitching dialog (net, pitch, margin) as a separate trip | A stitching rule on the zone that re-proposes when the zone or outline changes. | Only on named pours. | FRIC-53 |
| 15 | Impedance calculator trips to get widths | The class carries "90 ohm differential"; widths follow the fab's stackup (built: `kelvin pcb stackup --target`). | Never change hand-routed tracks. | FRIC-31 |
| 16 | Opening each datasheet to check pins against the footprint | A mismatch list on placement, silent when it matches. | Never claim a match when the PDF did not parse. | FRIC-09 |
| 17 | Order forms: layers, thickness, finish, colour, min via, impedance | An order sheet read from the board, one copy button per field. | Nothing is uploaded. | FRIC-19 |
| 18 | "Assign LCSC Part #" field creation in the Fields Table | The field exists on first import and is proposed for the rest. | Overwrite nothing the user typed. | FRIC-05 |

What KiCad already fixed and is only inconvenient now: jobsets run the exports from one file (KiCad 9), embedded files remove the font and model path problem (KiCad 9), design blocks reuse sheets and layouts (KiCad 9 and 10), tables in every editor (KiCad 9), teardrops are built in (since the 6.99 cycle), time-domain tuning and tuning profiles (KiCad 10), a graphical rule editor (KiCad 10), pin and gate swap with annotation (KiCad 10, off by default), variants (KiCad 10), and "fix actions" on 25 ERC and DRC error types (KiCad 10). None of these reaches a fab-ready CPL, a per-fab rule set, or a silkscreen tidy.

## 4. Checks the software should run by itself

Union of the published review and fab checklists I read (Altium, the AtlasPCB DFM list, the JAK Services cheat sheet, the KiCad forum threads, JLCPCB's capability and KiCad pages, OSH Park and AISLER notes). One row per check. Column "KiCad 10" is what the 10.0.8 source has (`DRCE_*` or `ERCE_*` names from the files named in the preface, or a custom-rule constraint from `drc_rule.h`). Column "Kelvin" is what the audit tree has, with the file. "nobody" means neither has it as a default check. `fab` means in the fab preflight (`crates/engine/src/fab/checks.rs`); `review` means the agent review (`crates/engine/src/ax/review/`).

| # | Check | Source | KiCad 10 | Kelvin | Nobody has it? |
|---|---|---|---|---|---|
| 1 | Copper layer count offered by the fab | JLCPCB capabilities (1 to 32 layers) | no | fab: yes (`board_checks`, 'Copper layers') |  |
| 2 | Board outline closed and inside the fab's size range | JLCPCB capabilities, Altium checklist | outline closed: `DRCE_INVALID_OUTLINE`; size range: no | fab: yes ('Board outline') |  |
| 3 | Minimum track width and spacing against the fab | JLCPCB, DFM list (45% failure rate, vendor) | yes if the user types the fab's numbers (`TRACK_WIDTH`, `CLEARANCE`) | fab: yes (`track_checks`, house limits by copper weight) |  |
| 4 | Annular ring against the fab | JLCPCB (PTH ring >= 0.20 mm 2 layer), DFM list (38%) | yes (`DRCE_ANNULAR_WIDTH`) | fab: yes (`ring_check`) |  |
| 5 | Drill size, hole to hole, hole to copper | JLCPCB, DFM list (32%) | yes (`DRCE_DRILL_OUT_OF_RANGE`, `DRCE_HOLE_CLEARANCE`, `DRCE_DRILLED_HOLES_TOO_CLOSE`) | fab: partly; KNOWN-114 says inner via hole to copper, plated hole to copper, via hole to track are not in the house table |  |
| 6 | Copper to board edge | JLCPCB, DFM list (18%) | yes (`DRCE_EDGE_CLEARANCE`) | via the DRC in `fab/checks.rs` `drc_checks` |  |
| 7 | Solder-mask bridge and sliver | Altium checklist, DFM list (28%) | yes (`DRCE_SOLDERMASK_BRIDGE`, mask sliver constraint) | same DRC; no fab-minimum row | fab minimum is nobody's |
| 8 | Mask expansion default against trace clearance and the fab | KiCad forum, 2017 ('7.87 mil') | no (the bridge check catches the result, not the cause) | no | yes (as a default-vs-fab check) |
| 9 | Silkscreen over pads, silk to edge, silk to mask | JLCPCB (0.15 mm), DFM list (12%), JAK | yes (`DRCE_SILK_CLEARANCE`, `DRCE_SILK_EDGE_CLEARANCE`, `DRCE_SILK_MASK_CLEARANCE`) | same DRC; no tidy |  |
| 10 | Silkscreen text height and thickness | JAK | yes (`DRCE_TEXT_HEIGHT`, `DRCE_TEXT_THICKNESS`) | same DRC |  |
| 11 | Reference designators exist on the plotted silkscreen | KiCad forum ('forgot to enable the reference designators') | no | no | yes |
| 12 | Polarity and pin-1 marks present and visible after assembly | JAK, Altium | no | no | yes |
| 13 | Zones filled and current | OSH Park, KiCad forum | DRC refills on request | fab: refills in memory (`check_zones`) |  |
| 14 | Unconnected items and shorts | all lists | yes (`DRCE_UNCONNECTED_ITEMS`, `DRCE_SHORTING_ITEMS`) | fab: 'Unrouted connections' |  |
| 15 | Schematic and board parity, missing, extra, duplicate footprints | all lists | yes (`DRCE_SCHEMATIC_PARITY`, `DRCE_MISSING_FOOTPRINT`, `DRCE_EXTRA_FOOTPRINT`, `DRCE_DUPLICATE_FOOTPRINT`) | same DRC |  |
| 16 | Power input pin not driven | KiCad forum | yes (`ERCE_POWERPIN_NOT_DRIVEN`); fixing it is manual (PWR_FLAG) | ported ERC |  |
| 17 | Unannotated or duplicate reference designators | KiCad forum (CPL 'ref**') | yes (`ERCE_UNANNOTATED`, `ERCE_DUPLICATE_REFERENCE`, with fix actions in 10) | fab: yes ('Reference designators') |  |
| 18 | Every BOM line has an assembler part number | JLCPCB, AISLER (MPN) | no | fab: yes warn ('Part numbers', `assembly_checks`) |  |
| 19 | Part number is of the form C1234 | JLCPCB | no | fab: yes ('odd_part_numbers') |  |
| 20 | Part is in stock; basic versus extended; lifecycle and second source | HN thread, JAK ('Check component availability and second sources'), Altium | no | import shows stock and class (`ax/src/parts.rs`); no check on an existing BOM | yes (as a BOM check) |
| 21 | DNP and excluded parts consistent between BOM and CPL | Fabrication Toolkit README | no | fab: yes ('Not populated', 'Left out of assembly') |  |
| 22 | CPL rotation matches the assembler's library | JLCPCB, KiCad forum | no | fab: 51-row table (`fab/rotations.rs`), no previewer check | partly |
| 23 | Courtyard missing, malformed, or overlapping (placement spacing) | Altium ('Component spacing') | yes (`DRCE_MISSING_COURTYARD`, `DRCE_MALFORMED_COURTYARD`, `DRCE_OVERLAPPING_FOOTPRINTS`) | same DRC |  |
| 24 | Through-hole pad with no hole, PTH or NPTH inside a courtyard | JAK ('through-hole pads ... plated') | yes (`DRCE_PAD_TH_WITH_NO_HOLE`, `DRCE_PTH_IN_COURTYARD`, `DRCE_NPTH_IN_COURTYARD`) | same DRC |  |
| 25 | Acute-angle copper (acid traps) | DFM list (22%) | tracks only, via custom rule (`TRACK_ANGLE_CONSTRAINT`); pours no | no | yes for pours |
| 26 | Copper slivers | DFM list | yes (`DRCE_COPPER_SLIVER`) | same DRC |  |
| 27 | Copper balance between layers | DFM list (20%) | no | no | yes |
| 28 | Via aspect ratio against thickness | DFM list (15%) | no | no | yes |
| 29 | Impedance target feasible on the stackup | DFM list (8%), Altium | no (calculator only) | widths computed (`kelvin pcb stackup`), no feasibility check | yes |
| 30 | Trace width sufficient for the current | KiCad forum checklist, JAK | no | no | yes |
| 31 | Decoupling capacitor near each power pin | JAK, Microchip note in `review` | no | review: yes (`decoupling`, 6.35 mm) |  |
| 32 | Crystal loop area and distance | ST note | no | review: yes (`crystal`) |  |
| 33 | Differential pair skew and coupling | TI, Intel notes in `review` | constraints if the user writes rules (`SKEW`, `DIFF_PAIR_GAP`, `MAX_UNCOUPLED`) | review: yes (`pairs`) |  |
| 34 | Thermal reliefs on through-hole pads and pours | Altium, DFM list (10%) | starved thermal only (`DRCE_STARVED_THERMAL`) | review: yes (`thermal`) |  |
| 35 | Test point or header on programming, debug and each rail | KiCad forum, JAK | no | no | yes |
| 36 | Mounting holes present, NPTH size and edge distance | JLCPCB (NPTH 0.50 mm) | partial (`HOLE_SIZE`, `EDGE_CLEARANCE`) | no | yes |
| 37 | Fiducials for assembly (3 on a panel) | search summary only; unverified | no | panel adds them (`fab/panel`); no check on a single board | yes |
| 38 | Gerber set complete and re-rendered | DFM list, KiCad forum ('missing drill file') | no | fab: preflight sheet renders every layer from the files (`fab/preflight.rs`) |  |
| 39 | Config, strap and address pins at a defined level | JAK | no | no | yes (agent) |
| 40 | IC power pins all connected and decoupled per datasheet | JAK | no (ERC pin types only) | review `power` for rails only | yes (agent) |
| 41 | ESD protection node order (connector, TVS, then IC) | JAK | no | no | yes (agent) |
| 42 | Connector and part current and thermal ratings | JAK | no | no | yes (agent) |
| 43 | Footprint against the datasheet land pattern | KiCad forum, JAK | no (library mismatch only: `DRCE_LIB_FOOTPRINT_MISMATCH`) | created parts verified (`parts/check.rs`); placed parts not audited | yes |
| 44 | Symbol pinout against the datasheet | KiCad forum (MOSFET D/S swap) | no | no | yes |
| 45 | Board-to-board connector pin-1 and mirror | KiCad forum, JAK | no | no | yes |
| 46 | Ground via at each ground pin and return vias at connectors | JAK | no | no | yes |
| 47 | Slot or cutout not crossed by copper after refill | JAK ('guard barriers') | partial (`DRCE_TEXT_ON_EDGECUTS` is text only; clearance to edge covers slots) | no | yes |
| 48 | Fonts embedded or present on the fab's side | OSH Park, AISLER known issues | an option to embed (KiCad 9); no warning | no | yes |
| 49 | Small board needs panelization or tabs | JLCPCB capabilities | no | panel builder checks rails and house limits | partly |
| 50 | Copper weight against minimum feature size | Altium checklist | no | fab: yes (`Copper::of(board)` house limits by weight) |  |
| 51 | Surface finish against fine-pitch pads | Altium checklist | no | no | yes |
| 52 | Via-in-pad fill and cap requirement flagged | Altium checklist, GitLab #20661 | no | no | yes |
| 53 | Creepage and clearance for high voltage | Altium checklist (HV), KiCad constraint | yes if the user writes it (`DRCE_CREEPAGE`) | ported DRC |  |

53 checks. Counted from the table: the KiCad 10.0.8 DRC and ERC have 15 of them outright and several more through custom rules; Kelvin's fab preflight has 14 (and the agent review 4 more); 24 rows are marked 'yes' in the last column, meaning nobody has them as a default check.

## 5. Fab house hand-off

What I could read for each house. Kelvin's current presets are `jlcpcb`, `pcbway`, `oshpark` (`crates/ax/src/fab.rs` usage line); there is no AISLER preset. KNOWN-114 states that no order was ever placed with any house, so none of Kelvin's output has been accepted by a real order.

| | JLCPCB | PCBWay | OSH Park | AISLER |
|---|---|---|---|---|
| Fabrication files | Gerber zip + drill (Excellon); KiCad gerber job file dropped when names change (`bundle.rs`) | Gerbers, drill, IPC netlist (from its plugin) | `.kicad_pcb` accepted directly (processed with the latest stable KiCad, 9.x when the page was written), or gerbers with KiCad names auto-detected | `.kicad_pcb` upload, or AISLER Push plugin; ODB++ also accepted |
| Naming | Per-house `upload_name` in `fab/house.rs` | not read | "We detect KiCad's output filenames automatically" | not read |
| Assembly files | BOM: Comment, Designator, Footprint, JLCPCB/LCSC Part #; CPL: Designator, Mid X, Mid Y, Layer, Rotation (mm) | BOM needs designator, quantity and MPN, plugin exports PnP (from a search summary of PCBWay's help center, not fetched) | no assembly | BOM and P'n'P from the Push plugin; MPN field named Mpn, MPN, mpn or AISLER_MPN, auto-assign only on a 100% MPN match |
| Rotation and position fixes | needed; plugin table of regexes; no standard zero ("expects customer data to be oriented the way the parts happen to be reeled") | not read | n/a | not read |
| Rules the file is checked against | 3/3 mil HDI lines; via 0.15/0.25 mm min; NPTH 0.50 mm; PTH ring 0.20 mm (2 layer); pad to silk 0.15 mm; via hole to track 0.2 mm; edge safety 0.2 mm | Kelvin's own table (`house.rs`, `pcbway_limits`); PCBWay's page was not read | design rules are not read from `.kicad_pro` on upload; zones not refilled; fonts fall back unless embedded (KiCad 9+) | custom fonts are not processed on direct upload; KiCad 5 thermal reliefs too thin; no assembly for 6 layers via Push (their notes) |
| Special | impedance workbook asked for controlled-impedance boards | place order from the plugin | 2 layer: $5 per square inch, 3 copies, ENIG, 9 to 12 days | revisions per push |
| In-tool ordering | Fabrication Toolkit and kicad-jlcpcb-tools are plugins; JLCPCB API keys need a long application ("several weeks of emailing back and forth") | PCBWay plugin places the order | upload site | AISLER Push |

What one command per fab has to do (`kelvin pcb fab --preset <house>`), in order:

1. Load the board and its project rules; refuse if the project's own DRC rules are missing (OSH Park's lesson: the rules file is not in an upload).
2. Refill zones in memory and run DRC with the project's rules, then with the house's limits under the board's copper weight and layer count. Fail on errors, warn on advice. (Done for three houses, KNOWN-114 lists what is missing.)
3. Plot the layers the house wants with its naming, drill files in its format, outline and X2 attributes as it needs. Zip with the house's name. (Done.)
4. Write BOM and CPL with the house's column names, UTF-8, mm, with rotation and offset corrections, DNP and exclude flags honoured, part numbers filled or flagged. (Done for the three; AISLER MPN column missing.)
5. Embed or flag fonts; embed the stackup; write the controlled-impedance workbook where the house asks. (Not done.)
6. Render every produced layer and write the preflight sheet with the order options read off the board (layers, thickness, finish, size, min via, copper weight), one copy button per field. (Sheet done; order options sheet not done.)
7. Print the exit code and the next step. Upload nothing.

## 6. Parts and libraries: from a distributor page to a placed part with footprint and 3D model

Steps below are counted from the cited instructions or reports. Where I have no vendor page that I could read, I count from a user's own report and say so.

| Route | Steps today | Where it hurts | Source |
|---|---|---|---|
| Stock KiCad library | search symbol (1), place (2), choose footprint if not linked (3), check against datasheet (4, usually skipped) | missing parts: "not included in the library" pushes users to routes below | forum 53300 |
| SnapMagic (SnapEDA) desktop app | 8 listed: open app, search, pick KiCad, Add to Library, wait, KiCad opens the PCB editor, add footprints, find the symbol (may need a KiCad restart), then import 3D separately | "3D models are not integrated with the footprint"; needs a restart; schematic side is not connected through an API | `support.snapmagic.com` article 5612390 |
| Ultra Librarian by hand | about 8: download, unzip, add `.lib` to symbol libraries, place, add `.pretty` in Manage Footprint Libraries, rebuild netlist, fix footprint nickname:name, re-update | a wrong table entry gives "footprint not found in any libraries"; 7,682 views on one thread | forum 21847 |
| EasyEDA or LCSC (easyeda2kicad) | one-time: pip into KiCad's own Python (long macOS path); per part: find C-number (1), run the CLI with `--full` (2), add symbol library (3), add footprint library (4), place (5), set LCSC field (6); KiCad 8 can also import whole EasyEDA projects and libraries | install friction; the model path; no stock or price | `easyeda2kicad.py` README (1,800 stars), KiCad 8 post |
| Manufacturer download | download (1), unzip (2), read the license, add libraries (3 and 4), check holes and mask against the datasheet (5), place (6) | "I spent an entire day fiddling with menus and settings" after a board came back with tight holes | forum 53300 |
| Kelvin today | `kelvin lib import C2040` or the palette form `part.import` (1), place (2); KLC fixes and verification run inside | LCSC only; no ZIP drop; no MPN or URL input; stock and price shown at import but not kept with the part | `crates/ax/src/parts.rs`, `engine/src/parts/` |

The shortest path Kelvin could offer:

1. One drop target in the window (and one palette entry): a part number, a distributor or manufacturer URL, an MPN, or a ZIP or folder from SnapMagic, Ultra Librarian or a manufacturer. Kelvin detects what it got.
2. It resolves to a record (the LCSC record is built; the others need a reader per format), writes symbol, footprint and model into the project library, runs the KLC and datasheet checks, and shows the part with a before and after of anything it changed. Zero library table dialogs.
3. "Place it" is the next key. The LCSC, MPN and manufacturer fields are already filled and the stock and class are shown.
4. When no record exists, drop the datasheet PDF: Kelvin reads pin table and land pattern (built: `parts/datasheet`, `parts/create`), shows the draft with the page numbers, and writes the part on confirm.

Total after the part is chosen: 2 keys. The agent is the right doer for: finding a part from a description, choosing among equivalents, and reading a hard datasheet. Plain code is the right doer for format detection, library writes, KLC rules and checks.

## 7. What the tool must not automate

Where engineers say automation gets in the way, with sources. The owner's contact said of autorouters, in chat: "It kinda just messes my stuff up icl" (`~/kelvin-build/audit/router-user-feedback.md`). The independent reads below say the same thing in other words.

| Source | What it says | Rule that follows |
|---|---|---|
| HN 43499992 (autorouters, 396 points), thrtythreeforty | "the typical auto router opinion of aesthetics is \"lol.\" So a lot of effort that could be spent typing in rules and cleaning up aesthetics is often spent just routing the damn board manually." | Cleanup that costs more than the work saved is a loss. A route is a preview the user accepts; one undo step. |
| HN 43499992, Animats and bsder | "Real Men Don't Use Autorouters"; "PCB autorouters are a pain in the ass that never work." | Do not make routing the default flow. Offer it for a named net group and keep hand-routed tracks as they are. |
| Flux's own post on AI Auto-Layout (vendor) | "traditional auto-routers ... producing layouts that are messy, hard to debug, and frustrating to refine"; "By the time you've configured everything, you might have already routed the board manually." It also shows the proposed routing for review. | Setup cost counts. Derive constraints from what exists (net classes, rails, pairs), and always show the proposal first. |
| KiCad forum 71403 (agentic MCP, Aug 2026), lufe | "I would have done a better layout for these three components faster than typing that prompt (we are talking about seconds)." | Do not ask the user to type for what two keystrokes or a good default does. The agent is for judgement work, not for chores a rule can do. |
| Same thread, the plugin's author | "I did not want the AI itself deciding that a PCB was correct. KiCad does the verification." | The agent proposes; deterministic checks decide. Every agent finding cites its evidence. |
| HN 35732042 (ChatGPT for hardware), hammyhavoc | "A hallucination could be a much more expensive problem than someone simply making a basic mistake that someone might otherwise catch" | Never present agent output as a verified fact; show page, pin and net. |
| KiCad 10 release thread, pin and gate swap | "This feature is not without risks, as it will modify your schematic-local symbols to not match the library symbols, so it is disabled by default." | Automation that rewrites the user's data is off by default. |
| GitLab #7272 (13 upvotes) | users want a "dry run" and "the option to disable (ignore) individual actions" for update from schematic | Per-item control beats an all-or-nothing tick box. |
| KiCad forum 30539 and 55877 | "refuse to just stay in place"; "The whole thing is a big mess, I'm not even trying to understand it." | Updates that move or delete parts without a visible list destroy trust. |
| KiCad forum 7885 (maui, 1.21Gigawatts) | maui asks for an 'ask to proceed' dialogue before export; 1.21Gigawatts notes automatic refill costs performance on old machines | Prefer a quiet check and a clear status over a blocking dialog; run in the background. |
| KiCad forum 53300 (joojala) | "Nobody but the designer of the board can take responsibility for the design. You can not externalize these factors." | The software prepares; the designer signs. No automatic acceptance of a part, a footprint or a fab option. |
| KiCad forum 24497 and 65580 (paulvdh, davidsrsb) | KiCad "has always favoured using generic symbols and footprints and avoided \"atomic\" symbol+footprint+3d model approach used by Eagle etc. The atomic model scales badly into huge libraries." | Do not bind footprint to symbol for good. Bind per project, as a default the user can change. |
| HN 50085553 (amelius) | "It's a pity JLCPCB always wants to nudge me towards their own EDA tools." | Fab-specific helpers must write open files and ask nothing of an account. No lock-in. |

Rules that follow, stated once:

1. Never change an item the user placed, routed, typed or locked, unless that single item is the subject of the action the user chose.
2. Every automatic change shows before it applies (a preview or a list) or is announced in one line and undoable in one step. Silent changes are limited to derived, regenerable data (a fill, a teardrop, a stitch result) that the user did not draw.
3. Automation that rewrites user data is off by default and says what it will rewrite.
4. A check blocks only what is certain (a closed outline, an unannotated reference). Advice never blocks.
5. An agent's output is a proposal with evidence. A deterministic check verifies the facts it cites; unverifiable claims are dropped, not softened.
6. Nothing leaves the machine without a button that names where it goes.

## 8. Sources

Every URL I read or tried. Kind: read = fetched and read; partial = first post only; search = surfaced by a search result and quoted from its summary, not fetched; title = seen only as a title in a listing; failed = could not be read.

1. [read] https://forum.kicad.info/t/bom-and-pnp-files-compatibility-nightmare/26091 : 2020, 1,916 views: JLC rejects KiCad CSV; 'not possible to get rotation right'; UTF-16 header trap
2. [read] https://forum.kicad.info/t/jlcpcb-bom-and-pick-and-place/19016 : 2019, 18,032 views: 'convoluted and non intuitive BOM process'; converter script pointer
3. [read] https://forum.kicad.info/t/pos-file-component-rotation/23242 : 2020, 4,066 views: SSOP, SOIC, SOT-23 rotation errors; JLC rejected for 'missing drill file'
4. [read] https://forum.kicad.info/t/fabrication-toolkit-not-compatible-with-jlcone-required-bom/72131 : Oct 2026: toolkit output not accepted by JLCONE; users convert pos file with own scripts
5. [read] https://forum.kicad.info/t/pcb-design-review-checklist-before-fabrication/67579 : Mar 2026: a 40+ item checklist; 'ERC - I have never even tried to run it.'
6. [read] https://forum.kicad.info/t/importing-parts-is-a-pain/53300 : 2024, 2,075 views: part import pain; 'Nobody but the designer ... can take responsibility'
7. [read] https://forum.kicad.info/t/how-do-you-guys-usually-handle-ic-shortages-ecos-without-missing-dumb-pin-differences/71925 : Oct 2026: LDO swap with swapped pins; two PDFs side by side
8. [read] https://forum.kicad.info/t/change-column-names-in-cpl-output/36381 : 2022, 1,482 views: renaming CPL columns by hand every export; sed script; rotation per part
9. [read] https://forum.kicad.info/t/hello-i-am-having-problems-with-bom-and-cpl-files-for-jlcpcb/47187 : 15,705 views: CPL designators show ref**
10. [read] https://forum.kicad.info/t/kicad-parts-manager-free-local-component-selection-and-library-import-tool-windows-beta/71998 : Oct 2026: a new community tool for part selection and import (shows demand)
11. [read] https://forum.kicad.info/t/footprint-associations-update-pcb-from-schematic/55877 : 2024: three tick boxes, UUID versus reference, 'a big mess'
12. [read] https://forum.kicad.info/t/how-is-pcbnew-supposed-to-handle-footprints-with-update-pcb-from-schematic/30539 : 2021: connectors that 'refuse to just stay in place' after update
13. [read] https://forum.kicad.info/t/panelization-in-kicad/258 : 2014, 13,006 views: panels 'tedious'; no board cloning
14. [read] https://forum.kicad.info/t/less-messy-way-to-name-nets/10191 : 2018, 9,132 views: net naming and classes
15. [read] https://forum.kicad.info/t/how-to-assigning-real-part-numbers-to-components/35512 : 2022, 13,345 views: part-number field 'a bit of a pain'; LCSC field and KiBoM
16. [read] https://forum.kicad.info/t/the-most-useful-and-easy-way-to-create-foot-print-and-symbol/65580 : Nov 2025: 'generic symbols and footprints' versus atomic parts
17. [read] https://forum.kicad.info/t/power-pin-not-driven/38363 : 2022, 4,472 views: PWR_FLAG explained
18. [read] https://forum.kicad.info/t/how-to-confirm-the-footprint-from-mouser-digikey-with-datasheet/46558 : 2023: distributor footprint versus datasheet; 'double checking every footprint'
19. [read] https://forum.kicad.info/t/automatic-assignment-of-footprint-and-3d-model/24497 : 2020: wish for MPN to footprint; 'copy the first resistor'
20. [read] https://forum.kicad.info/t/last-mistakes-you-made-on-a-pcb-you-had-fabbed/7885 : 8,904 views, 64 likes, KiCad 5 era: 40 real mistakes; stale zones; refdes not plotted; mask clearance; MOSFET D/S swap
21. [read] https://forum.kicad.info/t/kicad-agentic-mcp-an-ai-assistant-that-edits-your-board-through-kicads-own-api-and-lets-kicad-decide-whether-the-result-is-good/71403 : Aug 2026, 31 likes: third-party agent plugin; 'faster than typing that prompt'
22. [read] https://forum.kicad.info/t/v10-windows-no-symbol-libraries-found/67890 : Mar 2026, 3,239 views: V9 to V10 library and settings migration
23. [read] https://forum.kicad.info/t/help-importing-part-from-ultra-librarian/21847 : 2020, 7,682 views: Ultra Librarian import by hand
24. [read] https://forum.kicad.info/t/via-stitching-in-kicad-v10/68443 : Apr 2026: stitching plugin broke on KiCad 10
25. [read] https://forum.kicad.info/t/kicad-version-control-and-merging/1975 : 2016, 17,306 views: merging KiCad files in git
26. [read] https://forum.kicad.info/t/kikit-panelization-avoid-solder-mask-on-the-frame-tabs/62006 : 2025: 'doing it dozens of times'
27. [read] https://forum.kicad.info/t/post-v10-new-features-and-development-news/66611 : KiCad 11 development feed: match pad positions, diff and merge, stitching, headless API
28. [read] https://forum.kicad.info/t/post-v9-new-features-and-development-news/58848 : KiCad 10 development feed: ERC/DRC fix actions, variants, pin swap risk note
29. [read-partial] https://forum.kicad.info/t/kicad6-99-finally-added-the-teardrop-feature-non-plugins-cont/36270 : 2022: teardrops announced in the 6.99 cycle (first post only)
30. [read] https://gitlab.com/kicad/code/kicad/-/issues/15255 : 11 upvotes: placement file columns; EMS cannot tell 0402 47k variants apart
31. [read] https://gitlab.com/kicad/code/kicad/-/issues/7272 : 13 upvotes: dry run per action for sch to pcb update
32. [read] https://gitlab.com/kicad/code/kicad/-/issues/16005 : 12 upvotes: global page renumbering
33. [read] https://gitlab.com/kicad/code/kicad/-/issues/17200 : 32 upvotes: align footprints to grid
34. [read] https://gitlab.com/kicad/code/kicad/-/issues/13268 : 10 upvotes: import view presets from other projects
35. [read] https://gitlab.com/kicad/code/kicad/-/issues/5151 : 16 upvotes: rename all associated net names
36. [read] https://gitlab.com/api/v4/projects/kicad%2Fcode%2Fkicad/issues?order_by=popularity&sort=desc : the 100 most upvoted open issues and keyword searches; titles and upvotes for #9568, #15272, #2355, #19115, #4581, #15836, #22842, #2403, #11158, #7597, #5073, #9602, #15770, #18070, #23040, #20162, #21770, #14428, #24373, #16233
37. [read] https://github.com/Bouni/kicad-jlcpcb-tools : README (2,186 stars): JLC outputs, parts DB, rotation manager, impedance workbook, variants
38. [read] https://github.com/bennymeg/Fabrication-Toolkit : README (717 stars): rotation and position offsets, DNP exclusion, JLC formats
39. [read] https://github.com/yaqwsx/KiKit : README (2,086 stars): panelization and presets; 'labour-intensive, error-prone'
40. [read] https://github.com/INTI-CMNB/KiBot : README (768 stars): scriptable fab and doc outputs
41. [read] https://kibot.readthedocs.io/en/latest/configuration/outputs.html : KiBot output list (gerber, position, bom, ibom, pcb_print) and preflight run_drc
42. [read] https://github.com/INTI-CMNB/KiBot/discussions/453 : 3devo's KiBot and GitHub Actions workflow; version stamping; release diffs
43. [read] https://github.com/MitjaNemec/ReplicateLayout : README (138 stars): nine-step replicate procedure
44. [read] https://github.com/openscopeproject/InteractiveHtmlBom : README (4,683 stars): hand-assembly BOM
45. [read] https://github.com/uPesy/easyeda2kicad.py : README (1,800 stars): LCSC to KiCad library incl. 3D; pip into KiCad's Python
46. [read] https://api.github.com/repos/ (GitHub API) : stars and push dates for 20 plugin and tool repositories on 2026-12-09
47. [read] https://news.ycombinator.com/item?id=50085553 : Oct 2026, 147 points: AI KiCad 10 MCP; parts sourcing dominates time; JLC API key delay
48. [read] https://news.ycombinator.com/item?id=35922207 : CI/CD with KiCad and Gitlab, 232 points: one engineer's EMS packages and part-database checks
49. [read] https://news.ycombinator.com/item?id=35732042 : Flux ChatGPT for hardware, 312 points: hallucination objection
50. [read] https://news.ycombinator.com/item?id=31108652 : Melting KiCad, 278 points: opinions that other tools have a better UX (disagreeing views)
51. [read] https://news.ycombinator.com/item?id=43499992 : Autorouter lessons, 396 points: autorouter distrust
52. [read] https://news.ycombinator.com/item?id=49198464 : Launch HN ProvenMetal: AISLER and JLCPCB pricing exchange (context for AISLER)
53. [read] https://news.ycombinator.com/item?id=39263854 : Atopile, 595 points: copy-pasting schematic blocks; interfaces
54. [read] https://www.kicad.org/blog/2026/03/Version-10.0.0-Released/ : KiCad 10 release notes
55. [read] https://www.kicad.org/blog/2025/02/Version-9.0.0-Released/ : KiCad 9 release notes
56. [read] https://www.kicad.org/blog/2024/02/Version-8.0.0-Released/ : KiCad 8 release notes: EasyEDA import
57. [read] https://www.kicad.org/blog/2023/02/Version-7.0.0-Released/ : KiCad 7 release notes (read; no teardrop mention found)
58. [read] https://www.kicad.org/blog/ : index of KiCad 10.0.x releases up to 10.0.9 RC1
59. [read] https://jlcpcb.com/help/article/how-to-generate-the-bom-and-centroid-file-from-kicad : JLCPCB KiCad 10 guide, updated 2026-11-10: native BOM and CPL need renaming
60. [read] https://jlcpcb.com/capabilities/pcb-capabilities : JLCPCB limits
61. [read] https://jlcpcb.com/blog/ai-tools-for-pcb-design : JLCPCB's map of AI tools by workflow stage
62. [read] https://docs.oshpark.com/design-tools/kicad/ : OSH Park KiCad notes: rules not in uploads, refill, fonts
63. [read] https://docs.oshpark.com/services/two-layer/ : OSH Park 2 layer service and specs
64. [read] https://www.pcbway.com/helpcenter/generate_gerber/How_to_Export_Gerber__BOM__and_Pick_and_Place_Files_in_KiCad_9_0.html : PCBWay KiCad 9 export page and its plugin
65. [read] https://community.aisler.net/t/kicad/88 : AISLER Push plugin; MPN auto-assign; revisions
66. [read] https://community.aisler.net/t/known-pcb-design-tools-issues-and-limitations/2633 : AISLER known issues: fonts, thermal reliefs, ODB++
67. [read] https://support.snapmagic.com/en/articles/5612390-how-to-add-libraries-on-kicad-using-snapeda-desktop-app : SnapMagic desktop app steps for KiCad (up to v6)
68. [read] https://resources.altium.com/p/pcb-design-review-checklist-gets-you-manufacturing-quickly : Altium DFM and layout review checklist
69. [read] https://dev.to/abc_8b09c7009ee0029b85665/pcb-dfm-check-12-point-verification-before-ordering-with-failure-rates-from-200-monthly-reviews-1n9f : AtlasPCB 12-point DFM list with failure rates (vendor's own numbers)
70. [read] https://jak-services.github.io/en/pcb-design-rules.html : JAK Services design review checklist
71. [read] https://flux.ai/p/blog/ai-design-reviews : Flux AI design reviews (vendor)
72. [read] https://flux.ai/p/blog/introducing-ai-auto-layout : Flux AI auto-layout (vendor)
73. [read] https://docs.horizon-eda.org/en/latest/pool-why.html : Horizon EDA pool design
74. [read] https://hackaday.com/2017/05/18/kicad-best-practises-library-management : KiCad library management best practices (2017)
75. [search] https://www.altium.com/documentation/altium-365/bom-portal/sourced-manufacturer-supplier-data : Altium BOM Portal: live supply data, alternates with confidence (surfaced by search, vendor documentation)
76. [search] https://prodocs.easyeda.com/en/pcb/order-order-pcb : EasyEDA Pro order flow (surfaced by search; quote taken from the search result)
77. [search] https://www.pcbway.com/blog/News/PCBWay_Fabrication_Toolkit_for_Kicad_23c41e77.html : PCBWay plugin announcement (search summary)
78. [search] https://horizon-eda.readthedocs.io/en/latest/pool-mgr.html : Horizon pool manager, 'Create Part from Part' (search summary)
79. [search] https://github.com/neilenns/KiBot-CICD-Template : KiBot CI template (search summary)
80. [search] https://github.com/alphaseneca/kiforge : KiForge tag-triggered release exporter (search summary)
81. [search] https://github.com/yaqwsx/jlcparts and https://github.com/yaqwsx/PcbDraw : star counts only (GitHub API)
82. [title] https://forum.kicad.info/t/(search listing) 72040 Design Blocks auto-increment : title seen in the forum search listing; thread not read
83. [title] https://forum.kicad.info/t/(search listing) 64971 Replicating nested hierarchical layout : title seen in the forum search listing; thread not read
84. [title] https://forum.kicad.info/t/(search listing) 36349 Replicate layout bus : title seen in the forum search listing; thread not read
85. [title] https://forum.kicad.info/t/(search listing) 54136 Mounting hole placement : title seen in the forum search listing; thread not read
86. [title] https://forum.kicad.info/t/(search listing) 65798 Mounting holes : title seen in the forum search listing; thread not read
87. [title] https://forum.kicad.info/t/(search listing) 61417 Sheet annotation start : title seen in the forum search listing; thread not read
88. [title] https://forum.kicad.info/t/(search listing) 29074 Common layout for hierarchical : title seen in the forum search listing; thread not read
89. [title] https://forum.kicad.info/t/(search listing) 67972 Fab Toolkit and variants : title seen in the forum search listing; thread not read
90. [title] https://forum.kicad.info/t/(search listing) 55422 Avoid references with Fab Toolkit : title seen in the forum search listing; thread not read
91. [title] https://forum.kicad.info/t/(search listing) 57268 KIWI length matching plugin : title seen in the forum search listing; thread not read
92. [title] https://forum.kicad.info/t/(search listing) 72212 Teardrops 10.0.7 : title seen in the forum search listing; thread not read
93. [title] https://forum.kicad.info/t/(search listing) 49365 Teardrops 8.0.1 : title seen in the forum search listing; thread not read
94. [title] https://forum.kicad.info/t/(search listing) 51500 Linking between hierarchical sheets : title seen in the forum search listing; thread not read
95. [failed] https://esp32.com/viewtopic.php?p=154499 (bot challenge) : could not be read; not used
96. [failed] https://sschueller.github.io/posts/ci-cd-with-kicad-and-gitlab (empty page) : could not be read; not used
97. [failed] https://jlcpcb.com/blog/pcb-design-mistakes-and-how-to-avoid-them (empty) : could not be read; not used
98. [failed] https://www.reddit.com/r/KiCad (blocked) : could not be read; not used
99. [failed] https://app.ultralibrarian.com/content/help/?kicad.htm (script wall) : could not be read; not used
100. [failed] https://support.snapeda.com and https://www.snapeda.com/about/import/kicad/ (404) : could not be read; not used
101. [failed] Purdue ECE477, UIUC ECE445 and PCBPower DFM checklist PDFs (no text extractor) : could not be read; not used
102. [failed] https://aisler.net/help/design-rules (community landing page) : could not be read; not used
103. [failed] https://www.pcbway.com/helpcenter/design_instruction/How_to_generate_Gerber_files_from_KiCad.html (404) : could not be read; not used
104. [failed] https://github.com/bennymeg/Fabrication-Toolkit/main README (404; master read) : could not be read; not used

Totals: 74 read (one of them first post only), 7 search-summary only, 13 title only, 10 failed or blocked.

## 9. Not covered

- Reddit (r/KiCad, r/PrintedCircuitBoard, r/AskElectronics, r/electronics) refused automated reads, so there is no Reddit quote in this report. The owner's own collected complaints (`~/kelvin-build/audit/router-user-feedback.md`) are an AI search summary and I used them only for the owner's quoted chat lines.
- EEVblog forum: one search returned no list of KiCad annoyances and the threads I tried are not read here.
- PDFs I could not text-extract: Purdue ECE 477 PCB verification checklist, UIUC ECE 445 PCB checklist (FA25), PCBPower DFM checklist. Their contents are not used. Several checklist rows come only from HTML pages (Altium, AtlasPCB, JAK Services).
- JLCPCB's "6 critical PCB design mistakes" blog page, SnapEDA's own KiCad import page, Ultra Librarian's help page, PCBWay's design-rule page, AISLER's design-rule page, and the PCBWay plugin page returned empty, a 404 or a script wall. PCBWay and AISLER rule numbers are therefore not stated beyond what their plugin or notes say.
- Altium, EasyEDA Pro, Fusion, DipTrace and LibrePCB: I read vendor documentation only for Altium, EasyEDA Pro, Flux and Horizon, no independent user reviews of them. "What users praise as it just does it" is therefore thin: JLC and EasyEDA's integrated ordering, Altium's live supplier data and alternates, Flux's review and auto-layout are described by vendors. Fusion, DipTrace and LibrePCB were not reached.
- tscircuit, atopile: read only through HN threads (atopile 39263854); their documentation was not read.
- Plugins whose install counts the KiCad plugin manager shows (not reachable): I used GitHub stars as the proxy. PlaceBySch, HierPlace, KiBuzzard use, KiCost use, kifield, kicad-git-filters, PcbDraw (stars only), Freerouting (stars only), KiCost, SamacSys, Component Search Engine were not read in depth.
- Hacker News and the KiCad forum are skewed to people who write on forums; production engineers who never post are under-represented.
- Kelvin: the app path of most commands (whether a command is reachable from a menu and how it behaves in the window) was not traced here; I cite the command inventory and the engine file. No Kelvin binary was run.
- The 2017 to 2018 forum threads (KiCad 5 era) are used for human patterns, not current behaviour; where KiCad 10 differs I say so.
- Counts of steps are my reading of the cited instructions and the menu paths; they were not timed.
