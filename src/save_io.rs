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
#[link(wasm_import_module = "env")]
extern "C" {
    fn rwj_storage_read(buf_ptr: *mut u8, buf_cap: u32) -> u32;
    fn rwj_storage_write(ptr: *const u8, len: u32);
}

#[cfg(target_arch = "wasm32")]
pub fn load_save_data(_path: &Path) -> SaveData {
    let mut buf = vec![0u8; 16_384];
    let written = unsafe { rwj_storage_read(buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if written == 0 || written > buf.len() {
        return SaveData::default();
    }
    match std::str::from_utf8(&buf[..written]) {
        Ok(text) => SaveData::deserialize(text),
        Err(_) => SaveData::default(),
    }
}

#[cfg(target_arch = "wasm32")]
pub fn write_save_data_atomic(_path: &Path, data: &SaveData) -> anyhow::Result<()> {
    let encoded = data.serialize();
    let bytes = encoded.as_bytes();
    unsafe {
        rwj_storage_write(bytes.as_ptr(), bytes.len() as u32);
    }
    Ok(())
}
