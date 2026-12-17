# Zone hatch offsets lost on reload

## Integration decision

The parser change below was rejected. It would change saved copper on reopen, contrary to the repository's output rule. The command now names the affected layers and warns that board defaults will be ignored on reload. The integration test checks the active offset, its exact saved value and the empty reloaded setting independently. The test retains the comparisons for other settings. The underlying KiCad limitation remains.

## Failure

`what_the_strict_handlers_accept_is_the_same_after_save_reload_and_write_back` failed on Windows (`release-exec/access-1216/engine5.log`, line 500). The reloaded `zone_hatch_offsets` page gave `null` for B.Cu where the page before the save gave `[100000, -250000]`.

## Cause

The writer (`pcb/setup.rs`) wrote the offset into `(zone_defaults ...)`. `parse_zone_defaults` read the block into a local map named `dropped` and threw it away.

KiCad 10.0.8 has the same loss, so the test fixture is valid and the exact port is at fault for the user. Source evidence, read on the Windows PC from `D:/kelvin/ref/kicad`:

- `pcb_io_kicad_sexpr_parser.cpp:3007-3049` reads the block into the default zone settings (`m_LayerProperties`).
- `pcb_io_kicad_sexpr.cpp:608-616`, `panel_setup_zone_hatch_offsets.cpp:65-121` and `zone_filler.cpp:3984-3987` use `m_ZoneLayerProperties` of the board design settings.
- `zone.cpp:89` uses a partial export, and `zone_settings.cpp:230-234` copies the layer properties only in a full one. Loaded zones do not receive the offsets.

## Change

- `pcb/setup.rs`: `zone_defaults` loads into `design.zone_layer_properties`. Entries without an offset are not kept, so an empty block still writes what it wrote before.
- `core/setup/hatch.rs`: with the reader fixed, the next assertion would have failed. Only offset rows are stored in the file, so writing the reloaded page back added an empty F.Cu row and reported a `setup` change. `zone_hatch_offsets.set` now leaves a non-empty map alone when no effective offset differs. An empty map still gets every row, as KiCad's page writes it, which `zone_hatch_offsets_write_zone_defaults_for_the_layers_with_an_offset` requires.
- `docs/deviations.md`: new entry, section "Lane access (v0.2): board zone hatch offsets".
- No test changed.

## Similar effects checked

- The other setters that the test writes back go through `Commit::edit_project` or `set_bus_aliases`, which ignore an equal value.
- The zone filler (`pcb/zone_fill/hatch.rs:177`) reads the same map, so a reloaded board now fills as it did before the save.
- Per-zone `property` blocks already load into the zone. Unchanged.
- No `.kicad_pcb` or `.kicad_mod` under `demos` or `qa/data` has a `zone_defaults` block with a property. Several have an empty `(zone_defaults)`; its handling is unchanged.

## Limitations

- Nothing was built or run. Both edits were checked by reading the code. The parent runs the Windows tests.
- Assertions after line 156 of `integrity_tests.rs` have never run, because the test stopped there. They were reviewed by reading only.
- The deviation conflicts with rule 2 of `docs/deviations.md` for a board with saved offsets: its saved bytes and hatch fill differ from KiCad's after a reload. The orchestrator has to accept or reject it (rule 37c). Rejecting it means the command cannot promise that offsets survive a reload.
- KiCad's convert tool (`convert_tool.cpp:513-554`) makes a full export of the default zone settings, so on a reloaded board KiCad copies the offsets into the new zone as zone properties. Kelvin's convert does not do this, before or after this change. The effective fill matches; the saved zone does not.
- The other failures in the same log (`ax::units` and two `vcs::tests_savers` tests) were not examined.
