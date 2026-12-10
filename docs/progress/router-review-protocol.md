# Router review protocol

How a human judges routed boards blind, and what counts as a pass. This file is the protocol of spec 10.1 as implemented by `cargo xtask router-review-pack`. The pack is regenerated from the current tree at every stage sign-off, not per merge.

## What a judge sees

For each board in the pack there is one folder. Inside it, each of the three variants (the designer's board, Kelvin's result from the current tree, Freerouting's result on the same stripped board) appears under a letter: `A`, `B` or `C`. The letters are assigned by a seeded shuffle; the seed and the mapping are written to `key.json` in the pack folder. The coordinator moves `key.json` out of the folder before any judge sees the pack, and keeps it apart until the sheets are counted. A judge who sees `key.json` has seen the labels, and that judge's sheets do not count.

Each letter has:

- `A.png` (and `B.png`, `C.png`): the whole board at 1600 by 1000 pixels, cropped to the board's bounding box plus 2 mm, chosen once from the designer's board and used for all three variants. All copper layers, pads and `Edge.Cuts` are on; zones are drawn at 40 percent opacity; silkscreen, fab layers, courtyard and user drawings are off. The light theme is used for all three.
- `A-header.txt`: one identical electrical header line, with the numbers of that variant: `Unconnected: N | KiCad DRC errors: E | Vias: V | Length: L mm | Max pair skew: S mm`. The unconnected and DRC counts come from KiCad's own check of the variant board after a zone refill; vias, length and pair skew come from the router benchmark's scorer. The same line is the `header` column of the sheet.
- `A-layers/` with one PNG per copper layer (`F_Cu.png`, `B_Cu.png`, each inner layer), same crop and size.
- `A-zoom1.png` and `A-zoom2.png`: 4x zooms on the two densest areas of the board (5 mm grid cells with the most track segments, non-adjacent where the board allows), same crop rule inside the zoom.

Every variant goes through the same renderer, the same crop, the same layer pack and the same zone refill before rendering. Silkscreen text, the title block, timestamps and DRC markers are never drawn. Teardrops are removed from the render copy of each board (they are audited by DRC, not hidden from it). Nothing in a file name, a folder name or the sheet says which variant a letter is.

## What a judge writes

One verdict per image (per packet):

- `Keep`: fab as is, or 5 minutes of polish.
- `Fix`: 10 to 30 minutes of hand work.
- `Redo`: start this routing over.

Every `Fix` and every `Redo` carries at least one tag from this fixed list, and one sentence saying what is wrong:

`diagonal_slashes`, `swiss_cheese_vias`, `split_return_plane`, `thin_power_or_decap`, `bad_diff_pair_or_skew`, `acid_trap_or_pad_entry`, `tight_dfm_hugging`, `bga_choke`, `crosstalk_or_analog`, `weird_detour`, `other`

Once per board, the judge also writes in the sheet:

- `start_from`: which of the three letters they would start from.
- `hand_routed`: which of the three looks hand-routed.

The designer's board is in every pack as one of the letters. It is the human original: a judge who marks more than 40 percent of the human originals `Redo` is investigated before the votes are counted, because the judge is probably marking the board, not the routing.

## The two sizes of the pack

Stage B sign-off (the 0.2.0 release): the two counted boards are `sonde xilinx` and `pic_programmer`, three variants each, at least three judges (the owner and two engineers who have not seen the labels), 6 packets per judge. `StickHub` and `One-Air-Max` ride along as shown boards; they are marked `counted: no` in the sheet and do not enter the pass rule, so the judges see what stage B does not claim.

Stage B pass rule: Kelvin gets `Keep` or `Fix` on every one of the 6 ratings (2 boards by a majority of the judges each), `Keep` on at least one of the two boards by a majority, no `Redo` by a majority on either board, and Kelvin at least equal to Freerouting's median verdict on both boards.

Stage C sign-off (later version): all eight boards (`sonde xilinx`, `pic_programmer`, `StickHub`, `multichannel_mixer`, `One-Air-Max`, `CM5_MINIMA_3`, `RoyalBlue54L-Feather`, and `vme-wren` DDR4 Byte0+1), five judges (three of them with shipped 4-layer boards), 24 packets each. Pass: `Keep + Fix` at least 80 percent, `Keep` at least 50 percent, `Redo` at most 15 percent, no board with a majority `Redo`, and a higher median verdict than Freerouting on 7 of the 8 boards.

The reduced stage B pack is a proposal (owner decision 2 of R1-S2d); spec 10.1 defines only the stage C gate. Until the owner settles it, a stage B sign-off says who judged.

## After the judging

A tag that two judges cite on two boards, or that is attached to a `Redo`, becomes a computed metric in the router benchmark and a ledger row before the next milestone. The mapping already known:

| Tag | Metric |
| --- | --- |
| `diagonal_slashes` | `courtyard_diagonal_crossing_mm` |
| `swiss_cheese_vias` | `via_density_peak_per_cm2` |
| `weird_detour` | `open_space_detour_ratio` |
| `bad_diff_pair_or_skew` | `breakout_asymmetry_mm` |

The other tags get a metric only when a tag asks for one.

Completed sheets are stored under `docs/progress/router-review/<date>/`, one folder per judging round, with the pack's `key.json` copied in only after the votes are counted. A reviewer's name is stored as a letter, not a name: the coordinator keeps the letter-to-person list outside the repository.

## Running it

```
cargo xtask router-review-pack --stage B --out <DIR> --seed <NUMBER>
cargo xtask router-review-pack --stage C --out <DIR> --seed <NUMBER>
```

`--boards ROW,ROW` overrides the board list (the counted flags stay as the stage sets them). The seed is written to `key.json` and reproduced on request; pick a fresh seed per sign-off. Without the Freerouting jar the pack still builds, with the designer and Kelvin variants only, and `key.json` records what is missing; that pack does not sign anything off.
