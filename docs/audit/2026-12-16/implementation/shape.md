# Shape calls: M-PY-13

Written on 2026-12-16. M-PY-13 is done in part: repeated shape calls no longer make a request. Distinct shapes still cost one request each, and the `--python` help is unchanged.

## What changed

`pcbnew/_shape_engine.py`: `call()`, which sends every `shape.call`, keeps the answers that change no shape. The engine stays the only geometry code.

| Property | Behaviour |
| --- | --- |
| Key | SHA-256 of the whole request: class, method, state, arguments. A changed shape has a new key. |
| Kept | Answers whose `state` is null. Mutating calls and errors are never kept. |
| Stored form | JSON text. Each hit decodes new objects, so a caller cannot change a kept answer. |
| Scope | One engine session. A different session empties the cache. |
| Bounds | 16,384 entries, 4 MiB of answer text, 64 KiB for one answer, least recently used dropped first. Keys and Python object overhead come on top and were not measured. |

The cache also works when the session is the running app, because `shape.call` reads no board (`src/pcb/query.rs`, `handle_query`).

## Round trips

Measured with a stand-in engine that counts requests.

| Script | Requests before | Requests now |
| --- | --- | --- |
| `Length()` on 1,000 different chains, one pass | 1,000 | 1,000 |
| The same, two passes | 2,000 | 1,000 |
| `Length()` on 1,000 equal chains | 1,000 | 1 |

A repeated pass over more than 16,384 different requests, in the same order, reuses nothing. A miss adds one JSON encoding and one hash of the request; the time was not measured.

## Proof

Run on the Mac, Python 3.14.2, with `kipy` stubbed because it is not installed.

- `tests/test_pcbnew_shape_cache.py`: 11 tests pass.
- All of `crates/api/python/tests`: 61 tests pass.
- `python3 -B tools/ax/pcbnew_index.py --check` passes, so the index is not stale.

Each of these changes to a scratch copy of the code made at least one of the new tests fail: state left out of the key, arguments left out of the key, mutating answers kept, no emptying on a new session, answer objects shared, nothing kept, oldest entry dropped instead of least recently used, and each of the three bounds removed.

Not run: Windows, a real `kelvin api serve`, the real `kipy`, any Rust.

## Blocked

| Case | Why | What it needs |
| --- | --- | --- |
| Different shapes: one request each (a loop over 10,000 segments makes 10,000) | The engine has no batch query | A batch form of `shape.call` in `src/pcb/query_shape.rs`, a Python call for it, and a Rust build |
| `kelvin plugin api --python SHAPE_ARC.GetLength` still shows `(*arguments)` | The help reads `pcbnew_index.tsv`, which `tools/ax/pcbnew_index.py` builds from each method's signature and docstring. This task must not change the index. | Set `__signature__` from the overload table in `method()`, then regenerate the index. The generator prints parameters only, so `-> float` also needs a generator change or a docstring. |
| A script with no board still starts `kelvin api serve` for its first shape call | The geometry is in the engine only | No change proposed |

## For the Windows run

```
python -B -m unittest discover -s crates/api/python/tests
python -B tools/ax/pcbnew_index.py --check
```

With the real `kelvin`: a script that reads `Length()` of one chain twice, calls `Move`, and reads it again must print the same length three times and send three `shape.call` requests (`Length`, `Move`, `Length`).
