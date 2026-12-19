# 0.2.1 lane 021-linux-ngspice

Row: the Linux `tar.xz` runs SPICE out of the box on a clean Ubuntu 22.04+ machine with no system `libngspice`; `package-check` has no Linux exemption. Branch `021-linux-ngspice`, PC seat `seat-app3`, Linux proof in the PC's WSL `Ubuntu` and a container.

## Decisions

- The library stays beside the programs (`app-<v>/bin/libngspice.so.0`), the code models in `app-<v>/lib/ngspice`: the Windows and macOS layout, and the one the engine already searches first (`candidate_folders` puts the folder of the running program before any system path; `CODE_MODEL_FOLDERS` has `../lib/ngspice`). The addendum's `Kelvin/lib/` wording is met in effect: bundled first, `KELVIN_NGSPICE` still wins, no system file is read before it. No change to the lookup was needed.
- Source of the Linux files: Ubuntu 22.04 packages `libngspice0` (ngspice 36), `ngspice` (the six `.cm` files) and `libgomp1`, fetched by `tools/release/linux.sh` with a private apt list (`apt-get -o Dir::State::Lists=... update/download`, no root) and unpacked with `dpkg -x` into `~/kelvin-sysroot/ngspice`. `xtask package --ngspice-from <folder>` takes the library, `ngspice/*.cm` and `libgomp.so.1` from it. Without the option the packager looks in `install/<lib>` and the system multiarch folders.
- `libgomp.so.1` is bundled and opened first (`load_bundled_openmp`): in a minimal `ubuntu:22.04` container `libngspice.so.0` has `libgomp.so.1 => not found` (the first container run). glibc then matches the `DT_NEEDED` entry to the already loaded soname.
- SPICE_LIB_DIR and SPICE_SCRIPTS are not set: the engine already sets `__CMPATH` and loads each `.cm` with `codemodel`, and a run with no `spinit` on the machine shows no `MIF-ERROR` and no missing-file line.
- `package-check` now also runs `.op` and an XSPICE circuit (the `up-down-counter` demo: `d_state`, `adc_bridge`, `dac_bridge`, with its state file made absolute in the copy) and fails on `MIF-ERROR`, on a line `ERROR`, or when the log lacks the xspice marker. Linux exemption removed.
- The `linux.sh` fallback that accepted a failing simulator is gone; `KELVIN_REL_REF` and `KELVIN_REL_PROFILE=debug` let a lane run the script on its own snapshot.

## Evidence

Logs in `~/kelvin-build/021/linux-ngspice/`.

### Linux build and package (WSL Ubuntu 22.04, debug profile, `KELVIN_REL_REF=021-linux-ngspice KELVIN_REL_PROFILE=debug bash tools/release/linux.sh`)

Run 4 (final code): build 244 to 262 s warm, package 28 to 66 s, `package-check` on the extracted archive: `user folder: none of 106 program files names it`, `demos`, `xspice: a circuit of d_state, adc_bridge and dac_bridge code models ran (1139 bytes of log)`, `pcbnew`, `open`, `library_list` x2, `sim_ngspice: found in the package`, `sim_run: ran` x2 (`.tran` of the rectifier and `.op`), exit 0. Production start under `xvfb-run` (`ack-production` 2 s), both snapshots, `ldd`: no `not found`, newest glibc symbol `GLIBC_2.35`. The package holds `bin/libngspice.so.0` (7,398,960 bytes), `bin/libgomp.so.1` (298,776 bytes) and `lib/ngspice/{analog,digital,spice2poly,table,xtradev,xtraevt}.cm` (446 KB). Archive of the debug build: 171,502,404 bytes, SHA-256 `d21c90ae118be1ff59f1ca5daefd3c5778205b5fdc1777188aaaa91dc8d58cbe`. The WSL image has no libngspice, so this run alone already runs without a system ngspice; the container run below also has no libgomp.

### Clean container (`ubuntu:22.04`, `--network none`, no ngspice, no libgomp, `find /` finds 0 `libngspice*`, `spice2poly.cm`, `libgomp*` outside the package)

- Before the fix: `ldd libngspice.so.0` printed `libgomp.so.1 => not found` (`clean-run1.log`, `clean-run2.log`). That is why `libgomp.so.1` is bundled.
- With the fix, `xtask package-check` on the extracted tarball (`final.log`): `xspice ... ran`, `sim_ngspice: found in the package`, `sim_run: ran` x2 (`.tran`, `.op`), `open`, `demos`, `user folder` all pass. Two lines fail only because of the container: `pcbnew` (`a GPU device for headless rendering (no GPU adapter)`: the container has no Vulkan driver; the same line passes in the WSL run) and the exit code 1 that follows from it. Nothing that runs ngspice fails.
- Direct run through `kelvin mcp --level all` with the environment cleared (`neg4.log` A): the up-down counter `.tran 100n 200u` returns 2334 bytes, `isError` false, 0 `MIF-ERROR`, and the log has `Reducing trtol to 1 for xspice 'A' devices` (XSPICE devices are in the run).
- Controls (`neg4.log`): with `lib/ngspice` removed `kelvin` segfaults (ngspice 36 with `A` devices and no models); with `libgomp.so.1` removed the run does not open the project. Emptying or deleting a packaged file also stops `package-check` before the simulator, at `KELVIN-FILES does not list` (`neg2.log`): the file list guards the package contents too.

### Tests and gates on `seat-app3`

- `cargo test -p xtask contract_the_package_takes_ngspice`: 1 passed. Break-check: put the install folders before `--ngspice-from` in `ngspice_files`: the test failed (left `install/bin/ngspice.dll`, right `named/ngspice.dll`); restored.
- `cargo te discovery_tests` (the module I touched, `sim::simulator::ngspice`): 4 passed.
- `cargo check --workspace --all-targets`: finished, 0 errors. `cargo xtask comments`: 0 forbidden. `dead-pub`: 0. `dup-fn`: 0. `swallow`: 0. `test-bar`: 0. `python3 ~/kelvin-build/021-size-check.py` on the Mac: 0 over.

## Not proven

- Not run on a real Ubuntu 22.04 desktop or a second distribution (container and WSL only); not run in a release profile (the lane brief forbids it on the seats; the code path is the same).
- The bundled ngspice is 36 (Ubuntu 22.04's); no result was compared with ngspice 47 on Linux. Only the `.tran`, `.op` and XSPICE counter circuits ran.
- No test for `load_bundled_openmp`: only the container run proves it (there is no unit-level way to make a library that needs a missing library).
- `docs/release/0.2.1-notes.md` and the site were left to the orchestrator (see the report).
