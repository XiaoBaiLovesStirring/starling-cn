use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// Once a client tick, after the window's tick ran (`ClientTickEvent.Post`).
    pub(in crate::game) fn native_client_tick_post(&mut self) {
        self.fire_client_tick_post();
        // JS mods: `starlingOn("client_tick_post", …)`. High-frequency, so the
        // payload is just this client's player position: the only player-space
        // data a JS mod sees (a mod places things `entityTeleport`-style
        // around it). Empty when no player stands here (a title screen).
        let payload = match self.player.as_ref() {
            Some(player) => format!(
                "{{\"x\":{},\"y\":{},\"z\":{}}}",
                player.position.x, player.position.y, player.position.z
            ),
            None => "{}".to_owned(),
        };
        js_mods::js_reply("client_tick_post", payload);
    }
}
