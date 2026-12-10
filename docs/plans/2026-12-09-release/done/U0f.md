# U0f The bar, written down: section 8 of docs/design-bar.md
Lane: group U-1 lead (this thread)   Model: Sonnet 5.5   Branch: int/U-1   Commits: 2c1116dee
Files changed: 7; docs/design-bar/window-mock.tpl.html (356), docs/design-bar.md (123), crates/app/src/theme/mod.rs (6), crates/app/src/shell/chrome.rs (2), three pictures
Steps done: 1, 2, 3, 4, 5, 6   Steps not done: none
Anchors that had moved or were gone: none
Ran: `cargo build --bin kelvin-app` (seat-app2) "Finished `dev` profile"; `cargo xtask theme-check` "theme-check: 0 problems"; `cargo xtask dead-pub` "dead-pub: 0 problems"; `cargo xtask comments` "comments: 0 forbidden in 0 files"; `cargo test -p kelvin-app -- layout_tests first_picture_tests theme:: contrast_tests chrome_feel_tests agentbar::tests` "26 passed; 0 failed; 4 ignored"
Tests added: none (the package asks for none)
Scenes rendered and judged: default, checks-drc, selection, palette, about-version, hotkeys at 1440x900 before and after, copied from C:/kelvin-build/tmp-v02-seat-app2/u0f-before and u0f-after: no row clips or grows out of its container; the one change is the 2 pt shorter rail, and the selection inspector now shows one more row
Ten values checked against window-mock.tpl.html: side 244, insp 272, bar 52, dock 248, rail 26; row 28 radius 6 gap 10; icon button 28 radius 7; button 26 radius 7; field 24 radius 6; label column 76; dock header 40 padding 0 8 0 16; segmented 28 radius 9 buttons 24 radius 7; tool strip 36 radius 10; tooltip 26 radius 6; primary button 32 in a form
Deviations from the package: only the tokens with a user today were added (radius::ROW 6, space::STATUS_H 26, radius::BUTTON 7, space::ICON_BUTTON 28, the last two used by chrome::button_face). FIELD, SEG, SEG_THUMB, HEADER_H, FIELD_H, BUTTON_H, PRIMARY_H and KV_LABEL_W are added by the package that first uses each one: an unused pub const fails dead-pub, and section 8.10 fixes their names and values
Unsure about: the inspector label column today is 144 and the bar says 76; U1a's field row must not shrink long KiCad property names into truncation (checked then, not here)
Lead's verdict: accepted in batch 1 (the lead's own package)
