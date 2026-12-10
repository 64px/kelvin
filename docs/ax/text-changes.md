# Agent text changes

One line per pin of `xtask/checks/agent-text-hash.txt`: the new hash, then the reason for the text change. `cargo xtask agent-text` fails while the pinned hash has no line here.

- 87237c958cb6a06e251a5bc80572f11d22a14e05f9ec6d0cfb687367fea24dc3: initial pin (A9c), on the text as served at v02 051e6bb96 (after A2a, S-1 batch 1 and A-2 batch 3); no text changed by this pin.
- c6875dd0daf2f7be5f1ccbe7764d47d9570b6a938c72924e3b6ff0c819f942bc: A-2 batch 4: render takes marks, save, show and save_size (A3d); the do instructions of the ten-tool list cut to fit its cap; do, open and render descriptions shortened to stay under the pinned ceilings; the file-export, `plan` and plugin sentences reworded, same meaning.
- 1b6940d71c57552e94e31f56b5f9fb10c695237155e86c98a0bb263c6fa57f91: A8b: the do schema gains a bare `key` string (24 B, no description); instructions unchanged.
- 0637e6c437f44585477c8d28e60f82f6696254abdd13e9fc251e9d3a33a03d18: A3c step 5: the search limit default in the schema text is 5, not 8 (same byte count); the find schema is not in the default tools/list, so its new kinds and filters do not move the pinned sizes.
- 9542688aa8cc9fab1a7aaf428c44da54502b02ba4338ca612cf1395ba545ca7a: A-2 batch 6 (A3c with A8b): the search limit default in the tool list reads 5, not 8, on top of the A8b `key` field; sizes unchanged (4464 / 3850 B).
- a62b82264a911d1645a1c657a943676372be6ea825a1792e1cfa842aedb935a1: A-3 batch 1 (A6e, A7b), on top of A8b: do takes `checkpoint` and undo "all" or "to:NAME"; render takes `changes`; render, save and do text shortened to pay for them.
- a2a58f320c9a3324a7bb5399c8896094b251911cf60b1ecfd67e4275d93fe87a: A-3 batch 1 on top of A-2 batch 6: the text of both together (the line above and the A3c lines); 4470 / 3851 B, no new wording.
- a2a58f320c9a3324a7bb5399c8896094b251911cf60b1ecfd67e4275d93fe87a: A4a: tools/list gains title and diff-only annotations for the four default tools (4464 to 4470 B, ceiling 4514 kept); open, do, render and search descriptions and schema texts shortened to fit.
- c68add05d5daadff758fc7eaefc952771faaa7b622553a9bea1188668639bb0a: A-2 batch 8 (A4a): tool titles and annotations added, descriptions shortened to stay under the ceilings; `open` no longer says its call is only for the digest (4458 / 3850 B).
- e8bd65da5e5547f7ca175ee94f71b9b6aee8e1655dcec8dda040de8205a45aec: A-2 batch 8 on top of A-3 batch 1: the A4a titles, annotations and shorter wording on A-3's text; `do` no longer repeats what `create` does (the argument says it), and the fab sentence is shorter (4431 / 3851 B).
- d530846f277755c7118304938b6e14009895a014d80b09e883446945b7b7519c: A4b: do takes `limit`, `wait`, `job`, `stop`, `discard` and `recover` (names and types only); the 3D render, board-layer and plugin sentences of do shortened to pay for them (4388 / 3851 B).
- f24521a01b12df0cc5eb8cbe5e9c87f788f2c0b23d27498bae104132953816b0: A8c: find, check and search take `from` and say `next_from`; do takes `from` with `job: "r1"` to page a kept script result (names and types only in the schemas; 4440 / 3876 B).
- 631df14d1cb8cb86059c98c421ade5b419456524a04aec66b1f71a498a8d3374: A5: always-on text replaced (instructions 3876 to 2478 B; open/do/render/search descriptions rewritten, reference detail behind search); caps lowered to tools/list 4500 B and sum 7000 B (4481 / 2478 B).
- 87da4ae8d8d75dfb21eebeac6ce4ad33f5afdac8f2936ee154ac805333eb16a8: A5 review: the instructions name `undo` "all" and "to:NAME" and `checkpoint` again, paid for by shorter words elsewhere in them (4481 / 2499 B).
