# M-PY-05 one commit per flush, M-PY-10 repeated IPC reads

State: written, 45 Python tests pass on the Mac with `kipy` stubbed. Not run against real `kipy` or a `kelvin api serve`. No build, no git write.

## Files

| File | Change |
| --- | --- |
| `crates/api/python/pcbnew/_session.py` | `commit()` context manager replaces the per-request commit. Refused items raise. Read cache in `query`. |
| `crates/api/python/pcbnew/_board.py` | `_flush` sends updates, creates and deletes in one commit and keeps the queues on failure. `Add` of an item that waits for deletion turns into an update. |
| `crates/api/python/pcbnew/_items_board_extra.py` | Outside the two assigned files. `_present` flushes inside `try`, so a refused temporary item does not stay queued. |
| `crates/api/python/tests/test_pcbnew_flush.py` | New, 10 tests over a fake server that stages and drops commits. |

## M-PY-05

Server facts, read in `crates/api/src/pcb`:

- `CreateItems`, `UpdateItems` and `DeleteItems` join the client's open commit (`commit.rs`, `is_active`). `EndCommit` applies them as one transaction.
- `KelvinSetItemSettings` changes no board data. It stores settings that the next create or update of that item uses (`item_settings.rs`). It is safe inside the commit.
- `SetTitleBlockInfo` applies at once (`info.rs`, `apply_as`) and cannot join a commit. It is now sent after the item commit, so a refused item leaves the title block unchanged.

Behaviour:

- A request error, or a create or update status other than `ISC_OK`, drops the commit and raises. `ISC_NONEXISTENT` on an update is still ignored: a script may change an item after it removed it.
- After a failure the queued edits stay. The next flush sends all of them again.
- Item protos take the server's answer only after the commit succeeds.

Behaviour changes a script can see:

- A refused create used to be skipped without an error. It now raises, and every later read or save that flushes raises too, until the script removes the item or fixes the value. Known refusals: a new group, a table cell, a pad added to the board, an item that is already on the board, and in an attached session an item on a disabled layer.
- `Remove` then `Add` of one item used to delete it (the create was refused, then the delete ran). It now keeps it.

## M-PY-10

`Session.query` keeps the raw answer for `pad.*`, `track.*`, `item.effective_shape`, `item.hit_test`, `item.own_clearance` and `item.polygon`, keyed by name and arguments. Each call decodes a new object.

- Only for a board that the script serves itself (`session.process`). An attached board can be edited by the user, so it is never cached.
- Any request other than `KelvinQuery` clears the cache. The hook wraps `client.send`, so direct sends and `kipy` board methods clear it too. There is no edit counter to forget.
- `library.*`, `footprint.*` (`needs_update` reads library files) and `step.call` are not cached.

This saves repeated identical reads only. A loop over 500 different pads with one read each still sends 500 requests. Fewer needs a batch query in the server.

## Evidence

- `python3 -B -m unittest discover -s crates/api/python/tests -t crates/api/python/tests`: 45 tests, OK.
- 13 deliberate breaks in a scratch copy, each made at least one new test fail: no commit, commit on drop, no status check, `NONEXISTENT` fatal, queues not restored, title block first, `Add` after `Remove`, `_present` flush outside `try`, no cache, no clearing, cache when attached, cache every name, cache the decoded object.
- `git diff --check`: clean.

## Not proven, and limits

- "One script save is one undo step" holds for the item edits of one flush. A title block change is a second step. `SaveBoard` also sends `board.set_properties` and `board.set_variants` on their own, and `FOOTPRINT.GetField` sends `board.add_footprint_field` at once. A script that reads geometry between edits flushes, and so commits, more than once.
- The attached-app undo test (rule 31) was not run.
- If `EndCommit` times out after the server applied it, the retry is refused as "already exists". It fails loudly and duplicates nothing.
- A dropped commit leaves already sent item settings in the server until the next create or update of that item.
- A cached `item.*` answer for text with a date variable does not change at midnight within one run.

## Parent proof on Windows

1. `python -B -m unittest discover -s crates/api/python/tests -t crates/api/python/tests` with the real `kipy`.
2. The pcbnew oracle gate. Creates that were refused without an error before now raise, so a fixture that relied on that shows up here.
3. Against `kelvin api serve`, with a copy of a board that has at least two tracks:

```python
import pcbnew
from kipy.proto.common.types import KiCadObjectType as KOT

board = pcbnew.LoadBoard(path)
first, second = list(board.GetTracks())[:2]
stored = lambda: {m.id.value: m.width.value_nm for m in board._session.get_items([KOT.KOT_PCB_TRACE]) if hasattr(m, "width")}
before = stored()
first.SetWidth(first.GetWidth() + 1000)
board.Remove(second)
group = pcbnew.PCB_GROUP(board)
board.Add(group)
try:
    board.Refresh()
    raise SystemExit("FAIL: the group was accepted")
except RuntimeError as error:
    print(error)
assert stored() == before
board.Remove(group)
board.Refresh()
after = stored()
assert second.m_Uuid.AsString() not in after and after[first.m_Uuid.AsString()] == before[first.m_Uuid.AsString()] + 1000

read = lambda: board._session.query("item.polygon", item=first.m_Uuid.AsString(), layer=first.GetLayer(), clearance=0, error=5000, error_loc=0)
assert read() == read()
assert len(board._session._reads) == 1
first.SetWidth(first.GetWidth() + 1000)
board.Refresh()
assert not board._session._reads
print("OK")
```

The track widths assume that both first tracks are straight segments or arcs, not vias.
