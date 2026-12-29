# Integration Examples

Issue Jumper stays editor-neutral. Editor integrations should call the CLI with
the current workspace path and let the CLI resolve the branch, remote, platform,
and target URL.

Print ready-to-copy snippets:

```sh
issue-jumper integration print --target all
issue-jumper integration print --target vscode
issue-jumper integration print --target cursor
issue-jumper integration print --target rex
issue-jumper integration print --target generic
```

`print` is optional; `issue-jumper integration --target vscode` prints the same VS Code snippets.

Use `--command <path>` when the editor cannot see the same `PATH` as your shell:

```sh
issue-jumper integration print --target vscode --command /opt/homebrew/bin/issue-jumper
```

## VS Code

Create or update `.vscode/tasks.json` in the workspace:

```json
{
  "version": "2.0.0",
  "tasks": [
    {
      "label": "Issue Jumper: Open Current Issue",
      "type": "shell",
      "command": "issue-jumper",
      "args": ["open", "--repo", "${workspaceFolder}"],
      "problemMatcher": [],
      "presentation": {
        "reveal": "never",
        "panel": "dedicated",
        "clear": true
      }
    }
  ]
}
```

Add a user keybinding:

```json
{
  "key": "ctrl+alt+j",
  "command": "workbench.action.tasks.runTask",
  "args": "Issue Jumper: Open Current Issue"
}
```

## Cursor

Cursor can use the same task and keybinding shape as VS Code. If Cursor does not
inherit your shell `PATH`, print the snippet with an absolute CLI path:

```sh
issue-jumper integration print --target cursor --command /opt/homebrew/bin/issue-jumper
```

## Rex

Rex terminals often run on another host, where the local system browser is not the one you are
looking at. `issue-jumper rex` resolves the issue URL and opens it with `rex open`, so the page
appears on the computer running the connected Rex app:

```sh
issue-jumper rex --repo /absolute/path/to/repo
issue-jumper rex --repo /absolute/path/to/repo --client macbook
```

Print a snippet for `init.lua`, or install it directly:

```sh
issue-jumper install-rex
issue-jumper install-rex --key ctrl+alt+j
issue-jumper integration print --target rex --command /opt/homebrew/bin/issue-jumper
```

`install-rex` writes `issue_jumper.lua` next to `init.lua` and adds `require("issue_jumper")`, so
the `init.lua` entry stays a single line:

```lua
local function issue_jumper_block_call(ctx, method)
  local block_id = ctx and ctx.block_id
  if block_id == nil or block_id == "" then block_id = rex.block_id end
  if block_id == nil or block_id == "" then return nil end
  local session_id = ctx and ctx.session_id
  if session_id == nil or session_id == "" then session_id = rex.session_id end
  if type(rex.block) == "function" then
    local ok, handle = pcall(rex.block, block_id)
    if ok and type(handle) == "table" and handle.call ~= nil then
      local ok2, r = pcall(function() return handle:call(method, {}) end)
      if ok2 and type(r) == "table" then return r end
    end
  end
  if type(rex.block) == "table" and rex.block.call ~= nil then
    local ok, d = pcall(rex.session.describe_block, { block_id = block_id })
    local flavor = ok and type(d) == "table" and d.block and d.block.flavor or nil
    local creator = flavor and flavor:match("^(.*)%\.[^.]*$") or nil
    if creator ~= nil then
      local req = { block_id = block_id }
      if session_id ~= nil and session_id ~= "" then req.session_id = session_id end
      local ok2, r = pcall(rex.block.call, creator, method, req)
      if ok2 and type(r) == "table" then return r end
    end
  end
  if rex.call ~= nil and session_id ~= nil and session_id ~= "" then
    local ok, r = pcall(rex.call, "block.method", {
      session_id = session_id,
      block_id = block_id,
      method = method,
      args = {},
    })
    if ok and type(r) == "table" then return r end
  end
  return nil
end

local function issue_jumper_repo(ctx)
  local proc = issue_jumper_block_call(ctx, "process")
  if type(proc) == "table" then
    if proc.foreground and proc.foreground.cwd and proc.foreground.cwd ~= "" then
      return proc.foreground.cwd
    end
    for _, ancestor in ipairs(proc.ancestors or {}) do
      if ancestor.cwd and ancestor.cwd ~= "" then return ancestor.cwd end
    end
  end
  local pwd = issue_jumper_block_call(ctx, "pwd")
  if type(pwd) == "table" and type(pwd.pwd) == "string" and pwd.pwd ~= "" then
    return (pwd.pwd:gsub("^file://[^/]*", ""))
  end
  return nil
end

rex.action{
  name = "issue_jumper",
  title = "Issue Jumper: Open Current Issue",
  description = "Open the issue URL for the current Git branch with rex open.",
  category = "Issue Jumper",
  run = function(ctx)
    local argv = { "/opt/homebrew/bin/issue-jumper", "rex" }
    local dir = issue_jumper_repo(ctx)
    if dir ~= nil then
      argv = { "/opt/homebrew/bin/issue-jumper", "rex", "--repo", dir }
    end
    local r, err = rex.exec(argv, { timeout = 15 })
    if r == nil then error(tostring(err), 0) end
    if not r.ok then error(r.stderr ~= "" and r.stderr or r.stdout, 0) end
    return { url = r.stdout }
  end,
}

rex.bind("ctrl+b>j", "issue_jumper")
```

`rex open` needs Remote Control enabled in the Rex app. When several apps are connected, add
`--client <name>` to the arguments, which becomes `rex -C <name> open`.

`--target rex` prints a self-contained snippet with the action inline; `install-rex` prefers a
separate module file so the key binding can be updated without editing `init.lua`.

## Generic Editors

Any editor or launcher that can bind a shortcut to a command can run:

```sh
issue-jumper open --repo /absolute/path/to/repo
```

For tools that expose a workspace variable, replace `/absolute/path/to/repo` with
that variable. For scripts that need the URL instead of opening a browser:

```sh
issue-jumper url --repo /absolute/path/to/repo --print-url
```
