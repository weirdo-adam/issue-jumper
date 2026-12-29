use std::path::PathBuf;

use serde_json::json;

use crate::error::{IssueJumperError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum IntegrationTarget {
    All,
    VsCode,
    Cursor,
    Rex,
    Generic,
}

pub fn run(args: &[String]) -> Result<()> {
    let mut target = IntegrationTarget::All;
    let mut command = current_command_path();
    let mut iter = args.iter();

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "print" => {}
            "--target" => {
                target = parse_target(iter.next().ok_or_else(|| {
                    IssueJumperError::Usage("--target requires a value".to_string())
                })?)?;
            }
            "--command" => {
                command = PathBuf::from(iter.next().ok_or_else(|| {
                    IssueJumperError::Usage("--command requires a value".to_string())
                })?);
            }
            other => {
                return Err(IssueJumperError::Usage(format!(
                    "Unknown integration argument `{other}`"
                )));
            }
        }
    }

    print_examples(target, command.to_string_lossy().as_ref())?;
    Ok(())
}

fn parse_target(value: &str) -> Result<IntegrationTarget> {
    match value.to_ascii_lowercase().as_str() {
        "all" => Ok(IntegrationTarget::All),
        "vscode" | "vs-code" | "code" => Ok(IntegrationTarget::VsCode),
        "cursor" => Ok(IntegrationTarget::Cursor),
        "rex" => Ok(IntegrationTarget::Rex),
        "generic" | "shell" => Ok(IntegrationTarget::Generic),
        other => Err(IssueJumperError::Usage(format!(
            "Unknown integration target `{other}`"
        ))),
    }
}

fn print_examples(target: IntegrationTarget, command: &str) -> Result<()> {
    match target {
        IntegrationTarget::All => {
            print_vscode("VS Code", command)?;
            println!();
            print_vscode("Cursor", command)?;
            println!();
            print_rex(command);
            println!();
            print_generic(command);
        }
        IntegrationTarget::VsCode => print_vscode("VS Code", command)?,
        IntegrationTarget::Cursor => print_vscode("Cursor", command)?,
        IntegrationTarget::Rex => print_rex(command),
        IntegrationTarget::Generic => print_generic(command),
    }
    Ok(())
}

fn print_vscode(label: &str, command: &str) -> Result<()> {
    let task = json!({
        "version": "2.0.0",
        "tasks": [
            {
                "label": "Issue Jumper: Open Current Issue",
                "type": "shell",
                "command": command,
                "args": ["open", "--repo", "${workspaceFolder}"],
                "problemMatcher": [],
                "presentation": {
                    "reveal": "never",
                    "panel": "dedicated",
                    "clear": true
                }
            }
        ]
    });
    let keybinding = json!([
        {
            "key": "ctrl+alt+j",
            "command": "workbench.action.tasks.runTask",
            "args": "Issue Jumper: Open Current Issue"
        }
    ]);

    println!("{label} integration snippets");
    println!(".vscode/tasks.json:");
    println!("{}", pretty_json(&task)?);
    println!();
    println!("keybindings.json:");
    println!("{}", pretty_json(&keybinding)?);
    Ok(())
}

fn print_rex(command: &str) {
    let command = lua_quote(command);

    println!("Rex integration snippet for init.lua");
    println!("Opens the current branch's issue in the browser of the connected Rex app:");
    println!();
    println!("local function issue_jumper_block_call(ctx, method)");
    println!("  local block_id = ctx and ctx.block_id");
    println!("  if block_id == nil or block_id == \"\" then block_id = rex.block_id end");
    println!("  if block_id == nil or block_id == \"\" then return nil end");
    println!("  local session_id = ctx and ctx.session_id");
    println!("  if session_id == nil or session_id == \"\" then session_id = rex.session_id end");
    println!("  if type(rex.block) == \"function\" then");
    println!("    local ok, handle = pcall(rex.block, block_id)");
    println!("    if ok and type(handle) == \"table\" and handle.call ~= nil then");
    println!("      local ok2, r = pcall(function() return handle:call(method, {{}}) end)");
    println!("      if ok2 and type(r) == \"table\" then return r end");
    println!("    end");
    println!("  end");
    println!("  if type(rex.block) == \"table\" and rex.block.call ~= nil then");
    println!("    local ok, d = pcall(rex.session.describe_block, {{ block_id = block_id }})");
    println!(
        "    local flavor = ok and type(d) == \"table\" and d.block and d.block.flavor or nil"
    );
    println!("    local creator = flavor and flavor:match(\"^(.*)%\\.[^.]*$\") or nil");
    println!("    if creator ~= nil then");
    println!("      local req = {{ block_id = block_id }}");
    println!(
        "      if session_id ~= nil and session_id ~= \"\" then req.session_id = session_id end"
    );
    println!("      local ok2, r = pcall(rex.block.call, creator, method, req)");
    println!("      if ok2 and type(r) == \"table\" then return r end");
    println!("    end");
    println!("  end");
    println!("  if rex.call ~= nil and session_id ~= nil and session_id ~= \"\" then");
    println!("    local ok, r = pcall(rex.call, \"block.method\", {{");
    println!("      session_id = session_id,");
    println!("      block_id = block_id,");
    println!("      method = method,");
    println!("      args = {{}},");
    println!("    }})");
    println!("    if ok and type(r) == \"table\" then return r end");
    println!("  end");
    println!("  return nil");
    println!("end");
    println!();
    println!("local function issue_jumper_repo(ctx)");
    println!("  local proc = issue_jumper_block_call(ctx, \"process\")");
    println!("  if type(proc) == \"table\" then");
    println!("    if proc.foreground and proc.foreground.cwd and proc.foreground.cwd ~= \"\" then");
    println!("      return proc.foreground.cwd");
    println!("    end");
    println!("    for _, ancestor in ipairs(proc.ancestors or {{}}) do");
    println!("      if ancestor.cwd and ancestor.cwd ~= \"\" then return ancestor.cwd end");
    println!("    end");
    println!("  end");
    println!("  local pwd = issue_jumper_block_call(ctx, \"pwd\")");
    println!(
        "  if type(pwd) == \"table\" and type(pwd.pwd) == \"string\" and pwd.pwd ~= \"\" then"
    );
    println!("    return (pwd.pwd:gsub(\"^file://[^/]*\", \"\"))");
    println!("  end");
    println!("  return nil");
    println!("end");
    println!();
    println!("rex.action{{");
    println!("  name = \"issue_jumper\",");
    println!("  title = \"Issue Jumper: Open Current Issue\",");
    println!("  description = \"Open the issue URL for the current Git branch with rex open.\",");
    println!("  category = \"Issue Jumper\",");
    println!("  run = function(ctx)");
    println!("    local argv = {{ {command}, \"rex\" }}");
    println!("    local dir = issue_jumper_repo(ctx)");
    println!("    if dir ~= nil then");
    println!("      argv = {{ {command}, \"rex\", \"--repo\", dir }}");
    println!("    end");
    println!("    local r, err = rex.exec(argv, {{ timeout = 15 }})");
    println!("    if r == nil then error(tostring(err), 0) end");
    println!("    if not r.ok then error(r.stderr ~= \"\" and r.stderr or r.stdout, 0) end");
    println!("    return {{ url = r.stdout }}");
    println!("  end,");
    println!("}}");
    println!();
    println!("rex.bind(\"ctrl+b>j\", \"issue_jumper\")");
}

fn lua_quote(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

fn print_generic(command: &str) {
    let command = shell_quote(command);

    println!("Generic editor integration examples");
    println!("Open current repository issue or repository page:");
    println!("{command} open --repo /absolute/path/to/repo");
    println!();
    println!("Print the resolved URL for scripts:");
    println!("{command} url --repo /absolute/path/to/repo --print-url");
}

fn pretty_json(value: &serde_json::Value) -> Result<String> {
    serde_json::to_string_pretty(value).map_err(|err| IssueJumperError::Io(err.to_string()))
}

fn current_command_path() -> PathBuf {
    std::env::current_exe().unwrap_or_else(|_| PathBuf::from("issue-jumper"))
}

fn shell_quote(value: &str) -> String {
    if value
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '/' | '_' | '-' | '.'))
    {
        value.to_string()
    } else {
        format!("'{}'", value.replace('\'', "'\\''"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_known_targets() {
        assert_eq!(parse_target("vscode").unwrap(), IntegrationTarget::VsCode);
        assert_eq!(parse_target("cursor").unwrap(), IntegrationTarget::Cursor);
        assert_eq!(parse_target("generic").unwrap(), IntegrationTarget::Generic);
        assert_eq!(parse_target("all").unwrap(), IntegrationTarget::All);
    }

    #[test]
    fn rejects_unknown_target() {
        let err = parse_target("missing").unwrap_err();
        assert!(matches!(err, IssueJumperError::Usage(_)));
    }

    #[test]
    fn prints_vscode_example() {
        run(&[
            "print".to_string(),
            "--target".to_string(),
            "vscode".to_string(),
            "--command".to_string(),
            "/opt/homebrew/bin/issue-jumper".to_string(),
        ])
        .unwrap();
    }

    #[test]
    fn accepts_print_as_optional_subcommand() {
        run(&[
            "--target".to_string(),
            "generic".to_string(),
            "--command".to_string(),
            "/opt/homebrew/bin/issue-jumper".to_string(),
        ])
        .unwrap();
    }

    #[test]
    fn accepts_rex_target() {
        assert_eq!(parse_target("rex").unwrap(), IntegrationTarget::Rex);
    }

    #[test]
    fn prints_rex_example() {
        run(&[
            "print".to_string(),
            "--target".to_string(),
            "rex".to_string(),
            "--command".to_string(),
            "/opt/homebrew/bin/issue-jumper".to_string(),
        ])
        .unwrap();
    }

    #[test]
    fn quotes_lua_commands_with_spaces() {
        assert_eq!(lua_quote("/opt/issue-jumper"), "\"/opt/issue-jumper\"");
        assert_eq!(
            lua_quote("/Applications/Issue \"Jumper\""),
            "\"/Applications/Issue \\\"Jumper\\\"\""
        );
    }

    #[test]
    fn quotes_shell_commands_with_spaces() {
        assert_eq!(
            shell_quote("/Applications/Issue Jumper"),
            "'/Applications/Issue Jumper'"
        );
    }
}
