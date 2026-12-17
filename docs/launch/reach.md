# Reach: launch teardown, world communities, press and creators

Researched 8 December 2026. Nothing was posted, sent, signed up for or logged in to.

## Read this first: five things that can kill the launch

| # | Risk | Evidence | What to do before posting |
|---|---|---|---|
| 1 | **Missing credit to KiCad's authors.** 2,135 `.rs` files under `crates` and `xtask` start with `// Port of KiCad`. None of them names KiCad Developers, KiCad authors or `AUTHORS.txt`, and the repository root has no AUTHORS or NOTICE file. | `git grep` on `06993e782` and `origin/main` today. The packager does copy KiCad's `COPYRIGHT.txt` into releases when it finds it (`xtask/src/package.rs:158`); 15 non-Rust files keep upstream notices. | Add upstream copyright notices or at least KiCad's AUTHORS file and a credit section. This is not legal advice. The harshest threads against AI ports were about licence and credit ([Weavon](https://news.ycombinator.com/item?id=50762625), [pgrust](https://news.ycombinator.com/item?id=48841676), [chardet](https://news.ycombinator.com/item?id=47259177)). |
| 2 | **Claims that another research file says are false or risky:** "650 tools" (the default server is reported to list 4), "KiCad starts a separate program for each", and the headline "KiCad, reimagined." (trademark). | [seo-aeo.md, blockers B1 to B3](seo-aeo.md). I did not re-run them. | Fix or drop before any pitch. This file avoids all three. |
| 3 | **Install friction:** unsigned Windows build, un-notarized macOS build that needs an `xattr` command, "extreme beta" warning. | [README](../../README.md) | Say all of it in the first comment. Have a 30-second video so people can judge without installing. [DeepPCB's top comment](https://news.ycombinator.com/item?id=21660365) was a failed trial. |
| 4 | **Several venues ban AI-written text**, including translated or polished text in some. | V2EX, linux.do, Habr, LWN, 少数派 (section B) | Write the posts for those venues by hand, or skip them. |
| 5 | **KiCad's end-of-year fund drive is running now.** A launch that reads as "replace KiCad" during it will look hostile. | [KiCad fund drive post](https://www.kicad.org/blog/2026/12/2026-End-of-Year-Fund-Drive-The-Year-Our-Contributors-Doubled/) | Say you are independent, that the work is KiCad's, and link the donation page. |

Also useful: the timing is hot. OpenAI's [GPT-6 Astra launch](https://news.ycombinator.com/item?id=49554643) (3 September) included a KiCad demo ([EEBench's account](https://eebench.org/blog/can-ai-design-circuit-boards-yet/), 422 points), and AI-plus-PCB videos have drawn large audiences in four languages since (section C). A [Rust Pandoc port](https://news.ycombinator.com/item?id=50762625) made 350 points on 4 December and [Fireship covered a Rust rebuild](https://youtu.be/ICptdNWO4S0) on 7 December.

## How to read this, and its limits

- Hacker News numbers come from the [official API](https://github.com/HackerNews/API) and [Algolia](https://hn.algolia.com/api), read today. They are **final** scores, not 24-hour scores. Most votes land in the first day, but I could not measure that.
- "Top comment" is the first child in HN's own ranking. "Maker comments in first 3 h" counts comments by handles I identified as makers; a missed handle reads as 0.
- "Media on linked page" is a count of static HTML as it reads **today**. It misses JavaScript players and later edits.
- X search was unavailable (the lookup service returned 502), so X amplification is only what I could open by direct URL. "Not verified" means exactly that.
- Reddit, English social networks and the launch schedule belong to the other agent and are not repeated here.

# A. Viral teardown

45 launches with a Hacker News thread: 23 reached 300 points or more, 7 got 20 or fewer. The sample leans to winners and was picked by hand, so the counts show association at best.

Not in the tables: **Freerouting** (no launch thread of weight found; [2,342 stars](https://github.com/freerouting/freerouting)). **KiCad MCP servers that grew outside HN:** [mixelpixx/KiCAD-MCP-Server, 3,843 stars](https://github.com/mixelpixx/KiCAD-MCP-Server), [Seeed, 237](https://github.com/Seeed-Studio/kicad-mcp-server). **Blender MCP** spread on X, not HN ([54 points on HN](https://news.ycombinator.com/item?id=43357112); [an update post has 155,781 views](https://x.com/sidahuj/status/1901632110395265452)).

### A1. Rust and "faster" tools

| Launch | HN title (exact) and thread | Posted (UTC) | Pts / comments | Maker comments in first 3 h | Media on linked page |
|---|---|---|---|---|---|
| Ghostty 1.0 | [Ghostty 1.0](https://news.ycombinator.com/item?id=42517447) | Thu 2024-12-26 20:14 | 2,319 / 681 | 4 | none found |
| Zed open-sourced | [Zed, a collaborative code editor, is now open source](https://news.ycombinator.com/item?id=39119835) | Wed 2024-01-24 17:15 | 1,576 / 601 | 1 | 3 images |
| uv | [Uv: Python packaging in Rust](https://news.ycombinator.com/item?id=39387641) | Thu 2024-02-15 19:50 | 647 / 210 | 1 | 23 images; "8-10x", "80-115x" in text |
| Ruff | [Ruff – a fast Python Linter written in Rust](https://news.ycombinator.com/item?id=32666035) | Wed 2022-08-31 18:05 | 148 / 46 | 1 | 2 images; "10-100x" in README |
| Oxlint | [Oxlint – JavaScript linter written in Rust](https://news.ycombinator.com/item?id=38652887) | Fri 2023-12-15 10:48 | 299 / 206 | 0 | 4 images; "100 Times Faster" |
| Bun public beta | [Bun: Fast JavaScript runtime, transpiler, and NPM client written in Zig](https://news.ycombinator.com/item?id=31993429) | Tue 2022-07-05 20:41 | 1,431 / 314 | 3 | 4 images, benchmarks |
| Turbopack | [Turbopack, the successor to Webpack](https://news.ycombinator.com/item?id=33333695) | Tue 2022-10-25 17:35 | 626 / 312 | 0 | 6 images; "700x" in text |
| Helix | [Helix: a post-modern modal text editor](https://news.ycombinator.com/item?id=27358479) | Tue 2021-06-01 17:48 | 657 / 365 | 0 | 1 image |
| Ladybird site | [The Ladybird browser project](https://news.ycombinator.com/item?id=39271449) | Tue 2024-02-06 06:37 | 625 / 284 | 0 | not checked at the time |
| Typst open-sourced | [Typst, a new markup-based typesetting system, is now open source](https://news.ycombinator.com/item?id=35250210) | Tue 2023-03-21 18:18 | 520 / 146 | 4 | 2 images |
| Rio | [Rio: Terminal app built over WebGPU, WebAssembly and Rust](https://news.ycombinator.com/item?id=36057687) | Wed 2023-05-24 13:25 | 207 / 124 | 0 | 3 images |
| Lapce | [Lapce – Fast and Powerful Code Editor written in Rust](https://news.ycombinator.com/item?id=29549173) | Tue 2021-12-14 07:27 | 333 / 145 | 2 | 1 image |
| Servo v0.0.1 | [Servo v0.0.1](https://news.ycombinator.com/item?id=45643357) | Mon 2025-10-20 12:55 | 570 / 204 | 0 | 1 image |
| Warp public beta | [Show HN: Warp, a Rust-based terminal](https://news.ycombinator.com/item?id=30921231) | Tue 2022-04-05 16:40 | 946 / 726 | 3 | 2 YouTube links today |
| Biome beats the Prettier challenge | [Biome formatter wins the Prettier challenge](https://news.ycombinator.com/item?id=38435302) | Mon 2023-11-27 17:36 | 1 / 0 | 0 | 1 video |

| Launch | Earlier exposure | Top comment (paraphrase or short quote, from the thread above) | Amplifiers verified | What made it spread or die (my judgment) |
|---|---|---|---|---|
| [Ghostty 1.0](https://news.ycombinator.com/item?id=42517447) | [Teaser post, 94 pts, 2 months before](https://news.ycombinator.com/item?id=41914025); private beta of about 5,000 (author's comment) | Author thanks beta users. Next: antirez, "incredibly good and fast" | antirez in thread; [Publickey, 206 Hatena bookmarks](https://www.publickey1.jp/blog/24/ghostty_1012.html) | Known author plus a long closed beta that arrived as advocates |
| [Zed open-sourced](https://news.ycombinator.com/item?id=39119835) | Editor already shipping | Praise for responsiveness | [@zeddotdev post 17:07 UTC, 814,219 views](https://x.com/zeddotdev/status/1750203594186350876), 8 min before HN | Existing users plus an event: source opened |
| [uv](https://news.ycombinator.com/item?id=39387641) | Follow-on to Ruff, same company | Congratulations, then a lockfile question | not verified | Order-of-magnitude claim from a team that had already delivered one |
| [Ruff](https://news.ycombinator.com/item?id=32666035) | [Maker's own post the day before: 4 pts](https://news.ycombinator.com/item?id=32653290) | Doubt: compares a linter with fewer rules | not verified | Second submission, by a stranger, took off |
| [Oxlint](https://news.ycombinator.com/item?id=38652887) | [Maker's Show HN the day before: 15 pts, 0 comments](https://news.ycombinator.com/item?id=38638009) | Wants custom rules | not verified | Same URL, resubmitted by someone else next morning |
| [Bun public beta](https://news.ycombinator.com/item?id=31993429) | [Months of benchmark posts](https://x.com/jarredsumner/status/1542824445810642946); ["In 11 days" post, 633 likes](https://x.com/jarredsumner/status/1540340884113223680) | Author: built for a year, bun install about 20x faster. Next: adamwathan praising the benchmarks seen on X | adamwathan in thread; [JavaScript Weekly 597](https://javascriptweekly.com/issues/597) | Audience built before launch with one benchmark per post |
| [Turbopack](https://news.ycombinator.com/item?id=33333695) | Conference launch by Vercel | Happy with Parcel already | [Rebuttal of the benchmark reached 364 pts](https://news.ycombinator.com/item?id=33416989) | Company reach; the headline multiple was attacked within a week |
| [Helix](https://news.ycombinator.com/item?id=27358479) | None found | Cares about extensibility more than editing | not verified | One clear idea, short title, no hype |
| [Ladybird site](https://news.ycombinator.com/item?id=39271449) | Years of development videos | Admires one person starting an OS and a browser | not verified | Story of a person doing the "impossible" |
| [Typst open-sourced](https://news.ycombinator.com/item?id=35250210) | [Earlier HN threads and a waitlist app](https://news.ycombinator.com/item?id=34423590) | Comparison with LaTeX features | [LWN later, 786 pts on HN](https://news.ycombinator.com/item?id=45393842) | Names the pain (LaTeX) and opens the source |
| [Rio](https://news.ycombinator.com/item?id=36057687) | None found | Screenshot colour claim picked apart | not verified | Stack list in the title, no user benefit |
| [Lapce](https://news.ycombinator.com/item?id=29549173) | Author did not expect HN | Author: "really rough on the edges" | not verified | Fast plus Rust in an unfilled slot; author answered honestly |
| [Servo v0.0.1](https://news.ycombinator.com/item?id=45643357) | Long history | Explains it is the nightly build with a version number | not verified | Beloved name returning |
| [Warp public beta](https://news.ycombinator.com/item?id=30921231) | [Waitlist post 9 months earlier, 291 pts](https://news.ycombinator.com/item?id=27835057) | Telemetry and business-model concerns noted, but glad a team works on the terminal. Next: use open-source Alacritty | not verified | Waitlist converted to a Show HN |
| [Biome beats the Prettier challenge](https://news.ycombinator.com/item?id=38435302) | Project rename | no comments | not verified | Died: link submission with insider framing |

### A2. EDA and hardware tools

| Launch | HN title (exact) and thread | Posted (UTC) | Pts / comments | Maker comments in first 3 h | Media on linked page |
|---|---|---|---|---|---|
| LibrePCB first stable | [LibrePCB: First stable release published](https://news.ycombinator.com/item?id=18569969) | Fri 2018-11-30 15:57 | 235 / 51 | 1 | 2 images |
| Horizon EDA 2.4 | [Horizon EDA 2.4 Blog](https://news.ycombinator.com/item?id=33949444) | Mon 2022-12-12 00:45 | 6 / 0 | 0 | none found |
| tscircuit | [Show HN: React for Circuits](https://news.ycombinator.com/item?id=40175087) | Fri 2024-04-26 22:39 | 197 / 46 | 0 | 2 videos today |
| atopile | [Show HN: Atopile – Design circuit boards with code](https://news.ycombinator.com/item?id=39263854) | Mon 2024-02-05 17:30 | 595 / 292 | 22 | YouTube demo link in the post |
| Flux.ai public launch | [Flux.ai is modern PCB Design for all](https://news.ycombinator.com/item?id=34990597) | Thu 2023-03-02 01:02 | 1 / 0 | 0 | 34 images; "10x faster" |
| Quilter "Project Speedrun" | [Linux computer designed with AI boots on first attempt](https://news.ycombinator.com/item?id=46294254) | Tue 2025-12-16 20:50 | 79 / 24 | 0 | 1 video in the press article |
| DeepPCB | [DeepPCB: Pure AI-Powered, Cloud-Native Printed Circuit Board Routing](https://news.ycombinator.com/item?id=21660365) | Thu 2019-11-28 21:41 | 116 / 42 | 0 | 1 video |
| Launch HN: JITX | [Launch HN: JITX (YC S18) – Automating Circuit Board Design](https://news.ycombinator.com/item?id=17654865) | Tue 2018-07-31 17:01 | 112 / 54 | 6 | none (text post) |
| KiCad 10.0.0 | [KiCad 10.0.0 Release](https://news.ycombinator.com/item?id=47453976) | Fri 2026-03-20 13:05 | 89 / 17 | 0 | 5 images |
| KiCad 7.0 | [KiCad 7.0](https://news.ycombinator.com/item?id=34769574) | Mon 2023-02-13 02:43 | 433 / 119 | 0 | 6 videos, 28 images |
| SKiDL | [Python to Circuits](https://news.ycombinator.com/item?id=13483442) | Wed 2017-01-25 17:20 | 111 / 34 | 0 | page now 404 |
| Konnect (KiCad MCP) | [AI-assisted PCB design for KiCad 10](https://news.ycombinator.com/item?id=50085553) | Wed 2026-10-14 10:51 | 147 / 53 | 0 | none found |
| Copper-KiCad MCP | [Show HN: Copper-KiCad – MCP to design PCBs in KiCad better and cheaper](https://news.ycombinator.com/item?id=50489574) | Fri 2026-11-13 20:59 | 3 / 0 | 0 | 7 images |
| Simple KiCad MCP on Mac | [Simple MCP Server for KiCad on Mac](https://news.ycombinator.com/item?id=43420397) | Thu 2025-03-20 06:55 | 2 / 0 | 0 | none found |
| KiCad in the Browser | [Show HN: KiCad in the Browser](https://news.ycombinator.com/item?id=48793542) | Sun 2026-07-05 12:06 | 111 / 32 | 6 | live demo |
| KiDoom | [Show HN: KiDoom – Running DOOM on PCB Traces](https://news.ycombinator.com/item?id=46051449) | Tue 2025-11-25 22:13 | 362 / 49 | 0 | none in static page |
| Signex (Rust KiCad-compatible editor) | [Signex: AI-first EDA, KiCad-compatible schematic and PCB editor built in Rust](https://news.ycombinator.com/item?id=48174633) | Mon 2026-05-18 01:07 | 3 / 0 | 0 | 15 images |

| Launch | Earlier exposure | Top comment (paraphrase or short quote, from the thread above) | Amplifiers verified | What made it spread or die (my judgment) |
|---|---|---|---|---|
| [LibrePCB first stable](https://news.ycombinator.com/item?id=18569969) | [RC post 5 weeks before, 44 pts](https://news.ycombinator.com/item?id=18302409) | Version-control-friendly files. Next: "why over KiCad?" | not verified | Free EDA is a standing HN interest; "why not KiCad" arrives at once |
| [Horizon EDA 2.4](https://news.ycombinator.com/item?id=33949444) | None | no comments | not verified | Died: version blog post, no hook in title |
| [tscircuit](https://news.ycombinator.com/item?id=40175087) | None found | Doubts about designing electronics in JSX | not verified | Familiar frame ("React for X") |
| [atopile](https://news.ycombinator.com/item?id=39263854) | Founders' launch | "Circuits-as-text, not circuits-as-code" | not verified | Clear analogy; founders posted 22 comments in 3 h |
| [Flux.ai public launch](https://news.ycombinator.com/item?id=34990597) | Submitted by a third party | no comments | not verified | Died on HN at 01:02 UTC with a marketing title |
| [Quilter "Project Speedrun"](https://news.ycombinator.com/item?id=46294254) | Company campaign | Disputes the 3-month human baseline; notes the schematic already existed | [Tom's Hardware](https://www.tomshardware.com/tech-industry/artificial-intelligence/dual-pcb-linux-computer-with-843-components-designed-by-ai-boots-on-first-attempt-project-speedrun-was-made-in-just-one-week-and-required-less-than-40-hours-of-human-work) | Strong physical proof (it boots), claim scope attacked |
| [DeepPCB](https://news.ycombinator.com/item?id=21660365) | Third-party submit | Tried it: every test board failed | not verified | A public try that fails becomes the top comment |
| [Launch HN: JITX](https://news.ycombinator.com/item?id=17654865) | YC launch | Praise and design questions | [IEEE Spectrum](https://spectrum.ieee.org/tech-talk/computing/hardware/startup-jitx-uses-ai-to-automate-complex-circuit-board-design) | YC slot; modest score for a hard, paid product |
| [KiCad 10.0.0](https://news.ycombinator.com/item?id=47453976) | Release candidates | "Just donated $250" | [CNX](https://www.cnx-software.com/2026/03/22/kicad-10-release-dark-mode-graphical-drc-rule-editor-new-file-importers-and-more/), [9to5Linux](https://9to5linux.com/kicad-10-0-pcb-design-and-electronics-cad-software-released-as-a-major-update), [Hackster](https://www.hackster.io/news/what-s-new-in-kicad-10-63372efa034c) | Release notes do well with users, modestly on HN |
| [KiCad 7.0](https://news.ycombinator.com/item?id=34769574) | Release candidates | One concrete time-saving tool praised | not verified | Visual release notes; Altium switchers testify |
| [SKiDL](https://news.ycombinator.com/item?id=13483442) | Third-party submit | Suits bus-heavy schematics only | not verified | Odd idea, plain title |
| [Konnect (KiCad MCP)](https://news.ycombinator.com/item?id=50085553) | [GitHub: 1,466 stars](https://github.com/mixelpixx/Konnect) | Good at stackup and parts, terrible routes | Submitted by a third party | Rode the GPT-6 Astra KiCad demo wave six weeks later |
| [Copper-KiCad MCP](https://news.ycombinator.com/item?id=50489574) | None | no comments | not verified | Died: one more KiCad MCP |
| [Simple KiCad MCP on Mac](https://news.ycombinator.com/item?id=43420397) | [GitHub: 540 stars anyway](https://github.com/lamaalrajih/kicad-mcp) | no comments | not verified | Died on HN; grew through MCP lists (inference) |
| [KiCad in the Browser](https://news.ycombinator.com/item?id=48793542) | Hobby project | "I would love to learn by watching others" | not verified | Instant try, maker replied 6 times |
| [KiDoom](https://news.ycombinator.com/item?id=46051449) | None found | Compares it with tom7 projects | not verified | A stunt anyone understands |
| [Signex (Rust KiCad-compatible editor)](https://news.ycombinator.com/item?id=48174633) | [GitHub: 259 stars](https://github.com/alplabai/signex) | no comments | not verified | Died: closest neighbour to this product. "AI-first", third-party submit, no number, 01:07 UTC |

### A3. AI-built software

| Launch | HN title (exact) and thread | Posted (UTC) | Pts / comments | Maker comments in first 3 h | Media on linked page |
|---|---|---|---|---|---|
| Ladybird adopts Rust with AI | [Ladybird adopts Rust, with help from AI](https://news.ycombinator.com/item?id=47120899) | Mon 2026-02-23 11:29 | 1,274 / 698 | 0 | text only |
| Cloudflare vinext | [How we rebuilt Next.js with AI in one week](https://news.ycombinator.com/item?id=47142156) | Tue 2026-02-24 20:07 | 540 / 236 | 0 | 6 images; "4x faster" |
| pgrust, first try (Show HN) | [Show HN: Pgrust, Postgres in Rust (passing 100% of Postgres regression tests)](https://news.ycombinator.com/item?id=48674697) | Thu 2026-06-25 15:17 | 6 / 1 | 0 | README |
| pgrust, second try | [Postgres rewritten in Rust, now passing 100% of the Postgres regression tests](https://news.ycombinator.com/item?id=48841676) | Thu 2026-07-09 06:18 | 832 / 728 | 0 | README |
| Bun Rust rewrite merged | [Rewrite Bun in Rust has been merged](https://news.ycombinator.com/item?id=48132488) | Thu 2026-05-14 08:15 | 708 / 789 | 2 | pull request |
| "I vibecoded a 35k LoC recipe app" | [Show HN: I vibecoded a 35k LoC recipe app](https://news.ycombinator.com/item?id=43553031) | Wed 2025-04-02 01:57 | 126 / 242 | 8 | site |

| Launch | Earlier exposure | Top comment (paraphrase or short quote, from the thread above) | Amplifiers verified | What made it spread or die (my judgment) |
|---|---|---|---|---|
| [Ladybird adopts Rust with AI](https://news.ycombinator.com/item?id=47120899) | Known maintainer | "Byte-for-byte identical output requirement is the smartest part" | [Simon Willison](https://simonwillison.net/2026/Feb/23/ladybird-adopts-rust/), [The Register](https://www.theregister.com/2026/02/23/ladybird_goes_rusty/), [LWN](https://lwn.net/Articles/1059812/), [heise](https://heise.de/-11187278), [It's FOSS](https://itsfoss.com/news/ladybird-web-browser-rustification/) | Trusted human plus a mechanical proof of equivalence |
| [Cloudflare vinext](https://news.ycombinator.com/item?id=47142156) | Company blog | Reflects on how documented projects can be cloned | not verified | Stunt framing: famous thing, one week |
| [pgrust, first try (Show HN)](https://news.ycombinator.com/item?id=48674697) | None | Welcomes a rethink of Postgres | not verified | 6 points |
| [pgrust, second try](https://news.ycombinator.com/item?id=48841676) | [The 6-point Show HN 2 weeks before](https://news.ycombinator.com/item?id=48674697) | Author: "Wasn't expecting to see this up". Attacks on vibe code, unsafe count, licence change | Thread links a [172,768-view @BenjDicken post](https://x.com/BenjDicken/status/2074326407795417435) on rewriting Postgres two days earlier (causal link not verified) | "Passes 100% of the tests" is checkable |
| [Bun Rust rewrite merged](https://news.ycombinator.com/item?id=48132488) | Known project, owned by Anthropic | Doubts the "one week"; maintainer promises details | [ThePrimeagen video, 306K](https://youtu.be/NgUNjjV_AkY); [UB report, 488 pts next day](https://news.ycombinator.com/item?id=48150900) | Controversy carried it, and a second thread attacked soundness |
| ["I vibecoded a 35k LoC recipe app"](https://news.ycombinator.com/item?id=43553031) | None | Asks about maintainability | not verified | 242 comments on 126 points: argument, not adoption |

### A4. Solo makers and small teams

| Launch | HN title (exact) and thread | Posted (UTC) | Pts / comments | Maker comments in first 3 h | Media on linked page |
|---|---|---|---|---|---|
| $120k bowling system for $1,600 in ESP32s | [Show HN: I replaced a $120k bowling center system with $1,600 in ESP32s](https://news.ycombinator.com/item?id=48968606) | Sun 2026-07-19 14:41 | 2,935 / 359 | 1 | text post |
| Weavon (Pandoc in Rust) | [Show HN: Weavon, 99.93% Pandoc in 9.3 MB of Rust, 15-50x faster, PDF without TeX](https://news.ycombinator.com/item?id=50762625) | Fri 2026-12-04 16:03 | 350 / 174 | 16 | 1 image; large multipliers |
| Pryzmera GPU PDF viewer | [Show HN: Pryzmera – Fast PDF viewer fully rendering on the GPU](https://news.ycombinator.com/item?id=50730306) | Wed 2026-12-02 15:27 | 178 / 76 | 0 | 9 videos |
| Ghost Pepper dictation | [Show HN: Ghost Pepper – Local hold-to-talk speech-to-text for macOS](https://news.ycombinator.com/item?id=47666024) | Mon 2026-04-06 19:50 | 467 / 200 | 4 | none found |
| Semble code search | [Show HN: Semble – Code search for agents that uses 98% fewer tokens than grep](https://news.ycombinator.com/item?id=48169874) | Sun 2026-05-17 15:37 | 445 / 151 | 0 | 3 images |
| Firenook | [Show HN: Firenook – Firebase emulators in Rust: 40× faster writes, 10× less RAM](https://news.ycombinator.com/item?id=50378643) | Thu 2026-11-05 13:07 | 178 / 30 | 0 | 5 images |
| Subvocal glasses | [Show HN: Subvocal – Talk to your computer without making noise](https://news.ycombinator.com/item?id=50340088) | Mon 2026-11-02 17:16 | 849 / 393 | 27 | YouTube demo link |

| Launch | Earlier exposure | Top comment (paraphrase or short quote, from the thread above) | Amplifiers verified | What made it spread or die (my judgment) |
|---|---|---|---|---|
| [$120k bowling system for $1,600 in ESP32s](https://news.ycombinator.com/item?id=48968606) | None | Retrofitting old machines is an opportunity | not verified | Two prices, a personal story, a physical thing |
| [Weavon (Pandoc in Rust)](https://news.ycombinator.com/item?id=50762625) | None | Admires the author's website; then heavy GPL-to-Apache "laundering" attack | [GitHub: 921 stars](https://github.com/weavon/weavon) | Number-dense title; maker posted 16 comments in 3 h |
| [Pryzmera GPU PDF viewer](https://news.ycombinator.com/item?id=50730306) | 5 years of work | Compares with their daily tool | not verified | Origin story ("my father could not open PDFs") |
| [Ghost Pepper dictation](https://news.ycombinator.com/item?id=47666024) | None found | Compares with phone dictation | not verified | Local, free, MIT, one job |
| [Semble code search](https://news.ycombinator.com/item?id=48169874) | Recently open-sourced | Warns such tools make agents over-search | not verified | "98% fewer tokens than grep" |
| [Firenook](https://news.ycombinator.com/item?id=50378643) | None found | [Firebase founder](https://news.ycombinator.com/item?id=50387295): "Very cool" | Firebase founder in thread | Incumbent named, two multipliers |
| [Subvocal glasses](https://news.ycombinator.com/item?id=50340088) | YC F26 launch | Pre-order and a fit request | not verified | Science-fiction demo; 27 maker comments in 3 h |

## A5. Patterns, with counts

"Win" means 300 points or more.

| Pattern | Winners with it | Winners without it | Verdict |
|---|---|---|---|
| Established name, company or following behind it (my judgment) | 14 of the 23 winners | 9 winners had none | **Supported**, the strongest signal. Unknowns still win: [bowling](https://news.ycombinator.com/item?id=48968606), [Weavon](https://news.ycombinator.com/item?id=50762625), [Semble](https://news.ycombinator.com/item?id=48169874) |
| Earlier exposure (teaser, waitlist, beta, prior thread) | 9 of the 23 winners | 14 | Plausible, not measured against losers |
| Number in the title (speed, cost, tokens, tests) | 5 of 8 (62%) | 18 of 37 (49%) | Weak. [pgrust](https://news.ycombinator.com/item?id=48674697) had "100%" and got 6 |
| Title names the thing it replaces or beats | 6 of 10 | 17 of 35 | Weak |
| "Rust" in the title | 7 of 13 | 16 of 32 | **Folklore.** No difference |
| "AI" in the title | 2 of 6 | 21 of 39 | **Worse.** Both winners were established ([Ladybird](https://news.ycombinator.com/item?id=47120899), [Cloudflare](https://news.ycombinator.com/item?id=47142156)) |
| Maker submits it (against a third party) | 10 of 20 | 13 of 25 | **Folklore** either way |
| Maker posts 3+ comments in 3 h (maker-submitted only) | 6 of 9 | 4 of 11 | Associated; busy threads also force replies. All 7 failures had 0 |
| Video on or linked from the page | at least 3 of 23 | | Video is **not needed on HN**. It is the whole game on YouTube and X |
| Posted 11:00 to 18:00 UTC | 11 of 21 | 12 of 24 | **Folklore** in this sample |
| Monday or Tuesday | 15 of the 23 winners | | Not controlled for how many launches fell on those days. Do not rely on it |
| A first post failed and a later one worked | 3 of 3 pairs: [Ruff 4 then 148](https://news.ycombinator.com/item?id=32666035), [Oxlint 15 then 299](https://news.ycombinator.com/item?id=38652887), [pgrust 6 then 832](https://news.ycombinator.com/item?id=48841676) | | **Supported** that one miss is not final. All three later posts came from other people: never arrange that |

Two more observations from the failures: "one more KiCad MCP" dies ([Copper-KiCad](https://news.ycombinator.com/item?id=50489574), [kicad-mcp](https://news.ycombinator.com/item?id=43420397)), and the nearest neighbour to this product, [Signex](https://news.ycombinator.com/item?id=48174633) (Rust, KiCad-compatible, "AI-first"), got 3 points and no comment.

## A6. AI-built launches that were attacked

| Case | The attack | What defused it, or did not |
|---|---|---|
| [Ladybird adopts Rust](https://news.ycombinator.com/item?id=47120899) | Expected "slop" | **Defused.** Said it was human-directed, required byte-for-byte identical output. The top comment praised that rule |
| [pgrust](https://news.ycombinator.com/item?id=48841676) | Unreviewed vibe code, thousands of `unsafe`, licence changed | Partly. Maker answered with specifics (the parser was machine-translated with c2rust) |
| [Weavon](https://news.ycombinator.com/item?id=50762625) | GPL program re-implemented under Apache/MIT, "laundering" | Not defused. Black-box-oracle explanation did not satisfy critics |
| [chardet](https://news.ycombinator.com/item?id=47259177) | Rewrite used to relicense | Not defused; the complaint itself reached 535 points |
| [Bun](https://news.ycombinator.com/item?id=48132488) | "One week" doubted, then [unsoundness shown by Miri](https://news.ycombinator.com/item?id=48150900) | Not in the thread. A reproducible defect beats any statement |
| [Cursor browser](https://news.ycombinator.com/item?id=46646777) | "Implied success without evidence" (724 points) | Not defused. The claim could not be run |
| [Claude's C compiler](https://news.ycombinator.com/item?id=46941603) | Marketing claim did not match a test | Not defused |
| [Vibecoded recipe app](https://news.ycombinator.com/item?id=43553031) | Maintainability | 242 comments on 126 points |

For Kelvin: keeping GPL-3.0-or-later removes the relicensing attack. Fix credit (risk 1). State AI use in the first comment yourself. Give one command that reproduces one number. Link [docs/deviations.md](../deviations.md). KiCad has its own [tool-generated content policy](https://dev-docs.kicad.org/en/rules-guidelines/tool-generated-content/) for contributions; expect KiCad people to ask how the code was reviewed, and answer only with what is true.

## A7. Three launch shapes

All three assume the re-measured numbers are in hand. Replace every number below with the new one.

**Shape 1, "The proof" (HN first). Best expected reach.**
1. Before: fix risks 1 to 3. Commit the benchmark command. Ask one KiCad user outside the project to install and run it.
2. T+0: Show HN, plain title that names KiCad, one number and "same files". No "AI-native" in the title (see counts).
3. T+1 min: first comment: why, how it was built (AI agents, plainly), what checks the output against KiCad, what does not work, unsigned builds, independent, donate to KiCad.
4. T+0 to T+3 h: answer every technical comment yourself. Do not paste generated replies. Never ask anyone to upvote or comment.
5. T+1 h: X post with the 30-second clip and the repo link.
6. T+4 h to T+24 h: tips to Hackaday, CNX, Phoronix, heise (section C). Tips that can cite a live thread are easier to judge (my inference).
7. Day 2 to 7: publish the technical write-up ("how a port is checked against the original"). It is a second story with its own title.

**Shape 2, "The clip" (video first). Best chance of going beyond developers.**
1. One unedited screen capture, 30 to 45 s: open a real KiCad demo board, run DRC in both side by side, then an agent makes one visible edit and undo reverts it. The agent runs with `kelvin mcp --attach` (see seo-aeo.md B6). Show the command.
2. T+0: X and Bilibili/YouTube Short with the clip. Caption states that it is a beta.
3. T+0 to T+6 h: send the same clip plus the demo board to the AI-and-PCB creators in section C, one personal message each.
4. T+1 day: a longer video that includes one thing the agent does badly. The audience for [Tech Dregs' "KiCad slop is now possible"](https://youtu.be/dMsB66FZjVk) will look for it anyway.
5. Risk: if the agent demo fails live for others, it becomes the story. Demo only edits you have repeated.

**Shape 3, "Keep KiCad, check with this" (utility first). Lowest hostility.**
1. Lead with `kelvin` accepting the `kicad-cli` command line ([README](../../README.md#agents)): DRC, ERC and exports in CI, faster. Only publish if equality of outputs on the corpus is re-run for the release build.
2. T+0: a before/after CI job in a public repository anyone can fork.
3. Post where CI-for-hardware people are: KiCad forum Projects (other agent's file), Show HN with the CI angle, Hackaday tip.
4. Ask for one thing: "run it on your board and report a difference". Each report is a reply thread and a bug fix.
5. This shape does not ask anyone to trust an AI-built editor with their design, which matches "keep a copy of any design that matters".

# B. The whole world

Verdicts: **GO** (route exists, self-submission accepted or invited), **CAUTION** (conditions, or rules I could not read), **SKIP**. "Own words" means a person must write it; do not paste model or machine text.

## B1. China

| Community | Verdict | Self-submit | Language | Best format | Rule or evidence |
|---|---|---|---|---|---|
| 阮一峰 科技爱好者周刊 | **GO** | Yes, GitHub issue | Chinese preferred (English acceptance not verified) | Two lines and a screenshot | "[欢迎投稿文章/软件/资源，请提交 issue](https://github.com/ruanyf/weekly)" |
| HelloGitHub (monthly, 28th) | **GO** | Yes, [site or issue](https://github.com/521xueweihan/HelloGitHub/issues) | Chinese preferred | Repo link, one paragraph | [Periodical](https://hellogithub.com/periodical); route taken from a third-party description, check on site |
| GitHubDaily | **GO** | Yes, "[推荐或自荐项目](https://github.com/GitHubDaily/GitHubDaily/issues/new)" | Chinese | One-line description | [README](https://github.com/GitHubDaily/GitHubDaily) |
| V2EX 分享创造 | **CAUTION** | Yes | Chinese, own words | Short first-person post | "[请不要把 AI 生成的内容发送到这里](https://www.v2ex.com/about)". [Node](https://www.v2ex.com/go/create). A KiCad agent post in May [got 0 replies](https://www.v2ex.com/t/1215732) |
| linux.do | **CAUTION**, SKIP without a Chinese writer | Yes, weekly limit on promotion | Chinese, own words | Hand-written post | Search of the [guidelines](https://linux.do/guidelines) and [FAQ](https://linux.do/faq): promotion may not be AI-written or polished. The site refused my fetch, so read it yourself. Some pages carry text aimed at AI assistants asking them not to draft posts |
| Bilibili | **GO** for video | Yes | Chinese title and subtitles | 1 to 3 min screen demo | Not verified there (search refused). Chinese AI-PCB videos do draw viewers on YouTube: [67K](https://youtu.be/NTTStsE3I_c), [41K](https://youtu.be/-nUSKF3ez4M) |
| 电子发烧友 elecfans, KiCad forum | **CAUTION** | Presumably | Chinese | Forum thread | [Listed by KiCad as the Chinese forum](https://www.kicad.org/community/forums/). Rules not read |
| EEWorld, 面包板 | **CAUTION** | Unknown | Chinese | Forum thread | Rules not found |
| 嘉立创 [立创开源硬件平台](https://oshwhub.com/) | **SKIP** for the tool | Hardware projects | Chinese | none | It hosts hardware projects around JLC's own EDA; no tool route found |
| 掘金 Juejin | **CAUTION**, low | Yes | Chinese | Technical article | KiCad posts sit at hundreds to a few thousand views ([example](https://juejin.cn/post/7127057683894501413)) |
| 知乎 Zhihu | **CAUTION** | Yes | Chinese | Long answer | Rules and reach not verified |
| 少数派 sspai | **SKIP** unless a person writes a real article | Submission | Chinese | Article | [Fully AI-written submissions are returned](https://sspai.com/post/99838) |
| 微信公众号 | **CAUTION** | No cold route | Chinese | Let an account pick it up | Since March, accounts may not use AI or automation in place of a human author ([The Paper's report](https://m.thepaper.cn/newsDetail_forward_32934993); official text not read) |
| OSCHINA / Gitee | **CAUTION**, low | [Project add page](https://www.oschina.net/project/add) (login) | Chinese | Project entry | Submission rules not found |

## B2. Japan

| Community | Verdict | Self-submit | Language | Best format | Rule or evidence |
|---|---|---|---|---|---|
| GIGAZINE | **GO** | [Tip form](https://gigazine.net/news/contact3/) | Japanese; say it is machine translated if it is | Short facts and images | Form returned 403 to me today; route recorded on 14 November. Covered [Ladybird's Rust move](https://www.gigazine.net/gsc_news/en/20260224-ladybird-cpp-rust) |
| FabScene | **GO** | [Reader submission form](https://fabscene.com/about/) | Japanese | What it changes for makers | PCB stories do well on Hatena ([185 bookmarks](https://fabscene.com/new/special/pcb-manufacturing-democratization-history/)) |
| 窓の杜 (Impress) | **GO** | [Contact page](https://forest.watch.impress.co.jp/docs/info/contact.html) | Japanese | Free-software announcement | Ran a [Rust + GPUI app story, 217 bookmarks](https://forest.watch.impress.co.jp/docs/news/2147849.html) |
| Zenn | **CAUTION** | Yes | Japanese | Technical article, promotion only at the end | "[製品や採用の宣伝が主目的の投稿は避けてください](https://zenn.dev/guideline)"; AI allowed if checked. [Claude Code + KiCad, 26 likes](https://zenn.dev/yuta_enginner/articles/238c5292b5196a) |
| Qiita | **CAUTION** | Yes | Japanese | Same | [Guideline](https://help.qiita.com/ja/articles/qiita-community-guideline). KiCad tag is small ([246 items](https://qiita.com/tags/KiCad)) |
| Hatena Bookmark | **GO**, indirect | Others bookmark | any | A page worth saving | [Ghostty's site, 240 bookmarks](https://b.hatena.ne.jp/entry/s/ghostty.org/). Do not bookmark-farm |
| Publickey | **CAUTION** | comment@ (general), release@ (vendors) | Japanese | Short tip | [About page](https://www.publickey1.jp/about-us.html). Covered [Ghostty](https://www.publickey1.jp/blog/24/ghostty_1012.html) |
| elchika | **CAUTION** | Maker projects; [contact](https://elchika.com/contact/) | Japanese | A board you made with the tool | Rules not read |
| ProtoPedia | **SKIP** | Works gallery | Japanese | none | [Prototype showcase](https://protopedia.net/about), poor fit (rules not read) |
| X in Japanese | **CAUTION** | Yes | Japanese | Clip | Post only if someone can answer replies |

## B3. Korea, Taiwan, Hong Kong, India

| Community | Verdict | Self-submit | Language | Best format | Rule or evidence |
|---|---|---|---|---|---|
| GeekNews Show GN | **GO** | Yes, own work must use Show | Korean | Title "name - core function", factual | [Show rules](https://news.hada.io/blog/show), [guidelines](https://news.hada.io/guidelines): creator must answer; mass-produced unreviewed content is limited. GeekNews also summarizes HN stories ([Ghostty](https://news.hada.io/topic?id=18451)), so an HN win travels by itself |
| Clien | **SKIP** | No | Korean | none | Promotion goes to a board that only corporate members may post in ([board rule](https://www.clien.net/service/board/rule/10707409)) |
| OKKY, Naver cafés | **SKIP** | Membership | Korean | none | No rules or electronics fit verified |
| PTT Electronics | **CAUTION** | Yes, once | Traditional Chinese | One post | [Board rules](https://www.ptt.cc/bbs/Electronics/M.1299173213.A.09D.html): no unrelated ads, no repeat ad posts. Account barriers not verified |
| iThome (Taiwan) | **CAUTION** | Tip | Chinese | Short tip | Tip route not found |
| Taiwan YouTube | **GO** to pitch | n/a | Chinese | Clip | [DavidHuangLab KiCad + JLCPCB lesson, 262K](https://youtu.be/yPJ-4nEXykE) |
| Hong Kong forums | **SKIP** | | | | None verified |
| India: PCB Cupid community | **CAUTION** | Unknown | English | Community post | [Interview describing it](https://octopart.com/pulse/p/inside-indias-hardware-community) (January 2026). Rules not read |
| IndiaFOSS (talk) | **CAUTION**, later | CFP | English | Talk | A [KiCad workflow proposal](https://fossunited.org/c/indiafoss/2026/cfp/fn6lfnqdif) was filed for 2026 |
| IndiaHackerNews, LinkedIn habits, r/developersIndia | not verified | | English | | Reddit is the other agent's. I found no primary data for the other two |
| Hindi YouTube | **GO** to pitch | n/a | Hindi/English | Clip | [Claude + KiCad tutorial, 18K](https://youtu.be/5_32HxI3Q1w) |

## B4. Europe

| Community | Verdict | Self-submit | Language | Best format | Rule or evidence |
|---|---|---|---|---|---|
| heise online / c't / Make (DE) | **GO** | Tip: kontakt@heise.de ([contact](https://www.heise.de/kontakt/)); Make editor-in-chief address in the [imprint](https://www.heise.de/make/Impressum) | German best, English readable | Factual tip | Covered [Ladybird's AI port](https://heise.de/-11187278) |
| Golem (DE) | **GO** | redaktion@golem.de ([imprint](https://www.golem.de/sonstiges/impressum.html)) | German | Factual tip | Coverage of this category not verified |
| mikrocontroller.net, "Entwickeln mit KI" (DE) | **CAUTION** | Yes | German, own words | Technical thread, no ad tone | [Forum intro](https://www.mikrocontroller.net/topic/588177) (15 November) covers AI in PCB design and MCP. The site refused my fetch. Search notes from another of its forum areas say no advertising and no unchecked AI answers; the [terms](https://www.mikrocontroller.net/user/conditions) are unread. Has [strong sceptics](https://www.mikrocontroller.net/topic/579429) |
| LinuxFr dépêche (FR) | **CAUTION**, SKIP without a French writer | Yes, even without account | French, own words | Substantial news item | "[ne doit pas servir ... comme plate-forme publicitaire](https://linuxfr.org/regles_de_moderation)". Community is hostile to AI text ([77% voted no](https://linuxfr.org/sondages/faut-il-accepter-les-contenus-generes-par-ia-sur-linuxfr-org), [wiki on the dispute](https://linuxfr.org/wiki/accueil-mitige-des-contenus-rediges-par-ia)) |
| Korben (FR) | **GO** | [Contact form](https://korben.info/contact/) (refused my fetch) | French or English | Short, one visual | Covers [Zed](https://korben.info/en/zed-collaborative-editor-atom-creators.html) and [Ghostty](https://korben.info/en/ghostty-ultra-fast-native-terminal.html) |
| Journal du hacker (FR) | **CAUTION** | Invitation only | French | Link | [About](https://www.journalduhacker.net/about) |
| elektroda.pl (PL) | **CAUTION** | Yes | Polish | DIY or news thread | Publishes [AI-designs-PCB news](https://www.elektroda.pl/news/news4187247.html); [rules](https://www.elektroda.pl/rtvforum/faq.php) not read, a user claims AI text is banned |
| Wykop (PL) | **SKIP** | | Polish | | [Rules](https://wykop.pl/regulamin) not read; low fit |
| Italy: Mia Mamma Usa Linux | **CAUTION**, low | Proposals to workwithus@mmul.it | Italian | Article proposal | [Contact text](https://www.miamammausalinux.org/contatti/) (page answers 404 but shows the address) |
| Netherlands: Tweakers | **CAUTION** | Tip route not verified | Dutch | Tip | Site refuses automated access |
| Netherlands: Circuitsonline | **CAUTION** | Forum | Dutch | Thread | [Site](https://www.circuitsonline.net/), rules not read |
| Elektor (NL, DE, FR, EN) | **GO** | [Contact page](https://www.elektormagazine.com/pages/Contact-us) | English | Editorial tip | Electronics magazine with PCB readers |

## B5. Spanish, Portuguese, Russian, Turkish and others

| Community | Verdict | Self-submit | Language | Best format | Rule or evidence |
|---|---|---|---|---|---|
| Genbeta, Xataka (ES) | **GO** tip | [Form](https://www.genbeta.com/contacto), contacto@ ([Xataka](https://www.xataka.com/contacto)) | Spanish | Tip with one image | PCB coverage not verified |
| Hipertextual (ES) | **GO** tip, low | [Contact](https://hipertextual.com/contacto/) | Spanish | Tip | General tech |
| Menéame (ES) | **CAUTION**, low | Registered users | Spanish | Link | Spam not allowed ([FAQ](https://www.meneame.net/faq-es.php)) |
| Embarcados (BR) | **GO** | [Contact form](https://embarcados.com.br/contato/) | Portuguese | Article or tip | Ran a [local-LLM PCB design article](https://embarcados.com.br/llm-local-no-design-de-pcb-o-projeto-routeai/) |
| TabNews (BR) | **GO** | Yes, title starts "Pitch" | Portuguese | Short project post | [FAQ](https://www.tabnews.com.br/faq) |
| KiCad Brasil | **CAUTION** | Forum | Portuguese | Thread | [Listed by KiCad](https://www.kicad.org/community/forums/) |
| Diolinux (BR) | **GO** tip | "[Sugestões de pauta](https://diolinux.com.br/contato)" | Portuguese | Tip | Linux and open source |
| Habr (RU) | **SKIP** | Restricted | Russian | none | [Rules](https://habr.com/ru/docs/help/rules/) ban AI-generated or AI-edited text and limit ads. Habr writes about [KiCad 10](https://habr.com/ru/articles/1012982/) and [Ghostty](https://habr.com/ru/articles/870484/) on its own |
| OpenNET (RU) | **CAUTION** | [Add news](https://www.opennet.ru/add.shtml) | Russian, own words | Neutral news item | Rules not read |
| linux.org.ru | **CAUTION** | Registered users | Russian | News item | [Rules](https://www.linux.org.ru/help/rules.md) |
| DonanımHaber (TR) | **GO** tip, low | bulten@donanimhaber.com ([contact](https://www.donanimhaber.com/iletisim)) | Turkish | Press note | PCB coverage not verified |
| Arabic, Vietnamese, Indonesian | **SKIP** | | | | No community with a verified route or rule found ([KiCad lists none](https://www.kicad.org/community/forums/)). Revisit only if a native speaker offers |

## B6. Foreign tools that broke through

| Market | Example | Evidence |
|---|---|---|
| Japan | Ghostty, Zed, uv, Typst, Ladybird | [Ghostty site 240 bookmarks](https://b.hatena.ne.jp/entry/s/ghostty.org/); Zenn articles on [Zed, 284 likes](https://zenn.dev/smartcamp/articles/c421e752119cee), [uv, 412](https://zenn.dev/turing_motors/articles/594fbef42a36ee), [Typst, 180](https://zenn.dev/monaqa/articles/2023-04-19-typst-introduction); [Ladybird 145 bookmarks](https://www.publickey1.jp/blog/24/googlewebwebladybird_browser_initiativegithub.html) |
| Korea | Ghostty | Repeated GeekNews coverage: [1.0](https://news.hada.io/topic?id=18451), [interview](https://news.hada.io/topic?id=31294) |
| Germany | Ladybird, Flux.ai, DeepPCB | [heise](https://heise.de/-11187278); mikrocontroller.net news on [Flux.ai](https://www.mikrocontroller.net/news/flux-ai-kommunales-pcb-designsystem-mit-fortgeschrittener-ai) and [DeepPCB](https://www.mikrocontroller.net/news/deeppcb-ki-basierter-autorouter) |
| France | Zed, Ghostty | Korben, links above |
| Russia | Ghostty, KiCad, LibrePCB | [LibrePCB 1.3.0 on Habr](https://habr.com/ru/articles/894566/) |
| China, India, Spain, Poland, Turkey | not verified with numbers | |

**English or translation?** English works for GitHub-based lists and international editors. Korean, Japanese, Chinese, French, Russian and German community posts need the local language. Where a venue bans machine text, the choice is a human writer or nothing. For tips to editors where no ban was found, send English plus a short local summary marked as machine translated.

# C. Press, newsletters, podcasts, creators

## C1. Press, ranked

| # | Outlet | Published route | Angle that fits | Evidence they cover this |
|---|---|---|---|---|
| 1 | Hackaday | tips@hackaday.com or [form](https://hackaday.com/submit-a-tip/). "Don't send us press releases" | The engineering: how 855,000 lines were checked against KiCad. Personal note | [KiCad 8](https://hackaday.com/2024/02/26/kicad-8-makes-your-life-better-without-caveats/) |
| 2 | CNX Software | [Contact form](https://www.cnx-software.com/contact-us/); business enquiries not from free mail | Free tool that opens KiCad projects, three OSes | [KiCad 10](https://www.cnx-software.com/2026/03/22/kicad-10-release-dark-mode-graphical-drc-rule-editor-new-file-importers-and-more/) |
| 3 | Phoronix | news@phoronix.com ([contact](https://www.phoronix.com/contact), read via search) | Benchmarks with method; Linux build | [KiCad 9](https://www.phoronix.com/news/KiCad-9.0-Released) |
| 4 | Hackster.io | [Contact](https://www.hackster.io/contact); also post a project | Agent-designed board you built | [KiCad 10](https://www.hackster.io/news/what-s-new-in-kicad-10-63372efa034c) |
| 5 | heise / Golem | see B4 | KiCad port in Rust, GPL | [heise](https://heise.de/-11187278) |
| 6 | The Register | Email the relevant staffer ([list](https://www.theregister.com/Profile/contact)) | AI agents ported a large C++ suite: what held up | [Ladybird](https://www.theregister.com/2026/02/23/ladybird_goes_rusty/) |
| 7 | 9to5Linux | [Contact form](https://9to5linux.com/contact-us) | New Linux build | [KiCad 10](https://9to5linux.com/kicad-10-0-pcb-design-and-electronics-cad-software-released-as-a-major-update) |
| 8 | It's FOSS | [Contact](https://itsfoss.com/contact-us/) | Open-source PCB tool | [Ladybird](https://itsfoss.com/news/ladybird-web-browser-rustification/) |
| 9 | OMG! Ubuntu | [Tip page](https://www.omgubuntu.co.uk/tip), invites "a Linux app you'd love to see me cover" | Ubuntu install, screenshots | EDA coverage not verified |
| 10 | Tom's Hardware | tips@tomshardware.com ([about](https://www.tomshardware.com/reviews/about-us,4260.html)) | AI edits a real PCB | [AI-designed computer](https://www.tomshardware.com/tech-industry/artificial-intelligence/dual-pcb-linux-computer-with-843-components-designed-by-ai-boots-on-first-attempt-project-speedrun-was-made-in-just-one-week-and-required-less-than-40-hours-of-human-work) |
| 11 | All About Circuits | editorial@allaboutcircuits.com ([contact](https://www.allaboutcircuits.com/contact-us/)) | What it changes for a designer | Article coverage not verified; active [KiCad forum](https://forum.allaboutcircuits.com/threads/new-kicad-ver.205699/) |
| 12 | Electronics Weekly | editorial@ and products@electronicsweekly.com ([contact](https://www.electronicsweekly.com/contact-us/)) | Product note | [KiCad introduction, 2022](https://www.electronicsweekly.com/blogs/engineer-in-wonderland/nice-introduction-kicad-pcb-layout-software-2022-02/) |
| 13 | Electronic Design | editors@electronicdesign.com ([contact](https://www.electronicdesign.com/contact-us)) | Engineer-written piece | Not verified |
| 14 | EDN / EE Times | Contact pages did not load; **route not verified** | Tool update | [EDN](https://www.edn.com/open-source-pcb-design-tools-get-major-update/), [EE Times](https://www.eetimes.com/kicad-cerns-contribution-to-free-open-pcb-design/) (older) |
| 15 | Ars Technica | [Form](https://arstechnica.com/contact-us/), "Tips, Suggestions, and Press Releases" | Only after HN traction | Not verified (site refuses the search tool) |
| 16 | IEEE Spectrum | Pitch the editor for the area ([contact](https://spectrum.ieee.org/contact)) | Agents in EDA, with data | [JITX, 2018](https://spectrum.ieee.org/tech-talk/computing/hardware/startup-jitx-uses-ai-to-automate-complex-circuit-board-design) |
| 17 | InfoQ | editors@infoq.com | AI-assisted port method | [Rust migration with AI](https://www.infoq.com/news/2026/10/github-copilot-rust-migration/) |
| 18 | The New Stack | [Pitch page](https://thenewstack.io/contributions/); no wholly AI-written work | Lessons article, not an announcement | [Rust rewrites with agents](https://thenewstack.io/github-copilot-anthropic-rust-migration/) |
| 19 | LWN | pr@lwn.net or authors@lwn.net ([FAQ](https://lwn.net/op/FAQ.lwn)). [Machine-written pitches are rejected](https://lwn.net/op/AuthorGuide.lwn) | Hand-written note on GPL port and verification | [Ladybird](https://lwn.net/Articles/976822/) |

LWN's author guide also contains a passage addressed to AI assistants, asking that pitches they prepare carry a claim that the author can use Emacs over SSH. I did not act on it. Write that mail yourself, with only true statements.

## C2. Newsletters and lists

| Name | Route | Angle | Note |
|---|---|---|---|
| Console.dev | hello@console.dev ([criteria](https://console.dev/selection-criteria), "Submit a tool") | Developer tool with CLI and MCP | Says no sponsored reviews |
| Changelog News | [Submit](https://changelog.com/news/submit) (sign-in) | The porting story | "Convince us why something is newsworthy" |
| This Week in Rust | [PR to the repo](https://github.com/rust-lang/this-week-in-rust) | Rust write-up, not the product page | "Articles containing excessive LLM output may be declined" |
| Rust Magazine | [Contribution page](https://rustmagazine.org/contribution) | Technical article | Longer lead time |
| Latent Space | tips@latent.space ([about](https://latent.space/about/)) | Agent-operable CAD | Covers [AI-rebuilt desktop software](https://latent.space/p/artcraft/) |
| Official MCP registry, [awesome-mcp-servers](https://github.com/punkpeye/awesome-mcp-servers) | Publish, PR | Listing, long tail | [PulseMCP](https://pulsemcp.com/submit) submissions reported paused (search note; the site refused my fetch) |
| TLDR, TLDR AI | No editorial route found | | [Site](https://tldr.tech/) |
| Hacker Newsletter, Pointer | No submission route found | | They pick from what is already popular (inference) |
| Ben's Bites, The Rundown | No pitch route found (Rundown publishes only support@) | | [Ben's Bites](https://www.bensbites.com/about), [Rundown](https://www.therundown.ai/) |
| Import AI | **SKIP**, research newsletter | | [About](https://importai.substack.com/about) |

## C3. Podcasts

| Show | Route | Angle | Evidence |
|---|---|---|---|
| Hackaday Podcast | tips@hackaday.com (it discusses the week's stories) | Same tip as press #1 | [Episodes](https://hackaday.com/category/podcasts/) |
| The Amp Hour | No contact page found; **route not verified** | Guest: porting an EDA suite | [KiCad episodes](https://theamphour.com/tag/kicad/) |
| Embedded.fm | [Contact form](https://embedded.fm/contact), "suggest topics" | Verification of AI-written engineering tools | KiCad episode not verified |
| Rustacean Station | hello@rustacean-station.org ([repo](https://github.com/rustacean-station/rustacean-station.org)) | The Rust side: wgpu, 855k lines | [Site](https://rustacean-station.org/) |
| Changelog | [Request an episode](https://changelog.com/request) | Port story | After traction |

## C4. YouTube creators

Subscriber and view counts read today. Contacts are only those printed in the channel description; "none printed" means do not hunt for one. Several printed addresses are labelled for business or sponsorship: say in the first line that it is not a paid offer.

**Best fit (recent AI or PCB-tool videos), pitch these first**

| Creator | Subscribers | Last comparable video, views, date | Published route | Angle |
|---|---|---|---|---|
| Andreas Spiess | 530K | [AI does everything, ESP32](https://youtu.be/HmNyyT2poF8), 204K, 11 Oct | none printed | Agent works on the board too |
| How To Electronics | 110K | [Human vs AI PCB design](https://youtu.be/a58CnEQxctQ), 252K, 22 Nov | none printed ("contact us" on channel) | Same board, human and agent |
| ICHIKEN (JA) | 523K | [AI designed my board in 2 hours](https://youtu.be/qks8GUd94eM), 120K, 23 Jul | none printed | Japanese clip |
| Robert Feranec | 264K | [How professionals use KiCad](https://youtu.be/W-9w_EDOKKA), 90K, 17 Nov; [AI layout](https://youtu.be/aXjcSAsHkRQ), 25K, 21 May | business@fedevel.com | Large-board speed |
| Tech Dregs | 19.9K | [KiCad slop is now possible](https://youtu.be/dMsB66FZjVk), 63K, 11 Sep | none printed | Invite a hard test |
| atomic14 | 56.8K | [I asked AI to design 12 ESP32 boards](https://youtu.be/gt-0t01COPw), 20K, 3 Aug | chris+youtube@cmgresearch.com | Agent edits you can undo |
| Bastian Hildner (DE) | 2.9K | [KiCad + Fusion with Opus 5.5](https://youtu.be/_lK9B8GMbcU), 184K, 9 Oct | contact@xhbtec.de | German demo |
| PoleZero | 38.9K | [Hardware design with GPT-6](https://youtu.be/WF07pZi8Nrc), 966K, 27 Sep | none printed | Agent plus real EDA |
| GoFly (ZH) | 3.6K | [AI designs an F405 flight controller](https://youtu.be/NTTStsE3I_c), 67K, 6 Sep | none printed | Chinese MCP demo |
| EEVblog | 1.01M | [$175/hr to eliminate your PCB job](https://youtu.be/dgVYNaHekgs), 195K, 25 Sep | eevblog+business@ is for advertising; use the [KiCad forum section](https://www.eevblog.com/forum/kicad/) instead | Expect scepticism |

**Hardware and EDA, slower or weaker fit**

| Creator | Subscribers | Last comparable video, views, date | Published route |
|---|---|---|---|
| Phil's Lab | 250K | [KiCad 9 tutorial, part 2](https://youtu.be/igQWdVGZGpI), 117K, Nov 2025 | [phils-lab.net](https://www.phils-lab.net) |
| GreatScott! | 2.18M | [Can my DIY AI beat a flagship AI?](https://youtu.be/uDfdo2zfs88), 379K, 27 Sep | none printed |
| Predictable Designs | 101K | [9 things to check before ordering a PCB](https://youtu.be/5efGVI7IusE), 29K, 15 Oct | none printed |
| DigiKey | 228K | [KiCad 9 part 6](https://youtu.be/zdieFtrvjew), 47K, about a year ago | vendor channel |
| Stephen Hawes | 69K | [Prototype PCBs faster than 3D prints](https://youtu.be/wAiGCyZZq6w), 810K, about a year ago | none printed |
| Zack Freedman | 686K | [PCBs in two hours?](https://youtu.be/Hm_JrACrmVs), 312K, years old | none printed. **Low fit** |
| Unexpected Maker | 25.8K | none in recent uploads | none printed. **Low fit** |
| Shawn Hymel | 18K | none; last upload April | **Low fit** |
| haus:automation (DE) | 138K | [KiCad basics](https://youtu.be/BLYZ7ueZNqA), 301K, 2019 | youtube@haus-automatisierung.com (no support) |
| DavidHuangLab (ZH-TW) | 137K | [PCB lesson](https://youtu.be/yPJ-4nEXykE), 262K, 2022 | none printed |
| KiCad 中文学院 (ZH) | 9.5K | [KiCad basics 2025](https://youtu.be/IyuA1GlieC8), 11K | none printed |
| せでぃあブログ (JA) | 2.0K | [KiCad how-to](https://youtu.be/OWHsp5ImU4I), 30K, Mar 2025 | [cediablog.com](https://cediablog.com) |
| DIY Hideout (EN, dubbed) | 24K | [KiCad for beginners](https://youtu.be/d9_-lQq8ShE), 485K | website or Instagram, as printed |
| sm Tronics (HI) | 1.9K | [KiCad 9 in Hindi](https://youtu.be/m0mgRtaV0Gg), 34K | edtechsm@gmail.com |

**Rust and AI-agent channels** (they find stories themselves; none prints a pitch address)

| Creator | Subscribers | Last comparable video, views, date | Angle that would draw them |
|---|---|---|---|
| Fireship | 4.35M | [PHP rebuilt in Rust](https://youtu.be/ICptdNWO4S0), 716K, 7 Dec | "855,000 lines of KiCad, ported by agents" |
| ThePrimeagen | 1.17M | [The Great Bun Rewrite](https://youtu.be/NgUNjjV_AkY), 306K, 15 Jul | How the port is verified |
| Theo | 588K | [Rewrite TypeScript in Rust for $420k](https://youtu.be/ND_kRgU_WlY), 205K, 10 Oct | Cost and method, only with real figures |
| Matt Pocock | 469K | [Multi-repo agent setup](https://youtu.be/hWe-j78vNpc), 387K, 12 Nov | Weak fit |
| No Boilerplate | 291K | [My 2026 Rust toolkit](https://youtu.be/jlWnoRsGJNQ), 64K, 25 Aug | Weak fit |
| Let's Get Rusty | 179K | [Can agents write idiomatic Rust?](https://youtu.be/n83pvFuZ5fo), 39K, 19 Oct | The code itself, open to criticism |

# If we only do ten things

Ranked by expected reach per hour of work. The reach estimates are my judgment, not measurements.

| # | Do this | Hours | Why it ranks here |
|---|---|---|---|
| 1 | Fix credit to KiCad's authors, and the three disputed claims | 2 to 3 | Protects every other item. One licence thread would own the launch |
| 2 | Show HN in plain words (KiCad, one re-measured number, same files) and stay for 3 hours | 4 | Largest single channel; GeekNews, newsletters and editors read it |
| 3 | One Hackaday tip, personal, about the engineering | 0.3 | One mail reaches the site and its podcast |
| 4 | Record one real 30 to 45 s capture: side-by-side DRC, one agent edit, one undo | 3 | Every item below reuses it |
| 5 | Send the clip to the ten best-fit creators, one personal message each where a route is printed | 2 | AI-plus-PCB videos are drawing 20K to 966K now |
| 6 | Tips batch: CNX, Phoronix, 9to5Linux, It's FOSS, OMG! Ubuntu, Hackster, The Register, Tom's | 1.5 | Eight outlets from one fact sheet; each needs its own first line |
| 7 | Lists and newsletters: Console.dev, Changelog News, MCP registry, awesome-mcp-servers, 阮一峰, HelloGitHub, GitHubDaily | 1.5 | Cheap, long tail, self-submission invited |
| 8 | Japan tips: GIGAZINE, 窓の杜, FabScene | 1 | Open tip forms; Rust and PCB stories get bookmarked there |
| 9 | Germany: heise, Golem, Make | 0.7 | Large engineering audience; mikrocontroller.net only with a German speaker who can answer |
| 10 | GeekNews Show GN | 0.5 | Self-submission is the intended route |

Not on the list on purpose: Habr (bans AI-edited text), Clien (promotion is for corporate members), and V2EX, linux.do and LinuxFr unless someone writes in the language by hand.

## Not verified, check before relying

- 24-hour scores (only final scores exist here), X amplification for most launches, original Blender MCP launch post.
- Rules of: linux.do, mikrocontroller.net, elektroda.pl, Wykop, Tweakers, OpenNET, elecfans, EEWorld, Zhihu, WeChat, PCB Cupid. Several refused automated access.
- Contact routes marked "not verified" above. Search-derived routes (Phoronix address, HelloGitHub method, PulseMCP pause) need one look at the page.
- Subscriber counts and addresses change; re-read the page on the day you write.
- 23 links answered my plain fetch with 403 or no response (mikrocontroller.net, Phoronix, 9to5Linux, Korben, linux.do, elektroda and others). Their content here comes from search results or earlier research; open each by hand.
