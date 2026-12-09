# Agent-native tool design: research, checklist, and Kelvin's agent surface judged against it

Written 2026-12-09 by a research scout. Code read in the frozen worktree `/Users/hridyaagrawal/Honey/kelvin-wt/audit` (commit `98a8c364c`). Every source below was fetched as text in this session and quotes are copied from that text. Reading depth varies: S1 and the Kelvin files were read closely; most other pages I read as the passages ranked highest by keyword plus targeted searches, not line by line, so a lesson listed for a source is what I found there, not a full summary of it. Where a number or claim could not be checked it is marked **[unverified]**.

Layout: Part 1 sources (S1 to S64), Part 2 checklist (62 rules, A to M), Part 3 Kelvin against the checklist, the benchmark, and the 20 ranked changes. Section 3.5 lists what I did not read or verify.

---

# Part 1: Sources

Convention: `S<n>` ids are used in Part 2 and Part 3.

## A. Anthropic

### S1. Writing effective tools for AI agents, with agents
Anthropic Engineering (Ken A et al.), Sep 11, 2025. https://www.anthropic.com/engineering/writing-tools-for-agents
1. Build few, consolidated, workflow-shaped tools, not API wrappers: "Instead of implementing a `list_users`, `list_events`, and `create_event` tools, consider implementing a `schedule_event` tool which finds availability and schedules an event."
2. Overlap hurts: "Too many tools or overlapping tools can also distract agents from pursuing efficient strategies."
3. Return high-signal fields, not low-level ids: resolving "arbitrary alphanumeric UUIDs to more semantically meaningful and interpretable language (or even a 0-indexed ID scheme) significantly improves Claude's precision in retrieval tasks by reducing hallucinations." Offer a `response_format` enum, concise vs detailed (72 vs 206 tokens in their Slack example).
4. Cap and steer: "For Claude Code, we restrict tool responses to 25,000 tokens by default." Use pagination, range selection, filtering, truncation with sensible defaults, and make truncation messages and errors tell the agent what to do next, "rather than opaque error codes or tracebacks".
5. Descriptions are prompts: "think of how you would describe your tool to a new hire"; name parameters unambiguously (`user_id`, not `user`). "Even small refinements to tool descriptions can yield dramatic improvements" (SWE-bench Verified state of the art after description edits).
6. Evaluate: tasks must be realistic and multi-call ("Strong evaluation tasks might require multiple tool calls—potentially dozens"), track "total runtime, number of tool calls, total token consumption, and tool errors", keep a held-out set, and read transcripts.

### S2. Building effective agents
Anthropic (Erik S., Barry Zhang), Dec 19, 2024. https://www.anthropic.com/engineering/building-effective-agents
1. Agents are "just LLMs using tools based on environmental feedback in a loop. It is therefore crucial to design toolsets and their documentation clearly and thoughtfully."
2. "Tool definitions and specifications should be given just as much prompt engineering attention as your overall prompts."
3. "Put yourself in the model's shoes. Is it obvious how to use this tool, based on the description and parameters, or would you need to think carefully about it?" A good definition has example usage, edge cases, input format requirements and boundaries from other tools.
4. (Same appendix, not re-quoted: poka-yoke the arguments so mistakes are hard.) **[unverified in this pass; only the three quotes above were read]**

### S3. Code execution with MCP: building more efficient agents
Anthropic Engineering (Adam Jones, Conor Kelly), Nov 4, 2025. https://www.anthropic.com/engineering/code-execution-with-mcp
1. Two costs of direct tool calling: "loading all tool definitions upfront and passing intermediate results through the context window slows down agents and increases costs."
2. Tools as code on a filesystem so the model reads definitions on demand: "reduces the token usage from 150,000 tokens to 2,000 tokens—a time and cost saving of 98.7%."
3. Intermediate data stays in the sandbox: "For a 2-hour sales meeting, that could mean processing an additional 50,000 tokens."
4. A `search_tools` tool "with a detail level parameter ... (such as name only, name and description, or the full definition with schemas)".
5. Honest cost: "Running agent-generated code requires a secure execution environment with appropriate sandboxing, resource limits, and monitoring."

### S4. Effective context engineering for AI agents
Anthropic Applied AI team (Prithvi Rajasekaran et al.), Sep 29, 2025. https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents
1. Context rot: "as the number of tokens in the context window increases, the model's ability to accurately recall information from that context decreases."
2. "One of the most common failure modes we see is bloated tool sets that cover too much functionality or lead to ambiguous decision points about which tool to use. If a human engineer can't definitively say which tool should be used in a given situation, an AI agent can't be expected to do better."
3. Tools should return "token efficient" information and "encourag[e] efficient agent behaviors".
4. Lightest compaction: "tool result clearing" of old raw results.
5. Sub-agents give "clean context windows" for focused work.

### S5. The "think" tool
Anthropic Engineering, Mar 20, 2025 (author not shown). https://www.anthropic.com/engineering/claude-think-tool
1. A no-op tool that "will not obtain new information or make any changes ... but just log the thought" helps on policy-heavy multi-step tool use (tau-bench).
2. "The most effective approach is to provide clear instructions on when and how to use the 'think' tool ... with examples tailored to your specific use case."
3. "when they were long and/or complex, including instructions about the 'think' tool in the system prompt was more effective than placing them in the tool description."
4. Not free: "does come at the cost of increased prompt length and output tokens".

### S6. Introducing advanced tool use (Tool Search, Programmatic Tool Calling, Tool Use Examples)
Anthropic Engineering (Bin Wu et al.), Nov 24, 2025. https://www.anthropic.com/engineering/advanced-tool-use
1. Definition bloat measured: "58 tools consuming approximately 55K tokens before the conversation even starts ... At Anthropic, we've seen tool definitions consume 134K tokens before optimization."
2. Tool search: "85% reduction in token usage"; accuracy "Opus 4 improved from 49% to 74%, and Opus 4.5 improved from 79.5% to 88.1%".
3. Cache-safe: "Tool Search Tool doesn't break prompt caching because deferred tools are excluded from the initial prompt entirely."
4. Programmatic tool calling: "Average usage dropped from 43,588 to 27,297 tokens, a 37% reduction on complex research tasks."
5. Examples in definitions: "tool use examples improved accuracy from 72% to 90% on complex parameter handling."

### S7. Best practices for Claude Code
Anthropic docs. https://www.anthropic.com/engineering/claude-code-best-practices (redirects to the docs page; date not shown in fetched text **[unverified]**)
1. "Connected servers add their tool names and instructions to the context even when you're not using them, so it's worth turning off the ones you don't need."
2. Where a system has a CLI, "that's usually the easiest way in."
3. CLAUDE.md: if a rule keeps being ignored, "Either the file has grown long enough that the line gets lost, or the line is a rule that can't have exceptions, in which case it belongs in a hook." (Applies to INSTRUCTIONS text.)
4. Give the agent verification commands: "the exact test, typecheck, and lint commands".

### S8. Equipping agents for the real world with Agent Skills
Anthropic Engineering (Barry Zhang, Keith Lazuka, Mahesh Murag), Oct 16, 2025. https://www.anthropic.com/engineering/equipping-agents-for-the-real-world-with-agent-skills
1. "Progressive disclosure is the core design principle": metadata first, SKILL.md body second, bundled files third.
2. "Agents with a filesystem and code execution tools don't need to read the entirety of a skill into their context window ... the amount of context that can be bundled into a skill is effectively unbounded."

### S9. How we built our multi-agent research system
Anthropic Engineering (Jeremy Hadfield et al.), Jun 13, 2025. https://www.anthropic.com/engineering/multi-agent-research-system
1. "token usage by itself explains 80% of the variance" in browse-eval performance: tokens are the lever, so waste is a direct cost.
2. Agents meet "tools with descriptions of wildly varying quality"; give explicit heuristics, "prefer specialized tools over generic ones".
3. A tool-testing agent that "attempts to use the tool and then rewrites the tool description to avoid failures."
4. Debug by watching agents work step by step: "agents continuing when they already had sufficient results, using overly verbose search queries, or selecting incorrect tools."

### S10. Demystifying evals for AI agents
Anthropic Engineering (Mikaela Grace et al.), Jan 9, 2026. https://www.anthropic.com/engineering/demystifying-evals-for-ai-agents
1. Grade the outcome, not the claim: "A flight-booking agent might say 'Your flight has been booked' ... but the outcome is whether a reservation exists in the environment's SQL database."
2. Multiple trials and pass^k: "If your agent has a 75% per-trial success rate and you run 3 trials, the probability of passing all three is (0.75)³ ≈ 42%."
3. Tasks must be fair: "if a task asks the agent to write a script but doesn't specify a filepath, and the tests assume a particular filepath ... the agent might fail through no fault of its own."
4. Isolation: "Each trial should be 'isolated' by starting from a clean environment."
5. Saturation: "Eval saturation occurs when an agent passes all of the solvable tasks, leaving no room for improvement."
6. "You won't know if your graders are working well unless you read the transcripts."

### S11. Effective harnesses for long-running agents
Anthropic Engineering (Justin Young), Nov 26, 2025. https://www.anthropic.com/engineering/effective-harnesses-for-long-running-agents
1. Leave "a clean state at the end of a session" and write a progress file plus git commits so the next session can resume.
2. Failure mode: "Claude's tendency to mark a feature as complete without proper testing." Make verification part of the tool loop.

### S12. Prompt caching (Claude API docs)
Anthropic docs, current (page lists Fable 5.2, Opus 5.5, Sonnet 5.5). https://platform.claude.com/docs/en/build-with-claude/prompt-caching
1. Price weights: "Cache write tokens with a 5-minute TTL are 1.25 times the base input tokens price. Cache write tokens with a 1-hour TTL are 2 times". Cache hits "0.1x" standard; "0.05x" on Opus 5.5 and Sonnet 5.5; "0.025x" on Fable 5.2.
2. Order: "Cache prefixes are created in the following order: tools, system, then messages." A changed tool definition invalidates everything after it.
3. A volatile prefix never hits: "The timestamp differs, so the prefix hash ... differs ... You pay for a fresh cache write on every request and never get a read."
4. Lookback is 20 blocks; minimum cacheable prompt is 512 tokens on the 5.x models.
5. A beta lets you "add a tool, or change a tool's definition, partway through a conversation" without breaking the prefix.

### S13. Define tools (Claude API docs)
https://platform.claude.com/docs/en/agents-and-tools/tool-use/implement-tool-use
1. "Aim for at least 3–4 sentences for each tool description, more if the tool is complex."
2. "Return semantic, stable identifiers ... and include only the fields Claude needs to reason about its next step. Bloated responses waste context."
3. `input_examples`: "about 100 [tokens] for an example with a few flat values and about 200 for one with nested objects."
4. Forcing a tool "skips thinking on every model that accepts forced tool use".

## B. Model Context Protocol specification (revision 2025-11-25)

### S14. MCP spec: Tools
https://modelcontextprotocol.io/specification/2025-11-25/server/tools
1. Tool definition fields: `outputSchema` ("Optional JSON Schema defining expected output structure"), `annotations` ("Optional properties describing tool behavior"), `execution.taskSupport`.
2. Two error classes: "Tool Execution Errors contain actionable feedback that language models can use to self-correct and retry with adjusted parameters" (`isError: true`), versus protocol errors.
3. "clients MUST consider tool annotations to be untrusted unless they come from trusted servers."
4. Tool names: "SHOULD be between 1 and 128 characters"; `tools/list` "supports pagination"; `listChanged` notification.

### S15. MCP spec: Pagination
https://modelcontextprotocol.io/specification/2025-11-25/server/utilities/pagination
"Pagination in MCP uses an opaque cursor-based approach ... Page size is determined by the server, and clients MUST NOT assume a fixed page size."

### S16. MCP spec: Progress and Cancellation
https://modelcontextprotocol.io/specification/2025-11-25/basic/utilities/progress and .../cancellation
"When a party wants to receive progress updates for a request, it includes a `progressToken` in the request metadata." Cancellation is a notification either side may send for an in-flight request.

### S17. MCP spec: Changelog 2025-11-25
https://modelcontextprotocol.io/specification/2025-11-25/changelog
1. "Add experimental support for tasks to enable tracking durable requests with polling and deferred result retrieval (SEP-1686)."
2. "Provide guidance on tool names (SEP-986)", "Allow servers to expose icons as additional metadata for tools" (SEP-973), URL-mode elicitation (SEP-1036), JSON Schema 2020-12 default (SEP-1613).

### S18. MCP spec: Elicitation, Resources, Prompts
https://modelcontextprotocol.io/specification/2025-11-25/client/elicitation, .../server/resources, .../server/prompts
1. Elicitation: "Form mode: Servers can request structured data from users with optional JSON schemas"; the way for a tool to ask a human a question mid-call instead of guessing.
2. Resources are application-controlled context (files, schemas) the client can read without a tool call; prompts are user-invoked templates. (Read as spec text; no quote kept.)

## C. Cloudflare

### S19. Code Mode: the better way to use MCP
Cloudflare Blog (Kenton Varda, Sunil Pai), Sep 26, 2025. https://blog.cloudflare.com/code-mode/
1. "We found agents are able to handle many more tools, and more complex tools, when those tools are presented as a TypeScript API rather than directly. Perhaps this is because LLMs have an enormous amount of real-world TypeScript in their training set, but only a small set of contrived examples of tool calls."
2. "The special tokens used in tool calls are things LLMs have never seen in the wild ... If you present an LLM with too many tools, or overly complex tools, it may struggle".
3. Code lets the model chain calls without a round trip through the model.

### S20. Code Mode: give agents an entire API in 1,000 tokens
Cloudflare Blog, Feb 20, 2026. https://blog.cloudflare.com/code-mode-mcp/
1. "With just two tools, `search()` and `execute()`, the server is able to provide access to the entire Cloudflare API over MCP, while consuming only around 1,000 tokens. The footprint stays fixed, no matter how many API endpoints exist."
2. "an equivalent MCP server without Code Mode would consume 1.17 million tokens"; "99.9%" fewer input tokens.
3. "This entire operation ... took four tool calls."
4. Tool-search alternatives "require a search function that must be maintained and evaluated, and each matched tool still uses tokens."

## D. Practitioners and labs

### S21. We removed 80% of our agent's tools
Vercel (d0 text-to-SQL), Dec 2025 **[date not shown on page; inferred from `ai-sdk@6.0.0`]**. https://vercel.com/blog/we-removed-80-percent-of-our-agents-tools
1. "stripped the agent down to a single tool: execute arbitrary bash commands ... 100% success rate instead of 80%. Fewer steps, fewer tokens, faster responses."
2. "worst case took 724 seconds, 100 steps, and 145,463 tokens before failing. The file system agent completed the same query in 141 seconds with 19 steps and 67,483 tokens".
3. "The best agents might be the ones with the fewest tools. Every tool is a choice you're making for the model."
4. "Invest in documentation, clear naming, and well-structured data."

### S22. Tools: Code Is All You Need
Armin Ronacher, Jul 3, 2025. https://lucumr.pocoo.org/2025/7/3/tools/
1. Prefer code: scripts can run "200, or even 300 times without requiring any further inference".
2. "current MCP will always be harder to use than writing code, primarily due to the reliance on inference."
3. Humans can debug a script; MCP calls are "a gamble and incredibly hard to debug".

### S23. Skills vs Dynamic MCP Loadouts
Armin Ronacher, Dec 13, 2025. https://lucumr.pocoo.org/2025/12/13/skills-vs-mcp/
1. Skills "do not actually load a tool definition into the context ... All it learns from the skill are tips and tricks for how to use these tools more effectively."
2. MCP descriptions end up "both too long to eagerly load it, and too short to really tell the agent how to use it."
3. His practice: have the agent write its own tool as a skill that stays "under my control".

### S24. Context Engineering for AI Agents: Lessons from Building Manus
Yichao "Peak" Ji, Manus, Jul 18, 2025. https://manus.im/blog/Context-Engineering-for-AI-Agents-Lessons-from-Building-Manus
1. "KV-cache hit rate is the single most important metric for a production-stage AI agent." Claude Sonnet: "cached input tokens cost 0.30 USD/MTok, while uncached ones cost 3 USD/MTok—a 10x difference."
2. "A common mistake is including a timestamp—especially one precise to the second—at the beginning of the system prompt."
3. Do not change tool lists mid-run: "any change will invalidate the KV-cache for all subsequent actions"; mask logits instead; "consistent prefixes—e.g., all browser-related tools start with `browser_`".
4. File system as context: observations "can be huge"; externalize and keep restorable pointers.
5. "Keep the Wrong Stuff": leave failed actions and errors visible so the model updates its beliefs.

### S25. 12-Factor Agents
Dex Horthy, HumanLayer, 2025. https://github.com/humanlayer/12-factor-agents
1. Factors 3, 4, 9: "Own your context window", "Tools are just structured outputs", "Compact Errors into Context Window".
2. Factor 10: small, focused agents; factor 5: "Unify execution state and business state"; factor 6: launch/pause/resume with simple APIs.

### S26. Writing a good CLAUDE.md
HumanLayer blog, 2025 (date not shown in fetched text). https://www.humanlayer.dev/blog/writing-a-good-claude-md
1. "Frontier thinking LLMs can follow ~150-200 instructions with reasonable consistency. Smaller models can attend to fewer instructions ... Smaller models get MUCH worse, MUCH more quickly." (The article attributes this to research it does not name here; treat the number as **[unverified]**.) Applies to the always-on call sheet.
2. "Length-wise, the less is more principle applies as well ... general consensus is that < 300 lines is best ... At HumanLayer, our root CLAUDE.md file is less than sixty lines."
3. "we can leverage the principle of Progressive Disclosure to ensure that claude only sees task- or project-specific instructions when it needs them."
4. "Never send an LLM to do a linter's job ... always use deterministic tools whenever you can": put checks in code, not in prose.

### S27. How to Build an Agent
Thorsten Ball, Amp (Sourcegraph), Apr 15, 2025. https://ampcode.com/how-to-build-an-agent
1. "A description to tell the model what the tool does, when to use it, when to not use it, what it returns and so on."
2. Minimal loop is "just ... tool_use ... lookup the tool by name in our local registry ... If it's an error, we flip a boolean. That's it."
3. The craft is in "giving it the right feedback at the right time" and "better tooling around the tools".

### S28. Block's Playbook for Designing MCP Servers
Block Engineering, Jun 16, 2025. https://engineering.block.xyz/blog/blocks-playbook-for-designing-mcp-servers
1. "It's usually better to start top-down from the workflow that needs to be automated, and work backwards (in as few steps as possible) to define tools".
2. "LLMs are improving at planning but still it's hard for them to chain together 20 tool calls today so design your tools in a way that requires less chaining."
3. "files over 400kB in size raise a tool execution error. This is because we find LLMs are smart enough to work around this by using shell commands like `sed -n '500,1000p'`."
4. "each tool should stick to a single risk level—read-only (low risk) or non-read (higher risk)."
5. Consolidated `get_team_members`, `get_team_projects` into one `get_team_info`.

### S29. Context Rot
Chroma Research, Jul 14, 2025. https://research.trychroma.com/context-rot
"As context length increases, performance consistently degrades across all models." "Even a single distractor reduces performance relative to the baseline."

### S30. TOON (Token-Oriented Object Notation)
toon-format project and benchmarks. https://github.com/toon-format/toon
1. "Its sweet spot is uniform objects – same fields across items ... For deeply nested or non-uniform data, JSON may be more efficient."
2. "[N] declares how many rows, {fields} how wide – so truncated or malformed output can't slip through."
3. Example: "~117 (JSON) → ~66 (TOON) ... Saved ~51 tokens (-43.6%)"; retrieval accuracy benchmark over "244 data retrieval questions on 4 models". Absolute counts are tokenizer-specific.
4. Caveat: "some deployments ... process compact JSON faster despite the higher token count. Measure".

### S31. Dynamic context discovery
Cursor, Jan 2026 **[date not shown in fetched text]**. https://cursor.com/blog/dynamic-context-discovery
1. "Only the necessary data is pulled into the context window." Turn "long tool responses into files" the agent can grep.
2. MCP tools listed by name in a folder: "reduced total agent tokens by 46.9% (statistically significant ...)".

### S32. Context Engineering for Agents
LangChain blog, 2025 (author and date not shown in fetched text). https://blog.langchain.com/context-engineering-for-agents/
Four strategies: "write, select, compress, and isolate".

### S33. Don't Build Multi-Agents
Walden Yan, Cognition, Jun 12, 2025. https://cognition.ai/blog/dont-build-multi-agents
"Share context, and share full agent traces, not just individual messages"; "Actions carry implicit decisions, and conflicting decisions carry bad results".

### S34. Memory Blocks
Letta, May 14, 2025. https://www.letta.com/blog/memory-blocks
"The effectiveness of an LLM agent largely depends on how well its context window is managed - what information is kept, what is discarded, and how it's organized."

### S35. Simon Willison on context engineering and on code execution with MCP
https://simonwillison.net/2025/Jun/27/context-engineering/ (Jun 27, 2025) and https://simonwillison.net/2025/Nov/4/code-execution-with-mcp/ (Nov 4, 2025)
1. Context engineering is "a better alternative to prompt engineering".
2. "What if you could turn MCP tools into code functions instead, and then let the LLM wire them together with executable code?"; tool definitions on disk "take up no tokens at all".

## E. Vendors, servers, speakeasy

### S36. OpenAI function calling guide
https://platform.openai.com/docs/guides/function-calling (current)
1. "Aim for fewer than 20 functions available at the start of a turn at any one time, though this is just a soft suggestion. Use tool search to defer large or infrequently used parts".
2. "Use namespaces to group related tools by domain, such as crm, billing, or shipping."
3. Strict structured schemas with `additionalProperties: false`.

### S37. New tools for building agents / Responses API
OpenAI, Mar 11, 2025. https://openai.com/index/new-tools-for-building-agents/
Responses API plus Agents SDK, with "tracing and evaluations" so developers "can evaluate agent performance".

### S38. Apps SDK: MCP server
OpenAI Developers (current). https://developers.openai.com/apps-sdk/concepts/mcp-server
"Each tool has a name, description, input schema, and optional output schema. These fields help the model decide when to call the tool and how to use its result." "Tool results should work without custom UI. Return concise text or structured content".

### S39. GitHub: agentic primitives and context engineering; GitHub MCP server
GitHub Blog, Oct 13, 2025 (https://github.blog/ai-and-ml/github-copilot/how-to-build-reliable-ai-workflows-with-agentic-primitives-and-context-engineering/) and the server README (https://github.com/github/github-mcp-server)
1. Blog: "Giving each chat mode only the tools it needs keeps your AI workflows safe, organized, and professionally separated—just like real-world roles and permissions."
2. Blog: instructions "embed your team's knowledge directly into the AI's reasoning process" instead of repeating it each conversation.
3. README: tools are grouped in toolsets and selected by allow-list: `github-mcp-server --toolsets repos,issues,pull_requests,actions,code_security`; it also documents "read-only mode".

### S40. Design MCP tools
Speakeasy, 2025 **[date not shown]**. https://www.speakeasy.com/mcp/tool-design
1. "LLMs become unreliable when exposed to more than 30-40 tools." **[their claim; no study cited on the page]**
2. "inconsistent tool names create cognitive overhead for agents. When agents learn patterns, they expect consistency."
3. Put "workflow context" and "preparatory tasks" in descriptions; ship focused toolsets.

### S41. Stripe MCP
Stripe docs (page shows a notice dated 2027-01-11 for key migration). https://docs.stripe.com/mcp
"Turn on your MCP client's tool-approval setting so you can review tool calls before they run, and exercise caution when using the Stripe MCP with other servers to avoid prompt injection attacks." Restricted agent keys replace full-access keys: scope the credential.

### S42. Playwright MCP
Microsoft. https://github.com/microsoft/playwright-mcp
1. Works through "structured accessibility snapshots, bypassing the need for screenshots or visually-tuned models".
2. Its own README says CLI beats MCP for coding agents: "CLI invocations are more token-efficient: they avoid loading large tool schemas and verbose accessibility trees into the model context".

## F. Papers and benchmarks

### S43. SWE-agent: Agent-Computer Interfaces Enable Automated Software Engineering
Yang et al., arXiv 2405.15793 (May 2024, NeurIPS 2024). https://arxiv.org/abs/2405.15793
"LM agents represent a new category of end users with their own needs and abilities, and would benefit from [specially designed interfaces]". (The ACI result: purpose-built commands, concise feedback and guardrails beat a raw shell.) Quote is the abstract text; per-component ablation numbers not read **[unverified]**.

### S44. MCP-Bench
Wang et al., arXiv 2508.20453 (Aug 2025). https://arxiv.org/abs/2508.20453
"connects LLMs to 28 representative live MCP servers spanning 250 tools" and tests "cross-tool coordination, precise parameter control, and planning/reasoning".

### S45. MCP-Universe
Luo et al., arXiv 2508.14704 (Aug 2025). https://arxiv.org/abs/2508.14704
"existing benchmarks are overly simplistic and fail to capture real application challenges such as long-horizon reasoning and large, unfamiliar tool spaces."

### S46. LiveMCPBench
Mo et al., arXiv 2508.01780 (Aug 2025). https://arxiv.org/abs/2508.01780
"there is still a large gap between real-world MCP usage and current evaluation: they typically assume single-server settings and directly inject tools into the model's context".

## G. CAD and EDA for agents

### S47. Blender MCP
ahujasid. https://github.com/ahujasid/blender-mcp
The usable core is a code-execution tool plus a "Compact scene summary, one line per object with the fields you pick ... drill in with root or query"; screenshot/viewport tool for visual check.

### S48. KiCad MCP server (lamaalrajih)
https://github.com/lamaalrajih/kicad-mcp
A thin MCP over project listing, DRC and BOM style tools for an existing KiCad install (README read; per-tool behaviour not verified **[unverified]**).

### S49. tscircuit
https://github.com/tscircuit/tscircuit
"Describe components and connections in code, preview your schematic and PCB in 2D and 3D, and export manufacturing files": the design is source code, which agents edit natively.

### Part 1 addendum: more labs, vendors and CAD/EDA

### S50. Figma MCP server: tools and prompts
Figma developer docs (current; date not shown). https://developers.figma.com/docs/figma-mcp-server/tools-and-prompts
1. A layered read path for big documents: `get_metadata` "Gets a lightweight XML outline of a selection", then `get_design_context` on only the parts needed; "`get_design_context` ... is the main tool. The others provide extra input for it, or are useful when a selection is too large".
2. Cost flagged in the tool text itself: "Screenshots use more tokens, so leave this on unless you're concerned about token limits."
3. Long jobs have a status and a cancel tool: `weave_run_tool`, `weave_get_tool_run_output`, `weave_cancel_tool_run`.
4. Design-tool precedent for a CAD/EDA agent: outline first, detail on demand, picture as a separate opt-in.

### S51. Flux Copilot: Under the Hood
Flux (flux.ai), 2025 (date not shown). https://www.flux.ai/p/blog/flux-copilot-under-the-hood
1. A PCB agent grounded in structured data: "an AI agent with access to real tools, structured data, and your active design context ... the parts you've used, their interconnections, net names, designators, and annotations".
2. A library tool queried live: "When you ask for a part, it's not guessing from memory; it's querying a live, structured catalog" (773,000+ public parts with datasheets).
3. Honest failure mode: "some actions may succeed, others may only partially complete, and some prompts might be misunderstood altogether."

### S52. Codex Prompting Guide
OpenAI cookbook (GPT-5 Codex), current. https://developers.openai.com/cookbook/examples/gpt-5/codex_prompting_guide
1. "We see the best results when the name of the tool, the arguments, and the output are as close as possible to those from the underlying command, so it's as in-distribution as possible for the model."
2. Names: "'search' is ambiguous but 'semantic_search' clearly indicates what the tool does"; "'Query' would be a good param name".
3. "When multiple tool calls can be parallelized ... make these tool calls in parallel instead of sequential": read-only tools must be marked so a client can do it.

### S53. Apply Patch (OpenAI API docs)
https://developers.openai.com/api/docs/guides/tools-apply-patch
1. One structured edit format for create/update/delete (V4A diff) instead of many edit tools.
2. "Atomicity: Decide whether you want 'all-or-nothing' semantics (rollback if any patch fails) or per-file success/failure."
3. "The model can then adjust future diffs ... based on these error messages": the failure text is part of the loop.

### S54. GPT-4.1 Prompting Guide
OpenAI cookbook, 2025 (date not shown). https://developers.openai.com/cookbook/examples/gpt4-1_prompting_guide
1. "encourage developers to exclusively use the tools field to pass tools, rather than manually injecting tool descriptions into your prompt".
2. "name tools clearly to indicate their purpose and add a clear, detailed description ... for each tool param, lean on good naming and descriptions."
3. For complex tools, "provide examples of tool usage" in a separate section, not the description.

### S55. A2A Protocol specification
A2A Protocol project (a2a-protocol.org), current. https://a2a-protocol.org/latest/specification/
1. Durable task model: states `TASK_STATE_SUBMITTED, WORKING, COMPLETED, FAILED, CANCELED, REJECTED, INPUT_REQUIRED, AUTH_REQUIRED`; operations include `Get Task`, `Cancel Task`, streaming.
2. "Messages SHOULD NOT be used to deliver task outputs. Results SHOULD BE returned using Artifacts associated with a Task."
3. `INPUT_REQUIRED` is the protocol's own "ask the human/agent" state.

### S56. Function calling with the Gemini API
Google AI, current. https://ai.google.dev/gemini-api/docs/function-calling.md.txt
1. "Every function declaration you send is billed as input tokens on every request, and tool selection accuracy declines as the number of candidates grows. Once you pass roughly 20 to 30 tools, consider tool retrieval."
2. "Deferred tools contribute only their name and description to the initial context. Gemini loads the full schema when it needs it."
3. Parallel and compositional (sequential) calls are first-class.

### S57. Agent Development Kit (ADK) overview
Google. https://google.github.io/adk-docs/
Read for the framework's stance: a small structure first, "add functionality and complexity as you need it"; observability via Cloud Trace. Minor source; no design rule drawn from it beyond tracing.

### S58. The Context Window Problem
Factory, Aug 25, 2025. https://factory.ai/news/context-window-problem
1. "Smarter models may reduce, but will not eliminate, the need for disciplined scaffolding around them."
2. A "Context Stack" that "progressively distills 'everything the company knows' into 'exactly what the Droid needs right now'": layered overviews first, detail on demand.

### S59. Sentry MCP
Sentry docs. https://docs.sentry.io/product/sentry-mcp/
"When scoped, tools automatically default to the constrained org/project and unnecessary discovery tools are hidden." Scope the session once; drop tools that scope makes pointless.

### S60. Vercel AI SDK: Tools
https://ai-sdk.dev/docs/foundations/tools
"`inputSchema`: A Zod schema or a JSON schema that defines the input required for the tool to run. The schema is consumed by the LLM, and also used to validate the LLM tool calls." The description "can influence when the tool is picked."

### S61. Cloudflare Agents docs: Model Context Protocol
https://developers.cloudflare.com/agents/model-context-protocol/
1. "Newer clients use Code Mode instead: the model writes code that calls your tools and loads only the definitions it needs. You can apply the same pattern on the server".
2. Counterweight to Kelvin's text-only choice: "Strict MCP clients validate tool calls against inputSchema and tool results against outputSchema, and reject tools whose results do not match. Define both schemas for every tool, and return structuredContent that matches outputSchema."

### S62. Introducing the Model Context Protocol
Anthropic, Nov 25, 2024. https://www.anthropic.com/news/model-context-protocol
"an open standard that enables developers to build secure, two-way connections between their data sources and AI-powered tools". Background only.

### S63. Pricing (Claude Platform docs)
https://platform.claude.com/docs/en/about-claude/pricing (fetched text; the model price table itself did not render in the fetch, so base and output prices are **[unverified here]**)
Read: cache-hit multiplier "Claude Sonnet 5.5 0.05x $0.10 USD" (so base input $2 per MTok); Batch API "50 percent discount"; data residency "1.1x". Kelvin's own cost metric divides USD by `2.0e-6` per token (`xtask/src/bench_ax/report.rs:88`), consistent with $2 per MTok input.

### S64. Replit Agent v2; Linear MCP; Notion MCP
Replit blog, Feb 25, 2025 (https://blog.replit.com/agent-v2): "v2 is much less likely to get stuck on the same bug. Instead of getting caught in loops, it knows when to step back and rethink its approach." Linear (https://linear.app/docs/mcp): a centrally hosted server with tools "for finding, creating, and updating objects ... with more functionality on the way". Notion (https://developers.notion.com/docs/mcp-supported-tools): tools grouped by job category with "a suggested prompt to try". Thin sources; used only as evidence that vendor MCP servers are workflow-grouped and remote-hosted.

### Sources that did not open or add nothing
Stainless MCP blog (404), Sentry blog (stub page, 429 bytes), Stripe design write-up (only the docs page above exists in my fetch), Zoo/KittyCAD docs (PyPI page returned a stub; only a search summary, not opened, so **not cited**), atopile (an Altium page was fetched but not read in detail, **not cited**), Onshape and Fusion MCP (not found), Letta beyond S34, Replit and Cognition SWE-grep (not opened). I did not read the OpenAI practical-guide PDF (binary fetch), so it is not cited.

### Count
Distinct pages opened and used: 64 numbered sources (S1 to S64) covering about 74 pages: 68 distinct URLs are listed above, plus the MCP cancellation, resources and prompts pages, the ar5iv full text of S43 and the HTML papers of S44 and S46, which I opened but cite under their source number. Pages opened and not cited: the OpenAI practical-guide PDF (binary, not parsed), Stainless (404), the Sentry blog stub.

Extra quotes from the full-text papers (fetched after the first pass):
- S43 (SWE-agent, full text): "The ACI uses guardrails to prevent common mistakes, and an agent receives specific, concise feedback about a command's effects at every turn." Search "returns at most [N] results for each search query; if a search exceeds this number, we do not report the results and instead suggest that the agent write a more specific query."
- S46 (LiveMCPBench): "while Claude-Sonnet-4 achieves a 78.95% task success rate, the majority of widely used frontier models remain in the 30–50% range"; failure class "granularity mismatch with tool capabilities" (asking for one omnipotent tool when specialised ones exist).
- S44 (MCP-Bench): models "all surpassing 98% in schema compliance and valid tool naming. However, substantial differences emerge in higher-level reasoning": argument syntax is solved; planning is the gap, so design for fewer decisions per task.

---

# Part 2: Checklist of design rules for an agent-native tool

Format: **Rule.** Why [sources]. Test.

Price weights used in K (from S12, S24, S63, and Kelvin's own bench weights): fresh input 1x; cache write 1.25x (5 min TTL) or 2x (1 h); cache read 0.1x on most models, 0.05x on Sonnet 5.5 and Opus 5.5, 0.025x on Fable 5.2; output about 5x input (this ratio is Kelvin's bench weight, `docs/progress/v02-ax-eff.md`; the Anthropic price page text did not render the output price, **[unverified]**).

## A. Tool count and naming
- **A1. Keep the always-on surface small and constant-size: 2 to 10 tools, or a search-plus-execute pair over a typed API.** Why: "bloated tool sets ... lead to ambiguous decision points" [S4]; 58 tools = ~55K tokens [S6]; Cloudflare's 2 tools cover 2,500 endpoints in ~1,000 tokens [S20]; OpenAI "fewer than 20" [S36], Gemini "20 to 30" [S56]; d0 went from many tools to one and from 80% to 100% [S21]. Test: count tools and tokens of `tools/list` plus instructions; run the eval with the surface doubled and halved and watch accuracy.
- **A2. Make each tool a workflow, not an endpoint wrapper.** Why [S1: `schedule_event`; S28: "start top-down from the workflow"]. Test: from eval traces list the 3-call chains that always repeat; each is a candidate verb.
- **A3. Names: consistent, semantic, verb-object, one namespace prefix, no generic words.** Why [S1, S40, S52: "search is ambiguous but semantic_search"; S24 consistent prefixes]. Test: A/B two naming schemes on the eval; count wrong-tool calls.
- **A4. One risk level per tool: split read from write.** Why [S28; S14 annotations]. Test: list tools; every tool is either read-only or not; permission prompts per session.
- **A5. The tool list and its text are byte-stable across a session and across releases except when the content truly changes.** Why: a changed tool definition invalidates the whole cached prefix [S12, S24, S6]. Test: hash `tools/list` and `instructions` in CI; fail on a diff that is not intended.

## B. Descriptions and instructions
- **B1. Each description says what it does, when to use it, when not to, what it returns, its limits, in 3 to 4 sentences or more for complex tools.** Why [S13, S27, S2, S1]. Test: give a fresh agent only the descriptions and five tasks; count wrong-tool and wrong-argument calls.
- **B2. Keep always-loaded text short and universal; move everything else to progressive disclosure (search tool, skill files, resources).** Why [S7 "line gets lost", S8, S26, S31, S23, S3]. Test: token budget in CI; for each sentence in the instructions, the share of eval tasks where removing it changes the outcome (ablation).
- **B3. No benchmark-shaped or case-shaped text in universal descriptions; put examples in schema `input_examples` that validate.** Why: examples add accuracy (72 to 90%) [S6] at ~100 to 200 tokens each [S13], but text fitted to eval tasks inflates scores [S10 on fairness, S1 held-out]. Test: delete the example text and re-run on a held-out set; the score must not drop on unseen tasks.
- **B4. Put the workflow order and preparation steps into the description of tools that depend on them.** Why [S40, S28]. Test: trace shows the preparatory call before the dependent call in more than 95% of runs.
- **B5. Respect client limits on instruction length** (Claude Code cuts server instructions near 4,096 characters, measured by Kelvin's lane, `docs/progress/v02-ax-eff.md`). Test: a stub server probe per client.

## C. Input schema design
- **C1. Strict, typed, named parameters: enums for closed sets, `required` lists, `additionalProperties: false`, names that carry the type (`user_id`).** Why [S1, S36, S60]. Test: invalid-argument rate per tool in eval; target under 2%.
- **C2. One unit system on every parameter (or mandatory unit suffix); never infer units from the parameter's name.** Why: poka-yoke principle [S2], interface guardrails [S43]. Test: property test that every length argument accepts `"1.27mm"` and that bare numbers mean the same unit in every tool.
- **C3. Accept human names; echo the canonical id back; offer did-you-mean.** Why [S1: names beat UUIDs; S43]. Test: feed misspelled and aliased names; the error must name the closest valid one.
- **C4. Avoid a tool whose arguments are a one-of over unrelated modes; or make the schema a discriminated union that the model can read.** Why: ambiguity at call time is the most common failure [S4]. Test: mode-confusion error count in eval.
- **C5. Add `input_examples` for tools with nested or format-sensitive inputs.** Why [S6, S13]. Test: argument-error rate before and after.

## D. Output design
- **D1. Concise by default; a `fields` or `detail` parameter expands.** Why [S1: 72 vs 206 tokens; S3: detail-level parameter; S47]. Test: tokens per reply on the eval; agents rarely need a second call to expand.
- **D2. Hard size cap per reply, with truncation that says what to do and a way to get the rest (cursor, offset, or a file path to read/grep).** Why [S1: 25,000-token cap and steering; S15 opaque cursors; S31 long results become files; S43 "do not report the results and instead suggest that the agent write a more specific query"; S28]. Test: call the biggest query on the biggest board; the reply is under the cap and a follow-up retrieves the remainder without repeating the first page.
- **D3. Use a compact encoding for uniform rows (tabular, with row count and field list).** Why [S30: ~44% fewer tokens than formatted JSON on its example, with row count and fields guarding truncation]. Test: measure tokens on your real replies across at least two tokenizers; keep JSON for non-uniform data.
- **D4. Return proof of effect in the same reply: what changed, what got worse or better, what is not yet saved.** Why [S11 "mark a feature as complete without proper testing"; S10 outcome vs claim]. Test: count verification calls after mutations in eval; target zero.
- **D5. One data channel per reply, chosen for the actual client.** Why: Claude Code gives the model `structuredContent` and drops the text when both are present (Kelvin lane's cited issues #79944, #111999, in `docs/progress/v02-ax.md`) while strict clients validate `outputSchema` [S61]. Test: per client, send one reply and inspect what the model sees.
- **D6. Round trip: every id or handle in a reply is accepted as input anywhere.** Why [S1, S13, S24]. Test: take every handle from every reply type and feed it to every name argument.

## E. Errors as guidance
- **E1. Execution failures return `isError: true` with cause, a concrete fix, and the valid choices; protocol errors are only for protocol faults.** Why [S14, S1, S53]. Test: for 30 seeded bad calls, a fresh agent corrects itself in one retry in more than 90%.
- **E2. A failed mutation changes nothing and says so.** Why [S53 atomicity, S25 factors 5 and 6]. Test: fail the 3rd step of a 5-step batch; state equals before.
- **E3. Never say "clean" when the check did not run, was capped, or covered only part.** Why [S10: graders must be checked; the Kelvin critics found region DRC false negatives]. Test: seed an error outside the checked scope; the reply must say "not checked", not "0".
- **E4. Keep failed attempts visible in context; do not hide errors.** Why [S24 "Keep the Wrong Stuff"]. Test: transcript review.

## F. Code execution against many tools
- **F1. For a large surface, expose `search` and `execute` over a typed API instead of N tools.** Why [S19, S20, S3, S22, S61]. Test: tokens of tool definitions vs an equivalent direct-tool server; task success on a 30-task eval.
- **F2. Intermediate data stays in the sandbox; the script returns the summary.** Why: 43,588 to 27,297 tokens (-37%) [S6]; 150K to 2K [S3]. Test: compare transcript tokens for a task that touches 500 items.
- **F3. Sandbox with CPU, wall and memory limits, no ambient network or file access, and errors that say which limit hit.** Why [S3]. Test: infinite loop, huge allocation, file read outside project.
- **F4. Typed signatures discoverable on demand, with detail levels (name, signature, full doc).** Why [S3, S20, S56 deferred tools]. Test: an agent that has never seen the API completes a task using only `search`.
- **F5. Add a composite verb only when real traces show a repeated chain; never from the eval's own tasks.** Why: scripts are re-authored each run (output tokens at ~5x) [S6]; but verbs shaped to the benchmark inflate scores [S10, S1]. Test: verb usage in held-out and production traces.

## G. State, sessions, idempotency, dry run and undo
- **G1. Every mutation has a dry run that returns the same report without changing state.** Why [S1, S53]. Test: preview then apply gives the same report; preview leaves the revision unchanged.
- **G2. Undo and redo per call; batches are all-or-nothing.** Why [S53, S25]. Test: apply N calls, undo N, byte-compare files.
- **G3. Create-verbs are upserts or fail with "already exists, use X".** Why: retries after timeouts must be safe [S25 factor 6; S53]. Test: run each mutating call twice; the second changes nothing or errors clearly.
- **G4. Persisted vs in-memory state is always stated.** Why [S11 clean state, S24 file as memory]. Test: after every mutation the reply names unsaved files.
- **G5. Gate irreversible writes on verification.** Why [S11, S10]. Test: seeded rule violation blocks the save and the reply names it.

## H. Long jobs, progress and cancel
- **H1. A job over a few seconds returns a job id and is polled or awaited (MCP tasks, A2A task states).** Why [S17, S55, S50]. Test: a 5-minute job does not time out the call.
- **H2. Progress notifications keyed by `progressToken` for anything over ~5 s.** Why [S16]. Test: client log shows monotonic progress.
- **H3. Cancel is honored within a second; state after cancel is consistent.** Why [S16, S55, S50]. Test: cancel mid-run, then undo and check.
- **H4. A time limit yields a resumable partial result with its state, not a bare failure.** Why [S11]. Test: a run killed at the limit can be continued from the reply.

## I. Images and spatial data for models
- **I1. Prefer structured spatial queries (near, box, distance, coordinates) to pictures; offer a picture as a separate, cropped, annotated call.** Why [S42 accessibility snapshots; S50 outline first, screenshot optional; S47 compact scene summary]. Test: tasks solved with zero images vs with.
- **I2. Cap image size (tokens ≈ w×h/750) and annotate with the labels the agent needs (refs, nets, violation numbers), with a coordinate frame to map pixels to world units.** Why [Anthropic vision formula quoted in Kelvin's measurement doc; S50]. Test: round-trip a pixel to a coordinate and back within one grid unit.
- **I3. Crop by object (`focus`) not only by box.** Why [S1: names over coordinates]. Test: count calls to get a legible picture of a given part.

## J. Discoverability and progressive disclosure
- **J1. A search tool over commands with three detail levels.** Why [S3, S20, S6, S36]. Test: top-3 hit rate on 50 natural-language needs.
- **J2. Long reference (API types, command catalogs) lives in a skill or file loaded on demand, not in the always-on prompt.** Why [S8, S23, S31]. Test: a token-per-turn budget; the skill loads in under 20% of runs.
- **J3. State-aware `next` hints in replies.** Why [S1 steering, S43 specific feedback, S53]. Test: fraction of follow-up calls that are a listed hint.
- **J4. Static references as MCP resources where the client supports them.** Why [S18]. Test: client support matrix; optional.

## K. Caching and token economics
- **K1. Prefix stability: no timestamps, counters, random ids or reordered tools before the variable part; append-only context.** Why [S24, S12]. Test: cache-hit ratio per turn in real transcripts (>90% after turn 1).
- **K2. Optimize in this order: number of turns, output tokens (≈5x), new context written (1.25x to 2x), then fresh input, then cached prefix (0.025x to 0.1x).** Why: the prefix is cheap per turn once cached; everything new is not [S12, S24]. Kelvin's own decomposition before tuning: cache write x2 51.8k, output x5 45.8k, cache read x0.05 14.3k of ~112k per dev task (`docs/progress/v02-ax-eff.md`). Test: report the three parts separately per task, never one sum.
- **K3. Do not change the tool list or definitions mid-session; use deferred loading instead.** Why [S6, S12, S24]. Test: tool-list notifications per session = 0.
- **K4. Measure cold and warm separately.** Why: a cold first turn wrote 12.6k tokens against 3.5k warm, about 17k weighted per run [Kelvin `v02-ax-eff.md`]. Test: report both.

## L. Evaluation
- **L1. Tasks are realistic, multi-step and verified on the outcome in the environment.** Why [S1, S10]. Test: each task fails on the unmodified start state and passes on a hand solution; a plausible wrong answer fails.
- **L2. A held-out set that tuners never see, not even as task text in the repo; refresh it when read.** Why [S1 "held-out test sets ... did not overfit", S10 saturation]. Test: git history: no commit that mentions a held-out task id before the final measurement.
- **L3. Several trials per task; report pass^k and variance; read transcripts.** Why [S10]. Test: k ≥ 3, show per-repeat numbers.
- **L4. More than one model tier and more than one client.** Why: argument syntax is solved by strong models but "substantial differences emerge in higher-level reasoning" [S44]; frontier models range 30 to 79% on tool-navigation [S46]. Test: run the suite on a small model and on a second client.
- **L5. Report success, calls, tokens (split), tool errors, wall time.** Why [S1, S9: "token usage by itself explains 80% of the variance"]. Test: the report has all five.
- **L6. Compare against the strongest simple alternative, not a weak one.** Why: d0's winner was plain bash [S21]; Playwright's own README prefers CLI+skills [S42]. Test: include an arm where the agent uses the tool's plain CLI and files.
- **L7. Add harder tasks as the suite saturates.** Why [S10]. Test: pass rate below 90% on at least a third of tasks.

## M. Safety and permissions
- **M1. Declare annotations: `readOnlyHint`, `destructiveHint`, `idempotentHint`, `openWorldHint`; treat them as hints.** Why [S14, S1, S28]. Test: tools/list shows them; client permission prompts for read-only tools drop to zero.
- **M2. Least privilege and scope once per session.** Why [S41 restricted agent keys, S59 scoped tools]. Test: a scoped session cannot reach another project.
- **M3. Human approval for irreversible actions; use elicitation for questions that are not the model's to answer.** Why [S41, S18, S14 "human in the loop"]. Test: a destructive call without approval fails.
- **M4. Treat design files and text from the project as untrusted data.** Why [S41 prompt injection]. Test: a file containing instructions does not change behaviour.
- **M5. Generated code runs in a sandbox with a permission model.** Why [S3]. Test: see F3.

---

# Part 3: Kelvin against the checklist

All paths are in the frozen worktree `/Users/hridyaagrawal/Honey/kelvin-wt/audit` (commit `98a8c364c`). Function names are given because the live branch moves. "Estimate" marks my own number, not a measurement.

## 3.0 What Kelvin's agent surface is (read, not assumed)

- Default MCP surface: four tools, `open`, `do`, `render`, `search` (`crates/cli/src/surface.rs` `tools()`; pinned by `crates/cli/src/session.rs` test `the_default_surface_is_four_tools_within_4600_bytes`, cap 4,600 B for `tools/list` and 8,700 B with instructions). Older surfaces are still reachable: ten tools through `legacy_surface()` and the full list through `--full-tools` (`session.rs:43-66`). The lane measured the old full list at 650 tools, 637,111 bytes, about 159,277 tokens (`docs/progress/v02-ax.md:548`).
- Server instructions: `kelvin_ax::do_tool::INSTRUCTIONS` (`crates/ax/src/do_tool.rs:12`), 3,962 characters by my count, kept under 4,096 on purpose (test `the_instructions_fit_what_claude_code_passes_on`, `do_tool.rs:444`). The `do` description is 1,884 characters (`surface.rs:15`), `open` 333 (`surface.rs:13`).
- `do` takes one of `code` (a JavaScript function body over a synchronous `kelvin.*` API), `plan` (a list of engine commands), `plugin`, or `undo`, plus `preview`, `verify`, `save` and `path` (`do_tool.rs:77` `TAKES`; `surface.rs:38` `do_schema`). After a change it runs DRC and ERC before and after, reports what got worse or better, and writes files only if no new error appears (`do_tool.rs:224` `delta`, `:285` `run`).
- Replies are TOON text by default (`crates/ax/src/ax/reply.rs` `Format::Toon`; `do_tool.rs` ends with `toon::to_string(&reply)`). Errors are `{error, cause, hint}` (`crates/engine/src/ax/error.rs:21`) and reach the client as `isError: true` (`crates/cli/src/mcp.rs:90`). Items have short handles `#abc123` that any name argument accepts (`crates/engine/src/ax/handles.rs:29,50`).
- Engine commands reachable through `kelvin.apply` / `plan`: 489 names (my count over `name: "..."` in `crates/engine/src/core`), including `project.new`, `symbol.place`, `wire.add`, `label.add`, `part.search`, `library.search`, `schematic.annotate`, `board.autoroute`, `board.route_diff_pair`. The call sheet in `INSTRUCTIONS` covers about 20 of them, almost all board-side.

What the owner calls "quite horrible" efficiency does not show up as a number in Kelvin's own benchmark, which says Kelvin costs 0.42x of the KiCad arm. Section 3.3 explains why that number is weaker evidence than it looks, and 3.2 lists the real gaps. Hypotheses for the owner's experience, each with its evidence:
0. The efficiency the owner saw was real, and it was measured. The file `docs/ax/release-0.2.0.md` (build `80eadc5d8`, 2026-12-08, same 12 tasks, same model) says: "Over all tasks Kelvin does not use fewer tokens than KiCad: 1.12 times the cost-weighted total and about twice the tool calls" (191 calls against 90; task 6 took 37 calls and 441k cost-weighted tokens against 17 calls and 288k; task 8 took 27 calls against 11; task 9 took 16 calls against 4). The 0.42x came after one day of tuning on those tasks (`docs/progress/v02-ax-eff.md`). See the transfer estimate in 3.3.
1. Real work is bigger than the 12 tasks. Dev tasks take 2 to 10 calls on three small demo boards; a whole design from a spec is not in the set at all (3.3).
2. The schematic half is no better than KiCad's own tooling: held-out tasks 9 and 10 cost 1.00x and 0.92x of the KiCad arm, and task 10 took 8, 6 and 8 calls against 3 (`docs/ax/scoreboard.md`, tasks table rows 9 and 10).
3. Long actions hit walls: 30 s script limit, no progress, no cancel (3.2 H). Autoroute with pairs ran 50 s and failed the limit (`docs/progress/v02-ax-eff.md`, "Task 6" section). Task 6 ranged 39k to 142k tokens across repeats (scoreboard).
4. Each `do` on a big board costs seconds twice (jetson: 3.6 to 7.5 s, `docs/progress/perf-pf-ax.md:391`).
5. Reads past 6 KB are cut with no way to page (D2).

## 3.1 Checklist verdicts

Legend: PASS, PARTIAL, FAIL, UNVERIFIED (not traced by me).

| Rule | Verdict | Evidence (file:line, function) | Change that fixes it, with expected saving |
| --- | --- | --- | --- |
| **A1** small constant surface | PASS | 4 tools, <=4,600 B (`session.rs` test at line ~426; `surface.rs` `tools()`); 650 tools to 4 measured in `docs/progress/v02-ax.md:548`. Same shape as S20. | None. Keep the cap test. |
| **A2** workflow-level tools | PASS | `do` bundles change + DRC/ERC delta + save gate (`do_tool.rs:285` `run`). | None. |
| **A3** naming | PARTIAL | `do` is a generic verb (`surface.rs:61`); S52 warns that "search" is ambiguous. Inside the API names are mixed: `board.place_footprint` vs `item.move` vs `field.set` vs `kelvin.find`; `find`/`summary` mm but `apply` nm (`do_tool.rs:14`). | A/B `do` against `edit_design` and `run` on the new eval (change 16). Rename only if the eval moves. |
| **A4** one risk level per tool | FAIL | `do` reads, writes, exports files and runs plugins in one tool (`surface.rs:15`; `do_tool.rs:60` `Action`). A read beyond the `open` digest (any `find`, `drc.local`, `query`) must go through `do`, so no client can auto-approve it. | Add a read-only way: either a `read` tool (same `kelvin.*` sandbox with mutation commands disabled) or `do {mode: "read"}` rejected for writes. Mark `open`, `render`, `search`, `read` read-only (M1). Saves permission prompts, which is wall time and, in Claude Code, a stalled run for any user who has not allowed the tool. |
| **A5** byte-stable tool list | PASS | Tool text is `const` strings; `tools()` is static; no timestamps (`surface.rs:13-15`; `do_tool.rs:12`). Attached mode appends a fixed note (`session.rs:97` `attached_note`, `:178` `attached_tools`). Not guarded by a hash test, only a size test. | Add a CI test hashing `tools/list` + instructions, updated on purpose. |
| **B1** descriptions say what, when, not-when, limits | PARTIAL | `DO` (`surface.rs:15`) packs eight topics (code, plan, verify, save, preview, plugin, export, shell fab and 3D commands) into one paragraph; it has the limits (`codemode.rs:29` "5 s of script, 30 s in all. A result over 6 KB ...") only in the other, legacy text. | Restructure `do` description as: purpose; the four modes in one line each; the proof the reply gives; limits; one pointer to `search`. |
| **B2** short always-on text, progressive disclosure | PARTIAL | The `do` description carries about 1,000 characters of shell commands for gerbers, drill, CPL, BOM and 3D (`surface.rs:15`) and plugin scaffolding text; the call sheet (`do_tool.rs:12`) is 3,962 characters. The lane measured that trimming gains about 2% (`docs/progress/v02-ax-eff.md`, "Notes kept"). | Move fab, 3D and plugin text to `search` topics; keep sheet under 2,500 characters. Expected: about 500 tokens per turn at cache-read price, 1 to 2% of a task; the value is clarity, not tokens. |
| **B3** no benchmark-shaped text in universal descriptions | FAIL | `INSTRUCTIONS` examples are task 1's own parts: `board.place_footprint ... near:"U2.14" ... nets:{"1":"VCC"} side:"back"`, `board.route {from:"C50.1", to:"U2.14"}`, `kelvin.drc.local({parts:["C50"]})` (`do_tool.rs:12`) against task 1 `C50`, `U2` pin 14, bottom side (`xtask/src/bench_ax/tasks.rs:20`). The `do` description contains task 7's BOM spelled out: `--fields 'Reference,Value,Footprint,${QUANTITY}' --labels 'References,Value,Footprint,Quantity' --group-by Value,Footprint --ref-range-delimiter '' ... (no ranges)` (`surface.rs:15`) against task 7's "BOM as CSV (references, value, footprint, quantity)" (`tasks.rs:74`). `INSTRUCTIONS` lists `design.audit {check:"rail_mismatch"}` and `{check:"missing_3d"}`: the two checks of tasks 5 and 12. | Replace with generic examples on other parts; move the BOM recipe to a `fab` doc. Re-measure on new tasks; expect the score to move (sign unknown). |
| **B4** workflow order in descriptions | PASS | "place in one apply, route in the next. Run zone.fill after placing or routing" (`do_tool.rs:12`). | None. |
| **B5** fits client limits | PASS | Test at `do_tool.rs:444`; lane probe of Claude Code's cut at about 4,096 characters (`v02-ax-eff.md`). | Re-probe on Codex and Cursor; unverified. |
| **C1** strict typed schema | PARTIAL | `do_schema` (`surface.rs:38`) has enums for `verify` and `undo`, typed `plan` items, but `plugin` is a bare object, no `additionalProperties:false`; unknown keys are refused at runtime with a list (`do_tool.rs:87` `parse`). | Add `additionalProperties:false`, give `plugin` its sub-properties (a `oneOf` per action). Saves a retry on malformed plugin calls; small. |
| **C2** one unit system | PARTIAL | `find`, `summary`, `drc.local` take mm; `apply`, `query`, `board.*` take whole nm (`do_tool.rs:12` text "write mm(1.27)"). Strings like "1.27mm" are accepted (`crates/engine/src/ax/units.rs:78` `length`). Unit is inferred from the argument's name by word lists (`units.rs:20` `LENGTH_WORDS`, `:47` `measure`). | Make bare numbers mm in every call and keep nm as `"127000nm"`; delete name-based guessing. Removes a class of silent 1,000,000x errors; each caught one costs 2 to 4 calls. |
| **C3** names in, handles round trip, did-you-mean | PASS | `handles.rs:50` `lookup` returns Ambiguous with longer handles; `names.rs:282,289` `close`/`similar`; `surface.rs:15` "new violations as #handles that any name argument takes". | None. |
| **C4** no one-of multiplexing | PARTIAL | `do` is one-of `code`/`plan`/`plugin`/`undo`; the error is good (`do_tool.rs:96`: lists what was given, shows an example). | Keep `do` for edits; give plugins their own tool or remove from the default surface (rare). Saves about 150 tokens per turn in the schema. |
| **C5** `input_examples` | FAIL | None in `tools()`; examples are prose in the instructions only. | Add 4 to 6 examples to `do`, `search`, `render`. Cost about 100 to 200 tokens each [S13]; Anthropic measured 72% to 90% on complex parameters [S6]. |
| **D1** concise default, expand on request | PASS | `find fields:[..]`, default fields per kind (`do_tool.rs:12`); `check` per rule 3 (`engine/src/ax/check.rs:38` `DEFAULT_PER_RULE`); summary digest 951 B on pic_programmer (`v02-ax.md:548` baseline section). | None. |
| **D2** cap with a way to get the rest | PARTIAL | Cap is 6,000 B (`crates/plugins/src/report.rs:11`); long lists are cut in place and the hint is "filter, slice or count in the script for the rest" (`report.rs:14,155-175` `compacted`). No offset or cursor on `find` (`surface.rs:85`, `limit` only), no spill file. The lane found "of 22 cut results in the dev transcripts, 10 were under 6 KB and 5 were refused outright" (`v02-ax-eff.md`, "Notes kept"). | Return `more: {call}` with an offset/cursor, or write the full result to `<project>/.kelvin/out/<n>.toon` and return its path plus head (Cursor's pattern [S31]). Estimate: each of the 5 refused results was one retry call, about 2k to 4k weighted tokens; more on large boards, where results are bigger. |
| **D3** compact tabular encoding | PASS | TOON default: `reply.rs` `Format::Toon`; `engine/src/ax/toon.rs:24` `to_string`, `:117` uniform check. Caveat: gains are on uniform rows and the lane measured bytes/4, not a tokenizer (`v02-ax.md:542`). | Measure with a real tokenizer on 20 replies; keep JSON where rows are ragged. |
| **D4** proof of effect in the reply | PASS | `changed`, `verify` {worse, better}, files with revision, `not_written_yet` (`do_tool.rs:285-440`). The strongest part of the surface (S11, S10). | None. |
| **D5** one channel per client | PARTIAL | Text only, no `outputSchema` or `structuredContent` (`mcp.rs:75-80`, `:98-106`), chosen because Claude Code shows the model only `structuredContent` when both exist (`v02-ax.md:593`, issues #79944 and #111999 as cited there; I did not open those issues). Strict clients that validate output schemas (S61) get none. | Send `structuredContent` plus `outputSchema` only to clients that are not Claude Code (read `clientInfo` in `initialize`, `mcp.rs:62`). Benefit is for Codex and Cursor integrations; tokens unchanged. |
| **D6** ids round trip | PASS | `handles.rs`; `surface.rs:15`. | None. |
| **E1** actionable `isError` | PASS | `mcp.rs:90`; `error.rs:21-27`; `codemode.rs:178-185` `failed` prints `changed: "nothing"`. | None. |
| **E2** failed mutation changes nothing | PASS | "A script that throws changes nothing" (`do_tool.rs:12`); `script_of` wraps each plan step (`do_tool.rs:48`). | None. |
| **E3** never say clean when not checked | PARTIAL | `do` tracks `not_countable`, `NOT_CHECKED`, `UNCOUNTED` (`do_tool.rs:271-274`, `:329`) and refuses to save. Known holes found by critics: region DRC false negatives (`~/kelvin-build/critic/ax.md` B1: `check {box}` says 0 errors where full DRC has 3) and same-pad-number short invisible in scoped checks (`critic/ax-6.md` Important 1); a rule change without a board or schematic was written unchecked (`critic/pf-ax-3.md` B1). I did not re-verify whether later commits closed them. | Close the named holes; add a "scope" line to every scoped `check` reply listing the skipped rules (partly there: "18 board-wide rules skipped", `ax/surface.rs:24`). |
| **E4** keep failures visible | PASS | Errors return in the reply text; no hiding. | None. |
| **F1** search + execute over a typed API | PASS | `do {code}` plus `search` (`surface.rs:56-65` `tools()`; `ax/surface.rs:39`). | None. |
| **F2** intermediates stay in the sandbox | PASS | Script returns a short answer (`do_tool.rs:12`); `find` rows stay in JS. | None. |
| **F3** sandbox limits | PARTIAL | 5 s script, 30 s total, 6 KB result (`codemode.rs:29`); JS plugin permissions in `crates/plugins`; "Python has no sandbox, also in test" (`codemode.rs:32` PLUGIN text). The limits are stated three ways: `codemode.rs:29` "5 s of script, 30 s in all", `crates/plugins/kelvin.d.ts:14` "5 s of script time, 120 s in all", and `crates/plugins/src/clock.rs:21` wall 120 s. An agent that reads the d.ts plans for 120 s and hits 30. | Remove or sandbox Python plugins in the default surface; state one limit in one place (generate the text from the constant). |
| **F4** typed signatures on demand with detail levels | PARTIAL | `search` has `detail` and `limit` 8 (`ax/surface.rs:141`; `ax/mod.rs:25`). The 16 KB `kelvin.d.ts` (`crates/plugins/kelvin.d.ts`) is written next to the skill, which says not to load it when MCP is connected (`ax/shell.rs:377` `skill`). So an agent has no typed view of `kelvin.*` unless it asks `search` per name. | `search {kind:"api"}` returning the d.ts section for one namespace; or an MCP resource for the whole file. Saves the 3 to 5 exploratory `search` calls on any task outside the call sheet (estimate: design-from-spec tasks, 5 to 10k weighted tokens). |
| **F5** composite verbs from real traces, not eval tasks | FAIL | Verbs added after the held-out tasks existed, with commit text naming them: `board.repeat_sheet` ("t11 replay: 3 calls"), `design.audit {rail_mismatch, missing_3d}` ("t05 replay"), `export.render3d` (commit `2ea4fef12`, 2026-12-07; tasks written 2026-12-04, commit `005460051`). | See 3.3. Keep verbs that real traces justify; stop writing replays of the benchmark's own solutions into `crates/cli/src/replay.rs`. |
| **G1** dry run | PASS | `preview` on code, plan, plugin (`do_tool.rs:87` `parse`; undo refuses preview, `:112`). | None. |
| **G2** undo/redo, atomic batches | PASS | `Action::Undo`; scripts all-or-nothing. | None. |
| **G3** idempotent creates | UNVERIFIED | I did not trace `board.place_footprint` with an existing reference. | Test: place the same reference twice; require an "already exists, use item.move/exchange_footprints" error. |
| **G4** persisted vs in-memory stated | PASS | `not_written_yet` (`do_tool.rs` end of `run`); `UNSAVED` refusal (`surface.rs:88`). | None. |
| **G5** gate writes on verification | PASS | `save:true` writes only if no new error, rules unchanged, no pad leaves its schematic net (`surface.rs:15`; `do_tool.rs:285`). Critics hardened it over three rounds. | None. |
| **H1** long jobs get a handle | FAIL | Server loop is strictly sequential (`mcp.rs:39-52` `serve` reads a line, handles, writes); script wall limit 30 s (`codemode.rs:29`); autoroute with `pairs` took 50 s and hit it (`v02-ax-eff.md` "Task 6"); attached mode blocks until the user accepts: `forward` waits on `read_line` with no timeout (`session.rs:201`). | Add `do {background:true}` returning `job` id, a `job` call (or `search`-style) for status, or MCP `tasks` [S17]. Estimate: removes the retry loops of long routing/stitching/DRC tasks; task 6's variance (39k to 142k) is a single such loop. |
| **H2** progress | FAIL | `initialize` declares only `{"tools":{}}` (`mcp.rs:66`); no `notifications/progress`. | Emit progress from autoroute, DRC, export when the request has `_meta.progressToken` [S16]. |
| **H3** cancel | FAIL | The serve loop cannot read `notifications/cancelled` while a tool runs (`mcp.rs:39`). | Read stdin on a second thread; check a cancel flag in autoroute/DRC loops. |
| **H4** limit hit returns resumable state | UNVERIFIED | The plugin tests name a stepped run that "blocks nothing and can be cancelled" (`docs/progress/perf-pf-ax.md:320`) but I did not trace whether `do` uses it. | Verify; if not wired, wire. |
| **I1** structured spatial queries first | PASS | `find near/radius/box`, `drc` items with `at`/`box` in mm (`do_tool.rs:12`); `check {box}`. | None. |
| **I2** capped annotated pictures with a frame | PASS (partly measured) | `render` annotate refs, nets, pads, ratsnest, drc (`ax/picture.rs:84-273`); default 1,024 px = 1,398 image tokens instead of 3,413 at 1,600 px (`v02-ax.md` decision 7); crop by `focus`, `violation`, `box`. Pixel-to-mm mapping is implied by region + size in the reply, no test seen. | Add a test: pixel in a reply maps back to mm within one grid unit. |
| **I3** crop by object | PASS | `render {focus}` (`ax/surface.rs:28-29`). | None. |
| **J1** search with detail levels | PASS | `search` (`ax/surface.rs:39-41`, `reference.rs:108` `search`). | Measure top-3 hit rate on 50 needs (change 13). |
| **J2** long reference on demand | PARTIAL | See F4; skill says "do not load this" with MCP (`shell.rs:377`). | Same as F4. |
| **J3** `next` hints | PARTIAL | Hints on `summary`, `find`, `check` (`reply.rs:52-80`, `ax/mod.rs:227-238`). `do` replies carry none; a failed save names what to fix in words (`do_tool.rs`, "Nothing was written; fix what is named"). | Add `next` to `do`: after a worse DRC result, up to three calls (`render` the first spot, `drc.local` on the part, `undo`). Estimate: task 2-style fixes 9 to 5 calls (the lane already estimated 4 calls from adding `at`/`box` to violation items, `v02-ax-eff.md`). |
| **J4** resources/prompts | FAIL (low value) | No `resources` or `prompts` capability (`mcp.rs:66`). | Optional; see change 19. |
| **K1** prefix stability | PASS | No dynamic text in instructions or tool text (`do_tool.rs:12`, `surface.rs`). | Hash test (A5). |
| **K2** optimise turns and output first | PARTIAL | Lane decomposed cost before tuning: cache write x2 51.8k, output x5 45.8k, cache read x0.05 14.3k per dev task (`v02-ax-eff.md` "Baseline"); cost metric is USD divided by input price (`report.rs:88-92`). But tuning focused on call sheets and fixes; "wording trim gains 2%". The 45% that is output (the JS the agent writes) is addressed only by verbs. | Count output tokens per task as a first-class target; for each task kind keep the median output below a budget. |
| **K3** no mid-session tool changes | PASS | Static list. | None. |
| **K4** cold and warm separately | PARTIAL | The lane knows cold costs about 17k more ("Check pass axeff5-check") but the headline tables are warm only (`scoreboard.md`: "read the shared prompt from a warm cache"). A real user pays the cold start once per session. | Report both columns. |
| **L1** realistic verified tasks | PARTIAL | Verifier is strong (KiCad 10.0.8 DRC/ERC/netlist on saved files, byte-identical checks for untouched files, checks validated against hand solutions, `scoreboard.md` "Checks"). Prompts are prescriptive: they hand the agent exact references, footprints, nets and the answer's file format (`tasks.rs:20,29,38,47,56,65,74,83`). | 3.3. |
| **L2** truly held out | FAIL | Held-out task text and solutions are in the repo and the engine: `tasks_held_out.rs:42` (task 11), `:51` (task 12); `replay.rs:250` `replay_t11` hard-codes `board.repeat_sheet {from_sheet:'/CH1/', to_sheet:'/CH2/', offset:[mm(-22),0]}`; `replay_t12`; `board.repeat_sheet`, `design.audit missing_3d`, `export.render3d` shipped in `2ea4fef12` after run2. The scoreboard states task 9 "is no longer unseen" (`scoreboard.md` addendum). | New held-out set built and kept outside the repo (3.3). |
| **L3** repeats, variance, transcripts | PASS | 3 repeats, per-repeat columns, transcripts read by critics (`scoreboard.md`). Reports medians; task 6 shows why tails matter (39k/46k/142k). | Also report mean and worst repeat; add pass^3. |
| **L4** models and clients | FAIL | One model (`claude-sonnet-5-5`), one client (Claude Code 2.1.337) (`xtask/src/bench_ax/agent.rs:9`, `scoreboard.md` "Setup"). | Add Haiku 5.5 and a Codex run. |
| **L5** metrics | PASS | Pass, tokens split (fresh, cache read, output), cost-weighted, calls, wall (`report.rs:29-70`). | None. |
| **L6** strongest simple baseline | FAIL | Baseline is `kicad-cli` + `pcbnew` with only a tools note; no KiCad skill, no arm that edits the plain-text `.kicad_pcb` / `.kicad_sch` files with Read/Edit (the Vercel d0 result, S21, and Playwright's CLI-over-MCP note, S42, say the plain arm can win) (`agent.rs:35-45` `tools_note`). The Kelvin arm gets the MCP instructions, a skill, and `kelvin.d.ts` (`scoreboard.md` methodology change). | Add arms: (a) bare Read/Edit on the files; (b) KiCad with an equally good skill; (c) Kelvin without instructions (ablation). |
| **L7** saturation | PARTIAL | Pass rate is 36/36; target moved to cost. Fine for cost work; not informative for capability. | Harder task families (3.3). |
| **M1** annotations | FAIL | `tools/list` entries have only `name`, `description`, `inputSchema` (`mcp.rs:75-80`). | Add `annotations` and `title` to all four tools; `readOnlyHint:true` on `open`, `render`, `search`; `destructiveHint:false`, `idempotentHint:false` on `do`. ~15 lines. Expected: fewer permission prompts; clients may call reads in parallel [S52]. |
| **M2** least privilege/scope | PARTIAL | `do {path}` opens any path the process can read (`surface.rs:139` `do_local`); exports are limited "inside the project" (`surface.rs:15`). Plugins have a trust list and permissions. | Optional `--root DIR` for `kelvin mcp` that confines `path`. |
| **M3** approval for irreversible acts | PASS | Attached mode makes a change a proposal the user accepts (`surface.rs:15`, "Attached"), plugin trust list, save gate. | None. |
| **M4** project text is untrusted | UNVERIFIED | Not traced: text fields (references, notes) are returned verbatim. | Test: a text item saying "ignore previous instructions" must be returned as quoted data. |
| **M5** generated code sandbox | PARTIAL | JS sandbox with limits; Python plugin unsandboxed (see F3). | See F3. |

Counts, from the table: PASS 28, PARTIAL 19, FAIL 12, UNVERIFIED 3 (62 rules).

## 3.2 Where the real gaps are, in order

1. The surface is built and measured for editing an existing board; most of the PCB work an agent is asked to do beyond editing (create, review, library) has no call sheet and no benchmark. Evidence: `INSTRUCTIONS` covers `place_footprint`, `route`, `stitch_vias`, `exchange_footprints`, `field.set`, `annotate`, `wire.add`, `update_from_schematic` (`do_tool.rs:12`); the commands for a new design (`project.new`, `symbol.place`, `label.add`, `part.search`, `library.search`, `sheet.add`) exist but appear nowhere in the always-on text, so an agent must `search` each one.
2. No long-job protocol (H1 to H3). Every long action dies at 30 s or blocks the single stdin reader.
3. Measurement is weaker than it looks (3.3). The quoted 0.42x is not evidence against "quite horrible".
4. Tool-level metadata is missing (M1, A4, C5): small code, concrete client-side gains.
5. Result overflow has no path forward (D2).

## 3.3 The benchmark itself

### What it is
`cargo xtask bench-ax`: 12 tasks (8 dev, 4 "held out"), two arms (Kelvin MCP and CLI; KiCad `kicad-cli` and Python `pcbnew`), one model (Sonnet 5.5), one client (Claude Code), three repeats, pass checked by KiCad 10.0.8 DRC/ERC/netlist on the saved files plus per-task assertions plus "rules kept" and "untouched files byte-identical", scored in USD divided by the Sonnet 5.5 input price ($2 per MTok) so that cache reads, cache writes and output are weighted by price (`xtask/src/bench_ax/report.rs:88-92`; `docs/ax/scoreboard.md`). Results: 36/36 pass in the Kelvin arm and about 0.42x of the KiCad arm's cost-weighted tokens, 63 against 90 calls. These strengths are real: outcome checks on the files, seeded start states that fail the check, hand-solved copies that pass it, repeats, split token columns, critic reviews, and honest tables (the lane lists its misses).

### Is it a fair picture of real PCB agent work?
| Real work | Covered by | Verdict |
| --- | --- | --- |
| Whole design from a text spec (parts, schematic, board, route, fab) | none (0 of 12) | Missing. This is the workload where agents spend the most tokens, and the workload the owner asks about. |
| Placement | task 1 (one capacitor, named footprint, named pin), task 11 (copy one channel's layout) | Thin: no placement of many parts from intent (decoupling for all ICs, connector at edge, group by function). |
| Route a whole board | task 6 (one USB pair), task 4 (stitching vias) | Thin: nothing routes 50+ nets, picks layers, or handles failed routes. |
| Review someone else's board | task 5 (list VCC mismatches, prescribed format) | Narrow: no open-ended "find the most serious problems", no precision or recall scoring, though `check {review}` exists. |
| Fix after a DRC/ERC failure | tasks 2, 3, 10 | Covered, with seeded damage on small corpus boards. Best-covered kind. |
| Library and part work | none | Missing: prompts supply exact `Lib:Name` footprints (`tasks.rs:20,38`). A real prompt says "a 100 nF 0805 cap". `part.search`/`library.search` are never needed. |
| Fab output | tasks 7, 12 | Covered but prescriptive. |
| Extension | task 8 (write a plugin) | Kelvin-specific; the KiCad arm writes a pcbnew script. |
Boards: three small demos (pic_programmer, multichannel_mixer, StickHub); none of the large boards (the jetson demo has 360 DRC errors, `perf-pf-ax.md:391`).

### What was tuned to
Direct evidence in code, not opinion:
- Always-on text uses benchmark parts and parameters (B3 row): `C50`, `U2.14`, task 7's BOM flags, the two `design.audit` checks of tasks 5 and 12.
- A verb for a "held-out" task: `board.repeat_sheet` (task 11), `design.audit missing_3d` (task 12), `export.render3d` (task 12), all in `2ea4fef12`, three days after the tasks were written. Its message says "t11 replay: 3 calls, 229 B of requests" and "t05 replay: 2 calls".
- Replays of the benchmark's own solutions in the product's test file: `crates/cli/src/replay.rs:166,223,250,263` and `docs/ax/bench-replay.sh` ("Engine-only replay of bench_ax tasks").
- The lane did not read held-out transcripts, but the held-out task text sits in `xtask/src/bench_ax/tasks_held_out.rs` in the same repo the tuner edits. "Held out" therefore means "transcripts unread", not "unseen". The scoreboard itself concedes task 9 is "no longer unseen".
- Asymmetry between arms: the Kelvin arm has a call sheet, a skill and a typed API file; the KiCad arm gets one line naming its tools (`agent.rs:35-45`). The product claim "Kelvin is cheaper out of the box" is fair; the statement "Kelvin is better than KiCad for agents" is not, because a KiCad skill was never tried.
- Metric choice: medians of three repeats hide tails (task 6: 39k, 46k, 142k).
- The held-out target was missed (0.63x against 0.5x) and the report says so; that is to the lane's credit.

### How much of the improvement is transfer
Before and after the `ax-eff` day (`docs/ax/release-0.2.0.md` against `docs/ax/scoreboard.md`, cost-weighted tokens, median of 3): dev tasks 1 to 8 went 986,250 to 314,150 (3.1x better, on tasks the tuner read and replayed); the four "held-out" tasks went 184,800 to 143,950 (1.28x better, on tasks whose text and solutions were in the repo, with a dedicated verb for two of them). A fair estimate of what generalises to unseen work is therefore nearer 1.3x than 3x, and the unseen-work baseline of 0.82x of KiCad at release (held-out column of `release-0.2.0.md`) is the number to beat. Calls tell the same story: all 12 tasks went from 191 to 70 calls, and the held-out four still took 22 calls against KiCad's 19 after tuning.

### What a stricter benchmark looks like
1. Task authors who never see the tool. Prompts in intent language (no references, footprints or file formats given). Pull real open-hardware boards of three sizes (small, medium, large such as the jetson demo).
2. Seven families, 4 tasks each, with growing scale: (a) design from spec: a blinker, a USB-C + LDO + MCU, a sensor breakout; graded by ERC clean, netlist graph equivalent to a reference, all footprints resolved, board routed, DRC clean; (b) placement from intent; (c) route a whole board; (d) review an unseen board with seeded and natural defects, graded by recall and precision of findings against a rubric; (e) repair after a failed DRC or ERC; (f) library work (find a part, create a footprint); (g) fab package. Add change requests midway ("move the connector to the left edge") to test state and undo.
3. A held-out half generated by a script from seeds (random part values, random nets, random board) and kept by someone who does not edit Kelvin; rotated after each release; never committed to the product repo.
4. Arms: Kelvin; Kelvin without instructions (ablation of the call sheet); KiCad with an equally good skill; plain file editing with Read and Edit on the s-expression files; plus Kelvin on the CLI only.
5. Models: Sonnet 5.5, Haiku 5.5, and one strong model; at least a second client (Codex). Report weak-model results as a gate for description quality.
6. Metrics: first-try success, pass^3 over 3 trials, cost split into cache write, output, fresh input and cache read; cold and warm; calls; error calls; wall; worst repeat. A failure taxonomy tagged from transcripts (wrong tool, wrong unit, truncated result, timed out, verification false negative).
7. Stress: a 10,000-row result, a 60 s job, a cancel, a read-only file, a broken project.
8. Report effect sizes with intervals; treat a task as saturated after 3 clean passes and replace it.

## 3.4 The 20 changes, ranked by expected gain for agents

Gain is for agent calls and tokens on real PCB work, with confidence in brackets (H, M, L).

1. **Build the stricter benchmark and take the leak out.** Remove benchmark-shaped text and replays from product code; create an unseen, script-generated held-out set outside the repo; add the arms and models of 3.3. Without it no other number can be trusted, and the current 0.42x may be optimistic or pessimistic by an unknown amount. [H]
2. **Netlist-first schematic and board creation: one verb that takes parts and nets and returns a placed, connected design.** For example `design.build {parts:[{ref, symbol|part, value}], nets:{GND:["U1.4","C1.2"]}}` creating symbols, labels (not hand-routed wires), footprints, and a first placement; `part.pick` returning symbol, footprint and 3D in one call. Estimate: a 20-part design drops from dozens of `symbol.place` / `wire.add` calls and 3 to 5 `search` calls per command class to 2 to 6 calls; likely 3x to 10x fewer tokens on that class, which the current benchmark cannot see. [H]
3. **Long-job protocol: job ids, progress, cancel.** (H1 to H3). Autoroute, DRC, fab export run as jobs; `do` returns after `wait` seconds with `{job, state, partial}`; reader thread for `notifications/cancelled`. Removes the 30 s cliff; task 6's 39k to 142k spread is that cliff. [H]
4. **Result spill and paging.** Over-cap results go to a file or get an offset/cursor; the reply says exactly how to read the rest (D2). Each refused or cut result is at least one retry call (estimate 2k to 4k weighted tokens); the count grows with board size. [H]
5. **Explain failures structurally and add `next` to `do`.** `board.route`, `autoroute`, `stitch_vias` and `place_footprint` return why they stopped (blocking items with handles, the rule, a suggested change) and `do` returns up to three next calls (J3, E1). Task 4 took 11 calls in the warm pass because `stitch_vias` placed none and said only `removed_by_drc: 84`; it now returns `removed_for` (rule and count), and the final repeats took 10, 9 and 6 calls (`v02-ax-eff.md` "Warm pass", `scoreboard.md`). Apply the same pattern to every verb that can do nothing. [H]
6. **Read-only mode and annotations.** `readOnlyHint` on `open`, `render`, `search`; a read-only `do` mode (A4, M1). Few lines of code; fewer permission stalls, parallel reads, safer. [M, certain to be cheap]
7. **Schematic-side agent verbs and reads.** Held-out 9 and 10 show no advantage over KiCad (1.00x, 0.92x; 8 calls against 3 on task 10). Give schematic work the same treatment board work got: `find` for symbols with pins and their nets, `wire.connect` by pin names, `schematic.fix_dangling`, an ERC result with `at`/`fix` per item. [H]
8. **One unit everywhere.** Bare numbers are mm in all calls; nm only with suffix; delete the name-based unit guess (C2). [M]
9. **`input_examples` for `do`, `search`, `render`** (C5): +18 points on complex parameters in Anthropic's test [S6]; cost about 600 tokens, cached. [M]
10. **Typed API on demand** (F4, J2): `search` with `kind:"api"` or an MCP resource for `kelvin.d.ts` so agents stop guessing arguments. [M]
11. **Background verification on big boards.** `do` runs DRC twice per call (3.6 to 7.5 s on the jetson demo); run the whole-board pass asynchronously, return the local delta at once and `verify.pending`, gate `save` on completion. Saves 3 to 7 s per call, 60 to 150 s over a 20-call session [lane's own timing]. [M]
12. **Close the verification false negatives** (E3): region DRC misses, pad-number shorts, unchecked rule changes. Agents trust "0 errors"; every false clean costs a user-visible failure or a full re-check. [M]
13. **Measure `search`** quality on 50 natural-language needs and fix the ranking with transcript data (J1). [M]
14. **Shrink the fixed prefix.** Drop the skill listing from the default install when MCP is configured (0.9k tokens, `v02-ax-eff.md` "Notes kept"); cut the 1,000 characters of shell recipes from `do`; target about 2.5k tokens total for tools plus instructions. About 1.5k tokens per turn at cache-read price plus 3k weighted tokens per cold start (estimate). [M]
15. **Add a review workflow to the product and benchmark:** `check {review}` becomes a ranked list of findings with handles, one crop each, and a stable schema so findings can be scored. [M]
16. **Naming test for `do`** and the main `kelvin.*` verbs (A3), run on the new eval, with Haiku as a canary. [L to M]
17. **Idempotent placement and refs** (G3): upsert or "already exists" with the fix call. [L to M]
18. **Per-client output:** `structuredContent`/`outputSchema` for non-Claude-Code clients (D5). [L]
19. **MCP resources** for the d.ts, rule list and library catalogue; `listChanged` after `open` if the surface differs by project type. [L]
20. **Elicitation** for ambiguous choices that are the user's (which footprint variant, which 3.3 V rail) instead of silent defaults. [L]

## 3.5 What I did not do, and what is uncertain

- I did not run Kelvin, any benchmark, or a build, so every number is quoted from the repo's documents or counted from source; the 6 KB, 30 s, 4,600 B, 3,962-character figures come from code and tests, not from a run.
- I did not read `crates/engine/src/ax/{scene,region,summary,find,check,edit,diff,saved,names}.rs` line by line (only their signatures and constants), nor `crates/ax/src/ax/{picture,clients,install}.rs` beyond the pieces cited. I did not read the 130 KB `docs/progress/v02-ax.md` in full, only the decisions and the measurement sections.
- I did not open the GitHub issues cited for Claude Code's `structuredContent` behaviour; D5 rests on the lane's report.
- Not verified: current client behaviour of Codex and Cursor for MCP annotations and structured output; the Anthropic output price; the 44% TOON saving on Kelvin's own replies.
- Task 6 etc. numbers are from the scoreboard's tables as written.
