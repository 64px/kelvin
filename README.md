<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/banner-dark.svg">
    <img alt="Kelvin" src=".github/assets/banner-light.svg" width="100%">
  </picture>
</p>

<h3 align="center">PCB design, reimagined.</h3>

<p align="center"><b>9.3× faster on the median command-line job in the December 2026 benchmark.</b></p>

<p align="center">
  <a href="https://github.com/hridaya423/kelvin/releases"><img alt="Latest release" src="https://img.shields.io/github/v/release/hridaya423/kelvin?include_prereleases&style=flat-square&label=release&labelColor=1a1815&color=b05420"></a>
  <a href="LICENSE"><img alt="License: GPL-3.0-or-later" src="https://img.shields.io/badge/license-GPL--3.0--or--later-6b665f?style=flat-square&labelColor=1a1815"></a>
  <a href="docs/speed/scoreboard.md"><img alt="Median command-line job: 9.3x faster than KiCad 10" src="https://img.shields.io/badge/median_job-9.3x_faster-b05420?style=flat-square&labelColor=1a1815"></a>
  <a href="https://github.com/sponsors/hridaya423"><img alt="Sponsor" src="https://img.shields.io/badge/sponsor-GitHub_Sponsors-6b665f?style=flat-square&labelColor=1a1815"></a>
</p>

<p align="center">
  <a href="https://github.com/hridaya423/kelvin/releases">Download</a> · <a href="#speed">Speed</a> · <a href="#agents">Agents</a> · <a href="docs/plans/2026-11-16-agent-native-eda.md">Architecture</a> · <a href="progress.md">Progress</a> · <a href="docs/deviations.md">Deviations from KiCad</a>
</p>

Kelvin is a PCB design tool in Rust for people and AI agents. It opens a KiCad 10 project and saves it in KiCad's format, so a design moves between the two programs. You can edit a board on the GPU canvas, run commands from the palette or connect your own AI agent.

<p align="center">
  <img alt="The intro film of Kelvin: the wordmark and a board are milled into a white ceramic slab, molten copper pours into them and cools, and the camera rises to the finished copper wordmark" src=".github/assets/intro.webp" width="100%">
</p>

<p align="center"><sub>The film that plays on the first run. Any key skips it.</sub></p>

- **Fast.** In the December benchmark, the median whole job took 10.7% of KiCad’s time and used 19% of its peak memory. The Jetson AGX Thor design rule check took 1.39 seconds in Kelvin and 29.0 seconds in KiCad. [See the numbers](#speed).
- **One window.** Board, Schematic, Gerber, 3D, Footprint and Symbol are views of one window. KiCad gives each its own window.
- **Agent-native.** `kelvin mcp` gives Claude Code, Codex, Cursor or any MCP client four tools by default. Each edit is a command, and undo reverts it. `kelvin mcp --attach` puts the agent on the board you have open, on local port 47913.
- **All of KiCad.** The push-and-shove router, zone fill, DRC and ERC, the SPICE simulator, the 3D viewer, the symbol and footprint editors, the Gerber viewer, jobsets, and the Plugin and Content Manager.
- **Your files stay KiCad files.** The engine is a file-by-file port of KiCad 10.0.8, with KiCad's rounding and order. [docs/deviations.md](docs/deviations.md) lists every place where Kelvin differs.
- **Brings your old designs.** Importers for Altium, Allegro, CADSTAR, Eagle, EasyEDA, EasyEDA Pro, Fabmaster, gEDA, LTspice, PADS and P-CAD.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/welcome-dark.png">
    <img alt="The first screen of Kelvin: the wordmark, New project, Open, Clone repository, and three recent projects drawn as finished boards" src="docs/images/welcome-light.png" width="100%">
  </picture>
</p>

| Board editor | Schematic editor, dark | Command palette |
| --- | --- | --- |
| [![The board editor with an 8-layer board and the layer list](docs/images/board.png)](docs/images/board.png) | [![The schematic editor in the dark look](docs/images/schematic.png)](docs/images/schematic.png) | [![The command palette with the parts that match r1](docs/images/palette.png)](docs/images/palette.png) |

## Speed

On KiCad's own demo boards, Kelvin finished faster in 138 of 138 comparable timings. Across 106 whole jobs (start, load, work, write), Kelvin took a median of 0.107 of KiCad's time. The other 32 comparisons covered individual phases. IPC-2581 export of the Jetson AGX Thor baseboard hit the 600 s timeout in KiCad. Kelvin finished in 2.98 s. STEP export of the video board exited with an error in KiCad. Kelvin finished in 1.35 s.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/speed-dark.svg">
    <img alt="Bar chart of six jobs on the Jetson AGX Thor baseboard. Design rule check took 29.0 s in KiCad and 1.39 s in Kelvin (21×). Load the board took 5.36 s in KiCad and 0.37 s in Kelvin (15×). Gerber export took 11.6 s in KiCad and 0.91 s in Kelvin (13×). Design rule check with zone refill took 53.2 s in KiCad and 4.80 s in Kelvin (11×). Electrical rule check took 5.83 s in KiCad and 0.32 s in Kelvin (18×). Zone fill took 11.3 s in KiCad and 3.03 s in Kelvin (4×)." src=".github/assets/speed-light.svg" width="100%">
  </picture>
</p>

On 17 December 2026 we compared Kelvin’s `perf` build with KiCad 10.0.8 on Windows (Intel Core i9-13900K). Each value is the median of 3 runs after a warm-up. No compiler was running at the start. “Load the board” and “Zone fill” use timers inside each program. The other four rows measure whole processes, with KiCad running first in each pair. See the [full results](docs/speed/scoreboard.md) and [measurement limits](docs/speed/README.md#how-to-interpret-this-run).

The canvas uses wgpu. Pan and zoom on a Mac mini M4 at 2880 × 1800 took 0.515 ms of CPU time per frame at the median and 144.1 ms at the 95th percentile. [Three traces](docs/audit/2026-12-16/sweeps/frame_cpu.json) cover the pan and zoom frames. GPU time was not measured.

## Install

### Windows

1. Download `Kelvin-windows-x64.exe` from the [latest release](https://github.com/hridaya423/kelvin/releases).
2. Run it and choose a folder. It unpacks a `Kelvin` folder.
3. Run `Start Kelvin.cmd` in that folder.

> [!NOTE]
> Kelvin is a beta because it is early, and much is still to improve. Keep a copy of any design that matters, as with any new tool.

> [!NOTE]
> The file is not code signed. If Windows SmartScreen stops it, choose **More info**, then **Run anyway**.

The package holds KiCad 10's symbol and footprint libraries. It holds no 3D models.

### macOS

1. Download `Kelvin-macos-arm64.dmg` from the [latest release](https://github.com/hridaya423/kelvin/releases). It needs a Mac with Apple silicon.
2. Open it and drag Kelvin to Applications.
3. The app is not notarized, so macOS refuses its first start. Run this command once, then open Kelvin:

```sh
xattr -dr com.apple.quarantine /Applications/Kelvin.app
```

### Linux

Download `Kelvin-linux-x86_64.tar.xz` from the [latest release](https://github.com/hridaya423/kelvin/releases). It needs x86_64 and glibc 2.35 or later.

```sh
tar -xf Kelvin-linux-x86_64.tar.xz
./Kelvin/kelvin.sh
```

The package holds no ngspice. The simulator needs `libngspice` from your system.

## Build

Kelvin uses Rust edition 2024. The repository refuses a cargo command that has no build directory, so set `CARGO_TARGET_DIR` first.

```sh
export CARGO_TARGET_DIR="$HOME/kelvin-build/target"
cargo build --bin kelvin-app
"$CARGO_TARGET_DIR/debug/kelvin-app" path/to/project.kicad_pro
```

A build from the source reads the stock symbol and footprint libraries of a KiCad 10 installation. Set `KICAD_STOCK_DATA_HOME` to the `share/kicad` folder of that installation.

On its first run, Kelvin plays a short film and then asks whether to bring in your KiCad settings. Kelvin keeps its settings in its own folder and leaves the folder of KiCad as it is.

## Agents

The `kelvin` program is the server. An install does not put it on your `PATH`, so let it register itself with your client:

```sh
/Applications/Kelvin.app/Contents/MacOS/kelvin ax setup --install claude-code
```

`--install` takes `claude-code`, `codex`, `cursor` or `droid`. On Windows the program is `Kelvin\bin\kelvin.exe` and on Linux `Kelvin/bin/kelvin`, inside the folder you unpacked.

For any other MCP client, give the full path:

```json
{
  "mcpServers": {
    "kelvin": { "command": "/full/path/to/kelvin", "args": ["mcp"] }
  }
}
```

`kelvin mcp` works on project files. `kelvin mcp --attach` works on the design that the running app has open.

By default, `open` reads a design, `search` finds commands, `do` applies edits and runs checks, and `render` shows the result. To list commands individually, run `kelvin mcp --full-tools`. The [measured build](docs/audit/2026-12-16/round4/timing-r4-1217.json) exposed 686 tools.

The `kelvin` CLI also accepts these `kicad-cli` subcommands: `fp`, `jobset`, `pcb`, `sch`, `sym` and `version`.

## Pictures without a window

The app draws a named scene to a PNG file and opens no window. Use this to review an interface change.

```sh
"$CARGO_TARGET_DIR/debug/kelvin-app" --scene default --size 1440x900 --scale 2 --at 1 \
  --snap board.png path/to/project.kicad_pro
```

`--script FILE.json` replays timed input, and `--strip` tiles the frames of a transition into one image.

## Layout

| Path | Contents |
| --- | --- |
| `crates/engine` | S-expression layer, design model, geometry, fonts, project files, commands, checks |
| `crates/render` | wgpu scene, pipelines, camera, PNG output |
| `crates/app` | the application: Rune shell, canvas host, panels, theme |
| `crates/cli` | the `kelvin` binary: KiCad's command line and the MCP server |
| `xtask` | corpus harness, KiCad oracle, package builder |
| `vendor/rune` | the Rune interface library at the pinned revision |

## Tests

```sh
cargo test -p kelvin-app --bin kelvin-app
cargo test -p kelvin-render --lib
cargo xtask comments
```

The round-trip and oracle gates compare Kelvin's output with `kicad-cli` on KiCad's own demo and test files. [AGENTS.md](AGENTS.md) describes the gates and the rules for a port.

## Status

Kelvin is a working name, and the work is in progress. [progress.md](progress.md) states what works. KiCad® is a registered trademark of LF Projects, LLC. Kelvin is an independent project and is not affiliated with or endorsed by the KiCad project or LF Projects.

## Sponsor

Kelvin is free software, and one person maintains it. [Sponsor the work on GitHub](https://github.com/sponsors/hridaya423).

## License

GPL-3.0-or-later, the licence of KiCad. See [LICENSE](LICENSE).
