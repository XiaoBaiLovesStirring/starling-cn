use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// NeoForge's `ClientPauseChangeEvent.Pre`: cancel a proposed pause change.
    pub(in crate::game) fn native_client_pause_change_pre(
        &mut self,
        paused: bool,
        cancel: &mut bool,
    ) {
        self.fire_client_pause_change_pre(paused, cancel);
        // JS mods: `starlingOn("client_pause_change", …)`. The handler's
        // JSON return may set `{"cancel":true}` to keep the pause state.
        let payload = format!("{{\"paused\":{paused}}}");
        if let Some(reply) = js_mods::js_reply("client_pause_change", payload)
            && reply.get("cancel").and_then(|c| c.as_bool()) == Some(true)
        {
            *cancel = true;
        }
    }
    /// NeoForge's `ClientPauseChangeEvent.Post`: the pause state changed.
    pub(in crate::game) fn native_client_pause_change_post(&mut self, paused: bool) {
        self.fire_client_pause_change_post(paused);
        // JS mods: `starlingOn("client_pause_change", …)`. Listen only.
        let payload = format!("{{\"paused\":{paused}}}");
        js_mods::js_reply("client_pause_change", payload);
    }
}
