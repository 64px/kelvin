# U4b: screens below grade A (lead, batch 1)

| Scene | Cause | Who fixes |
| --- | --- | --- |
| `footprint-viewer`, `footprint-viewer-filtered`, `place-footprint-chooser*` | The F.Fab value of a small part runs off the preview edge, since the fit leaves F.Fab text out (orchestrator ruling). In the viewer the dimension labels sit close to the pads. | Open |
| `chooser-header` at 960x640 | The chooser dialog is taller than the window, so its buttons are off screen. | Dialog owner (U1) |
| `footprint-dimensions` | The scene adds dimensions after the open-time fit, so their text runs off the bottom. A scene staging limit, not the fit. | Open |
| `net-colors-many` | Two renders differ (determinism probe). `v02` fails the same way. | Orchestrator to assign |
| `3d-front`, `footprint-viewer-3d`, `board-page-fit`, `symbol-export-view` | UI-b4-24, UI-b6-16 gizmo, UI-b2-31 and the caption under the symbol are not built: the files are not this package's (reasons in `docs/progress/u4b.md`). | W3D, viewer3d owner |
