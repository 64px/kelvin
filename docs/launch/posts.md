# Kelvin launch posts

These replace the posts in `posts-final.md` for X, LinkedIn, r/ClaudeAI, r/ClaudeCode, r/PCB, Hackaday, Mastodon and Bluesky. Third version, 8 December: built for the feed. Every post leads with the fact that makes the reader stop, and each reply in the X thread is its own stop. `posts-final.md` still holds the kits for Hacker News, the KiCad forum, r/rust and r/mcp, the press sheet and the other languages.

## Numbers used here

All are today's published numbers. Swap them in one pass after 0.2 is measured.

| In the posts | Value today | Where it comes from |
|---|---|---|
| Jobs timed, jobs won | 138 of 138 | `docs/speed/scoreboard.md`, 30 November |
| Design rule check, Jetson AGX Thor baseboard | 48.8 s to 1.83 s | same |
| Open that board | 7.14 s to 0.38 s | same |
| Gerber export | 14.3 s to 1.2 s | same |
| Open its schematic, peak memory | 1,019 MB to 101 MB | same |
| Two jobs KiCad did not finish | IPC-2581: 300 s timeout, Kelvin 3.62 s. STEP: error, Kelvin 1.05 s | `copy.json`, `every.failed` |
| CPU per frame, pan and zoom | 2.8 ms | README |
| Lines of Rust | about 855,000 | `copy.json` |
| Round trip | 767 files identical, 3 malformed files fail | `docs/progress/v02-orchestrator.md`, 8 December 11:06 |
| Repo start | 16 November 2026 | first commit |

Three lines to check before posting:
- "All of it" holds only if every KiCad 10 tool is in 0.2.0. If one is missing, cut those three words.
- "A month ago" fits a launch near 16 December (first commit: 16 November). Later than that, count again.
- "30 years" and "600 people": KiCad dates from 1992, and its authors file has 628 lines.
- "ten thousand commits" is 10,544 on 8 December. "Six hundred-odd commands" is the 668 that `kelvin mcp --full-tools` listed that day.
- The r/ClaudeAI post names the models: Claude Sonnet 5.5 for the lanes, Claude Fable directing, Gemini when a lane was stuck. Correct it if that is not how you would put it.

---

## What the reading changed

Read on 8 December from Project Gutenberg, each passage in full.

- **Jerome K. Jerome, *Three Men in a Boat* (1889), the tin of pineapple.** Three men want one thing and have no tin-opener. The telling is a chain of plain actions joined by "Then": "Then Harris tried to open the tin with a pocket-knife, and broke the knife and cut himself badly." No sentence says the scene is funny. The tin "rolled over, uninjured, and broke a teacup." You read on because you want to know whether they get in. **Rule: a want and an obstacle, told as what happened, in order. Count things. Never tell the reader how to feel.**
- **Twain, *Life on the Mississippi* (1883), chapter 9.** A passenger sees "a peculiar sort of faint dimple" on the water; to the pilot it means "a wreck or a rock was buried there". Then the turn: "I had made a valuable acquisition. But I had lost something, too." **Rule: write what the trained eye sees, for readers who have that eye. Give the piece one turn.**
- **Conrad, preface to *The Nigger of the "Narcissus"* (1897).** "My task ... is, by the power of the written word to make you hear, to make you feel—it is, before all, to make you see." **Rule: "one window, GPU canvas" shows nothing. Six windows piling up on a desk can be seen.**
- **Thoreau, *Walden* (1854), the cost of the house.** "Two casks of lime, 2.40. That was high." "Chalk, 0.01." **Rule: a number earns belief when a small exact one sits next to it with a remark.**

What was wrong with the earlier posts by these rules: every paragraph was a claim of the same size, nothing happened in them, and nobody wanted anything.

Line that speaks for you, to change if it is not true: "I didn't type it" and "I have typed almost none of the code".

---

## X

### The launch post

245 characters, so it shows whole, with the video. The last line is there to make people ask how. The thread answers.

```
I rewrote KiCad in Rust. All of it.

DRC: 48.8 s → 1.83 s
RAM: 1,019 MB → 101 MB
Windows: 6 → 1

It opens your projects as they are. Claude can work on the board with you. It's free.

A month ago this repo was empty.

trykelvin.app
```

### The thread

Post these as replies to it, one after another. Each one has to stand alone, because each gets screenshotted alone.

**2. How**

```
How one person does that in a month: I didn't type it.

Fifteen Claudes did, one to a branch. 855,000 lines.

It isn't garbage for exactly one reason. No Claude was ever allowed to say its own work was good.

KiCad said.
```

**3. What that means**

```
KiCad is 30 years of work by more than 600 people. So I made it the judge.

Every file KiCad ever saved has to go into Kelvin and come back out identical. To the byte.

767 of 770 do. The other three are broken files.
```

**4. Your files** (attach a real one-line git diff)

```
Which is why your project is safe.

Kelvin has no file format. I moved one resistor and saved. That's the whole diff.

Hate it? Open the project in KiCad. You've already left.
```

**5. One window** (attach a screenshot with the tabs)

```
KiCad opens a window for the schematic.
One for the board.
One for 3D.
Then three more.

Kelvin has tabs.
```

**6. The agent** (attach the agent clip)

```
An AI with write access to your PCB should scare you.

So it doesn't get any. Claude shows you the change on your own copper and waits.

Yes or no. Undo is still yours.

kelvin mcp --attach
```

**7. The numbers** (attach the speed chart)

```
I timed 138 jobs against KiCad 10 on KiCad's own boards. Kelvin won 138.

Closest race: 0.59 of KiCad's time.

Two more aren't counted because KiCad never finished them. One hit my 300 second limit. Kelvin did it in 3.62.

Every row: github.com/hridaya423/kelvin/blob/main/docs/speed/scoreboard.md
```

**8. The ask**

```
It's a beta. There's one of me. It's my own port, not part of the KiCad project. Keep a copy of anything you love.

Then open the board that makes you get up for coffee.

Tell me if you sat back down.
```

### If your followers are mostly AI people

Same thread, different first post:

```
Fifteen Claudes rewrote KiCad in Rust.

855,000 lines. A month ago the repo was empty.

It's faster than the original at all 138 things I timed, and it opens the same files.

Here's the one rule that made it work ↓
```

---

## LinkedIn

Upload the video as a native video. Links go in the first comment.

```
I rewrote KiCad in Rust. All of it.

KiCad is the free PCB design suite: 30 years of work by more than 600 people. A month ago my repository was empty.

Today Kelvin opens the same projects, and:

• the design rule check on a large board takes 1.83 seconds, not 48.8
• its schematic opens in 101 MB of memory, not 1,019
• all six editors live in one window
• an AI agent can propose a change on the open board, and you accept or reject it
• it saves KiCad's own file format, so nobody else on the team has to switch

How: I didn't type most of it. Fifteen AI agents did, and KiCad graded every commit. Every file KiCad ever saved has to come back out of Kelvin identical, to the byte.

It's free and open source. It's a beta and I maintain it alone, so keep a copy of anything that matters.

What would it have to prove before you'd open a real board in it?
```

**First comment, straight away**

```
Download and source: trykelvin.app
Code: github.com/hridaya423/kelvin
All 138 timings and how they were made: github.com/hridaya423/kelvin/blob/main/docs/speed/scoreboard.md
Kelvin is my own port and is not part of the KiCad project.
```

---

## r/ClaudeAI

Flair: Built with Claude. Rule 7 asks for what it is, how Claude helped in detail, and that it is free to try.

**Title**

```
Fifteen Claudes rewrote a 30-year-old program in Rust in a month. 855,000 lines. One rule: Claude never grades Claude.
```

**Post**

```
The program is KiCad, the PCB design suite. More than 600 people wrote it over 30 years. A month ago my repo was empty, and now it opens KiCad projects, saves them back in KiCad's format, and is faster than KiCad at all 138 jobs I timed. It's called Kelvin and it's free and open source (GPL-3.0).

I have typed almost none of the code. This is how.

**Claude never grades Claude.** KiCad does. Take a file KiCad saved, load it in Kelvin, save it, compare the bytes. 767 of 770 come back identical and the other three are broken files. Every export is diffed against KiCad's own output. A lane's opinion of its code counted for nothing. Neither did mine.

**Fifteen lanes.** Fifteen Sonnets, each alone in its own branch with its own build folder. One Fable whose whole job was to read what they'd done, merge what compiled, and wake the ones that had stopped. When a lane went in circles I paused it and had Gemini dig.

**Two lines of the rules file did more than every prompt I wrote.**
"Do not invent behaviour. If KiCad's code is unclear, read more of it."
"A row that only compiles is not done."

**What ran out was RAM.** Fifteen Rust compilers on one PC drank the page file and Windows started killing them mid-build.

**The best catch wasn't mine.** A lane working on exports noticed that a broken sub-sheet loaded as an empty sheet, and that the next save would write the empty sheet over the real file. 261 bytes would have become 161. Nobody had asked it to look.

And Claude gets to use what it built: `kelvin mcp --attach` sits Claude Code at the board you have open. It shows you a change and you say yes or no.

Beta, one maintainer, not part of the KiCad project. Keep a copy of any board you care about.

github.com/hridaya423/kelvin
trykelvin.app

What would Claude have to prove before you let it near something you couldn't afford to lose?
```

## r/ClaudeCode, weekly showcase comment

```
Fifteen Claude Code agents rewrote KiCad (the PCB suite) in Rust: 855,000 lines in a month. It isn't garbage because Claude never graded Claude. KiCad did: its files have to round-trip to the byte. It's called Kelvin, it's free, and Claude Code can edit the board you have open. github.com/hridaya423/kelvin
```

---

## r/PCB

Gallery post: a dense real board, the schematic, 3D, the search box, a DRC result. Change anything that doesn't sound like you.

**Title**

```
I rewrote KiCad in Rust. DRC on the Jetson Thor board went from 48.8 s to 1.83 s, and it's one window. It opens your projects as they are.
```

**Post**

```
It's called Kelvin. It's free and open source.

What you get:
- Your KiCad 10 project opens as it is. Save, and it's still a KiCad file. Go back whenever you like.
- Schematic, board, 3D, Gerber, footprint and symbol editors are tabs in one window.
- It was faster at all 138 jobs I timed on KiCad's demo boards. Opening the Jetson schematic takes 101 MB of RAM where KiCad takes 1,019.
- The router, zone fill, DRC, ERC and simulator are KiCad's, ported down to the rounding.

What you should know first: it's a beta, there's one of me, the builds aren't signed, and most of the code was written by AI agents and checked against KiCad's own output, file by file, to the byte.

So don't trust it. Break it. Open your worst board and tell me which file it got wrong.

Not part of the KiCad project. GPL-3.0, like KiCad.

github.com/hridaya423/kelvin
```

---

## Hackaday tip

```
Subject: All of KiCad, rewritten in Rust in a month

Hi. A month ago I started porting KiCad 10 to Rust with a team of AI agents. It's now 855,000 lines, it opens and saves KiCad projects in KiCad's own format, and it runs the design rule check on the Jetson AGX Thor baseboard in 1.83 s where KiCad takes 48.8.

The part your readers will argue about is how it's checked: no agent grades its own work. Every file KiCad saved has to come back out identical to the byte, and every export is diffed against kicad-cli.

It's called Kelvin. GPL-3.0, beta, one maintainer, not part of the KiCad project.
github.com/hridaya423/kelvin
trykelvin.app
```

---

## Mastodon and Bluesky

```
I rewrote KiCad in Rust. All of it.

DRC: 48.8 s → 1.83 s
RAM: 1,019 MB → 101 MB
Windows: 6 → 1

Same project files. Free, GPL-3.0, beta. Written mostly by AI agents and checked against KiCad's own output, to the byte.

trykelvin.app
#KiCad #PCB #rustlang
```

---

## Hacker News

HN bans generated text, so the post and every reply are yours to write. The kit is in `posts-final.md`, section 3.1. A title made only of facts, as a starting point:

```
Show HN: Kelvin – KiCad 10 ported to Rust, same files, one window
```
