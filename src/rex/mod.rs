use regex::Regex;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::error::{IssueJumperError, Result};

mod platform;

pub const ACTION_NAME: &str = "issue_jumper";
const MODULE_FILE: &str = "issue_jumper.lua";
const DEFAULT_INIT_FILE: &str = "init.lua";
const BLOCK_START: &str = "-- issue-jumper: open current issue (managed block)";
const BLOCK_END: &str = "-- /issue-jumper";

#[derive(Debug, Clone)]
pub struct InstallOptions {
    pub key: String,
    pub force: bool,
    pub print: bool,
}

pub fn install_rex(options: InstallOptions) -> Result<()> {
    install_rex_from(options, current_executable, rex_init_file())
}

fn install_rex_from(
    options: InstallOptions,
    current_executable: fn() -> Result<PathBuf>,
    init_file: Option<PathBuf>,
) -> Result<()> {
    install_rex_with(options, current_executable()?, init_file)
}

fn install_rex_with(
    options: InstallOptions,
    executable: PathBuf,
    init_file: Option<PathBuf>,
) -> Result<()> {
    let module = module_source(&executable, &options.key);

    if options.print {
        println!("{MODULE_FILE}:");
        println!("{module}");
        println!("{DEFAULT_INIT_FILE} (add if missing):");
        println!("{BLOCK_START}");
        println!("require(\"{ACTION_NAME}\")");
        println!("{BLOCK_END}");
        return Ok(());
    }

    let init_file = init_file.ok_or(IssueJumperError::RexConfigPathNotFound)?;
    install_rex_into_dir(&init_file, &module, &options.key, options.force)?;

    println!("Installed Issue Jumper Rex integration.");
    println!("Action: {ACTION_NAME}");
    println!("Key: {}", options.key);
    println!("Module: {}", module_path(&init_file).display());
    println!("Config: {}", init_file.display());
    println!("Run `rex config reload` to pick it up.");
    Ok(())
}

pub(crate) fn install_rex_into_dir(
    init_file: &Path,
    module: &str,
    key: &str,
    force: bool,
) -> Result<()> {
    let config_dir = init_file
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    fs::create_dir_all(&config_dir)?;

    if !force {
        ensure_key_available(&config_dir, key)?;
    }

    write_text_file(&module_path(init_file), module)?;
    ensure_init_requires_module(init_file)?;
    Ok(())
}

fn module_path(init_file: &Path) -> PathBuf {
    init_file.with_file_name(MODULE_FILE)
}

fn ensure_key_available(config_dir: &Path, key: &str) -> Result<()> {
    let pattern = bind_pattern();
    let entries = fs::read_dir(config_dir)?;

    for entry in entries {
        let path = entry?.path();
        if path.file_name().and_then(|name| name.to_str()) == Some(MODULE_FILE) {
            continue;
        }
        if path.extension().and_then(|ext| ext.to_str()) != Some("lua") {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        for capture in pattern.captures_iter(&text) {
            let bound_key = capture
                .get(1)
                .map(|value| value.as_str())
                .unwrap_or_default();
            let bound_action = capture
                .get(2)
                .map(|value| value.as_str())
                .unwrap_or_default();
            if bound_key == key && bound_action != ACTION_NAME {
                return Err(IssueJumperError::RexKeyConflict(key.to_string()));
            }
        }
    }

    Ok(())
}

fn ensure_init_requires_module(init_path: &Path) -> Result<()> {
    let existing = if init_path.exists() {
        fs::read_to_string(init_path)?
    } else {
        String::new()
    };

    if existing.contains(&format!("require(\"{ACTION_NAME}\")"))
        || existing.contains(&format!("require('{ACTION_NAME}')"))
    {
        return Ok(());
    }

    let mut updated = existing;
    if !updated.is_empty() && !updated.ends_with('\n') {
        updated.push('\n');
    }
    updated.push_str(BLOCK_START);
    updated.push('\n');
    updated.push_str(&format!("require(\"{ACTION_NAME}\")\n"));
    updated.push_str(BLOCK_END);
    updated.push('\n');

    write_text_file(init_path, &updated)
}

fn module_source(executable: &Path, key: &str) -> String {
    let binary = lua_string(&executable.display().to_string());
    let key = lua_string(key);
    MODULE_TEMPLATE
        .replace("{{BIN}}", &binary)
        .replace("{{ACTION}}", ACTION_NAME)
        .replace("{{KEY}}", &key)
}

fn lua_string(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

fn write_text_file(path: &Path, text: &str) -> Result<()> {
    if path.exists() {
        fs::copy(path, path.with_extension("lua.bak"))?;
    }
    let temp_path = temp_path(path);
    let mut file = fs::File::create(&temp_path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    drop(file);
    replace_file(&temp_path, path)
}

fn temp_path(path: &Path) -> PathBuf {
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("init.lua");
    path.with_file_name(format!(".{file_name}.tmp-{}", std::process::id()))
}

fn replace_file(temp_path: &Path, path: &Path) -> Result<()> {
    #[cfg(windows)]
    if path.exists() {
        fs::remove_file(path)?;
    }

    match fs::rename(temp_path, path) {
        Ok(()) => Ok(()),
        Err(err) => {
            let _ = fs::remove_file(temp_path);
            Err(err.into())
        }
    }
}

fn bind_pattern() -> Regex {
    Regex::new(r#"rex\.bind\(\s*["']([^"']+)["']\s*,\s*["']([^"']+)["']"#)
        .expect("bind pattern should compile")
}

fn current_executable() -> Result<PathBuf> {
    std::env::current_exe().map_err(|err| IssueJumperError::Io(err.to_string()))
}

fn rex_init_file() -> Option<PathBuf> {
    platform::init_file()
}

const MODULE_TEMPLATE: &str = r#"-- Issue Jumper: open the current Git branch's issue with `rex open`.
-- Written by `issue-jumper install-rex`; rerun that command to change the key.

local BIN = {{BIN}}

local function trim(value)
  return (tostring(value or "")):gsub("^%s+", ""):gsub("%s+$", "")
end

-- The directory the calling block is working in, so the action works from any
-- pane without depending on the shell's current directory.
-- `rex.block(id)` is a callable handle on newer servers; on 1.0.x `rex.block`
-- is a table with only `call(creator, method, args)`, so try both.
local function block_call(ctx, method, args)
  args = args or {}
  -- Inside an action the context is ctx; rex.block_id/rex.session_id are script
  -- globals and are nil in the configuration file.
  local block_id = (ctx and ctx.block_id)
  if block_id == nil or block_id == "" then block_id = rex.block_id end
  if block_id == nil or block_id == "" then return nil end
  local session_id = (ctx and ctx.session_id)
  if session_id == nil or session_id == "" then session_id = rex.session_id end
  if type(rex.block) == "function" then
    local ok, handle = pcall(rex.block, block_id)
    if ok and type(handle) == "table" and handle.call ~= nil then
      local ok2, r = pcall(function() return handle:call(method, args) end)
      if ok2 and type(r) == "table" then return r end
    end
  end
  if type(rex.block) == "table" and rex.block.call ~= nil then
    local ok, d = pcall(rex.session.describe_block, { block_id = block_id })
    local flavor = ok and type(d) == "table" and d.block and d.block.flavor or nil
    local creator = flavor and flavor:match("^(.*)%.[^.]*$") or nil
    if creator ~= nil then
      local req = { block_id = block_id }
      if session_id ~= nil and session_id ~= "" then req.session_id = session_id end
      for k, v in pairs(args) do req[k] = v end
      local ok2, r = pcall(rex.block.call, creator, method, req)
      if ok2 and type(r) == "table" then return r end
    end
  end
  if rex.call ~= nil and session_id ~= nil and session_id ~= "" then
    local ok, r = pcall(rex.call, "block.method", {
      session_id = session_id,
      block_id = block_id,
      method = method,
      args = args,
    })
    if ok and type(r) == "table" then return r end
  end
  return nil
end

local function block_dir(ctx)
  local proc = block_call(ctx, "process")
  if type(proc) == "table" then
    if proc.foreground and proc.foreground.cwd and proc.foreground.cwd ~= "" then
      return proc.foreground.cwd
    end
    for _, ancestor in ipairs(proc.ancestors or {}) do
      if ancestor.cwd and ancestor.cwd ~= "" then return ancestor.cwd end
    end
  end
  local pwd = block_call(ctx, "pwd")
  if type(pwd) == "table" and type(pwd.pwd) == "string" and pwd.pwd ~= "" then
    return (pwd.pwd:gsub("^file://[^/]*", ""))
  end
  return nil
end

rex.action{
  name = "{{ACTION}}",
  title = "Issue Jumper: Open Current Issue",
  description = "Open the issue URL for the current Git branch with rex open.",
  category = "Issue Jumper",
  keywords = "issue jumper branch git open url tracker",
  run = function(ctx)
    local argv = { BIN, "rex" }
    local dir = block_dir(ctx)
    if dir ~= nil then
      argv = { BIN, "rex", "--repo", dir }
    end
    local r, err = rex.exec(argv, { timeout = 15 })
    if r == nil then error(tostring(err), 0) end
    if not r.ok then
      local msg = trim(r.stderr)
      if msg == "" then msg = trim(r.stdout) end
      error(msg ~= "" and msg or "issue-jumper failed", 0)
    end
    return { url = trim(r.stdout) }
  end,
}

rex.bind({{KEY}}, "{{ACTION}}")
"#;

#[cfg(test)]
mod tests;
