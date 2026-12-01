//! Atomic persistence helper for local highscores and stage progress (`save_data.cfg`).

use std::path::Path;

use crate::game::save::SaveData;

pub const DEFAULT_SAVE_PATH: &str = "save_data.cfg";

#[cfg(not(target_arch = "wasm32"))]
pub fn load_save_data(path: &Path) -> SaveData {
    match std::fs::read_to_string(path) {
        Ok(content) => SaveData::deserialize(&content),
        Err(_) => SaveData::default(),
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn write_save_data_atomic(path: &Path, data: &SaveData) -> anyhow::Result<()> {
    let tmp_path = path.with_extension("cfg.tmp");
    std::fs::write(&tmp_path, data.serialize())?;
    std::fs::rename(&tmp_path, path)?;
    Ok(())
}

#[cfg(target_arch = "wasm32")]
pub fn load_save_data(_path: &Path) -> SaveData {
    SaveData::default()
}

#[cfg(target_arch = "wasm32")]
pub fn write_save_data_atomic(_path: &Path, _data: &SaveData) -> anyhow::Result<()> {
    Ok(())
}
