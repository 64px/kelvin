

# r/ClaudeAI | score 735 | ratio 0.96 | 71 comments | 2026-12-18T13:04:01.000Z
## Vibe hardware is real: I ported all of KiCad to Rust. 21x faster DRC, built-in autorouter, and Claude edits live (56% more token efficient).

Designing real PCBs with Claude in KiCad hits a wall fast: six separate windows, slow checks, only manual push-and-shove routing, and Claude burning huge token budgets editing raw files blind.

So I built **Kelvin**, a free, open-source PCB design tool for Windows, macOS, and Linux. Open any KiCad project off disk and save normal KiCad files back (zero lock-in). All six editors (board, schematic, 3D, Gerber, footprint, symbol) sit as tabs in one GPU window (`wgpu`, 0.515 ms median CPU frame on M4 Mac mini), plus 11 importers (Altium, Eagle, EasyEDA, LTspice) and `kelvin pcb fab` for JLCPCB, PCBWay, and OSH Park zips.

# Live hardware editing with Claude (3.2x cheaper, 4x faster)

Hit **Cmd+J** in Kelvin (or `kelvin mcp --attach` from Claude Code / Desktop) to edit the open board live. Every change previews on your copper with the DRC diff so you accept or reject it, and one undo takes it back.

Instead of 686 CAD tools flooding context, the default MCP server exposes **4 tools** (`open`, `search`, `do`, `render`) plus zoomed PNG crops (`look: "R1"`) so Claude sees what it placed. Across 8 blind paired PCB tasks with Claude Sonnet 5.5 (8/8 passed on both):

|8 blind PCB tasks|KiCad 10|Kelvin|Gain|
|:-|:-|:-|:-|
|Total tokens|2.33M|**1.02M**|**56.3% fewer**|
|Billed API cost|$2.12|**$0.67**|**3.2x cheaper**|
|Total wall time|13m 23s|**3m 19s**|**4.0x faster**|
|Hardest board|22 turns, 6 err (926k)|**9 turns, 0 err (131k)**|**7x fewer**|

# Speed &amp; memory vs KiCad 10

On KiCad's demo boards (i9-13900K, Windows, median of 3 runs), Kelvin won **all 138 jobs timed** (9.3x faster median, 81% less peak RAM, closest race 2.3x):

|Job (demo boards)|KiCad 10|Kelvin|Gain|
|:-|:-|:-|:-|
|Jetson Thor DRC|29.0 s|**1.39 s**|**21x faster**|
|Jetson Thor ERC|5.83 s|**0.32 s**|**18x faster**|
|VME-Wren DRC + refill|2m 16s|**8.34 s**|**16x faster**|
|Jetson Gerbers|11.6 s|**0.91 s**|**13x faster**|
|Jetson IPC-2581|600 s timeout|**2.98 s**|**finished**|
|Open-board RAM|587 MB|**242 MB**|**59% less**|

# Built-in native autorouter

KiCad only ships manual push-and-shove routing (autorouting means exporting DSN files to Java Freerouting). Kelvin keeps push-and-shove *and* adds a **native Rust autorouter**: run it in the background on selected nets or 2-layer boards, preview the copper, keep only the nets you want without touching existing tracks, and undo in one click. Checks clearances, widths, lengths, and diff-pair spacing (dense BGA escapes stay on push-and-shove).

# How Claude helped build it

Over the past month I ran multiple Claude Sonnet 5.5 agents across isolated worktrees (\~946k lines of Rust, 13,886 commits) with an orchestrator merging branches. 

Free &amp; open source under GPL-3.0 (early beta, solo maintainer)

* **Website:** [trykelvin.app](https://trykelvin.app)
* **Source:** [github.com/hridaya423/kelvin](https://github.com/hridaya423/kelvin)

### Top comments
- [1] u/ClaudeAI-mod-bot: **TL;DR of the discussion generated automatically after 50 comments.** Okay, let's get the lay of the land. **The consensus is clear: everyone's jaw is on the floor.** The community is overwhelmingly impressed with OP's new tool, Kelvin, praising its insane speed, integrated workflow, and the sheer audacity of taking on KiCad. *   **The "Rewrite it in Rust" Debate:** One user brought up the "epidemic" of Rust rewrites and worried about the project's longevity with a solo dev. OP (u/Puzzled-Stick
- [45] u/New_Jaguar_9104: What did you use to make the video? 
- [34] u/sharovcom: An interesting project. There’s a bit of an epidemic lately, everyone’s rewriting everything in Rust. But this project is still too raw. KiCad is also free, but it has a community and a development team. Here, the only contributors are the author and Claude. Once the author gets tired of vibecoding, there’s a chance the project will be forgotten. Nevertheless, I will follow the development of the project with interest.
- [8] u/codescapes: 'AI hardware design' is going to pick up big time. Hardware is heavily developed in software, it's not like people are out there crafting PCBs by hand or drawing up board diagrams on chalkboards. I am actually more enthused about it that software because hardware design has historically had a much higher barrier to entry and doing it well is *hard*. We'll no doubt go through a period of some total shit getting built but things will be better out the other side.
- [9] u/cybernagl: Awesome!
- [8] u/madkoding: Does check rules, factories config like jlc? Generate gerbers bom cpl? 
- [6] u/portus387: Layouting a PCB is something that I want an AI to do for me like I want a robot to do sex for me! It’s a job I love to do. But first of all, let me congratulate you on making a good looking App that might make me leave Altium for it! I’m going to try!
- [3] u/Megalomidiac: Holy sh..
- [3] u/frknbls: Wow look amazing
- [3] u/bloodystriker: Just in time for my first PCB project, thanks. 
- [3] u/ChoiceHelicopter2735: I haven’t used KiCad in a decade. The worst part of the experience was finding the parts in the library or creating them when I couldn’t find them. I see that this has improved since then in native kicad. I very much wished for part manufacturers to publish reference design “modules” that brought along all of the recommended support parts that you could directly import into your board as a starting point. Some chips need several variants. Does Kelvin and/or AI help there?  Letting it read the mf
- [2] u/HabenochWurstimAuto: I understand nothing but the video looks dope.
- [2] u/THEarmpit: Neat stuff thanks for sharing. I've been working on a board and just had Claude swap the workflow over to your kelvin utility and do some intentional sabotage of my board to test if kelvin could find and correct it and Claude literally was astonished at the speed differences, with 100% sabotage detection rate.
- [2] u/Dwengo: Yo this is mad
- [2] u/mohdshayan: The 4 tools instead of 686 is the part more MCP servers should copy. A huge tool list eats context before the model has done anything, and a small open, search, do, render surface plus a picture to check its own work is pretty much how a person uses the app anyway. Curious how you handle a "do" call that's ambiguous, does it ask back or just pick the closest match?
- [2] u/_le_slap: Lemme bookmark this as yet another skill I need to learn to build cool shit
- [2] u/r00x: Ahh, I've been waiting for something like this. Claude struggles with KiCad a bit, particularly routing.
- [2] u/_tzar: Sounds incredible, I'll give it a try next time I work on a pcb. I previously was just getting it to edit the files directly and reloading the project which worked quite well actually, no MCP needed. This looks super slick though! Is there an easy way to search, filter and import components from JLCPCB/EasyEDA? I imagine using existing kicad plugins wouldn't be feasible
- [1] u/No_Issue_4425: Did you try to get into the artcraft movement? They have big momentum and it would be a nice addition to their ecosystem?
- [1] u/[deleted]: [deleted]
- [1] u/FBIFreezeNow: I just came
- [1] u/oo7reportingforduty: Unrelated but, why does the website feel choppy ?
- [1] u/Individual_Big873: KiCad still sends you to a Java app to autoroute, and you built a native one as a side quest.


# r/ClaudeCode | score 533 | ratio 0.96 | 76 comments | 2026-12-17T23:02:10.000Z
## Vibe hardware is real now: I ported all of KiCad 10 to Rust. 21x faster DRC, 56% more token efficient and more!

Trying to design a real circuit board with Claude in KiCad is  painful. KiCad splits everything across six windows, DRC stalls for half a minute on dense boards, and Claude burns through a mountain of tokens wrestling with raw board files blind.

So I built **Kelvin**, a completely free, open-source Rust port of KiCad for Windows, macOS, and Linux. You open any normal KiCad 10 project straight off disk and save normal KiCad files right back (zero lock-in, switch back to KiCad anytime), except all six views (board, schematic, 3D, Gerber, footprint, symbol) live as tabs inside one GPU window (`wgpu`, 0.515 ms median CPU frame on an M4 Mac mini). It also imports Altium, Eagle, EasyEDA, LTspice, and 7 other formats.

# The speed difference

On KiCad's own demo boards (i9-13900K, Windows, median of 3 runs after warm-up), Kelvin beat KiCad 10.0.8 on **all 138 jobs timed** (9.3x faster at the median, 81% less peak RAM, closest race still 2.3x faster):

|Job (KiCad demo boards)|KiCad 10|Kelvin|Difference|
|:-|:-|:-|:-|
|Jetson AGX Thor DRC|29.0 s|**1.39 s**|**21x faster**|
|Jetson AGX Thor ERC|5.83 s|**0.32 s**|**18x faster**|
|VME-Wren DRC + zone refill|2m 16s|**8.34 s**|**16x faster**|
|Jetson AGX Thor board load|5.36 s|**0.37 s**|**15x faster**|
|Jetson AGX Thor Gerber export|11.6 s|**0.91 s**|**13x faster**|
|Jetson IPC-2581 export|600 s timeout|**2.98 s**|**finished**|
|Open-board idle RAM (Jetson)|587 MB|**242 MB**|**59% less RAM**|

# Live vibe hardware with Claude

* **Hit Cmd+J (or run** `kelvin mcp --attach`) on any open board to connect Claude Code or Claude Desktop.
* **No blind edits on copper.** Every proposed change previews directly on your board along with the DRC diff. You click accept or reject, and one undo takes it back.
* **56.3% fewer tokens than KiCad.** Instead of dumping 686 CAD tools into context, the built-in MCP server exposes 4 tools (`open`, `search`, `do`, `render`) so Claude can inspect nets, batch edits, check DRC, and grab zoomed PNG crops of specific parts (`look: "R1"`). In a blind 8-task paired test with Claude Sonnet 5.5, both tools passed all 8 PCB tasks and Kelvin used **56.3% fewer tokens total** (1.02M vs 2.33M; one board design dropped from **926k tokens to 131k**, though KiCad used slightly fewer tokens on the two smallest setup/check tasks).

# How Claude helped build it

Over the past month I ran sonnet 5.5 subagents under a opus 5.5 orchestrator across worktrees (\~946k lines of Rust, 13,886 commits), No agent was allowed to judge its own code: KiCad 10.0.8 graded every commit. 767 KiCad 10 corpus files load and re-save byte-identical, and every Gerber, drill, DRC, and ERC is diffed against `kicad-cli`.

Completely free to download and try (GPL-3.0, early beta, solo maintainer)

[https://trykelvin.app](https://trykelvin.app)

[https://github.com/hridaya423/kelvin](https://github.com/hridaya423/kelvin)

### Top comments
- [1] u/AutoModerator: Hey! Thanks for posting to r/ClaudeCode  While participating in this thread, please follow our [community rules](https://www.reddit.com/r/ClaudeCode/about/rules). Keep discussions constructive. Attack the idea, not the person. ## For help, project discussions, tips, and general chat, join the [ClaudeCode Discord](https://discord.gg/4QbtMRErUc). *I am a bot, and this action was performed automatically. Please [contact the moderators of this subreddit](/message/compose/?to=/r/ClaudeCode) if you ha
- [52] u/mukeshkbj: sick video &amp; website!
- [8] u/yyzzoo: trimming 686 mcp tools down to 4 makes so much sense, huge tool lists burn through your context window before anything useful even happens
- [8] u/portugese_fruit: Did you do this all in one $200 plan? This looks awesome.
- [7] u/maxscipio: time for some silicon software!
- [4] u/Snoo_27681: Super cool! I'd be curious what the kicad community has to say about this. Seems like you did some good testing, but as someone who uses Kicad professionally I'm curious if thats enough to make me feel secure enough to trust a new tool. Also good work with the MCP, best to limit tokens.  I'd be curious what other optimizations you could do for agents that kicad doesn't do or it does slowly. Great work!
- [4] u/cl0udminer: That video is rad! 
- [4] u/fali12: Dope. I see a lot of shit on this sub,  but this one sticks out.  I know nothing about circuitry but it's really cool, I wish I knew more about it and how I could use it.
- [2] u/peculiar-ragdoll: nice, good job
- [3] u/Explor3Universe: Even throwing out the 926k run, I get 1.404M vs 889k across the other seven tasks. That's still a 37% reduction. What on earth happened on that one board?
- [3] u/NumerousMatter3985: very cool video 
- [3] u/sugarfreecaffeine: Nice!!! Pairing this with text to cad!!
- [3] u/Kemerd: I need to put this in https://nihil.sh lmao 
- [2] u/zatruc: Yes, design is superb, but how will vibe hardware be physically be made? I can't imagine a 3d printer doing this. 
- [2] u/macclary: I’m gobsmacked! This sounds amazing, I’ll definitely try it on my next board!! 😃😃😃
- [2] u/AshuraBaron: Perfect trailer. Don't show the product, just talk about and show pretty graphics. 
- [2] u/Slow-Oil1316: Really impressive benchmark table — beating KiCad on all 138 jobs and the 21x DRC on Jetson is a strong result. For anyone wiring an agent into this, the "no blind edits on copper" part is the headline: showing the DRC diff next to a proposed change and requiring accept/reject is exactly the guardrail most vibe-hardware demos are missing. Two things I'd be curious about: 1) How complete is DRC/ERC parity? Does Kelvin honor custom DRCRULES files (differential pairs, length tuning, courtyard/edge 
- [2] u/spiritualManager5: Impressive. But i think its enough to claim that youre Software is faster overall instead of putting every detail number on the Homepage 
- [2] u/jangwao: Right now I'm in Shenzhen and been through KiCad and looking to speed up PCB design, thanks will give it shot next week!
- [2] u/[deleted]: [deleted]
- [2] u/Cultural_Leek_3759: Nice. Will it be maintained in a month when you lost interest?


# r/PCB | score 0 | ratio 0.27 | 11 comments | 2026-12-18T17:43:24.000Z
## I built a free PCB editor that opens your KiCad 10 projects. Board, schematic and 3D in one window, live length tuning, and it saves straight back to KiCad

I got tired of six separate KiCad windows, waiting on DRC, and exporting DSN files to an outside Java tool just to autoroute. So I spent the last month building **Kelvin**: a free, open source alternative to KiCad, rewritten in Rust.

**It opens your .kicad\_pro / .kicad\_pcb straight off disk and saves normal KiCad files back.** No import, no export. Go back to KiCad whenever you want.

# Speed

Same machine (i9-13900K), KiCad 10.0.8 vs Kelvin, KiCad's own demo boards, median of 3 runs:

|Job|KiCad 10.0.8|Kelvin|
|:-|:-|:-|
|Jetson AGX Thor DRC|29.0 s|**1.39 s**|21x|
|VME-Wren DRC + zone refill|2 min 16 s|**8.3 s**|16x|
|Jetson board load|5.36 s|**0.37 s**|15x|
|Jetson Gerber export|11.6 s|**0.91 s**|13x|
|Jetson IPC-2581 export|timed out at 10 min|**2.98 s**|finished lol|
|RAM with Jetson open|587 MB|**242 MB**|59% less|

Faster on **138 of 138** timings. Median job **9.3x faster** with **81% less peak RAM**. Full table and the exact commands are in the repo, run them on your own boards.

# Autorouter, built in

No DSN round trip, no plugin.

* Route the whole board, a selection, or just the nets you pick. It runs in the background while you keep working.
* Diff pairs go first, then nets with length rules. It adds KiCad's own length-tuning meanders and checks clearance, length and skew **before** it shows you anything.
* You get a preview. Tick the nets you like, hit **Keep**, and one undo takes it all back. **Discard** leaves the board alone.
* Honest scope: it's great on small and medium 2-layer boards. It won't plan BGA escapes, so dense multilayer is still your job.

# Better UX :)

* **One window.** Board, schematic and 3D are tabs. Split it and selection cross-probes both ways (shot 2).
* **Cmd+K runs anything.** Every command by name, with its shortcut next to it (shot 4).
* **Checks live on the right.** Click a violation and it zooms straight to it (shot 3).
* **Numbers on the copper.** Length and target update on the track while you drag a meander (shot 5).
* **Bring your old boards.** Imports Altium, Eagle, EasyEDA, PADS, CADSTAR and 6 more. Fab bundles for JLCPCB, PCBWay and OSH Park.

# 

Early beta, and a 15 year old maintainer :)

Windows and Linux builds are unsigned.

Shots are KiCad's PIC programmer demo by Jean-Pierre Charras.

**Download:** [https://trykelvin.app](https://trykelvin.app)

**Source + full benchmark:** [https://github.com/hridaya423/kelvin](https://github.com/hridaya423/kelvin)

Got a messy KiCad 10 board? Try it on a copy and tell me where it differs from KiCad. That's the most useful thing you can do for it right now.

### Top comments
- [15] u/ub0baa: Yet another xkcd 927 instead of contributing to actual kicad
- [4] u/Mother_Equipment_195: Stop software slop
- [1] u/TallMasterShifu: Kicad is painfully slow
- [1] u/Nash_Voge: saving straight back to normal kicad files is what makes this usable. no lock-in means i can bail whenever it annoys me
