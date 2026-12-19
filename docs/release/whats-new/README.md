# What's new

One file per release, named `<version>.toml`. Kelvin embeds each file when it is built and shows the file for the version that is running: a line in the opening row after an update, the list behind it, Help > What's new, and the command palette ("what's new"). The release notes read the same file.

```toml
version = "0.2.1"

[[item]]
id = "rotate-by-angle"
title = "Rotate by any angle"
sentence = "Type an angle for the selected parts and watch them turn before you commit."
action = "kelvin.Edit.rotateByAngle"
```

- `version`: the release. Must equal the file name.
- `id`: lower case, digits and hyphens. Unique inside the file.
- `title`: a few words, sentence case.
- `sentence`: one sentence that says what a person can now do. Plain words: no marketing, no exclamation mark, no emoji, no key names (the list shows the live shortcut beside the button).
- `view` (optional): `"board"` when the action only works in the board editor (not in the footprint editor or another view); the item is greyed with a reason elsewhere.
- `focus` (optional): the key of a control to focus after the action ran, for example `arg-orthogonal_pad_entry`. It never changes a setting.
- `action`: what the Try it button runs. It is greyed out with the reason beside it when the command cannot run in the current view or state. Exactly one of a keymap command id (`kelvin.Edit.rotateByAngle`, `kelvin.Agent.mode`), an engine command (`board.optimize_tracks`) or a built-in plugin id (`fab-bundle`). A test fails when an id names none of them, so a renamed command cannot leave a dead button.

Only list what is merged. Keep it to six to eight items.

## Adding a release

1. Write `docs/release/whats-new/<version>.toml`.
2. Add one line to `RELEASES` in `crates/app/src/shell/whats_new/mod.rs`. A test fails when a file in this folder is not listed there.
