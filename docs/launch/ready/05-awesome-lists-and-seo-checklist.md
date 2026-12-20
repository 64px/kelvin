# Awesome Lists, Registries, Directories, and Search/AEO Submission Kit

Repo status as of December 18, 2026: **117+ GitHub stars** (unlocks `awesome-rust` 50-star threshold and `r/macapps` 100-star threshold).
Live site: `https://trykelvin.app` (now includes `/mcp/`, `/kicad/`, `/speed/`, updated `sitemap.xml`, `llms.txt`, `llms-full.txt`, and 12 AEO FAQs).

---

## 1. Ready-to-Open GitHub PRs & Issues

### A. `rust-lang/this-week-in-rust` (DO NOT PR — Closed per Issue #8575)
- **Live policy check (`rust-lang/this-week-in-rust#8575`):** TWiR stopped accepting PRs for `Project/Tooling Updates` after Issue 664 due to volume. Editors now source `Project/Tooling Updates` exclusively from **`r/rust`** (following `r/rust`'s non-code-dump guidelines). Post to `r/rust` instead of opening a TWiR PR.

### B. `rust-unofficial/awesome-rust` (UNLOCKED: 124 stars > 50-star requirement!)
- **File:** `README.md` under `## Applications` -> `### Graphics` (where GPU CAD & design apps like `cadcraft` and `design-os-studio` live; alphabetical right between `flxzt/rnote` and `ivanceras/svgbob`)
- **Line to add:**
```markdown
* [hridaya423/kelvin](https://github.com/hridaya423/kelvin) - Free, open-source (GPL-3.0) PCB design suite rewritten in Rust that opens and saves KiCad 10 projects, with a single wgpu window, built-in native autorouter, and optional MCP server.
```

### C. `joanbono/awesome-kicad` (668+ stars, active)
- **File:** `README.md` under `##### Other` (standalone KiCad-compatible tools; format: `+ [Name](url): description.`)
- **Line to add:**
```markdown
+ [Kelvin](https://github.com/hridaya423/kelvin): Free open-source (GPL-3.0) PCB design suite rewritten in Rust that opens and saves standard KiCad 10 projects, puts all six editors in one wgpu window, adds a built-in native autorouter and 11 format importers, and runs `kicad-cli`-compatible commands faster (independent project, early beta).
```

### D. `aolofsson/awesome-opensource-hardware`
- **File:** `README.md` under `## Board Design` (alphabetical, right before `* [kicad]`)
- **Lines to add:**
```markdown
* [kelvin](https://github.com/hridaya423/kelvin)
  * Open-source (GPL-3.0) PCB design suite rewritten in Rust, compatible with KiCad 10 files, with a single GPU window, built-in autorouter, and optional MCP server
```

### E. `punkpeye/awesome-mcp-servers` (Do AFTER submitting to Glama!)
- **Rule:** Requires a Glama server listing + backlink from `README.md` or `trykelvin.app` first.
- **File:** `README.md` under `Embedded System` (alphabetical)
- **Line to add:**
```markdown
- [hridaya423/kelvin](https://github.com/hridaya423/kelvin) 🦀 🏠 🍎 🪟 🐧 - Free GPL-3.0 PCB design suite in Rust compatible with KiCad 10 projects; exposes a 4-tool MCP server (`kelvin mcp` and live `--attach` mode) for editing copper, running DRC/ERC, and rendering boards.
```

### F. Chinese GitHub Weekly Issues (Self-submissions explicitly invited; huge star multipliers!)
Open an issue on each of these three repos:
- `https://github.com/ruanyf/weekly/issues/new` (阮一峰 科技爱好者周刊)
- `https://github.com/521xueweihan/HelloGitHub/issues/new` (HelloGitHub)
- `https://github.com/GitHubDaily/GitHubDaily/issues/new` (GitHubDaily)

**Ready-to-paste submission:**
```markdown
项目名称：Kelvin
项目地址：https://github.com/hridaya423/kelvin （官网：https://trykelvin.app）
项目协议：GPL-3.0-or-later（开源免费，独立项目，非 KiCad 官方）
项目简介：用 Rust 重写的开源 PCB 电路板设计套件（约 94.6 万行代码，基于 KiCad 10.0.8 引擎与文件格式），原生打开和保存 KiCad 10 项目文件（767 个测试文件字节级无损往返），将原理图、PCB、3D、Gerber、封装、符号六个编辑器整合到单个 wgpu 窗口，内置原生 Rust 自动布线器（支持实时预览、按网络保留/丢弃、一键撤销），并支持导入 Altium/Eagle/立创 EDA 等 11 种格式。在 138 项命令行基准测试中全部快于 KiCad 10.0.8（中位数快 9.3 倍，Jetson Thor DRC 从 29.0 秒降至 1.39 秒，空闲内存降低 59%）。内置可选的 4 工具 MCP 服务器（`kelvin mcp --attach` / `Cmd+J`），支持 Claude Code/Codex/Cursor 在实时画布上预览可撤销修改（8 项盲测 PCB 任务总 token 消耗降低 56.3%），也可完全离线无 AI 独立使用。目前为早期测试版。
```

### G. DO NOT SUBMIT
- `kitspace/awesome-electronics` (strictly forbids adding projects you are personally affiliated with).

---

## 2. Web Directories & MCP Registries (15-Minute Sweep)

| Where | URL | What to submit |
| --- | --- | --- |
| **AlternativeTo** (#1 Google & AI answer for "KiCad alternative"!) | `https://alternativeto.net/software/kicad/` | "Suggest new application" -> **Kelvin**, `https://trykelvin.app`, `https://github.com/hridaya423/kelvin`, Open Source (GPL-3.0), Windows/macOS/Linux, alternative to **KiCad**, **LibrePCB**, **EasyEDA**, **Altium Designer**. |
| **Glama MCP Directory** | `https://glama.ai/mcp/servers` | Click "Add Server", submit `https://github.com/hridaya423/kelvin`. Unlocks `punkpeye/awesome-mcp-servers` PR! |
| **mcpservers.org** (auto-translates to JP/KR/ZH!) | `https://mcpservers.org/submit` | Free form: `Kelvin`, `https://trykelvin.app/mcp/`, `https://github.com/hridaya423/kelvin`. |
| **Official MCP Registry** | `https://modelcontextprotocol.io/registry/quickstart` | `mcp-publisher init`, `login github`, `publish` as `io.github.hridaya423/kelvin` (100-char desc limit). |
| **Changelog News** | `https://changelog.com/news/submit` | Link `https://trykelvin.app` or GitHub; note 946k LOC Rust PCB rewrite, 138/138 faster CLI, 56.3% fewer MCP tokens. |

---

## 3. Search Engine & AEO Indexing (5 Minutes After Deploying `site/`)

Once you commit & deploy the updated `site/` (so `/mcp/`, `/kicad/`, `/speed/`, updated `sitemap.xml`, `llms.txt`, and `llms-full.txt` return HTTP 200 on `trykelvin.app`):

1. **Google Search Console** (`https://search.google.com/search-console`): Verify domain property (`trykelvin.app` via DNS TXT), submit `https://trykelvin.app/sitemap.xml`, request indexing for `/`, `/mcp/`, `/kicad/`, `/speed/`.
2. **Bing Webmaster Tools** (`https://www.bing.com/webmasters`): Import directly from Google Search Console (1 click), verify `sitemap.xml` (feeds Bing, Copilot, DuckDuckGo, and ChatGPT Search).
3. **Brave Search URL submit** (`https://search.brave.com/submit-url`): Submit `https://trykelvin.app/`, `/mcp/`, `/kicad/`, `/speed/` (feeds Brave Search and Claude web search).
4. **IndexNow** (pings Bing, Yandex, Naver, Seznam, Yep, Amazon, Internet Archive at once):
```sh
KEY=$(openssl rand -hex 16)
printf %s "$KEY" > site/public/$KEY.txt
# deploy site/, then run:
curl -s -X POST https://api.indexnow.org/indexnow -H 'Content-Type: application/json' \
  -d "{\"host\":\"trykelvin.app\",\"key\":\"$KEY\",\"urlList\":[\"https://trykelvin.app/\",\"https://trykelvin.app/mcp/\",\"https://trykelvin.app/kicad/\",\"https://trykelvin.app/speed/\"]}"
```
5. **Cloudflare check** (if `trykelvin.app` runs behind Cloudflare): Security -> Bots -> confirm AI Crawler / Search / Agent policies are **Allow** and Bot Fight Mode does not block `OAI-SearchBot`, `Claude-SearchBot`, `PerplexityBot`, `GPTBot`, or `ClaudeBot`.
