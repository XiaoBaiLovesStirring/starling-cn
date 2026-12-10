//! The JS mods' persistent KV store: `starling.storageGet`/`storageSet`
//! values written out with the world's save and read back when a level opens.
//!
//! Each mod's values land in `<world>/horizon-mods/<mod id>.json` beside the
//! save's region folders, one JSON object per mod (`{"task":"follow"}`). The
//! `SaveDir`'s root is the dimension's folder, so the store lives on the world
//! directory itself — every dimension of a world shares one store.

use super::*;
use std::collections::BTreeMap;
use std::path::PathBuf;

impl Game<'_> {
    /// `<world>/horizon-mods/`, beside the save's dimension folders.
    fn js_storage_dir(&self) -> PathBuf {
        self.save
            .root
            .parent()
            .unwrap_or(&self.save.root)
            .join("horizon-mods")
    }

    /// Read every `<mod id>.json` in `<world>/horizon-mods/` back into the JS
    /// runtime, so `storageGet` answers with what the save kept. A file that
    /// fails to parse logs and is skipped, keeping what the runtime holds.
    pub(in crate::game) fn js_storage_import(&self) {
        let dir = self.js_storage_dir();
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(mod_id) = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .map(|stem| stem.to_owned())
            else {
                continue;
            };
            let text = match std::fs::read_to_string(&path) {
                Ok(text) => text,
                Err(error) => {
                    log::warn!("JS mod storage {}: {error}", path.display());
                    continue;
                }
            };
            match serde_json::from_str::<BTreeMap<String, serde_json::Value>>(&text) {
                Ok(values) => horizon_mod_js::storage_import(&mod_id, values),
                Err(error) => log::warn!("JS mod storage {}: {error}", path.display()),
            }
        }
    }

    /// Write every mod's `storageSet` values out as `<mod id>.json` under
    /// `<world>/horizon-mods/`. Called when the level saves (`save_level`) and
    /// on `starling.flushStorage()`: a small write a few times a save, and
    /// restarts find the values the way the world left them.
    pub(in crate::game) fn js_storage_export(&self) {
        let dir = self.js_storage_dir();
        for (mod_id, values) in horizon_mod_js::storage_export() {
            if values.is_empty() {
                continue;
            }
            if let Err(error) = std::fs::create_dir_all(&dir) {
                log::warn!("JS mod storage {}: {error}", dir.display());
                return;
            }
            let path = dir.join(format!("{mod_id}.json"));
            match serde_json::to_string(&values) {
                Ok(text) => {
                    if let Err(error) = std::fs::write(&path, text) {
                        log::warn!("JS mod storage {}: {error}", path.display());
                    }
                }
                Err(error) => log::warn!("JS mod storage {mod_id}: {error}"),
            }
        }
    }
}
