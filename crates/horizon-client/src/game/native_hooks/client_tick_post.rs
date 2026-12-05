use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// Once a client tick, after the window's tick ran (`ClientTickEvent.Post`).
    pub(in crate::game) fn native_client_tick_post(&mut self) {
        self.fire_client_tick_post();
        // JS mods: `starlingOn("client_tick_post", …)`. High-frequency, so
        // the payload is empty.
        js_mods::js_reply("client_tick_post", "{}".into());
    }
}
