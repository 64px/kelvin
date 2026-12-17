<p align="center">
  <a href="https://kelvin.hridya.tech/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset=".github/assets/banner-dark.svg">
      <img alt="Kelvin" src=".github/assets/banner-light.svg" width="52%">
    </picture>
  </a>
</p>

<h3 align="center">PCB design, built around you.</h3>

<p align="center">An open-source editor for KiCad 10 projects.<br>Schematic, layout and 3D in one window.</p>

<p align="center">
  <a href="https://github.com/hridaya423/kelvin/releases/latest"><img alt="Download the latest beta" src="https://img.shields.io/github/v/release/hridaya423/kelvin?style=flat-square&amp;label=beta&amp;labelColor=252525&amp;color=b05420"></a>
  <a href="LICENSE"><img alt="GPL-3.0-or-later" src="https://img.shields.io/badge/license-GPL--3.0--or--later-6b665f?style=flat-square&amp;labelColor=252525"></a>
</p>

<p align="center">
  <strong><a href="#download">Download</a></strong> · <a href="#would-you-accept-this-move">Agent review</a> · <a href="#try-the-included-board">Demo</a> · <a href="#speed">Benchmarks</a>
</p>

<a href=".github/assets/board-and-3d.png">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset=".github/assets/board-and-3d.png">
    <img src=".github/assets/board-and-3d.webp" width="100%" alt="U3, a 7805 voltage regulator, appears first in the schematic and then on the PCB. The view pulls back to show the layout beside the rotating 3D board.">
  </picture>
</a>

<p align="center"><sub>Follow U3 from schematic to board. <a href="https://raw.githubusercontent.com/hridaya423/kelvin/main/.github/assets/board-and-3d.webp">Replay</a> · <a href=".github/assets/board-and-3d.png">Still</a></sub></p>

<a id="agents"></a>

## Would you accept this move?

> Shift U2 to the right by 3 mm to make room for a capacitor.

The orange pads show where the agent would put U2. Its pins would miss their traces. In this staged example, Kelvin flags **51 new violations** before the move goes through.

![Kelvin previews a 3 mm shift of U2 over the original pads. The review bar shows 51 new violations alongside Reject and Accept.](.github/assets/move-u2.png)

<details>
<summary><strong>See what happens when you reject it</strong></summary>

The preview disappears. U2 stays connected to its original traces.

![Kelvin confirms that the proposal was rejected. U2 is still on its original pads.](.github/assets/reject-u2.png)

</details>

Press **⌘J** on Mac or **Ctrl+J** on Windows and Linux. Choose a connected agent and select **Review** to approve or reject changes on the board. [Connect an agent](#connect-an-agent)

<a id="install"></a>

## Download

| Kelvin 0.2.0 beta | Size |
| --- | ---: |
| **[macOS (DMG)](https://github.com/hridaya423/kelvin/releases/download/v0.2.0/Kelvin-macos-arm64.dmg)**<br>11+ · Apple silicon | 295.5 MB |
| **[Windows (EXE)](https://github.com/hridaya423/kelvin/releases/download/v0.2.0/Kelvin-windows-x64.exe)**<br>10 or 11 · x64 | 97.8 MB |
| **[Linux (tar.xz)](https://github.com/hridaya423/kelvin/releases/download/v0.2.0/Kelvin-linux-x86_64.tar.xz)**<br>x86_64 · glibc 2.35+ | 98.8 MB |

<details>
<summary><strong>First launch on macOS, Windows and Linux</strong></summary>

- **Mac** · Drag Kelvin to Applications. The app is signed and notarized.
- **Windows** · Extract the files and run `Start Kelvin.cmd`. The beta is unsigned.
- **Linux** · Extract the archive and run `Kelvin/kelvin.sh`. Install `libngspice` for simulation.

</details>

If you installed the earlier 0.2.0, download the 17 December refresh manually.

[Release notes and limits](docs/release/0.2.0-notes.md) · [SHA-256](https://github.com/hridaya423/kelvin/releases/download/v0.2.0/SHA256SUMS)

> [!WARNING]
> Open a **copy** of your project in the beta. Kelvin reads and writes KiCad files, and the two editors can report different violations. [Check the differences](docs/deviations.md) before fabrication.

### Try the included board

1. On the welcome screen, open **Demo projects**. In `pic_programmer`, choose `pic_programmer.kicad_pro`.
2. Select **U3** in the schematic. Switch to **Board** to find the same voltage regulator on the PCB.
3. Open **Checks** and run the design rule check. The unmodified demo has zero violations and zero unconnected items. [Try the same check in the CLI](docs/development.md#run-a-design-rule-check).

### Route a trace

As you route, Kelvin shows the trace length, total net length and estimated impedance beside your cursor.

[![The route to D1 measures 84.3431 mm on the top layer. The full net measures 97.7928 mm.](.github/assets/trace.png)](.github/assets/routing.png)

[Routing](.github/assets/routing.png) · [Checks](.github/assets/checks.png) · [Property review](.github/assets/review.png)

Kelvin includes symbol and footprint libraries, templates, and two demo projects. Install KiCad’s 3D models separately for exact component shapes. On first launch, Kelvin can copy your KiCad settings into its own folder.

<details>
<summary><strong>Editors, imports and fabrication</strong></summary>

- Switch between the board, schematic, 3D view, Gerber viewer, and symbol and footprint editors in one window.
- Route with push and shove, tune lengths, fill zones, or [review an autorouter pass](docs/release/0.2.0-router.md) before you keep it.
- Run electrical checks and SPICE simulations. Use jobsets, export fabrication files, or extend Kelvin through the Plugin and Content Manager.
- Import designs from Altium, Allegro, CADSTAR, Eagle, EasyEDA, EasyEDA Pro, Fabmaster, gEDA, LTspice, PADS, and P-CAD.

[See the first-run film](.github/assets/intro.webp) · [Project status](progress.md)

</details>

## Connect an agent

Kelvin runs as a local [MCP server](docs/ax/mcp.md). An agent can open a project, search for commands, make edits, and render the result.

<details>
<summary><strong>Connect Claude Code, Codex, Cursor or another MCP client</strong></summary>

Find the bundled CLI. The installer leaves your `PATH` unchanged.

| Platform | Executable |
| --- | --- |
| macOS | `/Applications/Kelvin.app/Contents/MacOS/kelvin` |
| Windows | `Kelvin\bin\kelvin.exe` |
| Linux | `Kelvin/bin/kelvin` |

For Claude Code on macOS, run this once.

```sh
/Applications/Kelvin.app/Contents/MacOS/kelvin ax setup --install claude-code
```

For Codex, Cursor or Droid, replace `claude-code` with `codex`, `cursor` or `droid`. For a client with a JSON configuration, substitute the executable path below.

```json
{
  "mcpServers": {
    "kelvin": { "command": "/full/path/to/kelvin", "args": ["mcp"] }
  }
}
```

Use `kelvin mcp` for project files. Use `kelvin mcp --attach` for the design open in the app on local port 47913. The default tools are `open`, `search`, `do`, and `render`. Use `kelvin mcp --full-tools` to list all 686 tools individually.

[Agent commands](docs/ax/mcp.md) · [Routing example](docs/ax/autoroute.md) · [Long jobs](docs/ax/long-jobs.md)

</details>

Claude Sonnet 5.5 completed the [same eight PCB tasks](docs/ax/agent-tokens.md) with both Kelvin and KiCad. It used **56.3% fewer tokens in total** with Kelvin. Two board designs accounted for 75% of the savings. KiCad used fewer tokens on two tasks.

## Speed

Both command-line tools found **578 violations** on the Jetson AGX Thor baseboard. These are median check times over three runs after warm-up on Windows.

![Design rule check on the Jetson AGX Thor baseboard. KiCad 10.0.8 took 29.00 seconds and Kelvin took 1.39 seconds.](.github/assets/jetson-drc.svg)

Across 106 command-line jobs on Windows, Kelvin took a median of **10.7% of KiCad’s time** and used a median of **19% of its peak memory**.

<details>
<summary><strong>Six operations and benchmark method</strong></summary>

Kelvin finished faster in 138 of 138 comparable timings on KiCad demo projects. Of those, 106 measured the entire command-line process and 32 measured individual phases.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/speed-dark.svg">
  <img alt="Jetson AGX Thor baseboard. KiCad and Kelvin took 29.00 and 1.39 seconds for DRC, 11.58 and 0.91 seconds for Gerber export, and 53.20 and 4.80 seconds for DRC with zone refill." src=".github/assets/speed-light.svg" width="100%">
</picture>

We compared a Kelvin performance build with KiCad 10.0.8 on Windows using an Intel Core i9-13900K on 17 December 2026. Each time is the median of three runs after warm-up. KiCad ran first in every whole-job pair, so caching may affect the comparison. Board load and zone fill use internal timers. For editor responsiveness, see the separate [canvas measurements](docs/audit/2026-12-16/sweeps/frame_cpu.json).

</details>

[All timings](docs/speed/scoreboard.md) · [Raw data](docs/speed/scoreboard.json) · [Method and limits](docs/speed/README.md#how-to-interpret-this-run)

**Found a slower board?** [Share a reproducible case](https://github.com/hridaya423/kelvin/issues/new?template=performance.yml). Include the operation, hardware and timings. A public demo or a stripped-down example is enough.

## Development

Kelvin ports KiCad 10.0.8 to Rust and uses wgpu for the canvas. The CLI accepts the `fp`, `jobset`, `pcb`, `sch`, `sym`, and `version` command families.

[Build and test](docs/development.md) · [Architecture](docs/plans/2026-11-16-agent-native-eda.md) · [Report a bug](https://github.com/hridaya423/kelvin/issues/new) · [Sponsor Kelvin](https://github.com/sponsors/hridaya423)

## License

[GPL-3.0-or-later](LICENSE). The screenshots show [KiCad’s PIC programmer demo](https://gitlab.com/kicad/code/kicad/-/tree/10.0.8/demos/pic_programmer) under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).

Kelvin is a working name for an independent project. KiCad® is a registered trademark of LF Projects, LLC. Neither KiCad nor LF Projects endorses Kelvin.
