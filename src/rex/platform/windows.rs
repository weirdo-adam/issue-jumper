use std::path::PathBuf;

/// Path of the Rex config file (`init.lua`), matching how the `rex` CLI resolves
/// `REX_CONFIG` and `%APPDATA%\rex`.
pub(super) fn init_file() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("REX_CONFIG") {
        return Some(PathBuf::from(path));
    }
    std::env::var_os("APPDATA").map(|path| PathBuf::from(path).join("rex").join("init.lua"))
}
