# 15 · Show the risks before approval

The launch change keeps the current proposal card. It shows the check state and all new violations in a scrollable region. The approval bar no longer draws a second canvas warning behind the card. Standalone proposals keep their canvas cues.

On 13 December the Windows test moved U2 3 mm to the right at 960×640. It compared 51 rows with the live rule check and scrolled to row 51. Deleting U2 during a mouse press invalidated the proposal. Releasing Accept and pressing its shortcut left the proposal waiting for Dismiss. Removing the stale action guard made the keyboard check fail. Limiting the list to 50 rows made the last finding unreachable.

The initial 960×640 picture showed the end of the canvas warning behind the proposal. An overlap assertion failed to detect it in the test window and was replaced. Suppressing the duplicate only during an active bar review left the status visible. Disabling that guard failed the regression case. The restored app passed 55 focused tests, with three ignored.

Inspected agent-bar-waiting, agent-bar-waiting-stale, agent-ghost and agent-ghost-stale-unplaced at 960×640 and 1440×900 in ~/kelvin-build/release-exec/studio/badge-review-009f0aa04. The waiting card shows 51 new problems and the two buttons. Stale proposals show why U2 no longer applies and offer Dismiss. The standalone stale explanation remains visible below the card. See pc-safety.log, pc-safety-ui.log and pc-badge-review.log in the same studio folder.

This covers risk visibility and stale input. The extended inspector layout and other convenience work remain separate.
