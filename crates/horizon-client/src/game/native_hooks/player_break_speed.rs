use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// A player's destroy speed for the block at `pos` may be changed or canceled.
    pub(in crate::game) fn native_player_break_speed(
        &mut self,
        player: u32,
        pos: [i32; 3],
        state: u32,
        original_speed: f32,
        new_speed: &mut f32,
        canceled: &mut bool,
    ) {
        self.fire_player_break_speed(player, pos, state, original_speed, new_speed, canceled);
        // JS mods: `starlingOn("player_break_speed", …)`. The handler's JSON
        // return may set `{"new_speed":n}` (0 or less means cannot break) or
        // `{"cancel":true}` to keep vanilla's.
        if !*canceled {
            let payload = format!(
                "{{\"player\":{},\"pos\":[{},{},{}],\"original_speed\":{}}}",
                player, pos[0], pos[1], pos[2], original_speed,
            );
            if let Some(reply) = js_mods::js_reply("player_break_speed", payload) {
                if let Some(value) = reply.get("new_speed").and_then(|s| s.as_f64()) {
                    *new_speed = value as f32;
                }
                if reply.get("cancel").and_then(|c| c.as_bool()) == Some(true) {
                    *canceled = true;
                }
            }
        }
    }
}
