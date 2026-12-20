# Kelvin Outreach Master Plan (December 17, 2026)

Everything here is ready to execute. Nothing has been posted, sent, or modified on any external platform. Every number, link, and subreddit rule below was verified on December 17, 2026.

## 0. Urgent Pre-Flight Fixes (10 minutes before your first post)

Fix these four things before posting anywhere. Any one of them will derail the top comment on HN, X, or r/PCB.

1. **Fix the live GitHub repository description and homepage URL.**
   Right now `github.com/hridaya423/kelvin` shows:
   - Description: `"KiCad, reimagined in Rust: 7x faster on KiCad's own boards, one window, and 650 MCP tools so AI agents design PCBs with you"` (trademark risk from `"KiCad, reimagined"`, stale `7x`, and wrong `650 MCP tools`).
   - Homepage: `https://github.com/hridaya423/kelvin/releases` instead of your live site `https://trykelvin.app`.
   Run this once before launch:
   ```sh
   gh repo edit hridaya423/kelvin \
     --homepage "https://trykelvin.app" \
     --description "PCB design in Rust that opens and saves KiCad 10 projects. 9.3x faster on median CLI jobs, one GPU window, and MCP for AI agents."
   ```
2. **Confirm the release binaries on GitHub match the current build.**
   The `v0.2.0` tag on GitHub Releases was uploaded on December 8. If you want people downloading the December 17 editor, MCP, and speed fixes (including the 4-tool MCP server and `⌘J` Agent Bar), cut `v0.2.1` or refresh the release assets with SHA-256 checksums before posting.
3. **Prepare two short screen captures (the whole viral engine on X, Reddit, LinkedIn, and Hack Club).**
   - **Clip A (25 to 35 seconds, side-by-side speed + zero lock-in):** KiCad 10 on the left, Kelvin on the right, both opening the same dense board and running DRC with live timers. Start moving on frame 0 (no logo intro). At the end, move one part in Kelvin, save, and open the saved `.kicad_pcb` right back in KiCad.
   - **Clip B (25 to 35 seconds, live agent edit + undo):** Open a board in Kelvin, press `⌘J` (or attach Claude Code via `kelvin mcp --attach`), ask for a concrete edit, watch the preview + DRC delta appear on the copper, click Accept, then hit Undo once so people see they stay in control.
   - **Screenshot gallery (for image-only subs like `r/PCB`):** Already in `site/public/shots/` and `docs/images/` (board, schematic, 3D, command palette, checks/DRC, split view). Pick 4 to 5 sharp PNGs/WebPs of a dense real board.
4. **Mind the KiCad end-of-year fund drive.**
   KiCad's December fund drive is live right now. Never frame Kelvin as "replacing" or mocking KiCad. Credit KiCad's 30+ years and 600+ contributors upfront, state plainly that Kelvin is an independent GPL-3.0-or-later port (not affiliated with or endorsed by KiCad or LF Projects, LLC), and link `https://www.kicad.org/donate/` in your HN, EEVblog, and KiCad forum notes.

---

## 1. Verified Fact Sheet (December 17, 2026)

Every post in this kit pulls only from these verified measurements. Do not mix in older November 30 or December 8 numbers (`48.8 s`, `1.83 s`, `855k`, `7x`, `650 tools`, `trykelvin.dev`, `kelvin.hridya.tech`).

| Fact | Verified Value (Dec 17, 2026) | Source |
|---|---|---|
| Live website | `https://trykelvin.app` | Verified HTTP 200 |
| GitHub repo | `https://github.com/hridaya423/kelvin` | Public, GPL-3.0-or-later |
| First commit to today | Nov 16, 2026 to Dec 17, 2026 (31 days / 1 month) | `git log --reverse` |
| Codebase size | ~946,000 lines of Rust in `crates/` (938,392 at benchmark commit `94b3c4699`), 13,886 commits | `site/measured.json`, `git ls-files` |
| Speed scoreboard | Faster on **138 of 138** comparable timings vs KiCad 10.0.8 on KiCad's demo boards (Intel i9-13900K, Windows, `perf` build, median of 3 runs after warm-up, quiet start) | `docs/speed/scoreboard.md` |
| Median whole CLI job | **9.3x faster** (10.7% of KiCad's time) and **81% less peak memory** (19% of KiCad's RAM) across 106 whole-process jobs | `README.md`, `docs/speed/scoreboard.md` |
| Closest race (worst ratio) | `0.43` (ColdFire zone fill: `0.73 s` vs `0.31 s`, still 2.3x faster) | `docs/speed/scoreboard.md` |
| Jetson AGX Thor DRC | `29.0 s` in KiCad -> **`1.39 s`** in Kelvin (**21x faster**; peak RAM `2,493 MiB` -> `399 MiB`) | `docs/speed/scoreboard.md` |
| Jetson AGX Thor DRC + zone refill | `53.2 s` -> **`4.80 s`** (**11x faster**; peak RAM `2,449 MiB` -> `429 MiB`) | `docs/speed/scoreboard.md` |
| Jetson AGX Thor board load | `5.36 s` -> **`0.37 s`** (**15x faster**) | `docs/speed/scoreboard.md` |
| Jetson AGX Thor Gerber export | `11.6 s` -> **`0.91 s`** (**13x faster**) | `docs/speed/scoreboard.md` |
| Jetson AGX Thor ERC | `5.83 s` -> **`0.32 s`** (**18x faster**; peak RAM `2,267 MiB` -> `93 MiB`) | `docs/speed/scoreboard.md` |
| Jetson AGX Thor zone fill | `11.3 s` -> **`3.03 s`** (**4x faster**) | `docs/speed/scoreboard.md` |
| VME-Wren DRC + zone refill | `136.32 s` (over 2 minutes) -> **`8.34 s`** (**16x faster**) | `docs/speed/scoreboard.md` |
| Two jobs KiCad failed/timed out | Jetson IPC-2581: KiCad hit **600 s timeout**, Kelvin **`2.98 s`**. Video STEP export: KiCad exited with error (`exit 2`), Kelvin **`1.35 s`**. | `docs/speed/scoreboard.md` |
| Idle open-board RAM | Jetson AGX Thor open: `587 MiB` (KiCad `pcbnew`) -> **`242 MiB`** (`kelvin mcp`), **59% less memory** | `site/measured.json` |
| GPU canvas (wgpu) | Pan and zoom on Mac mini M4 (2880x1800): **`0.515 ms`** median CPU per frame (`144.1 ms` p95; GPU time not measured) | `site/measured.json` |
| Round-trip file oracle | **767** KiCad 10 corpus files re-save byte-identical (+ 349 legacy files matched against `kicad-cli upgrade`; 3 malformed corpus files rejected) | `docs/progress/v02-orchestrator.md` |
| MCP surface | **4 default tools** (`open`, `search`, `do`, `render`) instead of dumping **686 tools** into context (`--full-tools` exposes all 686). Live editing via `kelvin mcp --attach` (port 47913) or in-app `⌘J` Agent Bar with preview + accept/reject + undo. | `README.md`, `docs/ax/mcp.md`, `docs/release/0.2.0-notes.md` |
| Blind agent token benchmark | Claude Sonnet 5.5 passed **8 of 8** PCB tasks with both tools using **56.3% fewer tokens total** with Kelvin (`1,020,715` vs `2,334,646`; median per-task reduction `25.4%`). Standouts: designing a board `131k` vs `926k` (7x fewer), routing `45.6k` vs `214.8k` (4.7x fewer), review `89.1k` vs `247.0k`. All 18 copper/outline/drill outputs matched fresh KiCad exports. (Caveat: Kelvin used slightly more tokens on the 2 small setup/fab-check tasks.) | `docs/ax/agent-tokens.md` |
| Importers (11 formats) | Altium, Allegro, CADSTAR, Eagle, EasyEDA, EasyEDA Pro, Fabmaster, gEDA, LTspice, PADS, P-CAD | `README.md` |
| Platform notes | Prebuilt for Windows x64, macOS Apple silicon (arm64), Linux x86_64 (glibc 2.35+). Unsigned Windows (SmartScreen -> More info -> Run anyway), unnotarized macOS (`xattr -dr com.apple.quarantine /Applications/Kelvin.app`), Linux needs system `libngspice` for sim, 3D models omitted to keep download small. | `README.md` |

---

## 2. Why This Can Go Mega Viral Right Now (Live Timing Signals)

Checked live on December 17, 2026 via Aside across X, Reddit, LinkedIn, and Hack Club Slack:

- **AI + PCB design is peaking on X this exact week:** A GPT-6.3 PCB routing video pulled 2,625 likes / 1,217 bookmarks on Dec 12; CERN open-sourcing its KiCad libraries pulled 1,456 likes / 1,796 bookmarks on Dec 15; an open-source desktop editor with MCP support pulled 6,872 likes / 10,087 bookmarks yesterday (Dec 16); a joke "rewrote Go in Rust, 0% faster" post pulled 2,651 likes on Dec 4. Kelvin lands right in the middle of all four threads at once, except it is real, measurably faster, and graded byte-for-byte against KiCad.
- **Physical/engineering builds with Claude Code are crushing Reddit:** On `r/ClaudeCode` (540K subs), two `<Built with Claude>` engineering builds hit **4,698 upvotes** and **4,207 upvotes** in the last 30 days. Both used real media (gallery or video) plus a candid 350 to 500 word breakdown of what they built, how they used Claude Code, and what broke.
- **Keep the two narratives separate by audience:**
  - **AI / X / Hack Club / Dev audiences** stop scrolling for the audacity and the verification story: *"15 Claude agents ported 946,000 lines of KiCad to Rust in 31 days, and KiCad 10.0.8 itself graded every commit byte-for-byte."*
  - **Hardware / PCB / Altium / HN / EEVblog audiences** are burned out on AI hype. They stop scrolling for a real dense board screenshot, zero format lock-in (open your `.kicad_pcb`, save, switch back anytime), six editors in one window, and `29.0 s -> 1.39 s` DRC. Put MCP second and disclose AI authorship honestly in one plain sentence.

---

## 3. Prioritized Viral Rollout Schedule

**Account safety rule for Reddit (`u/Puzzled-Stick9170`, 704 link / 166 comment karma):**
Your account is already banned in `r/KiCad`, so Reddit's spam and ban-evasion filters will watch it closely. **Never blast 5+ subreddits in one day.** Space standalone Reddit posts to **1 to 2 per day max**, give every subreddit a unique title, body, and framing, never link Reddit threads from X or HN to ask for votes, and reply thoughtfully to comments in the first 2 hours.

### Wave 0: Ignition (Day 1, Tuesday to Thursday, 14:30 to 17:30 UTC)

Highest virality ceiling first. Clear 4 hours on your calendar to reply to every comment yourself.

| Order | Channel | Format & Flair | Why It Goes First | Copy File |
|---|---|---|---|---|
| 1 | **X (Launch Thread)** | Native video (Clip A) on Post 1, NO link in Post 1, 7-post thread | Highest uncapped viral ceiling; hits AI, Rust, and hardware feeds at once; feeds Fireship/Primeagen/Adafruit/Tom Doerr radar | [01-x-linkedin-hackclub-social.md](01-x-linkedin-hackclub-social.md) |
| 2 | **Hack Club `#ship`** (+ `#hardware`) | Casual builder post + Clip A or screenshots | Instant real builders testing, starring, and catching edge cases in the first 30 minutes | [01-x-linkedin-hackclub-social.md](01-x-linkedin-hackclub-social.md) |
| 3 | **Hacker News (Show HN)** | Link to GitHub repo + handwritten maker comment within 3 min | Feeds newsletters, GeekNews, Phoronix, LWN, and YouTubers. **You must write the text yourself** (HN bans AI text) | [04-hn-forums-press-creators.md](04-hn-forums-press-creators.md) |
| 4 | **`r/ClaudeAI`** (1.38M subs) | Native video (live `Cmd+J` PCB edit + instant DRC + 3D), flair `Built with Claude` | **#1 Reddit launch slot** (2.5x larger than `r/ClaudeCode`); "vibe hardware / live Claude PCBs" has proven 2.3K+ upvote pull here | [02-reddit-claude-ai-dev.md](02-reddit-claude-ai-dev.md) |

### Wave 1: Peak Momentum (Day 2, 12:30 to 19:00 UTC)

| Order | Channel | Format & Flair | Why It's Day 2 | Copy File |
|---|---|---|---|---|
| 5 | **`r/ClaudeCode`** (541K subs) | Native video (`kelvin ax setup --install claude-code` + `Cmd+J`), flair `Built with Claude` | Vibe hardware specifically inside Claude Code + 4-tool MCP / 56.3% token lesson | [02-reddit-claude-ai-dev.md](02-reddit-claude-ai-dev.md) |
| 6 | **LinkedIn** | Native video (Clip A), human builder story, links in first comment | Reaches EEs, hardware leads, robotics teams, and VPs who aren't on Reddit | [01-x-linkedin-hackclub-social.md](01-x-linkedin-hackclub-social.md) |
| 7 | **`r/PCB`** (57.6K subs) | **Image gallery ONLY** (video disabled!), 4 to 5 real board shots | **#1 live hardware subreddit.** Post only if Day 1 uncovered no data-loss bug | [03-reddit-hardware-eda.md](03-reddit-hardware-eda.md) |
| 8 | **Hackaday tip + EEVblog (`PCB/EDA/CAD`) + Press batch** | Personal tip to Hackaday (reaches podcast too), one clean EEVblog thread, tailored tips to CNX / Phoronix / Hackster / Tom's / Register | Riding Day 1 GitHub stars and X/HN momentum gives editors proof it's real | [04-hn-forums-press-creators.md](04-hn-forums-press-creators.md) |
| 9 | **X Day 2 Follow-up + Mastodon + Bluesky + Threads** | Clip B (live agent edit + undo) or "someone broke it on Day 1 and I fixed it" | Extends X wave into Day 2 and converts hardware skeptics | [01-x-linkedin-hackclub-social.md](01-x-linkedin-hackclub-social.md) |

### Wave 2: High-Signal Specialized Subreddits + Creators (Days 3 to 6, 1 to 2 Reddit posts/day)

| Day | Channel | Format & Flair | Unique Angle | Copy File |
|---|---|---|---|---|
| Day 3 | **`r/mcp`** (135K subs) | Video (Clip B) or gallery, flair `showcase` | 4-tool MCP design vs 686 tools + 56.3% blind token reduction + live `--attach` approval wire | [02-reddit-claude-ai-dev.md](02-reddit-claude-ai-dev.md) |
| Day 3 | **`r/Altium`** (8.3K subs) | Link or gallery + text | Built-in Altium importer, single GPU window, free GPL-3.0 local tool (live scan showed open-source tools top this sub) | [03-reddit-hardware-eda.md](03-reddit-hardware-eda.md) |
| Day 3 | **YouTube creators + Newsletters + Registries** | Personal 4-line notes (not paid offers) + PRs/submissions | Robert Feranec, atomic14, Tech Dregs, Bastian Hildner, Console.dev, Changelog, MCP registry, `awesome-kicad`, 阮一峰 weekly | [04-hn-forums-press-creators.md](04-hn-forums-press-creators.md) |
| Day 4 | **`r/vibecoding`** (421K subs) | Video (Clip A), flair `Showcase/Project` | Educational breakdown of how 15 agents built 946k lines without slop (Rule 3 requires how-it-was-built detail) | [02-reddit-claude-ai-dev.md](02-reddit-claude-ai-dev.md) |
| Day 4 | **`r/hwstartups`** (43.7K subs) | Video (Clip A) | Small-team speed, $0 seat licenses, imports Altium/EasyEDA/Eagle, drop-in CI `kelvin pcb drc` / Gerber export | [03-reddit-hardware-eda.md](03-reddit-hardware-eda.md) |
| Day 5 | **`r/SideProject`** (933K subs) | **Native video upload** (images disabled!), title MUST be `Kelvin - ...` | Huge general builder audience; plain visual story | [02-reddit-claude-ai-dev.md](02-reddit-claude-ai-dev.md) |
| Day 5 | **`r/LLMDevs`** (186K subs) | Gallery + citations, flair `Tools` | Context-budgeted tool design (4 tools vs 686) + reproducible paired eval + oracle-gated multi-agent porting | [02-reddit-claude-ai-dev.md](02-reddit-claude-ai-dev.md) |
| Day 6 | **`r/coolgithubprojects`** (146K subs) | **Link-only post** to GitHub repo + maker comment | Direct repo star driver; disclose authorship per Rule 3 | [02-reddit-claude-ai-dev.md](02-reddit-claude-ai-dev.md) |
| Day 6 | **`r/ECE`** (253K subs) | Video or gallery, flair `PROJECT`, **zero Discord links** | Student/engineer project story; ask what boards/workflows people want tested | [03-reddit-hardware-eda.md](03-reddit-hardware-eda.md) |

### Wave 3: Hardware Niches, Rust, FOSS, OS & Long Tail (Days 7 to 14, 1 post/day)

| Day | Channel | Format & Guardrail | Copy File |
|---|---|---|---|
| Day 7 | **`r/FPGA`** (100K subs) | Gallery of high-pin-count ColdFire+Xilinx & Jetson Thor boards | [03-reddit-hardware-eda.md](03-reddit-hardware-eda.md) |
| Day 8 | **`r/rust`** (435K subs) | **Owner writes in own words** (engineering deep dive on 946k LOC, C++ rounding, wgpu `0.515 ms`, or weekly thread first) | [02-reddit-claude-ai-dev.md](02-reddit-claude-ai-dev.md) |
| Day 9 | **`r/foss`** (70K subs) | Video/link, GPL-3.0-or-later, upfront KiCad credit & AI disclosure | [02-reddit-claude-ai-dev.md](02-reddit-claude-ai-dev.md) |
| Day 10 | **`r/diypedals`** (108K) or **`r/synthdiy`** (70K) | ONLY with an original/open-licensed pedal or synth board opened in Kelvin (no copyrighted layouts!) | [03-reddit-hardware-eda.md](03-reddit-hardware-eda.md) |
| Day 11 | **`r/ErgoMechKeyboards`** (104K) | ONLY with an open-source split keyboard KiCad PCB opened in Kelvin | [03-reddit-hardware-eda.md](03-reddit-hardware-eda.md) |
| Day 11 | **KiCad Forum (`forum.kicad.info`)** | **Owner writes in own words.** Humble, credits KiCad first, no speed taunts | [04-hn-forums-press-creators.md](04-hn-forums-press-creators.md) |
| Day 12 | **`r/AI_Agents`** (507K) | **Text-only, ZERO links in post body** (links go in comment per Rule 3!) | [02-reddit-claude-ai-dev.md](02-reddit-claude-ai-dev.md) |
| Day 13 | **`r/software`** (391K, Wednesday best) & **`r/windowsapps`** (26K, `Developer` tag) | Open-source native desktop release angle | [02-reddit-claude-ai-dev.md](02-reddit-claude-ai-dev.md) |
| Day 14 | **`r/linux`** (1.94M, keep <10% self-promo) & **`r/codex`** (248K, only with real Codex demo) | Platform-specific builds & Codex MCP workflow | [02-reddit-claude-ai-dev.md](02-reddit-claude-ai-dev.md) |
| After 100+ GitHub stars | **`r/macapps`** (267K) | Wait for 100+ stars to pass Rule 6 Trust check; prefix `[OS]`, Free flair | [02-reddit-claude-ai-dev.md](02-reddit-claude-ai-dev.md) |
| Optional / Hold | **`r/embedded`** (298K) | Strict no-self-promo + must feature a real microcontroller board; safer after community buzz | [03-reddit-hardware-eda.md](03-reddit-hardware-eda.md) |

---

## 4. Hard DO-NOT-POST List (Verified Live Rules)

Do not post in any of these. Every one of them risks instant removal or a permanent ban.

| Subreddit / Venue | Verified Reason to Skip |
|---|---|
| **`r/KiCad`** | **Account `u/Puzzled-Stick9170` is banned there (`user_is_banned: true`).** Posting from any alt is Reddit sitewide ban evasion. Sub also bans promotion of non-KiCad tools. |
| **`r/PrintedCircuitBoard`** | Explicitly bans AI posts, show-and-tell, and all self-promotion. Review requests only. |
| **`r/electronics`** | Rule 3 bans product announcements, *"Applicable even if free"*. |
| **`r/ElectricalEngineering`** | Bans advertising and classifies AI-generated work as low-effort. |
| **`r/AskElectronics`**, **`r/AskEngineers`**, **`r/engineering`** | Strict no self-promotion / no advertising. |
| **`r/opensource`** | *"All AI-generated content is low-effort and ban worthy."* |
| **`r/programming`** | *"No LLM-Written Content"* and no *"I made this"* posts. |
| **`r/LocalLLaMA`**, **`r/freesoftware`**, **`r/commandline`** | Explicitly ban LLM/AI-built projects or require local-model focus. |
| **`r/rfelectronics`**, **`r/electronic_circuits`**, **`r/vintagecomputing`** | Explicit bans on AI posts / AI code. |
| **`r/Anthropic`**, **`r/singularity`**, **`r/hardware`**, **`r/MachineLearning`**, **`r/selfhosted`**, **`r/cursor`**, **`r/diyelectronics`** | Off-topic, strict no-self-promo, or product-boosting bans. |
| **Lobsters** | Invite-only; bans new-user self-promo and repo links without heavy human authorship. Answer only if someone else submits it. |
| **Habr / V2EX / linux.do / LinuxFr** | Ban AI-written or AI-polished text. Skip unless written natively by hand in that language. |

---

## 5. Fast Reply Playbook (Write Every Reply Yourself in Your Own Voice)

Keep these grounded answers in your head when comments roll in:

- **"This is AI slop."**
  Own it directly. Yes, parallel AI agents wrote most of the ~946k lines. No agent was allowed to judge its own code: KiCad 10.0.8 graded every commit. 767 KiCad 10 corpus files round-trip byte-identical, and every export/DRC/ERC is diffed against `kicad-cli`. Also state honestly what that doesn't cover yet (interactive UI edge cases, boards unlike the corpus), and invite them to break it on a real board.
- **"Are you ripping off KiCad / violating GPL?"**
  No. Kelvin is an explicit derivative work under GPL-3.0-or-later (KiCad's exact license), full source is public, `NOTICE` and `docs/credits/KICAD-AUTHORS.txt` credit KiCad's authors, and every ported `.rs` file starts with `// Port of KiCad 10.0.8 <path>.`. Never say "from scratch" or "clean room". Link KiCad's donation page (`https://www.kicad.org/donate/`).
- **"Why not contribute to KiCad instead?"**
  Getting a unified single-window wgpu UI, a command core designed for both humans and MCP agents, and Rust memory layout required a different foundation that a mature suite serving hundreds of thousands of engineers shouldn't take as a disruptive rewrite from one person. KiCad stays the reference and file format.
- **"Benchmarks are cherry-picked / unfair."**
  Link `docs/speed/scoreboard.md` and `docs/speed/README.md`. Point out the exact setup (i9-13900K, Windows, median of 3 runs after warm-up, quiet start, CLI/phase jobs, KiCad ran first in each pair), quote the *smallest* speedup (`0.43`, still 2.3x faster), note plainly that interactive GUI panel DRC is not what those 138 rows measure, and invite them to run the command on their own board.
- **"Will it corrupt my board?"**
  Early beta, solo maintainer: keep a copy or use git. Files stay plain KiCad 10 S-expressions, so you can open them right back in KiCad at any second. If anything drops data, file an issue and it gets fixed first.
- **"Does the autorouter actually work?"**
  Be totally honest: the interactive push-and-shove router is KiCad's, ported. The autorouter is still experimental and rough on dense multilayer boards (doesn't plan BGA escapes, inspect every trace before fab). Never oversell it.
- **"Unsigned binary / macOS quarantine = malware?"**
  Solo student/indie maintainer, not paying for Windows EV signing / Apple notarization yet. Full GPL source is on GitHub with build instructions, and SHA-256 sums go in the release notes.
