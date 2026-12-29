# Usage

This guide covers installation, CLI usage, editor and Rex integrations, and configuration.

## Installation

### Homebrew

```sh
brew install weirdo-adam/tap/issue-jumper
issue-jumper install-zed --force
```

Homebrew installs the CLI only. Run `issue-jumper install-zed --force` for Zed task and keymap
integration, and `issue-jumper install-rex` for the Rex action and key binding. This keeps CLI
upgrades under Homebrew while letting the CLI explicitly write editor configuration.

If `issue-jumper` is not found after a Homebrew install, add Homebrew to your shell `PATH`:

```sh
eval "$(/opt/homebrew/bin/brew shellenv)"
```

### Shell Installer

```sh
wget -qO- https://raw.githubusercontent.com/weirdo-adam/issue-jumper/main/scripts/install.sh | sh
```

The installer downloads the supported Unix host archive from GitHub Releases, installs
`issue-jumper` to `~/.local/bin`, and runs `issue-jumper install-zed --force`.

Useful installer options:

```sh
wget -qO- https://raw.githubusercontent.com/weirdo-adam/issue-jumper/main/scripts/install.sh | sh -s -- --key ctrl-shift-j
wget -qO- https://raw.githubusercontent.com/weirdo-adam/issue-jumper/main/scripts/install.sh | sh -s -- --no-force
wget -qO- https://raw.githubusercontent.com/weirdo-adam/issue-jumper/main/scripts/install.sh | sh -s -- --no-zed
wget -qO- https://raw.githubusercontent.com/weirdo-adam/issue-jumper/main/scripts/install.sh | sh -s -- --version v0.1.3 --install-dir ~/.local/bin
```

Uninstall the copy installed by the shell installer:

```sh
wget -qO- https://raw.githubusercontent.com/weirdo-adam/issue-jumper/main/scripts/install.sh | sh -s -- --uninstall
```

The uninstall path verifies that the target looks like Issue Jumper before deleting it. Use
`--force-uninstall` only when you intentionally want to remove an unknown same-name file.

### Windows

GitHub Releases publish a Windows x64 `.zip` asset. Download it, extract `issue-jumper.exe`, and
place it on `PATH`.

## CLI

```sh
issue-jumper open [--repo <path>] [--platform <name>] [--rule <name>]
issue-jumper rex [--repo <path>] [--platform <name>] [--rule <name>] [--client <name>]
issue-jumper url [--repo <path>] [--platform <name>] [--rule <name>] [--print-url]
issue-jumper install-zed [--key <key>] [--force] [--print]
issue-jumper install-rex [--key <key>] [--force] [--print]
issue-jumper doctor [--repo <path>]
issue-jumper config lint [--repo <path>] [--path <file>]
issue-jumper integration [print] [--target vscode|cursor|rex|generic|all] [--command <path>]
```

Common commands:

```sh
issue-jumper open --repo /path/to/repo
issue-jumper rex --repo /path/to/repo
issue-jumper install-rex
issue-jumper url --repo /path/to/repo --print-url
issue-jumper doctor --repo /path/to/repo
issue-jumper config lint --repo /path/to/repo
```

## Rex

`issue-jumper rex` resolves the issue URL exactly like `open`, then opens it with `rex open` instead
of the local system browser. Use it when your terminal runs on another Rex host but you want the
page to open on the computer you are sitting at:

```sh
issue-jumper rex --repo /path/to/repo
issue-jumper rex --repo /path/to/repo --client macbook
```

`--client <name>` is forwarded to `rex -C <name> open` when several Rex apps are connected. It needs
a `rex` executable and Remote Control enabled in the Rex app; failures are reported with exit code 4,
the same as a system browser failure. When `rex` is not on `PATH`, the opener also looks in
`REX_BIN_DIR`, the helper inside `$REX_APP`, `/Applications/Rex.app`, and `~/Library/Application
Support/com.superlogical.rex/RexServer/Versions/Current`, where a macOS install keeps it.

### Install the Rex action and key binding

```sh
issue-jumper install-rex
```

This writes `<rex config dir>/issue_jumper.lua` with the action and key binding, and adds
`require("issue_jumper")` to `init.lua` when it is not there yet. Run `rex config reload`
(or restart the app) to pick it up.

Default entries:

| Entry | Value |
| --- | --- |
| Action | `issue_jumper` (`Issue Jumper: Open Current Issue`) |
| Default key | `ctrl+b>j` |
| Module | `~/.config/rex/issue_jumper.lua` |
| Config | `~/.config/rex/init.lua` |

The module stores the absolute path of the CLI, so Rex does not depend on its `PATH`. The action
reads the calling block's working directory and runs `issue-jumper rex --repo <dir>`, so it works
from any pane. An action's `rex.exec` sees the server's `PATH`, which usually holds neither the
server's bin directory nor Homebrew, so the CLI adds those directories when looking for `rex`.

Change the key with `--key`, which accepts any Rex key spec such as `ctrl+alt+j`, `cmd+j`, or a
chord like `ctrl+b>j`:

```sh
issue-jumper install-rex --key ctrl+alt+j
issue-jumper install-rex --print
```

Re-running the command replaces the managed block instead of adding a second `require`. If the key
is already bound to another action in your Rex config, the install fails with exit code 5; pass
`--force` to take the key over.

The Rex config location follows the `rex` CLI: `REX_CONFIG` when set, else `$XDG_CONFIG_HOME/rex`
or `~/.config/rex` (`%APPDATA%\rex` on Windows).

## Zed

Install or refresh the Zed task and keymap:

```sh
issue-jumper install-zed --force
```

Default Zed entries:

| Entry | Value |
| --- | --- |
| Task label | `Issue Jumper: Open Current Issue` |
| Task command | `issue-jumper open --repo $ZED_WORKTREE_ROOT` |
| Default keymap | `alt alt` |
| Manual entry | Command Palette -> `task: spawn` -> `Issue Jumper: Open Current Issue` |

`alt alt` means pressing and releasing Option/Alt twice. Use `--key <key>` when your platform or
keyboard layout needs a different binding:

```sh
issue-jumper install-zed --key ctrl-shift-j
issue-jumper install-zed --print
```

The installer writes the absolute CLI path into the Zed task so Zed does not depend on the same
`PATH` as your interactive shell.

## Other Editors

Print ready-to-copy snippets for VS Code, Cursor, and generic launchers:

```sh
issue-jumper integration print --target vscode
issue-jumper integration print --target cursor
issue-jumper integration print --target generic
```

`print` is optional:

```sh
issue-jumper integration --target vscode
```

Use `--command <path>` when the editor cannot see the same `PATH` as your shell:

```sh
issue-jumper integration print --target vscode --command /opt/homebrew/bin/issue-jumper
```

See [Integrations](integrations.md) for full snippets.

## Configuration

Configuration is optional. Issue Jumper loads global config first, then overlays the first matching
project config:

1. `$XDG_CONFIG_HOME/issue-jumper/config.json` or `~/.config/issue-jumper/config.json`
2. `<repo>/.zed/issue-jumper.json`
3. `<repo>/.issue-jumper.json`

On Windows, the global path is `%APPDATA%\issue-jumper\config.json`.

Set `"clear_inherited_config": true` in a project config when that project should ignore inherited
global config before applying its own fields.

Example Redmine/Jira-style override:

```json
{
  "fallback_platform": "redmine",
  "redmine_base_url": "https://redmine.example.com",
  "disabled_rules": ["global-redmine-number"],
  "issue_rules": [
    {
      "name": "redmine-number",
      "pattern": "(?i)redmine[-_](?P<id>\\d+)",
      "platform": "redmine"
    }
  ],
  "custom_platforms": [
    {
      "name": "jira",
      "host_patterns": ["jira.example.com"],
      "url_template": "https://jira.example.com/browse/{id}"
    }
  ]
}
```

Validate config files:

```sh
issue-jumper config lint
issue-jumper config lint --repo /path/to/repo
issue-jumper config lint --path /path/to/issue-jumper.json
```

Config files are strict JSON. Unknown fields, invalid regexes, unknown platform references, and
unsupported URL template placeholders are rejected.

## Mixed Install Sources

Avoid mixing Homebrew and shell-installer copies. If both Homebrew and `~/.local/bin/issue-jumper`
exist, the first directory in `PATH` wins in the terminal, while Zed uses the absolute command path
written by the last `install-zed` run.

To move an existing shell-installed setup to Homebrew:

```sh
wget -qO- https://raw.githubusercontent.com/weirdo-adam/issue-jumper/main/scripts/install.sh | sh -s -- --uninstall
/opt/homebrew/bin/issue-jumper install-zed --force
```
