# 03 · Script search pages

Base 27f9ec1ac. The recorded StickHub replay returned 10/94 parts, 43/63 C/D matches and GND alone. The plugin facade already requests all rows when limit is absent. Each union now reads its branches without a page, retains first occurrence and stable distance order, then slices once. Nets use their name. Object keys include sheet or owner context where needed. Hidden identity columns stay out of JSON.

The overlap scan covered 70 checkouts with no assigned path hit. Node with a synthetic host reproduced a missing marker, wrong second row and lost projected net before the edit and passed the same assertions afterward. This checks the wrapper only. Node syntax, rustfmt parsing and git diff --check passed.

PC proof pending on disposable copies with the audit scripts staged from the source checkout. Run on the batch seat.

```sh
blaze test -p kelvin-plugins find
blaze test -p kelvin-engine --lib ax::tests::paging
python3 docs/audit/2026-12-12/replay.py --kelvin "$KELVIN_BIN" --xtask "$XTASK_BIN" --stickhub "$KELVIN_REF/kicad/demos/stickhub"
```

Require nonzero test counts and the four find cases 94, 94, 63 and +1V8/GND. For red, omit next_from from found in prelude.js, then restore and replace the union key with item.id. Each mutation must fail find_pages_the_distinct_union_once_even_when_identity_is_projected_out. In engine find replace skip(from) with skip(0) to break stickhub_find_preserves_all_94_references_across_projected_pages. Restore and rerun.
