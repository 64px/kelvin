# r/SideProject (Day 2: Sunday 2026-12-20, 18:00 UTC)

- **Target slot:** Sunday 2026-12-20, 18:00 UTC (1:00 PM EST / 10:00 AM PST), 3 hours after `r/singularity`.
- **Flair:** None required (all top 20 posts of the month have no flair).
- **Post type:** **Native video upload ONLY** (`r/SideProject` disables image posts; 19 of the top 20 posts of the month are native video).
- **Voice check:** `r/SideProject` hits 98% to 99% upvote ratios for humble, plain-English human stories ("I got tired of X, so I built Y"), clean demos, zero subscriptions, and candid "what was harder than expected" notes. Zero AI hype or corporate marketing language.

---

## 1. Title Options (Ranked)

1. **`I got tired of juggling six windows and waiting 30s on DRC to design circuit boards, so I ported KiCad to Rust (free, open source)`**
   - *Why #1:* Matches the exact winning title DNA of `r/SideProject` (*"I got tired of keyframing phone mockups..."* [2,298], *"I made a visual Browser because I got sick of tabs"* [1,140], *"I got tired of staring at identical yellow folders..."* [535]). Immediately relatable even to people who have only touched KiCad once.
2. **`Kelvin - I ported all of KiCad 10 (PCB design) to Rust so everything lives in one GPU window, with a built-in autorouter and zero file lock-in`**
   - *Why #2:* Use this if the `r/SideProject` submit box enforces the `[Project name] - [Short description]` template on posting day.
3. **`I built a free Rust PCB editor that opens your KiCad 10 projects in one GPU window, runs DRC up to 21x faster, and saves straight back to KiCad`**
   - *Why #3:* Clear and direct, slightly more spec-heavy than #1's personal itch hook.

---

## 2. Media to Attach (Native Video Required!)

**Upload Clip 1 (25 to 30 seconds, native video, 60 fps, silent-friendly):**
Same crisp real-app demo recorded Saturday night (zero logo intro, starts directly on the board on frame 0):
1. **0:00 to 0:05:** Open Kelvin on `pic_programmer` or Jetson Thor, smooth pan and zoom on the light porcelain canvas.
2. **0:05 to 0:11:** Run DRC in the right-hand Checks panel, click a violation, camera zooms straight to the broken trace.
3. **0:11 to 0:17:** Split view (Schematic + Board side by side), click `U3` to show bidirectional cross-probing, then `Cmd+K` -> `tune` to drag a length-tuning meander with live mm readout.
4. **0:17 to 0:22:** Click the **3D** tab and orbit the assembled board inside the same window.
5. **0:22 to 0:28:** Press `Cmd+J`, show an agent edit previewing on the copper with Accept/Reject, click Accept, then `Cmd+Z` to show instant undo.

*(Important: Do NOT use `kelvin-intro.mp4` alone on `r/SideProject`. Every single 1K+ winner here shows the real product working immediately in the video.)*

---

## 3. Post Body (Ready to Paste)

```markdown
Hey r/SideProject,

I just put out the beta of **Kelvin**, a free open-source (GPL-3.0) PCB design app in Rust for macOS, Windows, and Linux.

I built it because designing circuit boards in KiCad always hit three annoyances for me: juggling six separate windows, waiting half a minute for DRC on dense boards, and exporting DSN files to an old Java app just to autoroute.

Kelvin opens your normal KiCad 10 `.kicad_pro` / `.kicad_pcb` files straight off disk and saves normal KiCad files back, so there's zero lock-in. All six views (board, schematic, 3D, Gerber, footprint, symbol) sit as tabs in one `wgpu` GPU window (`0.515 ms` median pan/zoom CPU frame on an M4 Mac mini), with split-view cross-probing, `Cmd+K` search, live length tuning on copper, a built-in Rust autorouter (great on small/medium 2-layer boards; dense BGA escapes stay manual), 11 importers (Altium, Eagle, EasyEDA, LTspice, etc.), and `kelvin pcb fab` for JLCPCB / PCBWay / OSH Park zips.

Across 138 CLI and phase timings on KiCad's demo boards (i9-13900K, Windows), Kelvin finished faster on all 138 (9.3x faster median, 81% less peak RAM; Jetson Thor DRC dropped `29.0 s` -> `1.39 s`, idle RAM `587 MB` -> `242 MB`). You can also press `Cmd+J` to preview undoable edits from Claude Code, Codex, or Cursor over a 4-tool MCP (saved 56.3% tokens in an 8-task file-mode test, live editing getting a big pass in 0.2.1), or run it 100% offline with zero AI.

Full transparency: I built the ~946k lines over 31 days using up to 15 parallel AI agents (mostly Claude Sonnet 5.5 lanes, Fable/Opus orchestrating, Gemini Neon on audits/copy, Muse Ember on cleanup) with a local KiCad 10.0.8 oracle checking 767 byte-identical corpus files so nothing drifted silently.

100% free GPL-3.0, zero telemetry, independent port crediting KiCad's 30+ years of contributors. macOS Apple Silicon DMG is Apple-notarized; Windows and Linux builds are unsigned (SmartScreen warns once). Early beta, solo maintainer, so test on a copy of your board and double-check DRC in KiCad before fab.

Downloads: [https://trykelvin.app](https://trykelvin.app)
GitHub: [https://github.com/hridaya423/kelvin](https://github.com/hridaya423/kelvin)

Would genuinely love honest feedback on what feels rough or missing!
```

---

## 4. First Comment (Post Immediately After Submitting)

```markdown
Quick note on the video: the board shown is KiCad's open-source `pic_programmer` demo (by Jean-Pierre Charras), which ships bundled inside Kelvin so you can poke around right after opening the app without digging up your own project first.

Also, if you're on Arch Linux, someone already packaged `kelvin-bin` on the AUR. Happy to answer any questions on the Rust/wgpu setup, the KiCad compatibility layer, or how the beta holds up on your boards.
```

---

## 5. Reply Bank (6 Most Likely Comments on `r/SideProject`)

### 1. "Wait, you ported 946k lines of KiCad in ONE month? How is that even possible?"
> definitely didn't type 946k lines by hand! i ran up to 15 parallel AI coding agents on isolated git worktrees (mostly Claude Sonnet 5.5, with Fable/Opus orchestrating and merging, Gemini Neon on audits/copy, Muse Ember on cleanup) and used our local `kicad-cli` 10.0.8 oracle harness so 767 KiCad files round-trip byte-identical and exports match KiCad. still plenty of early-beta rough edges in interactive UI, which is why i'm asking folks to test on a copy.

### 2. "Respect for keeping it free and GPL-3.0 instead of slapping a $29/mo subscription on it."
> appreciate that! honestly GPL-3.0 is also the right thing legally and ethically here since Kelvin is a direct port standing on 30+ years of KiCad's GPL-3.0 C++ work. everything stays local, offline-capable, and free.

### 3. "Is this safe to download on Windows? SmartScreen popped up."
> fair question! i'm a solo maintainer and haven't paid for a Windows EV signing cert yet, so SmartScreen warns on unsigned `.exe` downloads (macOS DMG is signed and notarized with Apple now). full GPL source, build instructions, and `SHA256SUMS` are right on the GitHub release if you'd rather inspect or compile from source.

### 4. "Why not just contribute back to KiCad?"
> KiCad is awesome and I credit their contributors everywhere in the repo. the catch is that putting all six editors in one `wgpu` window, moving to Rust data layouts, and building one shared command core for both the UI and MCP agents requires a totally different foundation than KiCad's C++ architecture. keeping native `.kicad_pcb` / `.kicad_sch` compatibility means zero lock-in: you never have to leave KiCad to try Kelvin.

### 5. "Wait, does it have a dark mode? That white background is blinding me haha."
> yep! the light "porcelain" look is the default, and there's a dark theme right in the first-run setup and Preferences > Common. you can also switch the layer palette to exact `KiCad` or `KiCad Classic` colors in either light or dark mode.

### 6. "How's the autorouter on a real 4-layer board?"
> being completely straight with you: it shines on small and medium 2-layer boards (checks clearances, widths, lengths, and diff pairs before showing you a preview so you can keep just the nets you like). on dense 4+ layer boards with fine-pitch BGAs, it won't plan BGA escapes and will leave opens for you to finish with the ported push-and-shove router.
