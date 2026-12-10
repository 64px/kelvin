# U4j progress

Task: a designer comparing a placed symbol or footprint with its library item, from
Inspect > Compare Symbol/Footprint with Library or from a checks marker. The shortest
path is: open the compare, read the verdict line, look at the drawing at the size the
panel gives it, and switch Schematic/Both/Library (footprint: blend) without the
controls contradicting each other.

Setup: branch t3/U4j from the U-3 integration head; symlink ~/Honey/kelvin-wt/U4j.

Step 1 (before pictures): not rendered by this lane. ~/kelvin-build/u3-before/u4j/ did
not exist when the lane started (checked 2026-12-10); the lead renders them later
today. The lane worked from docs/audit/2026-12-09/ui-findings/b2.md (UI-b2-92,
UI-b2-93, with the seen-in pictures described there) and did not see the before
pictures of compare-symbol, compare-footprint, compare-footprint-blend.

Step 2 (shared parts): U0b done (done/U0b.md), U0f done (done/U0f.md), U1a done
(done/U1a.md). The dialog shell is not used: the decisions ask for the compare as its
own panel, and the compare is opened from the checks panel, so it becomes its own
panel card beside the checks card in the right column.

Anchors (found by name at scene_table.rs:930 compare-symbol,
938 compare-footprint, 948 compare-footprint-blend): diff_selected_symbol and
diff_selected_footprint in shell/checks/inspect.rs, VisualDiff and Shown in the same
file, visual_diff and blend_slider in shell/checks.rs:441 and :459. The package's
"Owns" list (vcs/compare/) names the git revision compare; the findings' scenes are
the library compares above, so the edits land in shell/checks.rs,
shell/checks/inspect.rs and the footprint preview in crates/render. The git compare
(vcs/compare/view.rs summary() and changes_list()) was read: it is already its own
panel and its empty state already carries a verdict ("Nothing changed" and "The two
versions hold the same items."); nothing there contradicts a decision, so it is
verified, not re-fixed.

Step 4 (KiCad): no decision names a KiCad read. The slider behaviour of
FOOTPRINT_DIFF_WIDGET as ported is recorded in docs/parity/02-actions-pcb.md
(Compare Footprint with Library row): below 50 the library footprint fades, above 50
the board footprint fades, at 50 both are opaque. UI-b2-93's decision overrides the
centre (never both at full opacity), so the mapping changes only around the centre;
the endpoints 0 and 100 are unchanged.
