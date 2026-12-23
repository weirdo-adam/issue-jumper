use super::*;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn installs_module_and_requires_it_from_init() {
    let dir = temp_dir("install");
    let init = dir.join("init.lua");

    install_rex_into_dir(&init, "module text", "ctrl+b>j", false).unwrap();

    let module = fs::read_to_string(dir.join(MODULE_FILE)).unwrap();
    assert_eq!(module, "module text");
    let init_text = fs::read_to_string(&init).unwrap();
    assert!(init_text.contains(BLOCK_START));
    assert!(init_text.contains(r#"require("issue_jumper")"#));
    assert!(init_text.contains(BLOCK_END));
}

#[test]
fn keeps_existing_init_content_when_adding_require() {
    let dir = temp_dir("existing-init");
    fs::create_dir_all(&dir).unwrap();
    let init = dir.join("init.lua");
    fs::write(&init, "require(\"proxy\")").unwrap();

    install_rex_into_dir(&init, "module text", "ctrl+b>j", false).unwrap();

    let init_text = fs::read_to_string(&init).unwrap();
    assert!(init_text.starts_with("require(\"proxy\")\n"));
    assert!(init_text.contains(r#"require("issue_jumper")"#));
}

#[test]
fn does_not_duplicate_require_on_reinstall() {
    let dir = temp_dir("reinstall");
    let init = dir.join("init.lua");

    install_rex_into_dir(&init, "first", "ctrl+b>j", false).unwrap();
    install_rex_into_dir(&init, "second", "cmd+j", false).unwrap();

    let init_text = fs::read_to_string(&init).unwrap();
    assert_eq!(init_text.matches("require(\"issue_jumper\")").count(), 1);
    let module = fs::read_to_string(dir.join(MODULE_FILE)).unwrap();
    assert_eq!(module, "second");
}

#[test]
fn accepts_single_quoted_require_in_existing_init() {
    let dir = temp_dir("single-quoted-require");
    fs::create_dir_all(&dir).unwrap();
    let init = dir.join("init.lua");
    fs::write(&init, "require('issue_jumper')\n").unwrap();

    install_rex_into_dir(&init, "module text", "ctrl+b>j", false).unwrap();

    let init_text = fs::read_to_string(&init).unwrap();
    assert!(!init_text.contains(BLOCK_START));
}

#[test]
fn refuses_foreign_binding_for_same_key_without_force() {
    let dir = temp_dir("key-conflict");
    fs::create_dir_all(&dir).unwrap();
    let init = dir.join("init.lua");
    fs::write(&init, "rex.bind(\"ctrl+b>j\", \"board\")\n").unwrap();

    let err = install_rex_into_dir(&init, "module text", "ctrl+b>j", false).unwrap_err();

    assert!(matches!(err, IssueJumperError::RexKeyConflict(key) if key == "ctrl+b>j"));
    assert!(!dir.join(MODULE_FILE).exists());
}

#[test]
fn allows_binding_of_own_action_without_force() {
    let dir = temp_dir("own-binding");
    fs::create_dir_all(&dir).unwrap();
    let init = dir.join("init.lua");
    fs::write(
        &init,
        format!("rex.bind(\"ctrl+b>j\", \"{ACTION_NAME}\")\n"),
    )
    .unwrap();

    install_rex_into_dir(&init, "module text", "ctrl+b>j", false).unwrap();

    assert!(dir.join(MODULE_FILE).exists());
}

#[test]
fn force_overwrites_conflicting_binding() {
    let dir = temp_dir("force-conflict");
    fs::create_dir_all(&dir).unwrap();
    let init = dir.join("init.lua");
    fs::write(&init, "rex.bind(\"ctrl+b>j\", \"board\")\n").unwrap();

    install_rex_into_dir(&init, "module text", "ctrl+b>j", true).unwrap();

    assert!(dir.join(MODULE_FILE).exists());
}

#[test]
fn install_rex_prints_module_without_touching_config() {
    let dir = temp_dir("print-only");
    install_rex_with(
        InstallOptions {
            key: "ctrl+b>j".to_string(),
            force: false,
            print: true,
        },
        PathBuf::from("/opt/homebrew/bin/issue-jumper"),
        Some(dir.join("init.lua")),
    )
    .unwrap();

    assert!(!dir.exists());
}

#[test]
fn module_source_embeds_binary_and_key() {
    let module = module_source(Path::new("/opt/bin/issue-jumper"), "ctrl+b>j");

    assert!(module.contains("local BIN = \"/opt/bin/issue-jumper\""));
    assert!(module.contains("rex.bind(\"ctrl+b>j\", \"issue_jumper\")"));
    assert!(module.contains("name = \"issue_jumper\""));
    assert!(!module.contains("{{"));
}

#[test]
fn module_source_escapes_quotes_in_binary_path() {
    let module = module_source(Path::new("/Applications/Issue \"Jumper\"/bin"), "cmd+j");

    assert!(module.contains("local BIN = \"/Applications/Issue \\\"Jumper\\\"/bin\""));
}

#[test]
fn errors_when_config_path_is_missing() {
    let err = install_rex_with(
        InstallOptions {
            key: "ctrl+b>j".to_string(),
            force: false,
            print: false,
        },
        PathBuf::from("/opt/bin/issue-jumper"),
        None,
    )
    .unwrap_err();

    assert!(matches!(err, IssueJumperError::RexConfigPathNotFound));
}

#[test]
fn reports_missing_parent_directory_for_write() {
    let dir = temp_dir("missing-parent");
    let init = dir.join("nested").join("init.lua");
    install_rex_into_dir(&init, "module text", "ctrl+b>j", false).unwrap();

    assert!(init.exists());
    assert!(dir.join("nested").join(MODULE_FILE).exists());
}

#[test]
fn ignores_non_lua_files_when_checking_conflicts() {
    let dir = temp_dir("ignore-non-lua");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("notes.txt"), "rex.bind(\"ctrl+b>j\", \"board\")\n").unwrap();
    let init = dir.join("init.lua");

    install_rex_into_dir(&init, "module text", "ctrl+b>j", false).unwrap();

    assert!(dir.join(MODULE_FILE).exists());
}

#[test]
fn module_path_uses_init_file_directory() {
    assert_eq!(
        module_path(Path::new("/tmp/rex/init.lua")),
        PathBuf::from("/tmp/rex/issue_jumper.lua")
    );
    assert_eq!(
        module_path(Path::new("init.lua")),
        PathBuf::from("issue_jumper.lua")
    );
}

#[test]
fn install_rex_from_uses_injected_init_file() {
    let dir = temp_dir("from");
    let init = dir.join("init.lua");

    install_rex_from(
        InstallOptions {
            key: "cmd+j".to_string(),
            force: false,
            print: false,
        },
        || Ok(PathBuf::from("/opt/bin/issue-jumper")),
        Some(init.clone()),
    )
    .unwrap();

    let module = fs::read_to_string(dir.join(MODULE_FILE)).unwrap();
    assert!(module.contains("/opt/bin/issue-jumper"));
    assert!(init.exists());
}

fn temp_dir(label: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("issue-jumper-rex-{label}-{nonce}"))
}
