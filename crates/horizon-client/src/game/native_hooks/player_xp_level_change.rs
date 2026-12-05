use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// A server player's level is about to change through
    /// `Player.giveExperienceLevels`: once per level gained or lost by points,
    /// and for the anvil, `/experience add ... levels` and `PlayerRef::give_levels`.
    /// Change `levels`, or set `cancel` to leave the level unchanged. The
    /// player's state is swapped in, so `native_acting_player`, `native_tell`
    /// and the item helpers reach them. Server-side.
    pub(in crate::game) fn native_player_xp_level_change(
        &mut self,
        player: u128,
        name: &str,
        levels: &mut i32,
        cancel: &mut bool,
    ) {
        self.fire_player_xp_level_change(player, name, levels, cancel);
        // JS mods: `starlingOn("player_xp_level_change", …)`. The handler's
        // JSON return may set `{"cancel":true}` (the level stays) or
        // `{"new_levels":n}` (the signed level delta to apply instead).
        let payload = format!(
            "{{\"player\":\"{player:032x}\",\"name\":{},\"levels\":{}}}",
            js_mods::js_json_str(name),
            *levels,
        );
        if let Some(reply) = js_mods::js_reply("player_xp_level_change", payload) {
            if reply.get("cancel").and_then(|c| c.as_bool()) == Some(true) {
                *cancel = true;
            }
            if let Some(new) = reply.get("new_levels").and_then(|l| l.as_i64()) {
                *levels = new as i32;
            }
        }
    }
}
