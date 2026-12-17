# R2-06: a simulation without its values no longer says ok

State: implemented, **not compiled or tested**. No builds were allowed. `rustfmt` parses the changed files. The "before" results below were observed on `first-checked` (sha256 `f05cb5ad…add07a`, offline, private config). Every "after" result is expected, not observed.

## Causes

| Symptom | Cause |
| --- | --- |
| `brief` on a schematic `.ac` directive: `ok: true`, `traces: []` | `(gain)` was added only when the call passed `command` |
| Missing signal or empty measurement: `ok: true` | `ok` looked only at cancel and, with `brief`, solver failure |
| `.tf` (also `.pz`, `.sens`): all lists empty, `ok: true`, no problem | the reply carries no values for these analyses and did not say so |
| `.op`, `I(R1)`: "no signal I(R1)" | ngspice returns `I(r1)`; the match was case-sensitive |
| `brief` with one signal lists 36 | `signals` was always emitted |

## Contract now

`kelvin.sim.run`:

- `ok: false` when a requested signal has no value, a measurement is `null`, or the analysis returns no values. Partial traces stay in the reply. This applies with and without `brief`.
- `brief` reads a bare name as `(gain)` for an `.ac` run, from `command` or from the schematic's directive.
- `brief` omits the `signals` key once you ask for a signal or a measurement. A call that asks for neither still lists them. Full replies keep the key.
- A call with neither signals nor measure says so in `problems`, with one example name. `ok` stays true.
- A `null` measurement that names an unknown signal gets the three nearest names.
- `.op` matches names without case. `brief` returns only the requested operating points. A full reply puts them first and says how many points it left out.

`kelvin sch sim`:

- `--command` alone on `.ac`, `.dc` or `.tran` prints the same list on stdout and one next-step line on stderr.
- `--signal` without `--command` still exits 1, now with an example.
- `--brief` output and exit codes are unchanged.

No permission, level, file access or execution change.

## Changed

| File | Change |
| --- | --- |
| `crates/plugins/src/sim.rs` | the contract above; 4 tests |
| `crates/plugins/src/sim_summary.rs` | `base_name`, moved from the CLI so both use it |
| `crates/ax/src/cli/sim.rs` | stderr next step, error text, uses `base_name` |

## For the integrator

These files are outside my modules.

1. `crates/plugins/kelvin.d.ts`, `KelvinSim`: make `signals: string[]` into `signals?: string[]`. Add to the comment: `ok is false when a requested signal or measurement has no value. With brief:true, signals is listed only when neither signals nor measure is given.`
2. `crates/ax/src/ax/shell.rs`, "Simulation": replace "Read `problems` even on success for missing signals or unreliable measurements." with "`ok: false` means a requested value is missing; read `problems`, also on success."
3. Run `cargo xtask agent-text` after 1 and 2.
4. The refusal below level `all` is unchanged. I recommend no pointer to `kelvin sch sim`, which would read as a way around the level. If you want a hint, limit it to standalone `.cir` files and `kelvin sim netlist`, in the error text (`crates/plugins/src/error.rs` or `policy.rs`).
5. `round2/neon/probe.py`: `mcp_all_without_command_silent_empty` matches `ok: true` plus `measurements: []`, which every good run without `measure` also has. Check `traces` instead.

## Proof cases

Setup. Run from a fresh folder. `B` is the binary under test; set it before `HOME` changes.

```sh
B=/absolute/path/to/kelvin
W=$(mktemp -d)
export HOME=$W/home KELVIN_CONFIG_HOME=$W/cfg KICAD_CONFIG_HOME=$W/kcfg KICAD_CACHE_HOME=$W/kcache KELVIN_OFFLINE=1
export KICAD_STOCK_DATA_HOME=/Applications/KiCad/KiCad.app/Contents/SharedSupport
cp -R ~/kelvin-ref/kicad/demos/simulation/sallen_key $W/sk && chmod -R u+w $W/sk
mkdir $W/lp && sed 's/\.tran 1u 10m/.ac dec 10 1 1Meg/' \
  /Users/hridyaagrawal/Honey/kelvin/crates/plugins/tests/fixtures/sim-lowpass/sim-lowpass.kicad_sch > $W/lp/sim-lowpass.kicad_sch
cat > $W/do.py <<'EOF'
import json, subprocess, sys
exe, cwd, path, level = sys.argv[1:5]
p = subprocess.Popen([exe, "mcp"] + (["--level", level] if level != "default" else []), cwd=cwd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
def send(message):
    p.stdin.write(json.dumps({"jsonrpc": "2.0", **message}) + "\n"); p.stdin.flush()
def request(number, method, params):
    send({"id": number, "method": method, "params": params})
    while True:
        reply = json.loads(p.stdout.readline())
        if reply.get("id") == number: return reply
request(1, "initialize", {"protocolVersion": "2024-11-05", "capabilities": {}, "clientInfo": {"name": "proof", "version": "1"}})
send({"method": "notifications/initialized"})
for number, code in enumerate(sys.argv[5:], 2):
    result = request(number, "tools/call", {"name": "do", "arguments": {"path": path, "code": code}})["result"]
    text = "\n".join(c.get("text", "") for c in result["content"])
    print(">>>", code, "\n", len(text.encode()), "bytes\n", text)
p.stdin.close(); p.wait(10)
EOF
sk() { python3 -I $W/do.py "$B" $W/sk sallen_key.kicad_pro all "$@"; }
```

### Script surface

| # | Call | Before | After |
| --- | --- | --- | --- |
| 1 | `lp`, `{signals:['V(/out)'], brief:true}` | `ok: true`, `traces: []`, "no signal V(/out)" | `ok: true`, trace `V(/out) (gain)`, peak 1 at 1 Hz, falling `[1000]`, no `signals` |
| 2 | `sk`, `{command:'.ac dec 20 10 100k', signals:['V(/nope)'], brief:true}` | `ok: true`, 890 bytes | `ok: false`, one "no signal" line with nearest names, no `signals` |
| 3 | `sk`, `{command:'.tf V(/lowpass) V1'}` | `ok: true`, all empty, `problems: []` | `ok: false`, "returns no values for this analysis" |
| 4 | `sk`, `{command:'.ac dec 10 1 1meg', measure:['MAX V(/gone)'], brief:true}` | `ok: true`, value null, 36 signals | `ok: false`, "no signal V(/gone); nearest: …", no `signals` |
| 5 | `sk`, `{command:'.op', signals:['I(R1)']}` | "no signal I(R1); nearest: I(r1)…" | `ok: true`, `I(r1)` first, one "operating points left out" line |
| 6 | control: `sk`, `{command:'.ac dec 20 10 100k', signals:['V(/lowpass)'], brief:true}` | 1020 bytes, `ok: true`, 36 signals | same trace values and `ok: true`, `problems: []`, no `signals` |
| 7 | control: `sk`, `{command:'.tran 1u 1m'}` | `ok: true`, signals listed | same list and `ok: true`, plus the "no values yet" line |
| 8 | control: level `default`, `{command:'.op'}` | refused, "needs level all" | unchanged |

```sh
python3 -I $W/do.py "$B" $W/lp sim-lowpass.kicad_sch all "return kelvin.sim.run({signals:['V(/out)'], brief:true})"
sk "return kelvin.sim.run({command:'.ac dec 20 10 100k', signals:['V(/nope)'], brief:true})" \
   "return kelvin.sim.run({command:'.tf V(/lowpass) V1'})" \
   "return kelvin.sim.run({command:'.ac dec 10 1 1meg', measure:['MAX V(/gone)'], brief:true})" \
   "return kelvin.sim.run({command:'.op', signals:['I(R1)']})" \
   "return kelvin.sim.run({command:'.ac dec 20 10 100k', signals:['V(/lowpass)'], brief:true})" \
   "return kelvin.sim.run({command:'.tran 1u 1m'})"
python3 -I $W/do.py "$B" $W/sk sallen_key.kicad_pro default "return kelvin.sim.run({command:'.op'})"
```

### Shell surface

```sh
cd $W/sk
"$B" sch sim --signal 'V(/lowpass)' --brief sallen_key.kicad_sch                                   # rc 1; after: the error names an example
"$B" sch sim --command '.tran 1u 1m' sallen_key.kicad_sch 2>err.txt; cat err.txt                   # rc 0; after: err.txt holds the next step
"$B" sch sim --command '.ac dec 20 10 100k' --signal 'V(/nope)' --brief sallen_key.kicad_sch       # control: rc 2, nearest names, before and after
"$B" sch sim --command .op --signal 'I(R1)' --signal 'V(/LOWPASS)' --brief sallen_key.kicad_sch    # control: rc 0, two values, before and after
```

## To verify

```sh
cargo test -p kelvin-plugins sim
cargo test -p kelvin-ax sim
cargo xtask test-bar && cargo xtask dead-pub && cargo xtask file-size && cargo xtask dup-fn && cargo xtask swallow && cargo xtask comments
```

The new tests have not run and have not been seen to fail. Break once each, in `crates/plugins/src/sim.rs`:

| Test | Break |
| --- | --- |
| `contract_a_request_without_its_values_is_never_ok` | drop `missing.is_empty()`, `!unmeasured` or `!no_values` from `ok` |
| `contract_brief_lists_signals_only_to_discover_them` | set `listing` to `true` |
| `an_operating_point_is_found_whatever_case_ngspice_gives_it` | compare with `==` in `among` |
| `brief_reads_a_bare_name_as_gain_for_the_schematic_ac_directive` | return from `gain_by_default` when `command` is `None` (needs ngspice) |

## Still open, not part of R2-06

- `fourier` in `kelvin.sim.run` returns nothing. The engine leaves the result in the log and `bounded` does not copy it. Observed: `{fourier:['V(/lowpass)=1k'], …}` gives `ok: true`, `problems: []`, no Fourier data. It needs a new bounded reply field and its type. `kelvin sch sim --fourier` without `--signal` prints it.
- `brief: false` with a solver failure still returns `ok: true` with the warning in `problems`, as before.
- `kelvin sch sim --command .op --signal X` without `--brief` still says the analysis has no plot and does not suggest `--brief`.
