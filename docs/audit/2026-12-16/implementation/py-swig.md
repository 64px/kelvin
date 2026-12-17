# pcbnew SWIG integer boundaries (M-PY-06) and dropped errors (M-PY-09)

State: implemented in `crates/api/python/pcbnew`, tested on macOS with a stand-in `kipy`. Nothing ran against real `kipy`, protobuf, a board or Windows. No build and no Rust test ran.

## Oracle

The same calls ran in KiCad 10.0.7's SWIG `pcbnew` (`/Applications/KiCad`, settings and cache redirected to a scratch folder; the user's KiCad settings files kept their write times) and in this package. The target version is 10.0.8. KiCad's answers:

- A float, a string or `None` for an `int` or enum raises `TypeError`. A value past 32 bits raises `OverflowError`. `True` is accepted.
- `unsigned int` and `EDA_ITEM_FLAGS` refuse negative values.
- The `std::optional<int>` lengths that have a typemap raise `TypeError("Need an int or None")`, and `SystemError` past 32 bits.

Before the change the package accepted floats and strings at most of these sites and truncated them.

The probe scripts were lost when the scratch folder was emptied during the run. The expected messages in the test are what remains of them.

## What changed

- `_swig.py`: two private guards, `_swig_int` and `_swig_optional_int`.
- Layer and item-type functions; track, via, pad, footprint and target setters; teardrop, plot parameter, plotter, drill writer, connectivity, board layer count, layer depth, element visibility, zone priority and fill flag, `SEG` and `VECTOR2I` methods use them.
- A refused value raises before the item is touched.
- `True` is now accepted by `PCB_TARGET` setters and connectivity layer arguments, which refused it.
- M-PY-09 needed no production change: no broad handler in the current package drops an error silently.

## Tests

`crates/api/python/tests/test_pcbnew_swig_ints.py`, 7 tests. All `test_pcbnew_*.py` files pass.

| Mutation, on a scratch copy | Result |
| --- | --- |
| Each guard call replaced by `int(...)`, one at a time | 143 of 143 sites of this change fail the test |
| Same, at `Mils2IU` (added by the units owner with this guard) | survives this test; it is theirs to cover |
| Type check, range check, unsigned range, optional type, optional range removed from the guards | each fails |
| Every guard back to `int(...)` at once | 429 failing cases |
| `except Exception: pass`, bare `except: pass`, `suppress(Exception)` planted in `_drill.py` | each fails |
| Public `int_argument` planted in `_geometry.py` | fails |

Without a range check, a layer count of `2**70` does not return: the first mutation run hung there. The test stubs the layer builders so that it fails instead.

## Actions for other owners

1. Index owner: run `python tools/ax/pcbnew_index.py`. It was regenerated while the guards were still public and lists `int_argument` and `optional_int` (rows near 399 and 409). `--check` fails now, also on the units owner's new signatures.
2. A snapshot for a proof run (`access16-pass9`) was being taken before the guards became private. It may hold the public names.

## Not covered

| What | State |
| --- | --- |
| `_board.py` (8 sites in the audit), `_items_text.py` (16), `_eda_text_set.py` (1) | other owners, unchanged |
| `_item_geometry.py`, `_items_view.py`, `_via_extra.py`, `_track_extra.py` overrides (`HitTest`, `FlashLayer`, pad and track `TransformShapeToPolygon`, mask margins) | keep their own guards. In the probe they refused floats with a `PADSTACK` message, refused `True` where KiCad accepts it, and some did not check the range |
| `std::optional<int>` thermal gap, `LINE_STYLE` in `SetDash` | KiCad refuses every value, also an int. Ints (and `None` for the gap) still work here |
| `VECTOR2I.SetX`, `SetY`, `GetGerberProtelExtension` | not in KiCad's module; unchanged, `SetX` still truncates |
| `wxPoint` and `wxSize` `Set`, `Resize`, item assignment | still take floats; KiCad's behaviour not probed |
| `BOARD_ITEM.HitTest` accuracy, `PlotPoly` past 32 bits | KiCad's overload message differs; this package names the argument |
| `MARKER_BASE` setters, `PLOTTER.Text`, `BOARD.AddArea` | types read from KiCad's signatures, not probed by call |
| `EDA_SHAPE` polygon arguments, `SetPrimaryDrillSizeX` and `Y`, tertiary drill | method name in the message not confirmed |
| `SetDrillShape`, `SetDrillSizeX`, `SetDrillSizeY` on a pad | refuse correctly, but name the `SetPrimaryDrill...` method |
| KiCad's "Additional information" tail on overload errors | not reproduced by the new guards |

## Broad handlers that stay

- `plugins.py` (3) records the failure, as `kicadplugins.i` and `FootprintWizardBase.py` do.
- `_console.py`, `_runner.py` and `_export_functions.py` print or warn.
- `_misc_functions._swig_repr` is SWIG's own generated code.
- `_session.py` (other owner) suppresses a failed commit rollback while the first error is raised again. The test allows only that file.
- Narrow handlers that return a default (`except OSError: return False` and similar) were not changed.
- `cargo xtask swallow` still checks Rust only. The Python test holds this package.
