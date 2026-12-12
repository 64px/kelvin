# 09 · Focused board pictures

The audit showed both copper sides on StickHub U1, rejected focus with layers and enlarged a 15.32 mm comparison to 19.92 mm. Board pictures now share one frame and overlay path. A footprint, single-layer pad or finding whose references agree selects its copper side. Explicit layers win. A supplied box keeps nanometre precision and gets no extra margin. The response lists the layers and pixels per mm. The isolated scene leaves the cached board intact.

Local checks passed beside 71 checkouts with no competing edits. Rustfmt parsed all three files and git diff --check passed. PC tests and image inspection remain pending.

On the offline batch seat run `blaze test -p kelvin-ax picture -- --nocapture`. Check the printed front-part.png, auto.png, back.png, front.png, both.png and exact.png against the audit crops. U1 needs readable pad numbers on B.Cu. For a back-only review finding, pass its id to render and compare with the same finding and explicit B.Cu. Check the mark and box match.

For red, replace `shown.push(board.footprints[*i].layer)` with `shown.push(kelvin_engine::pcb::layer::F_CU)`. Run `blaze test -p kelvin-ax stickhub_u1_defaults`. Restore and separately make board pad_frame unconditional. Expect the box check to fail. Restore and rerun the full picture filter.
