use std::path::PathBuf;

/// Path of the Rex config file (`init.lua`), matching how the `rex` CLI resolves
/// `REX_CONFIG`, `$XDG_CONFIG_HOME/rex`, and `~/.config/rex`.
pub(super) fn init_file() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("REX_CONFIG") {
        return Some(PathBuf::from(path));
    }
    if let Some(path) = std::env::var_os("XDG_CONFIG_HOME") {
        return Some(PathBuf::from(path).join("rex").join("init.lua"));
    }
    std::env::var_os("HOME").map(|path| {
        PathBuf::from(path)
            .join(".config")
            .join("rex")
            .join("init.lua")
    })
}
