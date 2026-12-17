# Launch outreach plan

Written 2026-12-08. Nothing was posted, voted, messaged or signed up for while making it.

**Scope.** This file covers Reddit, Hacker News, Lobsters, social networks, forums, chat servers, directories, objections and the 48-hour schedule. Press, newsletters, podcasts, YouTubers, non-English communities and the teardown of past viral launches are in [reach.md](reach.md), written by a second research pass the same day. The schedule below includes its channels.

**Companion files.** [reddit-rules.md](reddit-rules.md) (raw rules for 89 subreddits), [reach.md](reach.md), [seo-aeo.md](seo-aeo.md) (directories, registries, site fixes), [headlines.md](headlines.md), [posts-draft-1.md](posts-draft-1.md) (earlier drafts; see [corrections](#corrections-to-the-earlier-drafts) before reusing any).

**Numbers.** Speed, memory and tool counts are being re-measured after 0.2. They appear here as `{median}`, `{jobs}`, `{drc}` and `{tools}`. Do not publish an old value.

**Times** are UTC. US Pacific is UTC-8 in December.

**State of the tree.** Checked 2026-12-08 15:15 UTC. Some blockers are being fixed as this is written, with changes not yet committed. Re-check the table on launch week.

**Confidence.** A link follows each external claim. "Judgement" marks my opinion. "Unverified" marks what I could not read first-hand.

## Fix these before the first post

Any one of these can turn the launch thread into a thread about the fault.

| # | Blocker | Evidence | Fix |
|---|---|---|---|
| 1 | **Credit to KiCad's authors is only partly in place.** 2,071 `.rs` files start `// Port of KiCad`. The samples checked have no copyright line. A root `NOTICE` and `docs/credits/KICAD-AUTHORS.txt` appeared on 2026-12-08 and are not committed. | Upstream files at `https://gitlab.com/kicad/code/kicad/-/raw/10.0.8/<path>` carry lines such as "Copyright (C) 2014-2017 CERN". [GPLv3](https://www.gnu.org/licenses/gpl-3.0.html) section 5(a): "The work must carry prominent notices stating that you modified it, and giving a relevant date." Section 4 requires an appropriate copyright notice and intact licence notices. | Commit both files and link them from the README. Add a modification date to the notice. Carry each source file's copyright lines into its port, so `cargo xtask comments` must accept them. Ship `NOTICE` and the authors file in the binaries (`xtask/src/package.rs` copies neither today). Whether a root notice alone is enough is a legal question. Not legal advice. |
| 2 | **Headline: fixed in the working tree, not yet committed or deployed.** README and `site/src/content/copy.json` now read "Open your slowest board." | [headlines.md](headlines.md); [Trademark](#trademark-and-the-headline). | Commit it. Check the GitHub description, social preview image, site title and package metadata for the old line. |
| 3 | **Public numbers are stale.** "650 tools" is wrong for the default server, which lists four tools: `open`, `do`, `render`, `search` (`crates/cli/src/surface.rs`). `--full-tools` lists the old set. | Repository read. | Batch update after 0.2, as decided. No post goes out before it. |
| 4 | **The benchmark is one run on a busy machine.** `docs/speed/scoreboard.md`: one timed run per job after warm-up, with four `rustc.exe` and two `cargo.exe` running at the start, Kelvin's `perf` profile against `kicad-cli` 10.0.8. | Repository read. | Several runs, clean machine, publish spread. Use the binary that users download, or say that the build differs (I did not verify which profile the release uses). Call them command-line jobs. |
| 5 | **"A full replacement for KiCad" and "extreme beta" cannot both be said.** | `site/src/content/copy.json` line 169 against the README beta note. | Say early beta everywhere. |
| 6 | **Round-trip claim needs a number.** The latest whole-corpus run recorded in `docs/progress/v02-orchestrator.md` (2026-12-08 11:06): 767 identical, 349 legacy, 3 failed (malformed corpus files). | Repository read. | Re-run on the release commit. Publish the real counts, not "every file". |
| 7 | **The Reddit account is banned from r/KiCad.** | Reddit's own API for the logged-in account, 2026-12-08. | Do not post there from any account. That is ban evasion. |
| 8 | **Landing page text that reads as AI-written gets the project dismissed.** | [KiCad in the Browser](https://news.ycombinator.com/item?id=48793542) and [ProvenMetal](https://news.ycombinator.com/item?id=49198464) threads both called out AI-written site copy. | The owner reads and rewrites the site and README text by hand. |
| 9 | **No demo video yet that shows the product.** The tracked film is the first-run intro. | `.github/assets/intro.webp`, `assets/brand/film/`. | Make the [assets](#assets-that-must-exist). |
| 10 | **KiCad's end-of-year fund drive is running.** A launch that reads as "replace KiCad" during it looks hostile ([reach.md](reach.md)). | [KiCad's fund drive post](https://www.kicad.org/blog/2026/12/2026-End-of-Year-Fund-Drive-The-Year-Our-Contributors-Doubled/) | Say the work is KiCad's, link the donation page in the maker comment and README, or wait until the drive ends. |

## The short version

**Position (judgement).** Lead with what a person can see and check: their KiCad 10 project opens, the same job finishes in a fraction of the time, and the file still opens in KiCad. Put agents second everywhere except the AI communities. Put the autorouter nowhere.

**Why that order.** EE communities are tired of AI tools ([forum](https://forum.kicad.info/t/72601): "every other day someone posts some Claude tool"). HN and r/PCB will probe AI authorship and routing quality. A timer and a file diff survive that; a tool count does not ([a "~600 tools to drive Altium" post got 19 points](https://www.reddit.com/comments/1xhr1ym)).

**Top ten channels in posting order**

| Order | Channel | When | Verdict |
|---|---|---|---|
| 1 | Hacker News, Show HN | Day 1, 14:00 | CAUTION |
| 2 | X thread with video | Day 1, 16:00 | GO |
| 3 | r/PCB | Day 1, 18:00 (conditional) | CAUTION |
| 4 | Hackaday tip | Day 1, 18:30 | GO |
| 5 | EEVblog forum, PCB/EDA/CAD board | Day 2, 09:00 | GO |
| 6 | r/ClaudeAI | Day 2, 13:00 | GO |
| 7 | r/ClaudeCode weekly showcase | Day 2, 16:00 | GO |
| 8 | MCP registry and directories | Day 2, any quiet hour | GO |
| 9 | r/mcp | Day 3, 15:00 | GO |
| 10 | r/rust, a handwritten engineering article | Following Monday, 13:00 | CAUTION |

**Three that need the most care:** Hacker News, the KiCad forum, r/PCB.

## Ranked channel table

Rank is audience times fit times the chance the post survives (judgement). Reddit "best time" comes from the day and hour spread of each sub's top posts of the last month. It is not a causal test.

### GO and CAUTION

| Rank | Channel | Audience | Fit | Attitude to AI-built work | Rule that matters | Format | Verdict | Best time (UTC) |
|---|---|---|---|---|---|---|---|---|
| 1 | [Hacker News](https://news.ycombinator.com/showhn.html) | Very large, no count published | High | Split. Rewrites with an oracle are respected; generated prose is banned | "[Please don't put generated text in HN posts.](https://news.ycombinator.com/newsguidelines.html) Write your text yourself" | Link to repo, plus a text comment | CAUTION | Tue to Thu, 14:00 to 18:00 |
| 2 | X | Per account | High | Friendly to AI PCB demos, with mockery of bad boards | Platform rules only | Native video, thread | GO | Weekday, 16:00 to 18:30 |
| 3 | [r/ClaudeAI](https://www.reddit.com/r/ClaudeAI/about/rules/) | 1,347,041 | Medium-high | Welcoming | "clear project was built with Claude/Claude Code or specifically for Claude BY YOU", "how Claude helped in detail", "free to try and say so" | Video or gallery with body | GO | Tue, Wed or Sat, 12:00 to 21:00 |
| 4 | [r/PCB](https://www.reddit.com/r/PCB/about/rules/) | 56,982 | Highest on Reddit | Wary. "ofc its vibecoded too" drew 121 points ([thread](https://www.reddit.com/comments/1xqocmu)) | Only rule: "Please do not post links blatantly selling electronic manufacturing services. Press releases are okay." | Image gallery or link (no video upload) | CAUTION | Sat, Mon, Tue or Thu, 15:00 or 18:00 |
| 5 | [EEVblog PCB/EDA/CAD](https://www.eevblog.com/forum/eda/) | Large forum, board count not read | High | Sceptical ([Claude Code thread](https://www.eevblog.com/forum/eda/claude-code-for-pcb-design/), 60,311 reads) | No self-promotion rule found. A member asked a tool author not to duplicate the post across boards ([thread](https://www.eevblog.com/forum/eda/abe-free-native-eagle-7-4-eda-mechanical-cad-and-mcu-simulation-suite/)) | One text thread with screenshots | GO | Weekday morning (judgement) |
| 6 | [r/ClaudeCode](https://www.reddit.com/r/ClaudeCode/about/rules/) | 526,916 | Medium | Welcoming | "Simple project sharing belongs in the weekly showcase thread. Standalone Built with Claude Code posts must be detailed" | Weekly comment, later a build write-up | GO | Mon, Tue or Sat, 15:00 to 21:00 |
| 7 | [r/mcp](https://www.reddit.com/r/mcp/about/rules/) | 133,447 | Medium | Welcoming to disclosed builds | "Self-promotion is allowed with proper disclosure." "No AI generated slop" | Showcase flair, short video | GO | Mon, Wed or Sat, 12:00 to 18:00 |
| 8 | [Hackaday tip](https://hackaday.com/submit-a-tip/) | [@hackaday 274.3K on X](https://x.com/hackaday) | High | Unverified | Own projects welcome ([seo-aeo.md](seo-aeo.md)) | Short factual tip | GO | Any weekday |
| 9 | [r/coolgithubprojects](https://www.reddit.com/r/coolgithubprojects/about/rules/) | 145,568 | Medium | Open | "AI is Allowed. Downvote Bad Content." Disclose your interest | Link post to GitHub only | GO | Tue or Sat, 12:00 or 18:00 |
| 10 | [r/rust](https://www.reddit.com/r/rust/wiki/rules) | 434,688 | Medium | Hostile to slop, split on LLM use | "Submissions appearing to contain AI-generated content may be removed"; code dumps are "Low-Effort unless otherwise newsworthy" | Handwritten article or text post, or the weekly thread | CAUTION | Mon or Tue, 12:00 or 15:00 |
| 11 | [r/SideProject](https://www.reddit.com/r/SideProject/) | 932,923 | Low-medium | Open | No rules listed; submit page asks for "[Project name] - [Short description]" | Video upload (images off) | GO | Mon or Wed, 12:00 or 15:00 |
| 12 | Directories and registries | Long tail | High for search | Neutral | Per list, in [seo-aeo.md](seo-aeo.md) | Entry or pull request | GO | Any |
| 13 | [KiCad forum](https://forum.kicad.info/) | 18,653 users, 894 active in 30 days | Highest | Tired and sceptical | [Terms](https://forum.kicad.info/tos) forbid unwanted commercial content and machine-generated posts | One handwritten topic | CAUTION | Weekday, after day 4 |
| 14 | LinkedIn | Per network | Medium | Unverified | Platform rules | Native video, story first | CAUTION (no first-party evidence) | Tue to Thu, 13:00 to 15:00 (unverified) |
| 15 | Mastodon | mastodon.social 282,862 monthly users | Medium, small reach | Cool to AI posts | mastodon.social: "use of generative AI must be disclosed" | Image or video with 3 to 5 tags | CAUTION | Weekday, 08:00 (judgement) |
| 16 | Bluesky | Small for EDA | Medium | Mixed | Platform rules | Video | CAUTION | Weekday, 15:00 (judgement) |
| 17 | [r/linux](https://www.reddit.com/r/linux/about/rules/) | 1,943,972 | Medium | Wary | Own content at most 10% of activity | Link or text | CAUTION | Mon, Tue or Fri, 15:00 or 18:00 |
| 18 | [r/foss](https://www.reddit.com/r/foss/about/rules/) | 69,898 | Medium | Wants disclosure ([291 points](https://www.reddit.com/comments/1vjgdjm)) | Must be FOSS; 30 days between reposts | Link or video | CAUTION | Mon or Tue, 15:00 or 18:00 |
| 19 | [r/embedded](https://www.reddit.com/r/embedded/about/rules/) | 296,875 | Medium | Burnt out ([525 points](https://www.reddit.com/comments/1w769ug)) | Off topic: "Hardware design that does not include a micro" | Only with a board that has a microcontroller | CAUTION | Mon or Wed, 15:00 |
| 20 | [r/hwstartups](https://www.reddit.com/r/hwstartups/) | 43,331 | Medium | Unverified | No rules listed | Text | CAUTION | Mon, 15:00 |
| 21 | [r/diypedals](https://www.reddit.com/r/diypedals/about/rules/), [r/synthdiy](https://www.reddit.com/r/synthdiy/) | 107,784 and 70,105 | Medium for hobby boards | Unverified | diypedals: "tools made FOR builders—feel free to share those as much as you like." | A pedal or synth board opened in Kelvin | CAUTION | diypedals: Sat, 21:00 |
| 22 | [r/vibecoding](https://www.reddit.com/r/vibecoding/about/rules/) | 411,962 | Low-medium | Pro-AI | Must explain how it was built; developer tools for vibe coding need mod approval | Build story | CAUTION | Unverified |
| 23 | [r/AI_Agents](https://www.reddit.com/r/AI_Agents/about/rules/), [r/ChatGPTCoding](https://www.reddit.com/r/ChatGPTCoding/wiki/promotion) | 499,858 and 413,494 | Low | Pro-AI | Weekly project threads | Comment | CAUTION | Any |
| 24 | [r/codex](https://www.reddit.com/r/codex/about/rules/), r/OpenaiCodex | 240,621 and 34,950 | Low | Pro-AI | Read the rules before posting; only if Codex was used or tested | Text with video | CAUTION | Unverified |
| 25 | [r/windowsapps](https://www.reddit.com/r/windowsapps/about/rules/), [r/software](https://www.reddit.com/r/software/about/rules/) | 25,958 and 390,813 | Low | Unverified | windowsapps: once a week, tagged Developer. software: own work only if open source, on set days | Link | CAUTION | Per rule |
| 26 | [r/macapps](https://www.reddit.com/r/macapps/about/rules/) | 267,177 | Low-medium | Strict on trust | 200+ karma, 60+ day account, Problem/Comparison/Pricing/Trust format (GitHub 100+ stars), once per 30 days | Text | CAUTION, only after 100 stars | Per rule |
| 27 | [r/ECE](https://www.reddit.com/r/ECE/about/rules/), [r/FPGA](https://www.reddit.com/r/FPGA/about/rules/) | 252,308 and 99,813 | Low | Unverified | No promotion rule seen; no low-effort posts | Question-led text | CAUTION | FPGA: Mon or Wed |
| 28 | [users.rust-lang.org](https://users.rust-lang.org/) | Small: recent announcements got 5 to 140 views | Low | Announcements [muted by default for low quality](https://users.rust-lang.org/t/142378) | Announcements category | Short handwritten post | CAUTION | Any |
| 29 | Discord: [Claude](https://discord.com/invite/6PPFFzqPDZ) (145,389), [Rust community](https://discord.gg/rust-lang-community) (73,966), Cursor (39,730) | As listed | Low | Unverified | Channel rules are not readable without joining | Showcase channel message | CAUTION (read the rules first) | Any |
| 30 | [Cursor forum, Built for Cursor](https://forum.cursor.com/c/showcase/built-for-cursor/10) | Unverified | Low | Pro-AI | Be upfront about what it is. Post only if Cursor was used or tested with Kelvin | Text with video | CAUTION | Any |
| 31 | [element14](https://community.element14.com/) | Unverified | Medium | [Staff regulate LLM content](https://community.element14.com/members-area/support/f/site-announcements-and-status/53245/regulation-of-content-created-and-submitted-to-the-site-using-llm-tools-and-chatgpt) | [Guidelines](https://community.element14.com/members-area/w/documents/4105/participation-guidelines-and-code-of-conduct) returned Access Denied to me | Unverified | CAUTION, unverified | Any |
| 32 | Product Hunt | Unverified | Low for EDA (judgement) | Unverified | Not researched | Gallery and video | CAUTION, unverified | Not researched |
| 33 | Threads | Unverified | Low | Unverified | Not researched | Cross-post of the video | CAUTION, unverified | Any |

### SKIP

| Channel | Why |
|---|---|
| [r/KiCad](https://www.reddit.com/r/KiCad/about/rules/) (26,224) | The account is banned there. The sub also says "No promotional content for [...] non-kicad tools". |
| [r/PrintedCircuitBoard](https://www.reddit.com/r/PrintedCircuitBoard/about/rules/) (107,728) | Bans AI content, promotion and show-and-tell. |
| [r/electronics](https://www.reddit.com/r/electronics/about/rules/) (1,434,964) | Bans product announcements, "Applicable even if free". |
| r/AskElectronics, r/ElectricalEngineering, r/AskEngineers, r/engineering | No self-promotion or advertising. ElectricalEngineering counts completely AI-generated work as low effort. |
| [r/opensource](https://www.reddit.com/r/opensource/about/rules/) (406,931) | "All AI-generated content is low-effort and ban worthy." |
| [r/programming](https://www.reddit.com/r/programming/about/rules/) (6,940,115) | "No LLM-Written Content" and no "I made this" posts. |
| r/freesoftware, r/LocalLLaMA, r/commandline, r/vintagecomputing, r/electronic_circuits, r/rfelectronics, r/de_EDV | Rules exclude AI-built software or AI posts. |
| r/hardware, r/singularity, r/MachineLearning, r/selfhosted, r/amateurradio, r/developersIndia, r/Anthropic, r/robotics, r/IOT | Off topic, no self-promotion, or age limits. |
| r/cursor, r/LocalLLM | Not about their subject. |
| All other subs marked SKIP in [reddit-rules.md](reddit-rules.md) | Weak fit or too small. |
| [Lobsters](https://lobste.rs/about) | Invite only. "New users (first 70 days) are not allowed to submit self-promo." Repository links are no longer accepted and posts need meaningful human authorship ([2026-10-18 update](https://lobste.rs/s/h0eate/updates_site_guidelines_ai_llm_tags)). If an established member submits it unprompted, answer there if invited. Do not ask anyone to. |
| [All About Circuits](https://forum.allaboutcircuits.com/threads/what-kind-of-links-are-allowed.162897/) | Search results show no commercial advertising and no joining to self-promote ([agreement](https://www.allaboutcircuits.com/user-agreement/)). Unverified: the page sat behind a captcha. |
| [MCP Contributors Discord](https://modelcontextprotocol.io/community/communication) | "Do not market products or services on the server". |
| Official Rust Discord | Archived, read only. |
| Slack workspaces | None found with a verifiable rule. |
| [kitspace/awesome-electronics](https://github.com/kitspace/awesome-electronics) | "Please only add projects to the list that you are not personally affiliated with." |
| mcp.so, Smithery, Wikipedia, homebrew-cask (for now) | Paid, closed, not notable yet, or blocked by Gatekeeper ([seo-aeo.md](seo-aeo.md)). |
| Electrical Engineering Stack Exchange | Answer real questions only. Not a launch channel. |

**Not read** (check before any post): r/Electronicsinindia, r/homeassistant, r/3Dprinting, r/lowlevel, r/ElectricalEngineeringProjects, r/olkb, r/guitarpedals, r/embedded_systems, r/Elektronics, r/electronicsforbeginners, r/CircuitBoardArt, r/ClaudeCodeShowcase, r/GithubCopilot. Private or missing: r/KicadPCB, r/LibrePCB, r/PCBDesign, r/open_source.

## Assets that must exist

| ID | Asset | Spec (judgement unless linked) |
|---|---|---|
| A1 | Release 0.2.0 with Windows, macOS and Linux downloads | Each tested from a clean download on a machine without the repo. State the unsigned and unnotarized steps next to each link. |
| A2 | Split-screen video, 20 to 40 s | Same board, same job, KiCad left, Kelvin right, on-screen timers, moving from frame 0, no logo card. Then save in Kelvin and open in KiCad. Slow enough to follow: the owner's past viewers said demos were too fast. GUI timing needs its own measurement; the scoreboard times `kicad-cli`. |
| A3 | Agent video, 20 to 40 s | `kelvin mcp --attach`: agent proposes, user accepts, undo reverts. |
| A4 | GIF of A2 under 10 MB | For the README and forums. |
| A5 | Five screenshots | Board (a large real board), schematic, 3D, command palette, a DRC result. |
| A6 | Benchmark page | Method, machine, runs, spread, command, all rows, rows where the gap is smallest, what is not measured (GUI, GPU time). |
| A7 | "Known gaps" page | What does not work, autorouter state, platforms, how to report a bug, how to go back to KiCad. |
| A8 | "How it was built and checked" page | Needed for r/ClaudeAI and for the AI objection. The owner keeps this off the README (decision of 2026-12-03), so give it its own page. Which AI tools, what the human decided, the oracle method, what it does not cover. |
| A9 | Credits and licence page | Result of blocker 1. |
| A10 | `trykelvin.app` live | Link to the homepage for the tour and GitHub for the source. |

## 48-hour schedule

**Day 1 is the first Tuesday after the blockers are cleared.** Avoid 21 December to 3 January (judgement). If 0.2.0 is not ready for 15 December, take the second week of January.

**Spacing rules.** One standalone Reddit post per day (the owner's earlier rule). Never the same title or body twice. Never ask for votes ([HN](https://news.ycombinator.com/showhn.html): "Please don't ask friends to upvote or comment"). Do not link a HN or Reddit thread from X or anywhere else. Do not delete and repost. Each venue gets text written for it.

**Before Day 1**

| When | Task |
|---|---|
| D-14 to D-7 | Blockers 1 to 6. Assets A1 to A9. |
| D-7 | Take normal part in HN, EEVblog, r/PCB and the KiCad forum only where there is something real to add. No seeding. |
| D-7 | Check that the HN account can submit a Show HN ([restriction](https://news.ycombinator.com/showlim)). If it cannot, email hn@ycombinator.com and ask. Do not post a plain link to get around it. |
| D-3 | Courtesy note to the KiCad project (owner's choice, owner sends). |
| D-3 | Write the press fact sheet and the creator notes ([reach.md C1 and C4](reach.md)). |
| D-1 | Fresh install test on all three platforms. Pin a "known problems" issue. Turn on issue templates. |

**Day 1, Tuesday**

| UTC | Action | Needs | Notes |
|---|---|---|---|
| 12:00 | Check downloads, site, repo public view | A1, A10 | |
| 13:00 | Publish GitHub release 0.2.0 | A1, A4 to A7, A9 | Quiet. No announcement yet. |
| 14:00 | **Show HN**, then the maker comment within 5 minutes | A2, A6, A7, A8 | Owner at the keyboard until 20:00. |
| 14:00 to 16:00 | Answer HN only | | |
| 16:00 | **X thread** with A2 | A2 | No HN link. |
| 18:00 | **r/PCB** | A5 | Post only if HN has found no install or data-loss fault. Otherwise move to Thursday 15:00. |
| 18:30 | **Hackaday tip** (also reaches its podcast) | A5, repo link | Personal note, not a press release. |
| 19:00 | Bluesky | A2 | |
| 19:30 | Press tips from [reach.md C1](reach.md): CNX, Phoronix, 9to5Linux, It's FOSS, OMG! Ubuntu, Hackster, The Register, Tom's Hardware | A2, A6 | One fact sheet, a different first line for each. |
| 20:00 | Triage: file every bug reported, reply with the issue link | | |
| 22:00 | Japan tips: GIGAZINE, 窓の杜, FabScene (07:00 in Japan) | A2 | Short, in Japanese, marked as machine translated if it is ([reach.md B2](reach.md)). |
| 22:00 | Patch release if a crash or data fault was found | | Say what was fixed in each thread that reported it. |
| 22:00 to 08:00 | Sleep. Leave one pinned note with expected reply time | | |

**Day 2, Wednesday**

| UTC | Action | Needs | Notes |
|---|---|---|---|
| 07:00 | Overnight replies on HN, X, r/PCB | | |
| 07:00 | GeekNews Show GN (16:00 in Korea) | A2 | Only if the owner can answer ([reach.md B3](reach.md)). |
| 07:30 | heise, Golem, Make tips | A6 | [reach.md B4](reach.md). |
| 08:00 | Mastodon | A5 | AI disclosure line. |
| 09:00 | **EEVblog** thread | A5, A6, A7 | Fold in fixes from day 1. |
| 10:00 | 阮一峰 weekly, HelloGitHub, GitHubDaily issues | A4 | Self-submission invited ([reach.md B1](reach.md)). |
| 11:00 | Directories: AlternativeTo, Glama, mcpservers.org, official MCP registry, awesome-mcp-servers, awesome-kicad. Newsletters: Console.dev, Changelog News | Per [seo-aeo.md](seo-aeo.md), [reach.md C2](reach.md) | |
| 12:00 | TabNews, Embarcados, Genbeta, Xataka | A2 | Local language ([reach.md B5](reach.md)). |
| 13:00 | **r/ClaudeAI** | A3, A8 | The one standalone Reddit post of the day. |
| 14:00 | LinkedIn | A2 | |
| 16:00 | Comment in the r/ClaudeCode weekly showcase | A3 | A comment, not a post. |
| 17:00 | Creators with a printed route: Robert Feranec, atomic14, Bastian Hildner; others only through routes they publish | A2, A3, the demo board | One personal message each; say it is not a paid offer ([reach.md C4](reach.md)). |
| 19:00 | X follow-up: one thing users found and how it was fixed | | Real material only. |
| 21:00 | Comment in [r/rust's weekly "What's everyone working on"](https://www.reddit.com/comments/1yey4fi) thread (the week's current one) | | |

**After the 48 hours**

| Day | Action |
|---|---|
| Thu | r/mcp, 15:00. If r/PCB moved to Thursday, r/mcp moves to Friday and the rest shift by a day |
| Fri | r/coolgithubprojects, 12:00 |
| Sat | r/SideProject or r/diypedals (one of them) |
| Sun | Rest, release notes |
| Mon | r/rust article, 13:00. Offer the same write-up to This Week in Rust and The Register or InfoQ |
| Tue | KiCad forum topic, only after the GPL notices are public |
| Wed on | r/linux, r/foss (with a Linux fix to report), r/ClaudeCode build write-up, then long tail, one per day |
| Week 2 | Podcasts from [reach.md C3](reach.md). A second angle: `kelvin` as a faster `kicad-cli` in CI, only after output equality is re-run on the release build |
| Each release | EEVblog and KiCad forum: reply in the same topic. No new threads. |

GitHub Trending target (owner's measurement, 2026-12-04): about 23 to 54 stars in a day reached places 5 to 8 for Rust, 158 reached place 4, 216 reached place 1.

## Briefs for the copywriter

**Who writes.** For Hacker News, the KiCad forum and r/rust the copywriter writes **no sentences to paste**. HN bans generated and AI-edited text, the KiCad forum bans machine-generated posts, r/rust may remove AI-looking content. Give the owner the bullet points below and let the owner write. I recommend the same for r/PCB, r/mcp and EEVblog.

**Never say, anywhere:** "KiCad, reimagined"; "full replacement"; "production ready"; "drop-in"; "650 tools"; "KiCad starts a separate program for each editor" (false: its schematic, symbol, board and footprint editors run in one process, [source](https://gitlab.com/kicad/code/kicad/-/raw/10.0.8/kicad/tools/kicad_manager_control.cpp)); "every file round-trips" without the real counts; "autoroutes your board"; anything that implies KiCad endorses it; anything that mocks KiCad.

**Always say:** free, GPL-3.0-or-later; early beta; one maintainer; independent port of KiCad 10, not affiliated with or endorsed by the KiCad project; keep a copy of your design. Where asked or required: built with heavy use of AI coding agents.

### 1. Hacker News

- **What works:** a working thing, a hard engineering fact, a stated way of checking correctness. [Quake in safe Rust](https://news.ycombinator.com/item?id=50016312) was praised for its pixel-diff harness. [Ladybird's port with AI help](https://news.ycombinator.com/item?id=47120899) was praised for byte-identical output under human direction.
- **What sinks:** AI-sounding copy, unclear credit to the original authors, benchmarks without method, tests that were edited to pass ([Bun rewrite thread](https://news.ycombinator.com/item?id=48132488)).
- **Title:** under 80 characters. Name, KiCad, and "same files". At most one re-measured number with its scope; leaving it out is safer ([guidelines](https://news.ycombinator.com/newsguidelines.html) warn against gratuitous numbers). No tool count and no "AI": in [reach.md's count of 45 launches](reach.md), AI-titled ones did worse and numbers helped only weakly.
- **Maker comment (owner writes):** 150 to 250 words. Why it exists; what is ported; how it is checked and what that misses; AI use stated in the first screen; what is broken; credit to KiCad's developers; one question.
- **Tone:** plain, first person, no adjectives. Concede fair points in one line.
- **Lead with:** the check method. **Never:** ask for upvotes, argue about whether AI code counts, quote the headline.
- **Examples**

| Post | Points / comments | Time | What the maker did |
|---|---|---|---|
| [Show HN: Atopile, design circuit boards with code](https://news.ycombinator.com/item?id=39263854) | 595 / 292 | Mon 17:30 | Long story-first text with a demo video link. Main push: routing is the hard part. |
| [Show HN: Quake ported to safe Rust, playable in browser](https://news.ycombinator.com/item?id=50016312) | 241 / 182 | Fri 05:22 | Bare link to a playable build. Objection: "passing it off as their own work". |
| [Show HN: SolidCraft, open-source parametric CAD in Rust (with MCP)](https://news.ycombinator.com/item?id=50064840) | 146 / 52 | Tue 00:11 | Bare repo link. First-listed comment pointed to the kernel it builds on. |
| [Show HN: KiCad in the Browser](https://news.ycombinator.com/item?id=48793542) | 111 / 32 | Sun 12:06 | Honest background text, "happy to answer". Copy was called AI-sounding. |

- **Other reference points:** [LibrePCB](https://news.ycombinator.com/item?id=37694414) 453/183 (asked about part library, autorouter, KiCad comparison); [Horizon EDA](https://news.ycombinator.com/item?id=23062174) 238/103 ("how does this compare to KiCad?"); [tscircuit](https://news.ycombinator.com/item?id=40175087) 197/46; [Konnect](https://news.ycombinator.com/item?id=50085553) 147/53 ("terrible routes"); [Signex](https://news.ycombinator.com/item?id=48174633), an "AI-first" KiCad-compatible editor in Rust, got 3 points; [uv, "extremely fast... written in Rust"](https://news.ycombinator.com/item?id=44357411) reached 753/336.
- **Timing:** weekdays 14:00 to 18:00 UTC, held loosely. The owner's earlier measure of 41,647 Show HN posts found AI-titled posts reached 50 points 2.6 to 3.2% of the time in that window against 1.7% outside it, with Saturday worst. [reach.md](reach.md) found no timing effect in its 45 hand-picked launches. Replying matters more: all seven failures there had no maker comment in the first three hours.
- **If it misses:** one miss is not final ([reach.md](reach.md) lists three launches that failed and later succeeded). Do not delete, and never arrange for someone else to resubmit.

### 2. X

- **What works:** a short native video that shows the thing happening, first frame already moving.
- **Length:** video 20 to 40 s; first post under 200 characters; 4 to 6 posts, not 8.
- **Lead with:** the split-screen timer, or the agent edit. **Disclose:** independent, beta, free, in the last post.
- **Never:** a link in the first post (judgement); a claim a viewer cannot see in the video; a rendered "AI designed this board" shot with bad routing. ["This AI slop PCB is amazing"](https://x.com/_MG_/status/2099280572443218113) got 4,199 likes.
- **Tags:** `#KiCad` and `#PCB` at most, in a reply (judgement).
- **Examples**

| Post | Result | Form |
|---|---|---|
| [GPT-6 Astra doing PCB layout in KiCad](https://x.com/ChihYang04/status/2095637507337826741) | 4,991 likes, 968k views | 18 s video |
| [AI harness designing a PCB](https://x.com/vjvarada/status/2101540743550734696) | 2,991 likes | Video |
| [KiCad plus OpenEMS harness](https://x.com/jumarmacato/status/2093020107509514674) | 1,816 likes, from a 794-follower account | Video |
| [Konnect "rebuilt in Rust"](https://x.com/Alacritic_Super/status/2083178014800490523) | 449 likes | Curator post |

- **Accounts that share this kind of thing:** [@adafruit](https://x.com/adafruit/status/2114740868980842564) (244.9K, reposts KiCad AI tools), [@Alacritic_Super](https://x.com/Alacritic_Super) (13.9K), [@embedsys](https://x.com/embedsys) (32.4K, runs a weekly), [@tom_doerr](https://x.com/tom_doerr) (221K, invites DMs about AI projects and says subscribers get priority), [@arturo182](https://x.com/arturo182) (34.5K), [@bunniestudios](https://x.com/bunniestudios) (24.9K). Tag nobody in the launch post.

### 3. r/ClaudeAI

- **What works:** "I made a real thing with Claude" with pictures, and a body that teaches.
- **Format:** flair "Built with Claude"; native video (A3) or gallery. The owner's earlier hits used five or six word titles. A 5 December post of theirs was removed for too little detail on how Claude built it. The owner's 7 November rule read said feed posts need more than 100 karma; the account has 154 comment and 651 link karma.
- **Length:** 200 to 350 words.
- **Must include:** what was built; how Claude helped, in detail (workflow, parallel agents, the oracle, where it failed); free to try, and say so; no referral links; little promotional language.
- **Check first:** the claim "built with Claude" must be true of the owner's work, and other models used must be named.
- **Lead with:** the build method and one failure it caught. **Never:** "Claude built it in a weekend".
- **Examples:** [My first ever PCB, entirely designed by Claude](https://www.reddit.com/comments/1wdgzue) 2,346; [an MCP that lets Claude play PC games](https://www.reddit.com/comments/1xr3gbs) 885; [Vibe Cad is a thing now](https://www.reddit.com/comments/1y1udv3) 574.

### 4. r/PCB

- **What works:** a screenshot of a dense real board and a plain statement of what the tool does. Free tools that solve one annoyance do very well.
- **What draws fire:** routing quality, return paths, "software person", "vibecoded".
- **Format:** gallery (video upload is off). Title: what it is and that it opens KiCad 10 files. Body 120 to 200 words.
- **Lead with:** the board on screen and the file compatibility. **Disclose:** author, beta, AI use in one sentence in the body. A hidden fact found later costs more than a stated one (judgement).
- **Never:** show an autorouted board; mention agents in the title.
- **Examples:** [open-source topological autorouter](https://www.reddit.com/comments/1xqocmu) 529 (top replies: 218 points from a reader who realised the screenshots were not just unrouted airwires, 121 on "vibecoded"); [open-sourced schematic reviewer after 18 months](https://www.reddit.com/comments/1uyt638) 368; [small KiCad 10 plugin for track ends](https://www.reddit.com/comments/1yd7btb) 250 at 99% upvoted.

### 5. EEVblog

- **What works:** one thread, factual, answered for months.
- **Format:** board [PCB/EDA/CAD](https://www.eevblog.com/forum/eda/) only. 200 to 300 words, 3 screenshots, download links, platform notes, known gaps.
- **Not** the EEVblog KiCad board, which [reach.md](reach.md) suggests as the alternative to emailing the channel: this is not KiCad, and posting it there reads as taking over their space (judgement).
- **Lead with:** importers and offline use (verify "offline" for the release before saying it), KiCad file compatibility. **Never:** cross-post to the AI or KiCad boards.
- **Examples** (reads, not scores): [ABE, an Eagle-compatible suite](https://www.eevblog.com/forum/eda/abe-free-native-eagle-7-4-eda-mechanical-cad-and-mcu-simulation-suite/) 8,064; [pcbview.io viewer](https://www.eevblog.com/forum/eda/pcbview-io-free-browser-based-pcb-design-viewer/) 7,243 with constructive replies; [Claude Code for PCB design?](https://www.eevblog.com/forum/eda/claude-code-for-pcb-design/) 60,311, sceptical, read it for the objections.

### 6. r/ClaudeCode

- **Weekly showcase comment:** 60 words, one line on what, one on how Claude Code was used, one link. Thread of 2026-12-08: [1yf0ytf](https://www.reddit.com/comments/1yf0ytf).
- **Later standalone:** "Built with Claude Code" write-up, 400+ words: what, how, what was learned. Lead with the oracle loop: an agent that can compare its output with a reference program.
- **Examples:** [an MCP that passes bot checks](https://www.reddit.com/comments/1yb2j3z) 2,614; [Home Assistant dashboard as a 3D dollhouse](https://www.reddit.com/comments/1xtssot) 398. A third comparable project launch was not collected.

### 7. r/mcp

- **Format:** showcase flair, short video, 150 words. State authorship.
- **Lead with:** the design decision: four tools (`open`, `do`, `render`, `search`) over a large command set, and attached mode where each change is a proposal the user accepts or rejects. Verify both on the release build.
- **Never:** a tool count as the boast; text that reads generated (ban risk).
- **Examples:** [Skills over MCP, "I built something similar"](https://www.reddit.com/comments/1y4utyx) 179; [MCP server for agents to hand each other work](https://www.reddit.com/comments/1yc6xww) 175; [web search and fetch MCP](https://www.reddit.com/comments/1y9a28n) 133.

### 8. Hackaday tip

- 80 to 120 words, one link, one image link. What it is, why a hardware hacker would care, licence, beta, independent. No adjectives, no multiplier without the method link.
- **Examples:** more press detail is in [reach.md](reach.md). A related pickup: [Adafruit's blog on a KiCad MCP tool](https://blog.adafruit.com/2026/10/26/ai-assisted-pcb-design-for-kicad-10-using-mcp/) (the site refused my link check).

### 9. r/coolgithubprojects, r/SideProject

- Link to GitHub (coolgithubprojects) or video upload (SideProject, title "Name - short description"). The README does the work, so its first screen needs A4.
- **Lead with:** the size of the result and one measured contrast.
- **Examples:** [Windows taskbar and Explorer rewritten in Rust](https://www.reddit.com/comments/1xylzjx) 1,126; [rust-anything, apps rewritten in Rust](https://www.reddit.com/comments/1xygs6n) 779; [VS Code rebuilt in Rust](https://www.reddit.com/comments/1ya3vv8) 338 with 409 comments. SideProject: [DEADBOARD, a circuit board repair game](https://www.reddit.com/comments/1xxt9ak) 502; [photo of a schematic to breadboard steps](https://www.reddit.com/comments/1yd0qhm) 274; [native Rust file explorer](https://www.reddit.com/comments/1y1ggok) 156.

### 10. r/rust (owner writes)

- **Not** a launch post. A text post or article on one hard problem: matching C++ rounding and ordering exactly; what the byte-identical gate caught; data layout without `Rc<RefCell<_>>`; compile times on a codebase this size. State AI use in the article.
- Alternative with no risk: the weekly thread.
- One self-promotion per week at most.
- **Examples:** [ty 1.0, a type checker in Rust](https://www.reddit.com/comments/1yacsn6) 477; [a Rust rewrite with benchmarks](https://www.reddit.com/comments/1su79cl) 424; [KiCad IPC bindings](https://www.reddit.com/comments/1rakpnx) 52. Mood: ["Vibe-coding Rust slop at work is killing my motivation"](https://www.reddit.com/comments/1ya27yk) 1,212.

### 11. KiCad forum (owner writes)

- Read first: [SpinZero thread](https://forum.kicad.info/t/70262). A KiCad developer wrote that building on KiCad source requires releasing your source, and thanked the author after they did.
- **Format:** one topic in Projects or Community. Short. Lead with: licence compliance and credit, file compatibility, what you want tested, how to report KiCad bugs upstream when Kelvin finds them (only if true).
- **Never:** speed taunts, "agent-native", any suggestion that KiCad is slow or old. Do not push users away from KiCad.
- **Moods:** ["about 4 million other KiCad MCP things"](https://forum.kicad.info/t/71403); [a tool that went closed and paid](https://forum.kicad.info/t/72347) was to be kept off the forum.
- **Examples:** [SpinZero](https://forum.kicad.info/t/70262), [a KiCad MCP server](https://forum.kicad.info/t/68678) (31 posts, 3,443 views), [KiCad AI projects list](https://forum.kicad.info/t/71760).

### 12. LinkedIn, Mastodon, Bluesky, Threads

| Network | Brief | Examples |
|---|---|---|
| LinkedIn | Story first, native video, link in the first comment (the owner's earlier research, unverified here). 120 to 180 words. | None collected (unverified). |
| Mastodon | 400 characters, alt text, `#KiCad #PCB #electronics #rustlang #FOSS`. Disclose AI. Not from fosstodon if it reads commercial ("DO NOT post commercial promotions"). chaos.social wants AI content marked ([rules](https://meta.chaos.social/rules)). Seven-day tag use: electronics 83, rustlang 121, kicad 8. | [@jaseg on KiCad beziers](https://chaos.social/@jaseg/117594027647159079) 48 boosts, 145 favourites; [@cccpresser on KiCon recordings](https://chaos.social/@cccpresser/117689646350547122) 3 boosts, 9 favourites. AI tool posts got close to no engagement. |
| Bluesky | Video, 250 characters. KiCad posts top out near 5 to 15 likes, so expect little. Accounts: [kicad.org](https://bsky.app/profile/kicad.org) 1,636, hackadayofficial 6,562, adafruit.com 15,434, oflynn.com 1,436. | [A recent @kicad.org post](https://bsky.app/profile/kicad.org/post/3n3s6xad4qk2y). |
| Threads | Same video, two lines. | None (unverified). |

### 13. Smaller CAUTION venues

| Venue | Lead with | Required | Example |
|---|---|---|---|
| r/linux | The Linux build, what it needs (glibc 2.35+, system `libngspice`) | Mostly take part; own content under 10% | [Open-source pool simulator](https://www.reddit.com/comments/1y87q7i) 63. Release news dominates the sub. |
| r/foss | GPL-3.0-or-later, source, credits | AI disclosure | [Phone Link alternative](https://www.reddit.com/comments/1ycscxj) 479; [XDM](https://www.reddit.com/comments/1xxktki) 237; [Rust YouTube Music client](https://www.reddit.com/comments/1xt2yu2) 174 |
| r/embedded | A real microcontroller board opened and checked | Must be about embedded | [Free PCB file inspector](https://www.reddit.com/comments/1xngwx9) 489 (asked: open source? NDA uploads? how much AI?) |
| r/hwstartups | Cost and speed for a small team | None listed | [Nihil IDE for agents](https://www.reddit.com/comments/1xznpyb) 39 |
| r/diypedals, r/synthdiy | A pedal or module board | Builder-useful | [SpiceForge simulator](https://www.reddit.com/comments/1xzj2j8) 141 |
| r/vibecoding | How it was built, honestly | Explain the build | None collected |
| Weekly threads (AI_Agents, ChatGPTCoding, codex) | Three lines and a link | Say tools and models used | Not applicable |
| r/windowsapps, r/software, r/macapps | One platform per post | Tags and format per rules | None collected |
| r/ECE, r/FPGA | A question: what would you need to try it? | No low effort | None collected |
| users.rust-lang.org, Discords, Cursor forum | Three lines, one link | Read channel rules first | None collected |

## Objection playbook

These are talking points. The owner writes the replies, in their own words, on every site.

### "This is AI slop"

- **Say:** Yes, AI coding agents wrote much of it. The check is a reference program: files and outputs are compared with KiCad 10.0.8 itself. Give the current counts. Say what that does not cover: interactive editing, UI state, boards unlike the corpus.
- **Show:** the gate commands, `docs/deviations.md`, one bug the oracle caught.
- **Never:** deny or shrink the AI use; call critics gatekeepers; say tests prove correctness.
- **Know:** KiCad has its own [tool-generated content policy](https://dev-docs.kicad.org/en/rules-guidelines/tool-generated-content/) for contributions ([reach.md A6](reach.md)). KiCad people may ask how this code was reviewed.
- **Best precedent:** Ladybird's [AI-assisted port](https://news.ycombinator.com/item?id=47120899) defused the charge with byte-identical output under human direction. A reproducible defect beats any statement ([Bun](https://news.ycombinator.com/item?id=48150900)).
- **Expect:** "who reviews 855,000 lines?" Answer truthfully about what the owner read and did not.
- **Risk:** the `unverified:` rows. `AGENTS.md` records features closed on a sample. Know the number before launch.

### "Is a port like this GPL-compliant? You are passing off KiCad's work"

- **Do first:** blocker 1. Without it the critic is right.
- **Say:** It is a derivative of KiCad, under the same licence, source published, upstream copyright notices kept, each ported file names its source. The engineering knowledge is KiCad's developers'. Link the credits page.
- **Never:** "inspired by", "clean room" or "from scratch". None is true.
- **Note:** KiCad's stock libraries ship in the packages under their own licence (CC-BY-SA 4.0 with an exception, [KiCad licenses](https://www.kicad.org/about/licenses/)). Include its notice.

### "Why not contribute to KiCad?"

- **Say:** The goals need a different foundation (one command core for people and agents, a new renderer, Rust), which is not a change a project that serves many users should take from one person. KiCad stays the reference. Files stay KiCad files.
- **Only if true:** bugs found in KiCad during the port were reported upstream. If none were, offer to.
- **Never:** claim KiCad cannot or will not improve. HN readers test claims against what KiCad's core developers say is hard: a reply in the [KiCad in the Browser thread](https://news.ycombinator.com/item?id=48793542) said a port solving what core developers cannot "smells fishy" (paraphrased apart from those two words).
- **Expect:** "AI seems to be driving people to fix problems badly themselves, rather than collaborate" ([forum](https://forum.kicad.info/t/71403)). Concede the pattern; describe what you will maintain.

### Trademark and the headline

[LF Projects trademark policy](https://lfprojects.org/policies/trademark-policy/) (updated 10 May 2024) lists KiCad® and says:

> "A trademark should not be used as part of your product name."
> "A trademark should not be used as your domain name or as part of your domain name."
> "Do not use LF Projects trademarks more prominently than your own company, product or service name."
> "fair use does not permit you to state or imply that the owner of a mark produces, endorses, or supports..."
> "A copyright license, even an open source copyright license, does not include an implied right or license to use a trademark"

It allows "compatible with" and "for use with" forms, and forbids "<mark> <product name>". KiCad's own [blog](https://www.kicad.org/blog/2021/10/Avoid-links-to-former-kicad-domain/) says its trademarks are registered to the Linux Foundation. Contact: trademarks@lfprojects.org.

- **Now:** the new headline carries no mark.
- **Keep it so:** product name first, "compatible with KiCad® 10" below it, the trademark and non-affiliation notice (the README has it now). No KiCad logo, no KiCad in the domain, repo name or headline. Comparisons by name are normal factual use, but keep them measured (judgement, not legal advice).

### "The benchmark is unfair"

- **Say:** What was timed (command-line jobs on KiCad's demo boards), machine, version, build, runs, command. Show the slowest ratio as well as the best. Say plainly that interactive GUI speed is not what these rows measure, and give GUI numbers only if measured.
- **Expect:** "single run", "debug KiCad?", "Windows only", "warm cache", "your outputs differ so you do less work". The last has the best answer: output equality with KiCad on the same jobs. Check it holds for each timed job.
- **Never:** "7x faster than KiCad" without "on these jobs".
- **Invite:** run it and post your numbers.

### "Is it stable? Will it eat my board?"

- **Say:** Early beta. Keep a copy or use git. What round-trips, with counts. How to go back: open the same files in KiCad.
- **Expect:** "will I lose 100 hours?" (asked of [Horizon](https://news.ycombinator.com/item?id=23062174)).
- **Do:** answer every data-loss report within the hour on day 1 and patch first.

### "One maintainer. It will be abandoned, or turn paid"

- **Say:** One maintainer, yes. GPL, so anyone can fork. Files remain KiCad's, so leaving costs nothing. State the sponsor link and whether any paid tier is planned (owner to decide; the KiCad forum reacted badly to [a rug-pull](https://forum.kicad.info/t/72347)).
- **Never:** promise a roadmap date.

### "What about the autorouter?"

- **Say:** In development. The interactive push-and-shove router is KiCad's, ported. Do not rely on the autorouter yet.
- **Never:** give completion numbers, show routed demo boards, or imply a prompt routes a board. Internal notes show it changed this week, including a fixed fault that replaced existing tracks.
- **Expect:** "routing is the hard part" ([Atopile](https://news.ycombinator.com/item?id=39263854)), "terrible routes" ([Konnect](https://news.ycombinator.com/item?id=50085553)).

### "Agents should not design boards"

- **Say:** Kelvin works without an agent. In attached mode each change is a proposal you accept or reject, and DRC and ERC are the same ones you run. An agent can be wrong about circuits; review it.
- **Source worth knowing:** [r/AskElectronics' AI guide](https://www.reddit.com/r/AskElectronics/wiki/ai) lists wrong pinouts and invented parts.

### "Unsigned binaries, a quarantine command: malware?"

- **Say:** Not signed or notarized yet; here are checksums and the build instructions.
- **Do:** publish SHA-256 sums before launch. Signing removes the objection if the owner will pay for it.

### "What about KiCad 11? What about my plugins?"

- **Say:** Kelvin targets KiCad 10.0.8 today. Promise nothing about 11 that is not decided. State which plugins were tested.

### "Competitors"

Know them, do not attack them: [Signex](https://github.com/alplabai/signex) (Rust, AI-first, KiCad-compatible), [Konnect](https://github.com/mixelpixx/Konnect), [pcbjam](https://demo.pcbjam.com/) (KiCad in the browser), [LibrePCB](https://librepcb.org/), [Horizon EDA](https://horizon-eda.org/), atopile, tscircuit, Flux, Quilter, DeepPCB. KiCad's own forum keeps a [list of 300+ AI tools](https://forum.kicad.info/t/71760).

## Direct pitches

Press, podcasts and YouTubers are in [reach.md](reach.md). These are the community routes. All are public. The owner sends; nothing here was contacted.

| Who | Why | Public route | Ask |
|---|---|---|---|
| Hackaday | Covers open hardware tools | [Tip form](https://hackaday.com/submit-a-tip/); tips address on [their Bluesky profile](https://bsky.app/profile/hackadayofficial.bsky.social) | A write-up |
| Adafruit blog | Reposted a KiCad AI tool ([example](https://blog.adafruit.com/2026/10/26/ai-assisted-pcb-design-for-kicad-10-using-mcp/)) | Contact route unverified | A mention |
| Embedsys Weekly (@embedsys) | Shares new EE tools | [X profile](https://x.com/embedsys) | Inclusion |
| @tom_doerr | Invites AI project DMs | [X profile](https://x.com/tom_doerr) | A look |
| awesome-kicad | 668 stars | [Pull request or issue](https://github.com/joanbono/awesome-kicad) | Entry |
| devbisme | Keeps the KiCad AI projects list, built from GitHub | [Forum topic](https://forum.kicad.info/t/71760) | Nothing: set accurate repo topics. They also [test AI tools](https://forum.kicad.info/t/71769) |
| KiCad project | Courtesy, trademark and licence goodwill | Unverified contact route; LF: trademarks@lfprojects.org | No endorsement. Tell them before they read it elsewhere |
| r/PCB and r/rust moderators | Ask whether the post fits | Modmail | Permission |
| Hacker News moderators | Show HN restriction | hn@ycombinator.com | Eligibility only |

This Week in Rust no longer takes pull requests for its project updates section. It does take article pull requests, and may decline ones with much LLM text ([reach.md C2](reach.md)).

## Risk register

| Risk | Likelihood | Impact | Evidence | Action |
|---|---|---|---|---|
| GPL attribution called out | High until per-file notices ship | Launch ends; reputation | Blocker 1; [SpinZero](https://forum.kicad.info/t/70262) | Fix before any post |
| Trademark complaint | Low once the new headline ships | Forced rename of pages | LF policy | Commit the new headline; check other surfaces |
| "AI slop" becomes the story | High | Thread sinks | [r/PCB](https://www.reddit.com/comments/1xqocmu), [HN](https://news.ycombinator.com/item?id=48793542) | Disclose first, handwritten text, show checks |
| Data loss or corrupted file on a user's board | Medium | Severe | Early beta, new code | Warning on every download; patch window on day 1 |
| Install fails (SmartScreen, Gatekeeper, glibc) | High | Many users drop | README | Clear steps by each link; checksums |
| Benchmark disputed | High | Credibility | Single run on a busy machine | Re-measure, publish method |
| A stale or false claim is found | Medium | Credibility | 650 tools; separate programs | Read every post against the release build |
| HN submission restricted or flagged | Medium | Lose the largest channel | [showlim](https://news.ycombinator.com/showlim); the owner's 18 November Show HN was flagged within a minute | Check eligibility early; do not repost |
| Reddit account flagged as spam | Medium | Lose Reddit | One banned sub already | One post a day, distinct text, reply to comments |
| Second account or vote help used | Must not happen | Permanent bans | [ClaudeCode rule](https://www.reddit.com/r/ClaudeCode/about/rules/): "No vote manipulation, ban evasion" | None. Never |
| Owner overwhelmed | High | Slow replies sink threads | One maintainer | Block day 1 and 2; issue templates; sleep window posted |
| Name clash | Medium | Search confusion | "kelvin" taken on crates.io, npm, PyPI ([seo-aeo.md](seo-aeo.md)); working name | Write "Kelvin PCB"; decide the name before launch, not after |
| Launch lands during KiCad's fund drive | High in December | Looks hostile | Blocker 10 | Link the donation page or wait |
| A competitor or news event takes the day | Low-medium | Less reach | Fast-moving field | Move by a week, not by hours |
| KiCad community turns hostile | Medium | Long-term damage | Forum fatigue | Credit generously, never taunt, post there last |

## Corrections to the earlier drafts

Before reusing [posts-draft-1.md](posts-draft-1.md):

- "KiCad starts a separate program for each editor" and "separate executables" are false.
- "650 tools" is stale.
- "The agent edits the open board" needs `kelvin mcp --attach`, and each change waits for the user to accept it.
- "Drop-in" and "Everything you expect from KiCad is included" overclaim for an early beta.
- "Every KiCad 10 demo and test file has to re-save byte-identical" needs the real counts.
- The Show HN comment must not be pasted. The owner writes their own.
- "Does it need KiCad installed? No" holds for release packages; a source build reads KiCad's libraries.

## Not verified

- LinkedIn, Threads and Product Hunt: no first-party evidence.
- element14 and All About Circuits rules: not read first-hand.
- Discord channel rules: not readable without joining. No KiCad Discord was verified.
- X search was unavailable; X examples are the ones that could be opened.
- 13 subreddits not fetched (listed above).
- Which build profile the release binaries use.
- Contact routes marked unverified in the pitch table.
- Items attributed to "the owner's earlier research" come from their own notes for another project, not from a check made here.
