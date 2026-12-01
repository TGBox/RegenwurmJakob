//! Atomic persistence helper for local highscores and stage progress (`save_data.cfg`).

use std::path::Path;

use crate::game::save::SaveData;

pub const DEFAULT_SAVE_PATH: &str = "save_data.cfg";

pub fn load_save_data(path: &Path) -> SaveData {
    match std::fs::read_to_string(path) {
        Ok(content) => SaveData::deserialize(&content),
        Err(_) => SaveData::default(),
    }
}

pub fn write_save_data_atomic(path: &Path, data: &SaveData) -> anyhow::Result<()> {
    let tmp_path = path.with_extension("cfg.tmp");
    std::fs::write(&tmp_path, data.serialize())?;
    std::fs::rename(&tmp_path, path)?;
    Ok(())
}
