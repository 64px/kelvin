# Agent text changes

One line per pin of `xtask/checks/agent-text-hash.txt`: the new hash, then the reason for the text change. `cargo xtask agent-text` fails while the pinned hash has no line here.

- 87237c958cb6a06e251a5bc80572f11d22a14e05f9ec6d0cfb687367fea24dc3: initial pin (A9c), on the text as served at v02 051e6bb96 (after A2a, S-1 batch 1 and A-2 batch 3); no text changed by this pin.
- c6875dd0daf2f7be5f1ccbe7764d47d9570b6a938c72924e3b6ff0c819f942bc: A-2 batch 4: render takes marks, save, show and save_size (A3d); the do instructions of the ten-tool list cut to fit its cap; do, open and render descriptions shortened to stay under the pinned ceilings; the file-export, `plan` and plugin sentences reworded, same meaning.
- fa0db73c335a52c6241a9f04a88295a41089ea90acd5303a9c02ff7dc874f4a1: A-3 batch 1 (A6e, A7b): do takes checkpoint and undo "all" or "to:NAME"; render takes changes; render, save and do descriptions shortened to pay for them.
