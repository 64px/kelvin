# Kelvin: SEO and answer-engine plan, 8 December 2026

Research and drafts only. Nothing was deployed, committed, registered, submitted or sent. `site/` was not edited. Drafts are in [seo/](seo/).

## Blockers: fix before anything gets indexed

An answer engine repeats what the first indexed pages say. These are wrong or exposed today.

| # | Problem | Evidence | Fix |
| --- | --- | --- | --- |
| B1 | "KiCad starts a separate program for each of these six" (`site/src/content/copy.json` `views.sub`, `views.h2`; `README.md` line 32) is false | KiCad 10.0.8 opens the schematic, symbol, board and footprint editors as windows of one process (`Kiway().Player`), and the 3D viewer is a window of the board editor. Only GerbView, the image converter, the calculator, the drawing-sheet editor and a few others start as programs (`Execute`). [kicad_manager_control.cpp](https://gitlab.com/kicad/code/kicad/-/raw/10.0.8/kicad/tools/kicad_manager_control.cpp) | h2: "Six views, one window." sub: "KiCad gives each its own window. In Kelvin they are views of one." |
| B2 | "`kelvin mcp` serves 650 tools" is false for the 0.2.0 code | Run on 8 December: the `target-walk` build of that day lists 4 tools (`open`, `do`, `render`, `search`); `--full-tools` lists 668; a build of 24 November listed 647. `crates/cli/src/surface.rs` | "A built-in MCP server" or "every engine command, behind four tools". Swap in README, `copy.json` (`meta.description`, `agents.stats`), GitHub description |
| B3 | The headline "KiCad, reimagined." breaks the written trademark rules | KiCad® is registered to LF Projects, LLC (US reg. 6568683). See "Trademark" below | Owner's call. Recommendation below |
| B4 | `"command": "kelvin"` in README does not work after an install | The package puts `kelvin` in `Kelvin/bin` or `Kelvin.app/Contents/MacOS`, not on PATH (`xtask/src/package.rs`) | Give full paths and `kelvin ax setup --install claude-code` |
| B5 | Page and README disagree on maturity | `copy.json` (read at 14:57) says "A full replacement for KiCad." and, in the FAQ, "Yes. Every KiCad 10 tool is ported and checked against KiCad's own files and outputs." README and the release title say "extreme beta". The FAQ also says "every claim on this page is a measured time or size", which these two claims are not | One wording everywhere. Keep "checked" only if every row's gate passed. Replace "A full replacement" with what is ported |
| B6 | "Your agent edits the open board" needs `--attach`, which no page shows | `crates/cli/src/main.rs`; plain `kelvin mcp` works on files | Say `kelvin mcp --attach` where the claim is made |
| B7 | The skill file that `ax setup` writes names tools the default server does not list | `kelvin ax setup --print` says "serves the tools summary, check, render, edit, search, open, save, undo, execute and plugin" | Code fix, outside this task |

Also: "Kelvin is a working name" (README, AGENTS.md). Search and citation equity attaches to a name. Decide before buying the domain. "kelvin" is taken on crates.io, npm and PyPI; it was free as a Homebrew formula or cask and on AUR on 8 December. The brand query today returns articles on four-wire Kelvin connections, so write "Kelvin PCB" in titles, listings and posts. No trademark clearance for "Kelvin" was done (unverified).

## The ten actions, in order

1. Fix B1, B2, B4, B5, B6 (45 min).
2. Decide the headline (B3) (15 min).
3. Ship readable HTML without JavaScript (30 min). Written and tested: [seo/static-content.ts](seo/static-content.ts).
4. Buy the domain, install `head.html`, `jsonld.html`, `robots.txt`, `sitemap.xml`, `llms*.txt` (45 min).
5. Verify in Google Search Console and Bing Webmaster Tools, submit the sitemap, send IndexNow (30 min).
6. GitHub: description, topics, social preview, homepage, README order (30 min).
7. Publish `/mcp/`: "How to let Claude Code edit a PCB" (2 h).
8. Show HN, with the benchmark method in the first comment (1 h plus a day of replies).
9. Publish `/kicad/`: compatibility and comparison, with where KiCad is better (2 h).
10. A 2 to 3 minute YouTube video of an agent editing a real board, with the same words in title and description (3 h).

## Ranked checklist

Effect: H, M, L. Minutes are work time.

### Before launch

| # | Do | Effect | Min | Evidence |
| --- | --- | --- | ---: | --- |
| 1 | Blockers B1, B2, B4, B5, B6 | H | 45 | table above |
| 2 | Headline decision | H (risk) | 15 | [LF Projects policy](https://lfprojects.org/policies/trademark-policy/) |
| 3 | Static HTML | H: OpenAI, Anthropic, Meta and Perplexity crawlers did not run JavaScript | 30 | [Vercel and MERJ measurement](https://vercel.com/blog/the-rise-of-the-ai-crawler), [Google](https://developers.google.com/search/docs/crawling-indexing/javascript/javascript-seo-basics) |
| 4 | Domain and head, JSON-LD, robots, sitemap | H | 45 | [Google AI guide](https://developers.google.com/search/docs/fundamentals/ai-optimization-guide), [OpenAI bots](https://developers.openai.com/api/docs/bots) |
| 5 | Check the host does not block bots (Cloudflare: Security, AI Crawler and Agent access policies: Search, Agent, Training all Allow; Bot Fight Mode off) | H if wrong | 5 | [Cloudflare](https://developers.cloudflare.com/bots/additional-configurations/block-ai-bots/), [Perplexity](https://docs.perplexity.ai/guides/bots) |
| 6 | `llms.txt`, `llms-full.txt` | L for search, M for coding agents | 5 | see "llms.txt" |
| 7 | GitHub metadata and README | H: it ranks before a new domain does | 30 | [seo/github-metadata.md](seo/github-metadata.md) |
| 8 | Baseline run of the prompt set | M: without it no later change can be judged | 45 | [seo/prompts.md](seo/prompts.md) |
| 9 | Docs-only install test (prompt F) | M | 20 | [openaeo](https://github.com/wespreadjam/openaeo) "Devtools" step |
| 10 | Lazy-load `route.webp`; keep `board.webp` preloaded | L | 10 | "Performance" |

### Launch day

| # | Do | Effect | Min | Evidence |
| --- | --- | --- | ---: | --- |
| 11 | Search Console (domain property, DNS TXT): submit sitemap, request indexing of `/`; check the generative AI features setting includes the site | H | 15 | [Google: a site must be included in Search generative AI features](https://developers.google.com/search/docs/fundamentals/ai-optimization-guide) |
| 12 | Bing Webmaster Tools (import from Search Console), sitemap | H: Bing covers Copilot; DuckDuckGo and ChatGPT search are reported to draw on it (secondary sources) | 10 | [Bing AI Performance](https://blogs.bing.com/webmaster/February-2026/Introducing-AI-Performance-in-Bing-Webmaster-Tools-Public-Preview), [index survey](https://www.giorgiomontaldo.com/insights/ai-assistants-search-indexes/) |
| 13 | IndexNow (Bing, Yandex, Naver, Seznam, Yep, Amazon, Internet Archive) | M | 10 | [participants](https://www.indexnow.org/searchengines.json) |
| 14 | Brave: submit the URL at https://search.brave.com/submit-url | M: Claude's web search is reported to use Brave (secondary sources) | 3 | [Brave crawler help](https://search.brave.com/help/brave-search-crawler), [index survey](https://www.giorgiomontaldo.com/insights/ai-assistants-search-indexes/) |
| 15 | Show HN | H | 60 | [rules](https://news.ycombinator.com/showhn.html) |
| 16 | X thread with the video; one KiCad-forum post (see rules) | M | 40 | off-page table |

### First week

| # | Do | Effect | Min |
| --- | --- | --- | ---: |
| 17 | `/mcp/` page and YouTube video | H | 300 |
| 18 | `/kicad/` and `/speed/` pages | H | 240 |
| 19 | AlternativeTo listing, listed as an alternative to KiCad | H: it was the first result returned for "KiCad alternative" | 15 |
| 20 | Glama, then punkpeye/awesome-mcp-servers | M | 75 |
| 21 | joanbono/awesome-kicad PR | M | 10 |
| 22 | mcpservers.org form | M: its translated pages show up in non-English searches | 5 |
| 23 | Hackaday tip; This Week in Rust PR | M | 30 |
| 24 | Official MCP registry (needs an `.mcpb` per platform) | M | 150 |
| 25 | Yandex Webmaster, Naver Search Advisor | L | 30 |
| 26 | Own Homebrew tap, AUR `kelvin-bin` | L | 60 |

### First month

| # | Do | Effect |
| --- | --- | --- |
| 27 | One independent benchmark or review: send the method and one-command reproduction to people who test EDA tools | H |
| 28 | awesome-rust PR once the repo has 50 stars | M |
| 29 | Chinese and Japanese README, one article each (written or checked by a native speaker) | M |
| 30 | Notarize macOS, sign Windows. This unlocks winget and homebrew-cask | M |
| 31 | Day 7 and day 30 prompt runs; read Search Console and Bing AI Performance | M |
| 32 | Wikidata item after independent coverage exists | L |

## What the evidence says (measured against folklore)

Measured:

- Google: AI Overviews and AI Mode use the normal index and ranking. No special files, markup or rewriting. Unique first-hand content matters most. Pages made per query variant are scaled content abuse. [Guide](https://developers.google.com/search/docs/fundamentals/ai-optimization-guide)
- JavaScript: GPTBot, OAI-SearchBot, ChatGPT-User, ClaudeBot, Meta and Perplexity crawlers fetched but did not execute scripts; Googlebot and Applebot render. [Vercel and MERJ](https://vercel.com/blog/the-rise-of-the-ai-crawler) (about two years old; re-testing was not done)
- Overlap: about 12% of URLs cited by ChatGPT, Gemini and Copilot were in Google's top 10 for the same prompt; Perplexity 29%; AI Overviews 76%. [Ahrefs](https://ahrefs.com/blog/ai-search-overlap/)
- Mentions: YouTube mentions (about 0.74) and branded web mentions (0.66 to 0.71) correlate with AI visibility far more than backlinks. Correlation, brand-level. [Ahrefs](https://ahrefs.com/blog/ai-brand-visibility-correlations/)
- Earned media: AI search cites third-party sources over brand-owned pages much more than Google does, with a big-brand bias. [Chen et al.](https://arxiv.org/abs/2509.08919)
- Retrieval comes first: with neither the brand's domain nor a brand query in the retrieval path, mention rates were 2.8% (GPT) and 3.8% (Gemini); with the brand's own page cited, 49% and 58%. Observational. [arXiv 2609.23162](https://arxiv.org/abs/2609.23162)
- GEO paper: adding statistics, quotations and citations raised visibility 30 to 40% on its metric; keyword stuffing did not help. [Aggarwal et al.](https://arxiv.org/abs/2311.09735). A 2026 survey of 45 studies says those gains assume the page was already retrieved, that relevance and position are the reproducible levers, and that generic rewrite tricks transfer poorly. [Survey](https://arxiv.org/abs/2607.14035)
- Schema: 1,885 pages that added JSON-LD got no citation lift. [Ahrefs](https://ahrefs.com/blog/schema-ai-citations/)
- Clicks: with an AI summary, people clicked a result on 8% of visits against 15%, and a cited source on 1%. [Pew](https://www.pewresearch.org/short-reads/2025/07/22/google-users-are-less-likely-to-click-on-links-when-an-ai-summary-appears-in-the-results/). So the goal is to be named correctly, not only clicked.
- Chinese engines (Doubao, DeepSeek, Yuanbao, Qwen): content fit and repeated occurrence across sources predict being surfaced; cited pages are recent (half-life 39 to 68 days); app and web cite different sources. [arXiv 2607.15771](https://arxiv.org/abs/2607.15771)
- Code generators favour widely used libraries and rarely choose the less popular option. [Findings of ACL 2026](https://arxiv.org/abs/2503.17181). So a coding agent will keep reaching for KiCad tooling until Kelvin is common in text; the `/mcp/` page and listings are the lever.

Folklore or weak (vendor data, volatile): "Reddit is X% of citations" (trackers disagree and shares moved sharply in 2026), "FAQ schema wins AI answers", "chunk your page", "llms.txt gets you cited", any promised percentage lift.

### llms.txt

Ship it; expect nothing from search. Google ignores it ([guide](https://developers.google.com/search/docs/fundamentals/ai-optimization-guide)). In 137,000 domains, 97% of files got no request in May 2026; among AI fetchers GPTBot was first and Claude Code second ([Ahrefs](https://ahrefs.com/blog/llmstxt-study/)). Kelvin's users point coding agents at docs, so the cost of five minutes is fair. Format: [llmstxt.org](https://llmstxt.org/).

## Query map

Results seen on 8 December through a US search tool that gives no positions, so "top results" means returned, not ranked. Google, Bing, Baidu, Yandex and Naver were not queried directly.

| Query or question | Intent | What comes back now | Asset that should answer | Chance, 3 months |
| --- | --- | --- | --- | --- |
| Kelvin PCB; what is Kelvin PCB | brand | Kelvin connection articles (TI, Cadence, EasyEDA); no product | `/`, GitHub | high |
| PCB design in Rust; Rust EDA | explore | atlantix-eda, CircuitCraft, fr4, Copper, Topola, [Signex](https://github.com/alplabai/signex) | GitHub repo, `/`, TWiR | high |
| KiCad MCP server | install | [mixelpixx](https://github.com/mixelpixx/KiCAD-MCP-Server) (3,843 stars), lamaalrajih (540), kicad-mcp-pro (288), Seeed (237), JLCPCB guide, ProtoFlow comparison | `/mcp/` titled "An MCP server for PCB design that reads KiCad files". State that Kelvin is not a KiCad plugin | medium |
| how can Claude Code edit a PCB | how-to | JLCPCB step-by-step, KiCad MCP repos, mcpservers.org | `/mcp/` with the commands first | medium to high |
| AI agent run DRC and fix violations | how-to | same cluster | `/mcp/#drc` | medium |
| KiCad alternative | switch | AlternativeTo, Wondershare listicle, Altium and Capterra comparisons, Hackaday on LibrePCB | AlternativeTo entry, `/kicad/` | low on own page, high via AlternativeTo |
| faster KiCad; KiCad slow DRC; large board | problem | KiCad GitLab issues, old Launchpad threads, forum | `/speed/` with the board names, job times, method | medium |
| faster kicad-cli; KiCad CI Gerber export | problem | KiCad CLI manual, KiBot, kicad-exports actions | `/speed/#cli` with a GitHub Actions example | medium; nothing found that answers "faster" |
| single window KiCad; KiCad multiple windows | problem | not checked | `/kicad/` | unknown |
| KiCad autorouter | plugin | atomic14/KiCadRoutingTools, DeepPCB, Freerouting, GridLess, Trouting, OrthoRoute | none yet. Do not target until the autorouter has published completion numbers | none |
| AI PCB design tool | compare | Flux, Quilter, SnapMagic, Siemens, JLCPCB and Elecrow round-ups | get into round-ups by email with one checkable fact | low |
| open source PCB design software | category | KiCad, CERN, LibrePCB, Debian, vendor blogs | AlternativeTo, awesome lists | low |
| KiCad in the browser or ported | explore | [ZiroEDA](https://github.com/ZiroEDA/ziro-designer) is a TypeScript port | `/kicad/` says what Kelvin is: native, Rust | medium |
| open Altium or Eagle project free | migrate | not checked | `/import/` later | unknown |
| KiCad 替代 | switch (zh) | AlternativeTo | Chinese README | low to medium |
| KiCad MCP (ja) | install | translated mcpservers.org pages, JLCPCB | mcpservers.org listing | medium |
| KiCad Alternative (de) | switch | heise download, mikrocontroller.net wiki, AlternativeTo, Altium | those three third-party pages | low |

### Pages to write

Plain HTML files under `site/public/<name>/index.html`. Vite copies them untouched, so they need no framework and no JavaScript. One question per page, answer in the first paragraph, then a table, then limits, then a date. Four pages is the ceiling for launch month.

- `/mcp/` h1 "Let Claude Code, Codex or Cursor edit a PCB". Commands, the four tools, file mode and attach mode, one real transcript with its renders, what the agent cannot do. Publish no token claim: `docs/ax/scoreboard.md` shows Kelvin's arm using more tokens than KiCad scripting.
- `/kicad/` h1 "Kelvin and KiCad". What round-trips, the deviations list, what is shared, where KiCad is the better choice (stability, plugins, community, 3D models), how to go back. The title uses "and", not "vs" or "reimagined".
- `/speed/` h1 "Kelvin against kicad-cli: every measured job". Full table, machine, date, command, the two jobs KiCad did not finish, "one run per job", and that these are not interactive timings.
- `/zh/`, `/ja/` only with a native check. Add `hreflang` pairs both ways.

## On-page plan

| Element | Value |
| --- | --- |
| `title` | "Kelvin: PCB design in Rust, compatible with KiCad 10" (52 characters). The policy's own correct pattern is "<your product> compatible with <mark>". [Title links](https://developers.google.com/search/docs/appearance/title-link) |
| Meta description | in [seo/head.html](seo/head.html), no numbers. [Snippets](https://developers.google.com/search/docs/appearance/snippet) |
| `h1` | One. Recommended: "PCB design, rebuilt in Rust." with "Opens and saves KiCad 10 projects." under it. Today: "KiCad, reimagined." |
| `h2` | Keep the visual ones; make nouns explicit: "Faster than kicad-cli on all measured jobs", "Your AI agent edits the open board", "Opens and saves KiCad 10 projects", "Common questions about Kelvin" |
| First 100 words | The canonical sentence, as text |
| Canonical | `{{SITE_URL}}/`. 308 from `www` and `http`. One host |
| Open Graph, X | in `head.html`. `og.png` is 1200x630, 568 KB. It prints "7x faster": re-render when numbers are re-measured, or drop the number |
| JSON-LD | [seo/jsonld.html](seo/jsonld.html): `WebSite` (sets the [site name](https://developers.google.com/search/docs/appearance/site-names)), `WebPage`, `SoftwareApplication`, `SoftwareSourceCode`, `Person`. Every property is in the file |
| Software rich result | Not available: it requires `aggregateRating` or `review`. [Doc](https://developers.google.com/search/docs/appearance/structured-data/software-app). Never invent one |
| FAQ | Keep visible questions and answers in HTML. No `FAQPage` markup: [Google removed FAQ rich results on 7 May 2026](https://developers.google.com/search/updates) |
| Favicon | SVG plus 96x96 PNG, square. [Doc](https://developers.google.com/search/docs/appearance/favicon-in-search) |
| Images | Product pictures are `<img>`, not CSS or canvas ([Google does not index CSS images](https://developers.google.com/search/docs/appearance/google-images)). Rename: `kelvin-pcb-board-editor.webp`, `kelvin-schematic-editor.webp`, `kelvin-push-and-shove-routing.webp`, `kelvin-drc-results.webp`, `kelvin-gerber-viewer.webp`, `kelvin-3d-viewer.webp`. Alt says what is on screen, from `public/shots/index.json` |
| Canvas content | Anything drawn only in WebGL is invisible to every crawler. Each figure it draws must also be DOM text |
| Footer | The trademark notice (below) |

### FAQ additions

Add to `copy.json` so people and crawlers get them: "Is Kelvin a KiCad MCP server?" (No: it is a PCB tool with its own MCP server that reads KiCad files.), "Is Kelvin faster than KiCad?" (with method and date), "How do I connect Claude Code?" (the command).

### Performance budget

Measured on the built page (headless Chrome, local server, no scroll; text gzipped): desktop 29 files, about 1.4 MB (slabs 642 KB, shots 599 KB, JS 79 KB, fonts 68 KB); 390 px wide 15 files, about 0.9 MB. Not measured: LCP, INP, CLS, a real phone.

Targets at the 75th percentile ([web.dev](https://web.dev/articles/vitals)): LCP 2.5 s, INP 200 ms, CLS 0.1.

| Budget | Value |
| --- | --- |
| LCP element | the hero text or `board.webp` (329 KB; serve a 1120 px and a 2240 px `srcset`), never a canvas |
| First load | 1.5 MB desktop, 1 MB phone |
| JS | 90 KB gzipped |
| Main thread | no task over 50 ms from shader or texture work after first paint; a texture upload took 6 ms in the site notes |
| Intro | the `h1` paints under it (site notes say 0.2 s). It plays on every load by the owner's choice; keep it skippable and never delay the DOM text |
| Fallback | WebGL off or lost: text, images and download links still work |

Run PageSpeed Insights once on the deployed URL. A new site has no field data for weeks.

## Crawl plan

### The page is empty without JavaScript

`site/index.html` serves `<div id="app"></div>`. All text is built by `main.ts`.

Fix, for Vite 8 and plain TypeScript: a build plugin renders semantic HTML from `copy.json` into `#app`; the script replaces it. No new dependency, same words for everyone, so it is progressive enhancement and not [cloaking](https://developers.google.com/search/docs/essentials/spam-policies).

```sh
cp docs/launch/seo/static-content.ts site/
```

- `site/vite.config.ts`: `import { staticContent } from './static-content';` and `plugins: [copyMeta(), staticContent()]`
- `site/src/main.ts`: `app.append(` becomes `app.replaceChildren(`

Tested on scratch copies of `site/`. Against the 14:49 copy, `vite build` passes and the HTML carries 799 words, one `h1`, nine `h2`, eight `h3`, two tables and 12 links. On the 14:44 copy, with scripts removed the page reads top to bottom (screenshot checked); with scripts the DOM has one `h1`, one `main` and the usual canvases, and the first screen looks unchanged. The plain version is hidden while the script loads and returns after 4 s if it never runs. The site was being edited during the test: re-run the build after merging. The plugin skips a section whose key is gone and fails the build if the hero or FAQ disappears.

Check after deploy: `curl -s {{SITE_URL}} | grep -c "<h2"` must be 9 or more.

### Install the drafts

```sh
cp docs/launch/seo/{robots.txt,sitemap.xml,llms.txt,llms-full.txt} site/public/
# head.html replaces the contents of <head> in site/index.html; jsonld.html goes before </head>
SITE_URL=https://example.dev VERSION=0.2.0 DATE=$(date +%F)
sed -i '' -e "s#{{SITE_URL}}#$SITE_URL#g" -e "s#{{VERSION}}#$VERSION#g" -e "s#{{DATE}}#$DATE#g" \
  site/index.html site/public/{robots.txt,sitemap.xml,llms.txt,llms-full.txt}
```

Set `VITE_SITE_URL` in `site/.env` (it holds `https://trykelvin.dev` today) and set `meta.title` and `meta.description` in `copy.json` to the strings in `head.html`. The `llms` files describe 0.2.0: `ax setup` and the four-tool server are not in `v0.1.0-preview.1`, and `main` on GitHub is still at 3 December. Publish the release and push before the site goes live.

No domain may contain "kicad" ([policy](https://lfprojects.org/policies/trademark-policy/)).

### robots.txt

Everything allowed. Facts behind the list: OAI-SearchBot decides ChatGPT search appearance, GPTBot is training only, ChatGPT-User may ignore robots ([OpenAI](https://developers.openai.com/api/docs/bots)); ClaudeBot, Claude-User, Claude-SearchBot ([Anthropic](https://support.claude.com/en/articles/8896518-does-anthropic-crawl-data-from-the-web-and-how-can-site-owners-block-the-crawler)); PerplexityBot, Perplexity-User ([Perplexity](https://docs.perplexity.ai/guides/bots)); Google-Extended is a control token with no user agent of its own ([Google](https://developers.google.com/crawling/docs/crawlers-fetchers/google-common-crawlers)); [Mistral](https://docs.mistral.ai/robots/), [DuckDuckGo](https://duckduckgo.com/duckduckgo-help-pages/results/duckassistbot), [Apple](https://support.apple.com/en-us/119829), [Meta](https://developers.facebook.com/docs/sharing/webmasters/web-crawlers), [Amazon](https://developer.amazon.com/amazonbot), [Yandex](https://yandex.ru/support/webmaster/en/alice), [Brave](https://search.brave.com/help/brave-search-crawler). Bytespider has no official document that I found.

### Sitemap and IndexNow

Google uses `lastmod` when it is accurate and ignores `priority` and `changefreq` ([doc](https://developers.google.com/search/docs/crawling-indexing/sitemaps/build-sitemap)).

```sh
KEY=$(openssl rand -hex 16); printf %s "$KEY" > site/public/$KEY.txt   # deploy, then:
curl -s -X POST https://api.indexnow.org/indexnow -H 'Content-Type: application/json' \
  -d "{\"host\":\"HOST\",\"key\":\"$KEY\",\"urlList\":[\"https://HOST/\"]}"
```

[Protocol](https://www.indexnow.org/documentation). One post reaches all participants. It does not reach Google or Baidu.

## Off-page plan

Third-party pages are what engines cite for a new project. Use the canonical sentence in [seo/github-metadata.md](seo/github-metadata.md) everywhere. Disclose that you are the author everywhere.

### GitHub

See [seo/github-metadata.md](seo/github-metadata.md). Releases are indexed pages: give each a descriptive title.

### Directories and lists

| Where | Route | Rules that matter | When |
| --- | --- | --- | --- |
| [AlternativeTo](https://alternativeto.net/software/kicad/) | account, "Suggest new application", then "alternative to KiCad", LibrePCB, EasyEDA | Pages refuse automated fetches; submission rules unverified | week 1 |
| [joanbono/awesome-kicad](https://github.com/joanbono/awesome-kicad) (668 stars, active) | PR or issue. Section "Other" or "GUI". Format `+ [Kelvin](https://github.com/hridaya423/kelvin): description.` | [CONTRIBUTING](https://github.com/joanbono/awesome-kicad/blob/main/CONTRIBUTING.md) | week 1 |
| [punkpeye/awesome-mcp-servers](https://github.com/punkpeye/awesome-mcp-servers) | PR under "Embedded System": `- [hridaya423/kelvin](https://github.com/hridaya423/kelvin) 🦀 🏠 🍎 🪟 🐧 - PCB design in Rust that reads and writes KiCad 10 projects; an agent edits the board, runs DRC and ERC and renders it.` | A Glama listing backlink is required and checked; public repo you install yourself; alphabetical. [CONTRIBUTING](https://github.com/punkpeye/awesome-mcp-servers/blob/main/CONTRIBUTING.md) | after Glama |
| [rust-unofficial/awesome-rust](https://github.com/rust-unofficial/awesome-rust) | PR, `[hridaya423/kelvin](url) - description`, alphabetical | More than 50 stars or 2,000 crates.io downloads. [CONTRIBUTING](https://github.com/rust-unofficial/awesome-rust/blob/main/CONTRIBUTING.md) | at 50 stars |
| [kitspace/awesome-electronics](https://github.com/kitspace/awesome-electronics) | **Do not submit** | "Please only add projects to the list that you are not personally affiliated with." [contributing](https://github.com/kitspace/awesome-electronics/blob/master/contributing.md) | never by you |
| [aolofsson/awesome-opensource-hardware](https://github.com/aolofsson/awesome-opensource-hardware) | PR under "Board Design" | rules unverified | week 2 |
| [RepoRecon KiCad AI](https://forum.kicad.info/t/kicad-ai-related-projects/71760) | automatic from GitHub descriptions and topics | no manual entry | free |

### MCP registries

| Where | Route | Notes |
| --- | --- | --- |
| [Official registry](https://modelcontextprotocol.io/registry/quickstart) | `mcp-publisher init`, `login github`, `publish`; name `io.github.hridaya423/kelvin` | A GitHub binary goes in as [MCPB](https://modelcontextprotocol.io/registry/package-types): URL must contain "mcp", `fileSha256` required. Description limit 100 characters |
| [Glama](https://glama.ai/mcp/servers) | "Add Server" with the repo URL; claim with `glama.json` | It builds and starts the server; test a Dockerfile that unpacks the Linux release (unverified) |
| [mcpservers.org](https://mcpservers.org/submit) | free form | review up to two weeks (owner's notes, November) |
| [mcp.so](https://mcp.so/submit) | the form is a $39 paid listing; free route was a GitHub issue on `chatmcp/mcpso` | skip paying |
| PulseMCP | submissions were paused; it reads the official registry | owner's notes |
| Smithery | skip: proxy and identity shut down on 31 October | [site banner](https://smithery.ai) |
| mcpmarket.com, claudemarketplaces.com | free forms | low value |
| Cursor | add a "cursor://anysphere.cursor-deeplink/mcp/install" button only after testing; it needs an absolute path, so a fixed link works on macOS only | [docs](https://cursor.com/docs/context/mcp/install-links) (redirected to docs.grok.com on 8 December) |

Per-client commands: [Claude Code](https://code.claude.com/docs/en/mcp), [Codex](https://developers.openai.com/codex/mcp).

### Packages

| Where | State | Route |
| --- | --- | --- |
| Own Homebrew tap | possible now; unsigned app still needs the quarantine step | cask in `hridaya423/homebrew-tap` |
| homebrew-cask | blocked: must pass Gatekeeper; self-submission needs 90 forks, 90 watchers or 225 stars and a 30-day-old repo | [acceptable casks](https://docs.brew.sh/Acceptable-Casks), [policy](https://docs.brew.sh/Package-Acceptance-Policy) |
| winget | needs a silent installer; today's exe asks for a folder | [validation](https://learn.microsoft.com/en-us/windows/package-manager/package/repository) |
| AUR | `kelvin-bin` from the Linux tarball; name was free | [guidelines](https://wiki.archlinux.org/title/AUR_submission_guidelines) |
| Flathub | later. Desktop ID needs a domain you control; names must not violate trademarks; beta goes to the beta branch | [requirements](https://docs.flathub.org/docs/for-app-authors/requirements) |
| crates.io | skip: `kelvin` is taken and the app is not a library | |

### Communities

| Where | Rule | Advice |
| --- | --- | --- |
| Show HN | something people can run; no landing page; no vote asking. [Rules](https://news.ycombinator.com/showhn.html) | Link the repo. Title: "Show HN: Kelvin – a Rust port of KiCad 10 that AI agents can edit". Say beta and one maintainer in the first comment |
| forum.kicad.info | no unwanted commercial content, no machine-generated posts ([terms](https://forum.kicad.info/tos)); members push back on tool ads | one topic, written by hand, say it is independent, ask for round-trip bug reports |
| r/KiCad, r/PrintedCircuitBoard | current rules could not be fetched. A 2022 snapshot of r/PrintedCircuitBoard bans promotion | read the sidebar; ask moderators |
| r/rust | rules unverified | an engineering post about the port, not an ad |
| r/opensource | reported to ban AI-made and AI-focused projects ([Tom's Hardware](https://www.tomshardware.com/tech-industry/artificial-intelligence/reddits-r-opensource-bans-ai-made-and-ai-focused-projects-also-bans-non-english-speakers-sweeping-new-rules-spark-backlash-over-linux-kernel-contributions-and-solo-developers)) | skip |
| Lobsters | invite only; no self-promotion for new users' first 70 days. [About](https://lobste.rs/about) | skip unless already a member |
| Electrical Engineering Stack Exchange | disclose affiliation; answers that exist to promote are flagged. [Rule](https://electronics.stackexchange.com/help/promotion) | only answer questions you can solve fully without Kelvin; no launch-week answers |
| [Hackaday](https://hackaday.com/submit-a-tip/) | tips of your own projects welcome; no press releases | one short email with the interesting engineering |
| This Week in Rust | pull request to its draft issue (route unverified) | week 1 |
| YouTube | | strongest mention correlate in the Ahrefs data; own video first, then one EDA channel |

Comparison round-ups that answer engines pull for these queries (JLCPCB's KiCad MCP guide, ProtoFlow and Cherry Blossom comparisons) are mostly run by sellers of rival tools. Do not expect inclusion.

Google warns that seeking inauthentic mentions does not work and spam systems act on it. No bought links, no sock puppets, no generated comment replies.

### Wikipedia and Wikidata

- Wikipedia: Kelvin is not notable today. It needs significant coverage in independent reliable sources; list entries and launch bursts do not count ([NSOFT](https://en.wikipedia.org/wiki/Wikipedia:Notability_(software))). Do not write the article, and do not add Kelvin to the KiCad article (conflict of interest).
- Wikidata: needs an item "described using serious and publicly available references" ([notability](https://www.wikidata.org/wiki/Wikidata:Notability)). Wait for one independent article. Then: instance of free software and EDA software; programmed in Rust; licence GPL-3.0-or-later; source repository; official website; based on KiCad; different from Kelvin.

## Outside English

The cheapest cover for all of these is: English page readable without JavaScript, IndexNow, Bing Webmaster, and a README in the language written by someone who reads it. Chinese, Japanese and Korean posts need a person who can answer replies.

| Market | What matters | Realistic action | Skip |
| --- | --- | --- | --- |
| China | Baidu, Doubao, DeepSeek, Yuanbao, Qwen, Kimi. Google, ChatGPT and Claude are largely unavailable. Engines lean on their own ecosystems (Toutiao, WeChat, Zhihu: vendor claims) | `README.zh-CN.md`; submit to [阮一峰 weekly](https://github.com/ruanyf/weekly/issues) (issues welcome) and [HelloGitHub](https://hellogithub.com/periodical) (self-recommendation welcome); a Gitee mirror with release files for download speed; one V2EX post | Baidu Search Resource Platform and ICP: offshore sites can be indexed without ICP, slowly (vendor sources); account needs were not verified |
| Japan | Google (Yahoo! Japan uses it) and a high Bing share (about a third in 2026 per [secondary StatCounter reports](https://www.silkdrive.com/insights/search-engines-in-japan)) | Bing Webmaster; one [Zenn](https://zenn.dev/guideline) or [Qiita](https://help.qiita.com/ja/articles/qiita-community-guideline) article that explains the engineering. Both forbid posts mainly for advertising; Qiita says technical explanation of your own work is not advertising | paid directories |
| Korea | Naver and its AI Briefing, which a vendor reports draws about 70% from Naver's own blogs and Q&A (unverified); Google; ChatGPT | [Search Advisor](https://searchadvisor.naver.com/) plus IndexNow; allow Yeti; one [GeekNews](https://news.hada.io/guidelines) "Show" post (own work must use Show; new accounts wait) | a Naver Blog: its robots.txt blocks GPTBot, OAI-SearchBot, ClaudeBot and PerplexityBot ([file](https://blog.naver.com/robots.txt)), so it helps only inside Naver |
| India | Google, ChatGPT, Gemini; ChatGPT leads assistants ([Sensor Tower via TechCrunch](https://techcrunch.com/?p=3095753); the page refused a direct fetch) | English content covers it; post to Indian maker and college electronics groups you already belong to | Indic-language pages |
| Germany | Google; Ecosia and Qwant use Bing, Google and their own [Staan](https://www.heise.de/en/news/Ecosia-and-Qwant-launch-German-web-index-11385019.html) index; heise and mikrocontroller.net are cited third parties | one [mikrocontroller.net](https://www.mikrocontroller.net/articles/Hilfe:Forum_Nutzungsbedingungen) project post in German (read the terms first); heise news tip | a German site before there is German interest |
| Russia | Yandex and [Search with Alice](https://yandex.ru/support/webmaster/en/alice), which answers from Yandex's index | Yandex Webmaster and IndexNow | Habr, unless you write a real engineering article: promotion is allowed only once, in the "Я пиарюсь" hub ([rules](https://habr.com/ru/docs/help/rules/)) |
| France and EU | Le Chat (Vibe) has its own index bot | covered by robots.txt | |

## Measurement

| Tool | Read | When |
| --- | --- | --- |
| Search Console | indexing, queries, generative AI performance report | day 2, 7, 30 |
| Bing Webmaster | indexing, AI Performance (citations, cited pages, grounding queries) | day 7, 30 |
| Prompt set | [seo/prompts.md](seo/prompts.md): mention rate, citation rate, wrong facts, per engine | before, day 7, day 30 |
| Server or host logs | hits by OAI-SearchBot, Claude-SearchBot, PerplexityBot, ChatGPT-User, Claude-User, and `/llms*.txt` | weekly |
| Analytics referrers | chatgpt.com, perplexity.ai, claude.ai, gemini.google.com, copilot.microsoft.com; `utm_source=chatgpt.com` | weekly |
| GitHub | referrers, release download counts | weekly (traffic keeps 14 days: save it) |

Same prompts, repeated runs, per engine. Answers vary from run to run, so a single before-and-after pair proves nothing.

## Risks

### Trademark (the largest)

Policy, [LF Projects Trademark Policy](https://lfprojects.org/policies/trademark-policy/), updated 10 May 2024, which lists "KiCad®". Quotes:

- "A trademark should never be used as a verb or noun. A trademark should be used only as an adjective followed by the generic name/noun."
- "A trademark should not be used as part of your product name." and "A trademark should not be used as your domain name or as part of your domain name."
- "Do not use LF Projects trademarks more prominently than your own company, product or service name."
- "You may make fair use of word marks to make true factual statements. But fair use does not permit you to state or imply that the owner of a mark produces, endorses, or supports your company, products, or services."
- "Do not use LF Projects trademarks in a manner that would disparage LF Projects or its projects (e.g., untruthful advertising, false/misleading promotional materials, etc.)."
- Correct: "<your product name> for <mark>", "<your product name> compatible with <mark>". Incorrect: "<mark> <your product name>", "<mark> – <your product name>".
- A notice "should be used on the most prominent and/or first appearance", with ® after the first use.

Registration: USPTO 6568683, "KICAD", class 9, EDA and PCB design software, owner LF Projects, LLC, live ([TSDR](https://tsdr.uspto.gov/statusview/sn90476958)); KiCad says its marks are held by the Linux Foundation ([post](https://www.kicad.org/blog/2021/10/Avoid-links-to-former-kicad-domain/)). Other countries were not checked.

Reading (not legal advice): "KiCad, reimagined." as a 96 px headline puts the mark above the product name and uses it as a noun, for a competing product in the registered class. B1 adds a false comparative claim. A complaint could go to the host, the registrar or GitHub in launch week, and a changed headline would then also cost the indexed title.

Recommendation, in order of safety:

1. Headline "PCB design, rebuilt in Rust." and "Compatible with KiCad® 10 projects." below it. Recommended.
2. Keep the tagline smaller than "Kelvin", never in `title`, domain, repo description or package names.
3. Keep it and email trademarks@lfprojects.org first. No answer within two days of launch is not permission.

Draft, if option 3 (not sent): "I maintain Kelvin, a GPL-3.0-or-later Rust port of KiCad 10 at https://github.com/hridaya423/kelvin. May the project describe itself with the line 'KiCad, reimagined.', with a notice that it is not affiliated with or endorsed by the KiCad project? If not, which wording would you accept?"

Notice for every page, README and listing with room: "KiCad® is a registered trademark of LF Projects, LLC. Kelvin is an independent project and is not affiliated with or endorsed by the KiCad project or LF Projects."

Also: do not use KiCad's logo; "kicad-cli compatible" is a factual statement, keep it as that.

### Other risks

| Risk | Detail | Guard |
| --- | --- | --- |
| Benchmark challenge | The 30 November scoreboard backs the count: 138 jobs have a ratio, the worst is 0.59 (Kelvin faster), KiCad timed out or failed on two more, and no whole-process job used more memory in Kelvin. The weak points: one run per job, compiler processes running at the start, command-line and in-process timers only, while "Faster than KiCad at all 138 jobs" reads as the whole program | re-measure on a clean machine, several runs; always say "command-line jobs" next to the number |
| Community reaction | a one-person port of a loved project with AI in the pitch | credit KiCad on the page; say what it owes; say beta; ask for bug reports |
| Spam penalty | many near-duplicate query pages, machine-translated sets, invented ratings, hidden text, bought links | four real pages; [spam policies](https://developers.google.com/search/docs/essentials/spam-policies) also apply to AI answers |
| New domain | weeks before Google ranks it | GitHub and third-party pages carry week 1 |
| Stale numbers | cached in directories and answers | no numbers in titles, descriptions, listings |

Numbers to swap after re-measuring: `copy.json` (`speed`, `memory`, `agents.stats`, `agents.lines`, `views.stat`, `every`), `every.json`, README, `og.png`, `llms-full.txt` ("Measured speed"), GitHub description. The static HTML follows `copy.json` on its own.

## Not verified

- No query on Google, Bing, DuckDuckGo, Baidu, Yandex or Naver result pages; no positions.
- No baseline of LLM answers. No account was opened anywhere.
- Reddit rules; AlternativeTo rules; Baidu account requirements; Search Console's generative AI inclusion setting (named in Google's guide, screen not seen).
- JSON-LD parses locally but was not run through the Rich Results Test or the Schema.org validator.
- The Windows and Linux binary paths come from `xtask/src/package.rs`, not from an unpacked release.
- The four-tool server and `ax setup` were run on a local Mac build, not on a release file.
- Most Chinese, Japanese and Korean market figures come from vendor blogs.
- Rankings of effect are judgement informed by the sources, not measurements on this product.

Earlier work reused: `~/Honey/phonedriver-launch/research/seo-aeo.md` (pages that win are guide and comparison pages on the vendor's domain; directories rank before a new site), `directories.md` (registry routes), `~/Honey/phone-use/.context/aeo-panel` (prompt panel script).
