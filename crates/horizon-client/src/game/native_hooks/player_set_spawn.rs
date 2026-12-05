use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// NeoForge's `PlayerSetSpawnEvent`: a server player's respawn point is about to be
    /// set (`ServerPlayer.setRespawnPosition`), once for each call vanilla makes: every sleep
    /// in a bed (the same bed too, which refreshes its angle), an anchor that is a new
    /// point, `/spawnpoint`, and the copy to the new player when a player respawns and their
    /// respawn block was found (`pos` is none for a player with no point). A respawn block
    /// that is gone makes no call. `pos` is the block position and `dimension` its level;
    /// `forced` is `/spawnpoint`'s flag. Set `cancel` and the point stays as it was (the
    /// respawned player is left with none). `player_entity_id` is the server's entity id for
    /// the player. Server-side.
    pub(in crate::game) fn native_player_set_spawn(
        &mut self,
        call: mod_api::__private::PlayerSetSpawnCall<'_>,
    ) {
        let payload = format!(
            "{{\"player\":\"{:032x}\",\"entity\":{},\"name\":{},\"dimension\":{},\"pos\":{},\"forced\":{}}}",
            call.player,
            call.player_entity_id,
            js_mods::js_json_str(call.name),
            js_mods::js_json_str(call.dimension),
            call.pos
                .map(|p| format!("[{},{},{}]", p[0], p[1], p[2]))
                .unwrap_or_else(|| "null".into()),
            call.forced,
        );
        // JS mods: `starlingOn("player_set_spawn", …)`. The handler's JSON
        // return may set `{"cancel":true}`: the point stays as it was. The
        // call is consumed by the native dispatch, so JS is asked first and
        // its cancel folds into the call the native listeners then see.
        if js_mods::js_reply("player_set_spawn", payload)
            .and_then(|reply| reply.get("cancel").and_then(|c| c.as_bool()))
            == Some(true)
        {
            *call.cancel = true;
        }
        self.fire_player_set_spawn(call);
    }
}
