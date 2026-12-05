use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `PlayerSpawnPhantomsEvent`: the phantom spawner is about to decide whether to try a
    /// spawn near a non-spectator server player, before its difficulty and rest rolls.
    /// `result` starts empty, meaning `Default` (skylight and sea level check); `Allow` skips
    /// that check and `Deny` stops the attempt. `phantoms` starts with a randomly drawn
    /// group size; set it to override the count. Without mods the original draw order is kept.
    pub(in crate::game) fn native_player_spawn_phantoms(
        &mut self,
        player: u128,
        name: &str,
        pos: [i32; 3],
        result: &mut Option<PhantomSpawnResult>,
        phantoms: &mut Option<i32>,
    ) {
        self.fire_player_spawn_phantoms(player, name, pos, result, phantoms);
        // JS mods: `starlingOn("player_spawn_phantoms", …)`. The handler's
        // JSON return may set `{"result":"allow"}` (always try),
        // `{"result":"deny"}` (never try) or `{"phantoms":n}` (the group
        // size); anything else is vanilla's.
        let payload = format!(
            "{{\"player\":\"{player:032x}\",\"name\":{},\"pos\":[{},{},{}],\"phantoms\":{}}}",
            js_mods::js_json_str(name),
            pos[0], pos[1], pos[2],
            phantoms.map_or("null".into(), |n| n.to_string()),
        );
        if let Some(reply) = js_mods::js_reply("player_spawn_phantoms", payload) {
            match reply.get("result").and_then(|r| r.as_str()) {
                Some("allow") => *result = Some(PhantomSpawnResult::Allow),
                Some("deny") => *result = Some(PhantomSpawnResult::Deny),
                _ => {}
            }
            if let Some(count) = reply.get("phantoms").and_then(|p| p.as_i64()) {
                *phantoms = Some(count as i32);
            }
        }
    }
}
