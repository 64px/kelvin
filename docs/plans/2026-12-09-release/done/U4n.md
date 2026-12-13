# U4n Plugins, console, remote symbols and database library
Lane: [U4n](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3Ab864fcd1-9947-48b9-adc2-7df419d14a26)   Model: GPT-6.3 Astra High   Branch: t3/implement-u4n-plugins-console-remote   Commits: 2bb622b31 plus this record
Files changed: 15 including records. Largest are shell/plugins/panel.rs, shell/console.rs, shell/plugins/assembly.rs, database_settings/mod.rs and remote_symbols/view.rs.
Steps done: 2 dependency review, 3 code for UI-b0-08, UI-b1-40, UI-b5-57 and UI-b6-10, 4 no decision required a KiCad source read, 5 and 6 implemented.
Steps not done: 1 and the visual part of 3 belong to U-3. Batch integration and gates pending.
Anchors that had moved or were gone: scene_table.rs lines 44–45, 47, 51–52, 530, 1833–34 and 1884–88. All 13 present.
Ran: git merge-base --is-ancestor 07a1ee8b4 v02 → "base is ancestor of v02"
Ran: git diff --cached --check → exit 0
Ran: rustfmt --edition 2024 --config skip_children=true --emit stdout → "10 Rust files parsed"
Ran: node new Function on index.js → "Panelizer JS syntax OK"
Ran: python3 -B tomllib and git show comparisons → "Panelizer: unchanged permissions and original params, blank output default, only JS delta is output forwarding"
Ran: python3 -B scene and presenter lookup → 13/13 registered, "U3c: referenced presenter symbols present"
Tests added: a_pending_folder_choice_cannot_change_the_next_project at c954ff153. The PC-only panel fixture also checks output safety.
Scenes rendered and judged: none. U-3 compares all 13 before and after. First 12 need 1440×900 light, 960×640 and dark.
1–5 plugin-panel-written, plugin-fab-written, plugin-fab-written-dark, assembly, assembly-dark
6–8 python-console, database-settings, database-settings-unreachable
9–13 remote-symbols, remote-symbols-empty, remote-symbols-invalid, remote-symbols-failed, remote-symbols-signing-in
Deviations from the package: approved builtin/panelizer/{kelvin-plugin.toml,index.js} add optional project-relative output. Variable-height assembly and provider rows use Rune matched hover with shared row states. Assembly offers a copy and keeps the original save warning.
Integration: U3c 5bf2becb1 supplies shell::explain. Keep U4n's write card before U3c's generic error, U3c trust refusal, U2a filename cuts and U4n database forms with one details field.
Integration: U2g 0f7021a56 supplies remote progress, cancellation, scrolled list and console edge fade. Neither pending dependency merged here.
Unsure about: small dock height with Details open and provider scrolling during sign-in. Force read-only fixtures to see failures. Check blank and nested Panelizer output, refusal outside the project, escaping links, both source boards and existing file protection.
Lead's verdict: pending renders and final gates. The stale picker mutation wrote a path into the next project. Restoring the guard passed. Two panel runs passed 5/5 each, including project and rules siblings, source boards, traversal, links and mark collisions. [Proof](../../../progress/release-U-3.md).
