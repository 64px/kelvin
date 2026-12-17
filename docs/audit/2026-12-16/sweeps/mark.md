# Explicit pin 1 mark for manual lands

Status: written, not compiled in the crate. The new engine test has not run.

## API

`kelvin.lib.create` with manual pads takes `pin1_mark_mm: [x, y]`. Engine command: `footprint.new`, same name.

For `kelvin.d.ts` and the guide (not edited here):

> `pin1_mark_mm?: [number, number]` With manual pads only: the centre, in mm, of a filled 0.3 mm pin 1 dot on the front silkscreen. Refused without a pad numbered 1, or nearer than 0.1 mm to a pad mask opening. Omit it for no mark. A package draws its own mark.

The dot's centre must be more than 0.25 mm from the edge of every pad's bounding box, plus that pad's mask margin. The courtyard grows to hold the dot.

Refusals:

- a mark with `package`, with `register: true`, or with neither pads nor package
- no pad numbered `1`
- the dot touches a mask opening or its clearance
- the value is not `[x, y]`, or lies beyond ±500 mm

## Changes

- `crates/engine/src/parts/footprint.rs`: the generated marker's dot and mask test are now `pin_one_dot`, shared by both paths. Its size and placement are unchanged.
- `crates/engine/src/parts/create/land.rs`: `explicit_land` places the mark.
- `crates/engine/src/core/footprint_edit/library.rs`: the argument and the package refusal.
- `crates/plugins/src/prelude.js`: `createPart` only.
- `crates/engine/src/core/footprint_edit/tests.rs`: `a_manual_pin_one_mark_is_refused_on_a_pad_mask_or_without_pin_one`.

## Proof (MacBook, no Cargo)

- `rustfmt --emit stdout` parsed the four Rust files. This is a syntax check, not a type check.
- A `rustc` harness compiled the text of `silk_obstacles`, `ring_touches`, `pin_one_dot` and the `explicit_land` mark block against stub types. It passed: refused at x = 0.74 and 0.75 beside a 1 mm pad, accepted at 0.76, refused without pad 1 and at x = 501, no dot when omitted.
- The same harness with the clearance refusal removed failed.
- A Node harness ran the real `createPart` with stubbed calls: the mark is forwarded, absent when omitted, and refused with a package. `node --check` passed on `prelude.js`.

## Still to run

- `cargo te` for the new test and the existing footprint creation tests.
- Assembly and registration checks: their code is unchanged, and they have not been run.
