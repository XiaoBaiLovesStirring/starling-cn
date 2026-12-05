use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// NeoForge's `ClientPlayerChangeGameTypeEvent`: observe the local player info game type change.
    pub(in crate::game) fn native_client_player_change_game_type(
        &mut self,
        player_id: i32,
        player_uuid: u128,
        current_game_type: i32,
        new_game_type: i32,
    ) {
        self.fire_client_player_change_game_type(
            player_id,
            player_uuid,
            current_game_type,
            new_game_type,
        );
        // JS mods: `starlingOn("client_player_change_game_type", …)`.
        // Listen only; the game types are `GameType` ids (0 survival,
        // 1 creative, 2 adventure, 3 spectator).
        let payload = format!(
            "{{\"player_id\":{player_id},\"player\":\"{player_uuid:032x}\",\"current\":{current_game_type},\"new\":{new_game_type}}}"
        );
        js_mods::js_reply("client_player_change_game_type", payload);
    }
}
