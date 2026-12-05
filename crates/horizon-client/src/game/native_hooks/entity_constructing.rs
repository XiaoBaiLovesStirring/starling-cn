use super::*;
use super::js_mods;

impl Game<'_> {
    /// `EntityEvent.EntityConstructing`: a new entity of type `kind`, whose attachments are
    /// `holder`'s, is being made on this side (see `modding/entity_initialization.rs`).
    pub(in crate::game) fn native_entity_constructing(
        &mut self,
        holder: mod_api::Holder,
        kind: &str,
    ) {
        self.fire_entity_constructing(holder, kind);
        // JS mods: `starlingOn("entity_constructing", …)`, listen only. The
        // attachments holder is not an entity id, so only `kind` travels.
        let payload = format!("{{\"kind\":{}}}", js_mods::js_json_str(kind));
        js_mods::js_reply("entity_constructing", payload);
    }
}
