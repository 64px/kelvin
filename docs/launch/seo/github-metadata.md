# GitHub metadata for hridaya423/kelvin (proposed, nothing applied)

State read on 2026-12-08: public, 1 star, 16 topics, Discussions off, no custom social preview, homepage points at Releases, latest release `v0.1.0-preview.1`, description "KiCad, reimagined in Rust: 7x faster on KiCad's own boards, one window, and 650 MCP tools so AI agents design PCBs with you".

## Canonical sentence

Use it verbatim at the top of the README, on the site, in directory entries and in release notes. Same words everywhere is what lets an engine tie the sources to one entity.

> Kelvin is a free, open-source PCB design tool written in Rust. It is an independent port of KiCad 10: it opens KiCad 10 projects, saves them in KiCad's format, and includes an MCP server for AI agents.

## Description (151 characters)

No benchmark number and no tool count: search engines and directories cache this line for months.

```text
Open-source PCB design tool in Rust, compatible with KiCad 10 projects. One window, GPU canvas, and a built-in MCP server so AI agents can edit boards.
```

## Homepage

`{{SITE_URL}}`, once it answers 200.

## Topics (20, the GitHub limit)

Keep the 16 present topics and add 4. Counts are public repositories per topic, read 2026-12-08.

| Add | Repositories |
| --- | ---: |
| `codex` | 61,068 |
| `circuit-design` | 500 |
| `pcb-layout` | 532 |
| `electronic-design-automation` | 149 |

```sh
gh repo edit hridaya423/kelvin \
  --description "Open-source PCB design tool in Rust, compatible with KiCad 10 projects. One window, GPU canvas, and a built-in MCP server so AI agents can edit boards." \
  --homepage "{{SITE_URL}}" \
  --add-topic codex --add-topic circuit-design --add-topic pcb-layout --add-topic electronic-design-automation \
  --enable-discussions
```

Rules: lowercase, numbers and hyphens, 50 characters or less, at most 20. https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/classifying-your-repository-with-topics

## Social preview

Settings, General, Social preview (no API). PNG, JPG or GIF under 1 MB, 1280x640 for best display. https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/customizing-your-repositorys-social-media-preview

`.github/assets/social-preview.png` is the bare wordmark: a link in a chat does not say what Kelvin is. Render a 1280x640 version of `site/public/og.png` with these two lines and no number:

```text
PCB design in Rust.
Opens and saves KiCad 10 projects. Free and open source.
```

Alt text for places that take it: `Kelvin: open-source PCB design in Rust, compatible with KiCad 10`.

## README order

1. Banner with `alt="Kelvin"`.
2. An `h1` or first bold line that contains "Kelvin" and "PCB design". Today the first heading is the trademark tagline.
3. The canonical sentence.
4. Download links per platform.
5. One real screenshot.
6. `## Let an AI agent edit a PCB`: full binary path, `ax setup --install`, `--attach`, the four tools.
7. `## Speed`: table, method, date, link to the scoreboard.
8. `## Compatibility with KiCad`: what round-trips, what differs, link to deviations.
9. `## Install`, `## Build`, `## Status`.
10. Footer: "KiCad® is a registered trademark of LF Projects, LLC. Kelvin is an independent project and is not affiliated with or endorsed by the KiCad project or LF Projects."

Fix before launch (evidence in `seo-aeo.md`, "Blockers"): "KiCad starts a separate program for each", "serves 650 tools", `"command": "kelvin"` (not on PATH).

## Release v{{VERSION}}

Title: `Kelvin {{VERSION}} (beta): PCB design in Rust for KiCad 10 projects`

First lines of the notes:

```text
Kelvin is a free, open-source PCB design tool written in Rust. It opens and saves KiCad 10 projects and includes an MCP server for AI agents. Downloads below: Windows x64, macOS Apple silicon, Linux x86_64.
```

Keep the asset names unchanged between releases: the site links `releases/latest/download/<file>`. Mark the release as latest, not pre-release, or those links skip it.

## Other files at the repository root

| File | Why |
| --- | --- |
| `SECURITY.md` | the app listens on a local port and runs agent scripts |
| `CONTRIBUTING.md` | people arriving from a launch look for it |
| `CITATION.cff` | gives GitHub a "Cite this repository" entry with the right name |
| `glama.json` | `{"$schema":"https://glama.ai/mcp/schemas/server.json","maintainers":["hridaya423"]}` |
| `.github/FUNDING.yml` | present |

## Pinned issue

"Known limits": beta state, unsigned builds, no 3D models in the package, what is not yet verified. A skeptic finds it before they write the comment.
