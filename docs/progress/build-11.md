# 11 Preview a move across channels

The old board.multichannel_areas query accepted only reference. With reference, source and anchor UUIDs and after in nm, the preview now uses the source's current position for before and returns revision, move and targets[].preview. The existing query and repeat_layout keep their old behavior without preview arguments. Apply and undo belong to card 19.

Preview checks placement, side and orientation against each anchor, group and footprint locks, and copper and footprint overlap. Bounds are conservative across layers. Repeated footprints with the same pad count need matching symbol paths, so some electrically distinct parts can be skipped. This is a placement preview, not a DRC result.

The audit counted 192 viable pairs of 676 per mixer channel. That count does not measure query time. B01 sent the separate timing and parity experiment to root. No topology optimization or benchmark run here.

The overlap scan found no conflicts across 68 checkouts. git diff --check and rustfmt --edition 2024 --emit stdout on all three changed Rust files passed. PC runtime and mutation checks pending under the build-seat rule.

```sh
blaze test -p kelvin-engine --lib multichannel
```

Require both multichannel_preview tests and the existing query and repeat tests to run. The six-channel fixture expects (67,13) mm and (83,7) mm, plus locked, local change, attached copper and collision skips. It compares the serialized board, revision, undo depth, directory entries and saved board bytes. The second fixture requires an ambiguous match skip. On a disposable batch seat replace rotate_point(offset, rotation) with offset and require the 180 degree assertion to fail. Restore it, disable the ambiguity branch and require the second fixture to fail. Restore and rerun the full filter.
