use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// Before a new server level selects its initial world spawn
    /// (NeoForge's `LevelEvent.CreateSpawnPosition`).
    pub(in crate::game) fn native_create_spawn_position(
        &mut self,
        position: &mut [i32; 3],
        rotation: &mut [f32; 2],
        cancel: &mut bool,
    ) {
        self.fire_create_spawn_position(position, rotation, cancel);
        // JS mods: `starlingOn("create_spawn_position", …)`. The handler's
        // JSON return may set `{"cancel":true}` (vanilla's search is skipped),
        // or `{"new_x":n}`, `{"new_y":n}`, `{"new_z":n}` to move the spawn.
        let payload = format!(
            "{{\"position\":[{},{},{}],\"rotation\":[{},{}]}}",
            position[0], position[1], position[2], rotation[0], rotation[1],
        );
        if let Some(reply) = js_mods::js_reply("create_spawn_position", payload) {
            if reply.get("cancel").and_then(|c| c.as_bool()) == Some(true) {
                *cancel = true;
            }
            if let Some(new) = reply.get("new_x").and_then(|v| v.as_i64()) {
                position[0] = new as i32;
            }
            if let Some(new) = reply.get("new_y").and_then(|v| v.as_i64()) {
                position[1] = new as i32;
            }
            if let Some(new) = reply.get("new_z").and_then(|v| v.as_i64()) {
                position[2] = new as i32;
            }
        }
    }
}
