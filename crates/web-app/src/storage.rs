use serde::{Serialize, de::DeserializeOwned};

pub fn read<T: DeserializeOwned>(key: &str) -> Option<T> {
    serde_json::from_str(&read_text(key)?).ok()
}

pub fn write<T: Serialize>(key: &str, value: &T) -> bool {
    serde_json::to_string(value).is_ok_and(|text| write_text(key, &text))
}

#[cfg(target_arch = "wasm32")]
pub fn read_text(key: &str) -> Option<String> {
    browser_storage()?.get_item(key).ok().flatten()
}

#[cfg(target_arch = "wasm32")]
pub fn write_text(key: &str, text: &str) -> bool {
    browser_storage().is_some_and(|storage| storage.set_item(key, text).is_ok())
}

#[cfg(target_arch = "wasm32")]
fn browser_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn read_text(key: &str) -> Option<String> {
    std::fs::read_to_string(app_path(key)?).ok()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn write_text(key: &str, text: &str) -> bool {
    let Some(path) = app_path(key) else {
        return false;
    };
    let Some(folder) = path.parent() else {
        return false;
    };
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    if std::fs::create_dir_all(folder).is_err() || std::fs::write(&temp, text).is_err() {
        return false;
    }
    if std::fs::rename(&temp, path).is_err() {
        let _ = std::fs::remove_file(temp);
        return false;
    }
    true
}

#[cfg(not(target_arch = "wasm32"))]
fn app_path(key: &str) -> Option<std::path::PathBuf> {
    use std::{env::var_os, path::PathBuf};

    #[cfg(target_os = "windows")]
    let directory = PathBuf::from(var_os("LOCALAPPDATA")?);
    #[cfg(target_os = "macos")]
    let directory = PathBuf::from(var_os("HOME")?).join("Library/Application Support");
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let directory = var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))?;
    Some(
        directory
            .join("programming-game")
            .join(format!("{key}.txt")),
    )
}
