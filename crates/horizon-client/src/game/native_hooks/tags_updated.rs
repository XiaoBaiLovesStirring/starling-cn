use super::*;
use super::js_mods;

impl Game<'_> {
    /// Tags changed on this side (NeoForge's `TagsUpdatedEvent`), after they are readable.
    pub(in crate::game) fn native_tags_updated(&mut self, cause: mod_api::TagsUpdateCause) {
        let phase = self.mod_phase.clone();
        let _reload = phase.reloading().expect("tags notice on its owning thread");
        self.fire_tags_updated(cause);
        // JS mods: `starlingOn("tags_updated", …)`. Listen only.
        let cause_json = match cause {
            mod_api::TagsUpdateCause::ServerDataLoad { reload } => {
                format!("{{\"server_data_load\":{reload}}}")
            }
            mod_api::TagsUpdateCause::ClientPacketReceived { integrated_server } => {
                format!("{{\"client_packet_received\":{integrated_server}}}")
            }
            _ => "null".into(),
        };
        let payload = format!("{{\"cause\":{cause_json}}}");
        js_mods::js_reply("tags_updated", payload);
    }
}
