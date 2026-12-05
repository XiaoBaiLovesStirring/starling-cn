use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// Server player `player` (their UUID) would move from `from` to `to` (or turn from
    /// `from_rotation` to `to_rotation`); set `cancel` to veto the report. Before it is
    /// committed. Server-side.
    pub(in crate::game) fn native_player_move(
        &mut self,
        player: u128,
        from: [f64; 3],
        from_rotation: [f32; 2],
        to: [f64; 3],
        to_rotation: [f32; 2],
        cancel: &mut bool,
    ) {
        self.fire_player_move(player, from, from_rotation, to, to_rotation, cancel);
        // JS mods: `starlingOn("player_move", …)`. High-frequency, so the
        // payload is only the player and where they got to; the handler's
        // JSON return may set `{"cancel":true}` to veto the report.
        let payload = format!("{{\"player\":\"{player:032x}\",\"to\":[{},{},{}]}}", to[0], to[1], to[2]);
        if let Some(reply) = js_mods::js_reply("player_move", payload)
            && reply.get("cancel").and_then(|c| c.as_bool()) == Some(true)
        {
            *cancel = true;
        }
    }
}
