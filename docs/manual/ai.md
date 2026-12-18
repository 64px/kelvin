# Working with AI

AI is optional. Designing, checking and exporting a board need no AI, no account and no internet connection. Kelvin has no model of its own and no terminal. It gives an agent a set of tools that read and edit the design, and it shows you each change before it lands.

There are three ways to use an agent with Kelvin.

| | Agent bar | Outside agent over MCP | Headless command line |
| --- | --- | --- | --- |
| Where you type the request | In Kelvin, `Ctrl+J` | In your agent's own terminal or editor, for example Claude Code, Codex or Cursor | In a shell or a script |
| Who starts the agent | Kelvin starts the agent program you installed (`claude`, `codex` or `droid`) | You start it | You, or CI |
| What the agent can touch | The design open in Kelvin, through Kelvin's tools only | Either the files of a project (`kelvin mcp`) or the design open in the app (`kelvin mcp --attach`) | The files of a project |
| Who reviews the change | You, in Kelvin: **Review** or **Auto-apply** | `--attach`: you, in Kelvin. `kelvin mcp`: the agent's checked save, then you in the app or in git | The checks of the save, then you |
| Needs the app open | Yes | Only for `--attach` | No |
| Best for | Quick edits to the board in front of you | Long jobs, scripts, and agents that also edit code or other files | CI, batch jobs and tools without MCP |

## Turn AI on or off

The first-run screen asks **Use AI in Kelvin?** with the choices **Use AI agents** and **No AI**. Change the answer at any time from the command palette: **Turn AI off** closes the agent bar, stops listening for agents and ends running sessions, and **Turn AI on** brings them back. The setting is saved. While AI is off, Kelvin has no agent bar, no agent commands and no MCP connection to the app.

## The agent bar inside Kelvin

Press `Ctrl+J` (`Cmd+J` on macOS) or choose the sparkle button at the right of the tool strip. The bar replaces the tool strip at the bottom of the canvas. Type a request and press `Enter` (`Shift+Enter` starts a new line).

![The agent bar at the bottom of the canvas with a request typed in, the agent picker at its left and the mode, Review, at its right.](images/agent-bar.png)

### What it needs

The bar does not contain a model. It runs an agent program that is already on your computer and signed in with your own account:

| Program | Looked up as | Notes |
| --- | --- | --- |
| Claude Code | `claude` | |
| Codex | `codex` | Not offered on Windows yet. Kelvin starts Codex without your `config.toml`, so sign in with `codex login` or name your key in `agents.json` |
| Droid | `droid` | |

Kelvin looks for them on your `PATH` and in a few usual install folders. The provider menu in the bar lists what it found, with **Rescan for agents** to look again. To add another copy, or an agent with its own key, write `agents.json` in the `agent` folder of Kelvin's settings folder:

```json
{
  "level": "project",
  "agents": [
    { "name": "Claude (work)", "like": "claude", "program": "claude", "env": { "ANTHROPIC_API_KEY": "$WORK_KEY" } }
  ]
}
```

`like` is `claude`, `codex` or `droid` and says which command line Kelvin uses. `program` is a name on the `PATH` or a full path. A value in `env` that starts with `$` is read from your environment, and `$$` writes a literal `$`. Kelvin's settings folder is `~/Library/Preferences/kelvin/10.0` on macOS, `%APPDATA%\kelvin\10.0` on Windows and `~/.config/kelvin/10.0` on Linux.

Kelvin starts the agent for each request with Kelvin's tools only. Claude Code runs with its own tools turned off and only Kelvin allowed, Droid runs with `--only-tools MCP:kelvin`, and Codex runs with its shell, browser and web search turned off and read-only file access. The agent cannot run shell commands from the bar.

### Review, accept, reject and undo

The mode button in the bar sets how changes land.

| Mode | What happens |
| --- | --- |
| **Review** | Each proposal waits for you. "Accept or reject each proposal before it applies." |
| **Auto-apply** | "Apply edits immediately. Keep or undo the whole run at the end." |

In **Review**, a proposal appears as a card above the bar, titled **Proposal from Claude**. It says how many items were added, changed and removed, whether DRC found anything new near the change (**DRC near the change**), and lists the field changes as old value and new value. The change is drawn on the design before you accept it, and the eye button hides it. Then:

| To | Do this |
| --- | --- |
| Apply the proposal | **Accept**, or `Ctrl+Enter` |
| Throw it away | **Reject**, or `Ctrl+Backspace` |
| Step through the edits of a proposal | The arrows on the card |
| Stop the run | `Ctrl+.`, or **Stop** in the bar |
| Undo an accepted proposal | `Ctrl+Z`. A proposal of several edits undoes in one step |

When the agent asks to do something that is not a design edit, for example to run a plugin or an operation, the buttons read **Allow** and **Don't allow**. **Allow** runs the operation once. A proposal that no longer fits the design, because you changed it meanwhile, can only be dismissed.

In **Auto-apply**, edits land as the agent works and the run ends with **Keep** (`Ctrl+Shift+Enter`) or **Undo run** (`Ctrl+Shift+Backspace`). **Undo run** reverts every edit of the run.

### Access

The agent's access level limits what it can do whatever the mode. The mode menu shows it as **Session access**:

| Level | What the agent can do |
| --- | --- |
| `read` | Inspect the design. The bar shows **Read-only** |
| `design` | Read and edit the board and the schematic |
| `project` | Edit the design and write project files. This is the default |
| `all` | Edit files, use the network and open programs |

Set the level in `agents.json` (`"level": "design"`). A project can lower it with a file `.kelvin/agent-level` in the project folder that holds one word: `read`, `design`, `project` or `all`. The lower of the two applies, so a project can never raise it.

### Conversations

The provider menu in the bar holds **Stop the run**, **History**, **New conversation**, **Rescan for agents** and **Connect agents outside Kelvin...**. A follow-up request continues the same agent session until you start a new conversation.

## An outside agent over MCP

Kelvin includes an MCP server. Any MCP client can use it: Claude Code, Codex, Cursor, Droid, Claude Desktop, VS Code, Windsurf, Gemini CLI and Zed are the ones Kelvin can configure for you. There is no terminal in Kelvin for this. You work in the agent's terminal or editor, and Kelvin is the tool server and, with `--attach`, the place where you review.

### Connect an agent

In Kelvin open **Preferences > Common > Agents outside Kelvin**. It lists the agents it finds. Choose **Connect** on one to add a `kelvin` entry to that agent's configuration file. **Replace** changes an existing entry, and the old file is kept as `<file>.bak`. Connect only agents that you use outside Kelvin. The first-run screen offers the same.

From a shell, `kelvin ax setup --print` shows what Kelvin would write, and this installs it for one client:

```sh
kelvin ax setup --install claude-code
```

The client names are `claude-code`, `codex`, `droid`, `cursor`, `claude-desktop`, `vscode`, `windsurf`, `gemini` and `zed`. `--force` replaces an existing configuration after saving a `.bak` copy. For any other client, add this server to its MCP configuration with the full path of the `kelvin` program:

```json
{ "mcpServers": { "kelvin": { "command": "/full/path/to/kelvin", "args": ["mcp"] } } }
```

The program is `/Applications/Kelvin.app/Contents/MacOS/kelvin` on macOS, `Kelvin\bin\kelvin.exe` in the Windows folder and `Kelvin/bin/kelvin` on Linux. The installer does not put it on your `PATH`. `kelvin version` checks that it runs.

### Work on files: `kelvin mcp`

`kelvin mcp [PROJECT]` serves one project from disk over stdio. The agent does not need the app. It reads and edits the project through the default tools `open`, `search`, `do` and `render`, and a save runs Kelvin's checks first. A save that would add errors, change rules or leave files unchecked is refused unless the agent accepts those findings explicitly. Use `--full-tools` to list all tools individually.

If the project is open in Kelvin while an agent saves it, Kelvin shows `<file> changed on disk` and asks whether to **Reload** or **Keep this copy**. To review what the agent saved, use **Review changes** in the version control panel, `kelvin pcb diff` and `kelvin sch diff`, or `git diff`.

### Work in the open design: `kelvin mcp --attach`

`kelvin mcp --attach [PORT]` connects the agent to the design that the app has open, through a local port (47913 unless `KELVIN_ATTACH_PORT` says otherwise). Edits go to you for review in the app, exactly as they do from the agent bar, and the same mode, access level, **Accept** and **Reject** apply. The app listens only while AI is on and the first-run steps are done. It writes a token to the settings folder each time it starts to listen, and `kelvin mcp --attach` reads it. On macOS and Linux only your account can read that file.

Start `kelvin mcp --attach` from the agent's configuration the same way as `kelvin mcp`, replacing `"args": ["mcp"]` with `"args": ["mcp", "--attach"]`. `kelvin mcp --level LEVEL` or `KELVIN_LEVEL=LEVEL` lowers the access level for the session. The stricter of the two wins.

## The headless command line

Without MCP, an agent or a script can call Kelvin from a shell:

```sh
kelvin do board.kicad_pcb 'return kelvin.footprints()'
kelvin do board.kicad_pcb 'kelvin.apply("board.set_title_block", {revision:"B"})' --save
```

`kelvin do PROJECT CODE` runs one JavaScript script on one project. Without `--save` the script is a preview: its edits are shown and rolled back. With `--save` the script runs for real and the project is written through the checked save. `kelvin ax search QUERY` finds the available calls. The exit codes are 0 done, 1 failed, 2 bad command line and 3 `--save` did not save. See [Command line](command-line.md#agents) for the rest.

## What an agent sees

The default tools are four: `open` (the digest of a project), `search` (the API reference, so the agent finds calls by asking), `do` (run a script that calls `kelvin.*`, preview an edit or save) and `render` (a picture of a part or of the design). Names follow KiCad: parts `U1`, pads `U1.3`, nets `+3V3`, layers `F.Cu`. For long jobs, `do` returns a job that the agent polls or stops, and results stay readable by ID. The [MCP reference](https://github.com/hridaya423/kelvin/blob/main/docs/ax/mcp.md) and the [long jobs page](https://github.com/hridaya423/kelvin/blob/main/docs/ax/long-jobs.md) list the arguments.
