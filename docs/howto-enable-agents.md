# How to enable AI agents in the open window

LightCraft can hand its open window to an AI agent (an MCP client such as Claude Code, Cursor or LM Studio): the
agent sees the photos you see, runs the same commands as the menus, and takes screenshots. This page says how to
switch that on, what happens then, and how it behaves with the library lock. The tools themselves, the other ways
to connect and every command are in [mcp.md](mcp.md); the wire protocol is in [control-protocol.md](control-protocol.md).

**It is off by default.** Two switches must both be on. With either one off, the app opens no port and writes no
connection file.

| Switch | What it is | Where |
|---|---|---|
| 1. The suite's `AI-MCP` flag | One per-user flag for every Craft app | `flags.toml`, or `CRAFT_FLAGS` for one run |
| 2. The launcher's app list | A list of the apps agents may use; it must name `lightcraft` | `apps.json`, normally kept by the ArtCraft Launcher (Settings › AI agents) |

If the flag is on, only the list decides. If it is off, the list means nothing, and LightCraft has no consent of
its own: agents get no window.

## Turn it on

The paths below are the Linux ones, which are the ones tried here. The other systems use the folders named in the
`craft-flags` and `craft-ai-agents` libraries: `%LOCALAPPDATA%\ArtCraft\` on Windows and
`~/Library/Application Support/ArtCraft/` on macOS.

1. **The flag.** Create `~/.config/ArtCraft/flags.toml`:

   ```toml
   [flags]
   AI-MCP = true
   ```

   or start the app with `CRAFT_FLAGS=AI-MCP` for one run. The file is shared by every Craft app and the
   launcher, so the flag turns on for all of them. The app reads the flag once, **when it starts**: restart it
   after you change it.

2. **The app list.** If you use the ArtCraft Launcher, switch on *Let AI agents use Craft apps* there and make sure
   LightCraft is on its list; the launcher writes the file. Without the launcher, write
   `~/.config/ArtCraft/mcp/apps.json` yourself (the launcher may replace it):

   ```json
   {"version":1,"apps":[{"id":"lightcraft","name":"LightCraft","command":"/usr/bin/lightcraft-filmscan-cli","args":["mcp"]}]}
   ```

   `CRAFT_MCP_DIR` names another folder for the list. The app asks for the list every 2 seconds, so a change
   there needs **no restart**.

   The id is `lightcraft` for the official app, LightCraft Film Scan and a build you made yourself alike. Every one
   of them that is running opens its own port once the switch is on.

3. **Check.** Open Settings › AI Agents: it says whether agents are allowed and on which port. In the settings
   folder two files appear, `agent-connection.json` (port, process id, token file) and `agent-control.token`
   (readable by you only).

## Connect a client

Add the command-line tool to the client, in *open window* mode (no port, no token, no flag in the client's setup):

```sh
claude mcp add lightcraft -- lightcraft-filmscan-cli mcp      # LightCraft Film Scan (.deb)
claude mcp add lightcraft -- /path/to/lightcraft-cli mcp      # a build of your own
```

The tool finds the window through `agent-connection.json` in the app's settings folder on every call, so the app
may be started, closed or change port while the client stays connected. LightCraft Film Scan's launcher scripts set
its own settings folder and library (`~/.config/lightcraft-filmscan`, `~/Pictures/LightCraft Film Scan Library`),
and the tool you start through them finds that folder.

Everything the tool does goes through the window's own commands, so you watch it happen.

## What protects the connection

- The server listens on `127.0.0.1` only, on a free port (Settings › AI Agents › Control Port; 0 is the default).
- Every connection signs in first. The tool answers a challenge, so the token itself never crosses the wire; a
  request without it gets `authentication required`.
- Turn the switch off (remove the app from the list, or turn the launcher's switch off) and the server stops and
  the connection file goes within seconds, without a restart. A file a crashed run left behind is removed at the
  next start.
- The `--control PORT` option is a different thing: its port has **no** sign-in. Use it only when you need it.

**What it does not protect.** The *read* and *write* folders on the settings page are only told to the agent. They
are not enforced: an agent that is let in can open and save files anywhere you can. Give agents only libraries you
can afford to lose, and keep backups.

## When the window is closed

`lightcraft-cli mcp` decides by Settings › AI Agents › *When LightCraft is closed* (or `--when-closed` for one
session):

| Choice | What happens |
|---|---|
| `launch` (the default) | The tool starts the app that sits next to it, detached, and waits. The app inherits the tool's environment, so through `lightcraft-filmscan-cli` it opens the Film Scan settings and library. |
| `headless` | The tool runs the commands without a window, in a session that does not open your library (it holds no lock on it). To work on a library without the window, start the tool with `--headless --library DIR`. |
| `error` | The tool answers with an error asking you to open the app. |

A session that went headless stays headless, so the library does not change under the agent.
If you allow agents while such a session is already running, restart the client's MCP server. A session without a
window does not list the window tools (screenshot, clicks, keys); [mcp.md](mcp.md) names the exceptions.

## The library lock

One program at a time can have a library open: an exclusive operating-system lock on `catalog.lock` in the library
folder (see [catalog-persistence.md](catalog-persistence.md)). This decides what works together:

| What is open | A second program on the same library |
|---|---|
| The app's window | `lightcraft-cli run --library DIR` and `mcp --headless --library DIR` stop with "This library is already open in LightCraft (process N …)". Use the open-window mode instead: it edits the window's own library. |
| `lightcraft-cli mcp --headless --library DIR` | The app can't open that library until the tool ends. |
| A plain `mcp` with the window closed (`headless`, no library) | Nothing is locked; the app opens the library normally. |
| Two app windows | The second one reports the library as already open. It can still serve agents, but without a library. |

The lock is the operating system's: it is released when a program ends, also when it is killed. A `catalog.lock`
file, or the note `catalog.lock.owner` beside it, left behind by a killed program does not block anything.

Pick one way to work on a library at a time: the window with the open-window mode, or a headless session with
`--library` while the window is closed.

## Turn it off

Remove the app from the launcher's list (or delete `apps.json`), or set `AI-MCP = false` in `flags.toml`
(restart the app for the flag). The setting *Allow Agent Control* on the settings page refuses agents as well.

## Limits

- Only the Linux paths and the open-window mode, the lock behaviour and the closed-window start were tried on a
  real build (a Linux x86_64 build of LightCraft Film Scan 0.22.0+filmscan.9); Windows and macOS follow the same
  libraries but were not tried.
- The ArtCraft Launcher itself was not part of the tests: its list was written by hand in the same format.
- The feature is upstream's (LightCraft's *agents in the open window*); LightCraft Film Scan adds nothing to it.
