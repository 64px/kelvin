# Build and test Kelvin

Use a Rust toolchain with the 2024 edition. Set `CARGO_TARGET_DIR` before you run Cargo. The workspace expects an explicit build directory.

## Build from source

Run these commands from the repository root in a POSIX shell.

```sh
export CARGO_TARGET_DIR="$HOME/kelvin-build/target"
cargo build --locked --bin kelvin-app --bin kelvin
```

A source build uses the stock libraries from a KiCad 10 installation. Set `KICAD_STOCK_DATA_HOME` to its `share/kicad` directory. For the following examples, set `PROJECT` to the absolute path of a copy of a `.kicad_pro` file.

```sh
"$CARGO_TARGET_DIR/debug/kelvin-app" "$PROJECT"
```

## Run a design rule check

With the bundled CLI on your `PATH`, run this in a writable copy of the PIC programmer demo directory.

```sh
kelvin pcb drc -o report.txt pic_programmer.kicad_pcb
```

Kelvin 0.2.0 prints the following result for the unmodified demo.

```text
Found 0 violations
Found 0 unconnected items
Saved DRC Report to report.txt
```

## Capture a window without opening it

```sh
"$CARGO_TARGET_DIR/debug/kelvin-app" --scene default --size 1440x900 --scale 2 --at 1 \
  --snap board.png "$PROJECT"
```

Use `--script FILE.json` to replay timed input. Use `--strip` to tile the frames of a transition into one image.

## Tests

```sh
cargo test -p kelvin-app --bin kelvin-app
cargo test -p kelvin-render --lib
cargo xtask comments
```

The round-trip and oracle checks compare Kelvin’s output with KiCad on its demo and test projects. [AGENTS.md](../AGENTS.md) describes the reference data, environment variables and verification rules.

## Code map

| Path | Responsibility |
| --- | --- |
| [crates/engine](../crates/engine) | KiCad files, design model, geometry, commands and checks |
| [crates/render](../crates/render) | wgpu scenes, camera, pipelines and PNG output |
| [crates/app](../crates/app) | Desktop application, canvas, panels and theme |
| [crates/cli](../crates/cli) | Command line, MCP server and sessions |
| [crates/ax](../crates/ax) | Agent tools, code execution and exports |
| [crates/api](../crates/api) | KiCad IPC and Python integration |
| [crates/plugins](../crates/plugins) | JavaScript plugin host and permissions |
| [xtask](../xtask) | Corpus comparisons, benchmarks and packaging |
| [vendor/rune](../vendor/rune) | Rune user interface library |

See the [architecture](plans/2026-11-16-agent-native-eda.md) and [build notes](building.md).
