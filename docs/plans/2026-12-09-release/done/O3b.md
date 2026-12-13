# O3b Connecting agents outside Kelvin

O-L, Astra 6.3 High, branch `int/O-L`. This package changes the installer and the app's first agent contact.
Reproduced KNOWN-32 on the batch 3 sources. After an explicit replacement, the Cursor entry still had its HTTP type and URL beside command and args. The test failed. Saved both originals and the red log in `target/ol-proof/before`.
The installer now distinguishes disabled and remote entries, refuses silent replacement and generates the same edits for the preview and the write. Codex uses the workspace's existing toml_edit version. Command-line installation still supports the native client tools.
The old modal is gone. Preferences lists every client with its file and the action available. Only the chosen row changes. The first run still selects found agents that lack an entry, after the AI choice. Conflict rows wait for explicit replacement.
The offer checks the first own board and waits for receipts to clear. Scanning runs off the UI thread. The three suggestions fill the input. The ledger records discovery, offer, first message and first accepted proposal.
Seat-app1 d8bfde881. Preview and both app client tests failed under mutation and passed after restoration. Inspected preferences-agents, agent-bar-first-use, agent-bar-none and agent-offer-toast. The conflict shows both paths and the safe choice. The offer sits clear of the board controls. Evidence in target/ol-proof/run5.
L2 owns real agent access. No external client was launched.
