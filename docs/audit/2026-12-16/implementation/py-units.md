# `pcbnew` unit and rounding helpers now follow KiCad 10.0.8

The follow-up Windows run supersedes the overflow and CDPoint caveats below. The tracked comparison passed all 243,313 cases after the overflow fix. All 75 additional Windows probes matched, including point conversion. The 13 local unit tests passed. BOX2D remains untested. See [integration results](../README.md).

## Original handoff

The public helpers match the signatures and conversions in KiCad's generated wrapper. The local Python tests pass (72 of 72). Nothing was run against a real `pcbnew`.

## Sources read on the PC

| File | Used for |
| --- | --- |
| `D:/KiCad/bin/Lib/site-packages/pcbnew.py` (SWIG 4.3.1) | public signatures, parameter names, the Python helper bodies |
| `pcbnew/python/swig/units.i`, `common/swig/math.i` | the same helpers at source |
| `include/eda_units.h`, `common/eda_units.cpp` | `Mm2mils`, `Mils2mm`, `Mils2IU` |
| `include/base_units.h` | `MilsToIU` |
| `libs/kimath/include/math/util.h`, `vector2d.h`, `box2.h` | `KiROUND` overloads and clamping |

## What changed

| Helper | Before | Now |
| --- | --- | --- |
| `pcbnew.KiROUND` | rounded a scalar to an int | takes `(x, y)` and returns `VECTOR2I`; any single argument raises `TypeError` |
| `Mm2mils`, `Mils2mm` | returned a float | return a rounded int, clamped to 32 bits |
| `Mils2IU` | ignored the scale and accepted a float | `(EDA_IU_SCALE aIuScale, int mils)` |
| `FromMM`, `ToMM`, `FromMils`, `ToMils` | accepted tuples, lists, bools and subclasses; `FromMM` kept the vector type | accept exactly `int`, `float`, `wxPoint`, `wxSize`, `VECTOR2I`, `VECTOR2L`; a vector gives a tuple |
| `VECTOR2I_MM`, `wxPointMM`, `wxSizeMM` and the `Mils` forms | keywords `x`, `y` | `mmx`, `mmy` |
| `wxRectMM`, `wxRectMils` | keywords `width`, `height` | `wx`, `wy` |

The package still needs a scalar `KiROUND` for its own geometry. `_geometry.KiROUND` is unchanged, and `__init__.py` binds the public name to the SWIG form after all the star imports.

`PutOnGridMM` and `PutOnGridMils` already matched.

## Checked

`tests/test_pcbnew_units.py` has 11 tests. With the code broken in memory, one break at a time, a test failed for each: the public scalar `KiROUND`, the 32-bit clamp, `Mm2mils`, `Mils2mm`, `Mils2IU`'s scale, the exact-type check and the `wxRectMM` keywords. The unbroken control passed.

```
cd crates/api/python && PYTHONPATH=. python3 -B -m unittest discover -s tests
```

## Limits

- `KiROUND(shape.CDPoint(i))` works in KiCad and raises `TypeError` here. `SHAPE_SIMPLE.CDPoint` in `_shape_chain.py` returns an opaque `VECTOR2<double>` pointer that keeps no coordinates. That file was outside this task. The package has no `BOX2D` value either.
- `KiROUND` of NaN, infinity or a value past 64 bits gives -2147483648 for each affected number. This is inferred from how x64 converts such values, not observed. The PC's Windows SDK ships no `llround` source.
- On overflow KiCad also calls `wxFAIL_MSG`. Whether its Python build reports that assert was not checked. Kelvin clamps silently.
- `Mils2IU` past 32 bits gives -2147483648. The C++ conversion is undefined there, and this is the usual x64 result.
- The overload `TypeError` omits SWIG's list of prototypes, as elsewhere in this package.
- Not run: real `pcbnew`, any Rust build or gate, the Windows Python.
