# pcbnew members: three improvements per definition (2026-12-16)

The findings below describe the original source review. The counts and linked tables reflect the regenerated index. See [integration results](../README.md) for later checks. The first builder left the third recommendation blank for 90 classes. The builder now checks every row and explicitly labels proposed coverage checks with `f`.

**Verdict.** Most of the pcbnew package has no defect that a source read can show. The concrete gaps cluster in a few places. Fix these first:

1. **`GetTextBox` refuses rotated text, but KiCad never rotates it** (M-PY-01). KiCad's `EDA_TEXT::GetTextBox` returns the unrotated box at any angle. The engine's `item.text_line_box` already ports that. Partly fixed in the tree: `PCB_TEXT` and `PCB_FIELD` now use it, and the other text classes still raise.
2. **`TextHitTest` hits empty corners of rotated and knockout text** (M-PY-03). It tests the axis-aligned bounding box. KiCad rotates the point into the text frame.
3. **One save is several commits** (M-PY-05). `BOARD._flush` sends title block, per-item settings, an `UpdateItems` commit, a `CreateItems` commit and a `DeleteItems` with no commit. A failure part way leaves the earlier parts applied. 147 definitions reach `_flush`.
4. **Shape geometry starts a hidden server** (M-PY-13). 111 `SHAPE_*` methods come from tables and run as engine `shape.call` queries. With no board loaded, the first call writes an empty board and starts `kelvin api serve`. Every call is one IPC round trip.
5. **136 definitions truncate floats with `int()`** (M-PY-06). KiCad's SWIG wrapper raises `TypeError` instead. `SetWidth(0.2e6)` works in Kelvin and fails in KiCad. A millimetre value such as 1.6 becomes 1 nm with no error.
6. **The gap table is out of step with the code in two rows.** `EDA_TEXT_SET._field_text_box` raises `NotImplementedError` and has no row. The `PCB_TABLE.ViewGetLOD` row names a raise that no longer exists. The gap test in `crates/api` should catch both on its next run.

The five named reads each get three items in [named.json](named.json). The sharpest: `pad.polygon` promises the mask shape but returns copper without the mask margin (M-OP-01). It also answers a front outline for a back pad, because the layer defaults to `F.Cu` (M-OP-02). `text.extents` accepts a 1 nm size and measures the stroke font in place of a missing font, without saying so (M-OP-04). Its rotation follows KiCad's handler line for line in source. The numbers are not compared yet (M-OP-05). `specFromDatasheet` skips the path checks and the page cache of `kelvin.datasheet` (M-JS-01).

## Files

| File | Holds |
| --- | --- |
| [build.py](build.py) | The builder. It parses each module with `ast`, never imports pcbnew, and refuses to finish on an unknown recommendation id. Runs in about 1 s. |
| [definitions.tsv](definitions.tsv) | 3,595 definitions (212 functions, 3,383 methods) and 218 classes. Each row has a category, `module:line`, signals and three ranked items as `rec\|value\|s or f\|status\|why`. |
| [inherited.tsv](inherited.tsv) | 7,132 inherited lookups (`Class.member` to its owning definition and category). |
| [named.json](named.json) | `board.origin`, `item.bounding_box`, `pad.polygon`, `text.extents` and `kelvin.parts.specFromDatasheet`, audited by hand against KiCad 10.0.8 source. |
| [recommendations.json](recommendations.json) | 21 new recommendations (M-PY-01 to 13, M-OP-01 to 06, M-JS-01 and 02) in the schema of `../opus`. Reused ids keep their K-* and S-* names. |
| [summary.json](summary.json) | Counts, cross-checks and the lists behind the numbers below. |

```sh
python -B docs/audit/2026-12-16/members/build.py
```

## Numbers

| Measure | Value |
| --- | --- |
| Index rows matched to an AST node | 3,595 of 3,595, including 111 table-installed shape methods and 26 `ZONE_SETTINGS` lambdas |
| Members after inheritance | 10,178 (the earlier 10,177 plus `Session.commit`, added at 18:13) |
| Class lineage from AST C3 equals the index | 210 of 218. Seven get bases at run time. `TRACK_STATIC_VIEW` is a renamed private `PCB_TRACK`. |
| Categories | unsupported 193, file effects 32, state mutation 881, adapter 954, accessor 1,354, pure helper 181 |
| Definitions with three concrete items | 147 with three, 279 with two, 986 with one and 2,183 with none |
| Index effects column versus this builder's file category | 3,588 agree, 7 differ (listed in `summary.json`) |
| Inherited members that always raise `NotImplementedError` | 75, across 36 classes (M-PY-12) |

**Categories.** The six categories are tested in this order, and the first match wins:

- **unsupported**: the body always raises, or it does nothing beyond a warning.
- **file effects**: it writes a file directly, through `_files`, or through the server's `SaveDocument`.
- **state mutation**: it reaches `_touch`, a server write or a `self` assignment.
- **adapter**: it asks the server, starts a `kelvin` child process or delegates in one call.
- **accessor**: it reads its own state.
- **pure helper**: none of the above, and it is a module function or a static method.

Signals propagate through module calls, imports (local imports included), `self` calls resolved by the index lineage, subclasses of the owner, and `X(...).method` when at most four classes define the method.

**Unsupported splits in two.** 55 definitions raise `NotImplementedError`, and each gets M-PY-08 at value 3 with its gap reason. 138 always raise `TypeError` or `SystemError`, as KiCad's SWIG wrapper does for the same call forms. Those are exact ports, such as `EDA_ITEM.IsType` and `str_utf8_Map.asdict`. They get M-PY-08 at value 1, which warns at test time and keeps the behaviour.

**Concrete versus filler.** An item marked `s` comes from a fact at the cited line. An item marked `f` is the category check, valued 1 at most and ranked last: a parity check against KiCad's module (S-PY-11), a served-value comparison (S-IPC-02) or a missing docstring (S-PY-12). Each filler names what to compare, such as the proto field or the engine query. 2,183 definitions have no concrete gap. Most are accessors of proto fields. This mapping does not invent three defects where the source shows none.

## Status drift during this run

Another session edited the package while this ran. `build.py` probes the tree each time it runs, so statuses follow the tree:

| Rec | State at about 18:25 |
| --- | --- |
| M-PY-01 | Partly in tree: `PCB_TEXT` and `PCB_FIELD` fixed. |
| M-PY-02 | In tree, uncommitted: `FILE_OUTPUTFORMATTER` writes through `_files.write`, which syncs and keeps the mode. |
| M-PY-04 | Partly in tree: `pcbnew_index.tsv` gained an effects column at 18:13. Check that `python.rs` prints it. |
| M-PY-11 | In tree: the two shadowing cases found at 18:10 (`PCB_TARGET.TransformShapeToPolygon`, `PCB_TABLE.ViewGetLOD`) were changed by 18:20. |
| S-PY-02, S-PY-03, S-PY-04, S-PY-05, S-PY-07, S-PY-09 | In tree: `_host.py` finds the program, applies the run budget, keeps stderr and warns once for editor-only calls. `_board.py:1100` stops a dropped board's server with `weakref.finalize`. |
| S-PY-01, S-PY-08 | One raw site is left: `PLOT_CONTROLLER.OpenPlotfile` creates the output folder with `os.makedirs` outside `_files`, so the run report does not list it. Server-side saves (`Session.save`, `save_as`) are also missing from the Python run report. |

## Limits

- Source only. No build, binary, server, KiCad module, GUI, network or agent was used. "In tree" means the code is present and uncommitted, not that it passes tests.
- Call resolution is static. Calls through attributes of arbitrary objects can be missed, and the four-candidate rule can over-reach. The seven file-category disagreements with the index effects column show the size of both.
- M-PY-06 assumes SWIG's default conversion, which rejects floats for `int` parameters. Confirm it with the S-PY-11 harness on the PC before changing 136 sites.
- `named.json` is hand-written. `build.py` does not regenerate it.
