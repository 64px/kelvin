# U4a: screens below grade A (lead, batch 1)

| Scene | Cause | Who fixes |
| --- | --- | --- |
| `point-editor-angles`, `-anchors-debug`, `-extension-snaps`, `-fixed-length`, `-snap-lines` | The staged graphic polygon is filled solid on F.Silkscreen, white in dark theme, and hides the board under it. KiCad fills graphic polygons by default (parity, UI-b2-67). | Orchestrator: keep parity or change the default |
| `footprint-text-box-point-editor` | The inspector title wraps over the first section header. | U4f (UI-b2-25), batch 2 |
| `footprint-point-editor` at 960x640 | The inspector covers the staged arc: the footprint fit does not leave room for the inspector. | Open |
