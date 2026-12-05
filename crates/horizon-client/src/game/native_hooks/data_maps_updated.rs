use super::*;
use super::js_mods;

impl Game<'_> {
    /// The data maps of `registry` (`minecraft:item`) changed on this side
    /// (NeoForge's `DataMapsUpdatedEvent`), after they are readable.
    pub(in crate::game) fn native_data_maps_updated(
        &mut self,
        registry: &str,
        cause: mod_api::DataMapsUpdateCause,
    ) {
        let phase = self.mod_phase.clone();
        let _reload = phase
            .reloading()
            .expect("data maps notice on its owning thread");
        self.fire_data_maps_updated(registry, cause);
        // JS mods: `starlingOn("data_maps_updated", …)`. Listen only.
        let cause_name = match cause {
            mod_api::DataMapsUpdateCause::ServerReload => "server_reload",
            mod_api::DataMapsUpdateCause::ClientSync => "client_sync",
            _ => "other",
        };
        let payload = format!(
            "{{\"registry\":{},\"cause\":{}}}",
            js_mods::js_json_str(registry),
            js_mods::js_json_str(cause_name),
        );
        js_mods::js_reply("data_maps_updated", payload);
    }
}
