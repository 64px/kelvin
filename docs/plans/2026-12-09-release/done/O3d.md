# O3d The AI switch

O-L, Astra 6.3 High, branch `int/O-L`. An existing installation without a saved choice keeps AI on. The listener waits until the first screen closes. The first run writes the choice before it connects clients.
Guards cover palette commands and key searches, shortcut dispatch and command execution, the bar and its offer, proposals, the outside-agent page and the attach listener. Menus reference no agent actions in this tree. The app keeps the current switch in its window state.
Turning off stops active and parked tabs, clears pending proposals, closes the listener and its sockets and drops the token. The confirmation lists files with a matching entry. Keep them is the safe default.
The installer had no removal routine. A new one removes a matching entry, rechecks the file before writing and saves a numbered backup. It leaves a different entry, other servers and unrelated settings alone. Standalone CLI use stays available.
On d8bfde881 all three tests failed under mutation and passed restored. The opt-out check bound the released port and found no token. Keep left the file byte-identical. Remove preserved a backup. Inspected ai-off-main, ai-on-main, ai-off-preferences and ai-turn-off-confirm under target/ol-proof/run5. Searching agent while off shows Turn AI on first. Keep them is the default.
The interactive Mac pass stays with the owner. No window or paid agent run here.
