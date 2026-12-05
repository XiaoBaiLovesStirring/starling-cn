use super::*;
use super::js_mods;

/// The hook point. It does nothing in Horizon.
impl Game<'_> {
    /// `chunk`'s ticket level went from `old` to `new` (NeoForge's
    /// `ChunkTicketLevelUpdatedEvent`): a ticket began or ceased to keep it
    /// alive or ticking. Told in the order the level's tickets changed it,
    /// once a tick after they were updated, never with `old == new`.
    /// Server-side.
    pub(in crate::game) fn native_chunk_ticket_level_updated(
        &mut self,
        chunk: ChunkRef,
        old: mod_api::ChunkTicketLevel,
        new: mod_api::ChunkTicketLevel,
    ) {
        self.fire_chunk_ticket_level_updated(chunk, old, new);
        // JS mods: `starlingOn("chunk_ticket_level_updated", …)`. Listen
        // only; a level is its `ChunkLevel` number, null when unloaded.
        let level_json = |level: mod_api::ChunkTicketLevel| {
            level.level().map_or("null".into(), |n| n.to_string())
        };
        let [x, z] = chunk.pos();
        let payload = format!(
            "{{\"chunk\":[{},{}],\"old\":{},\"new\":{}}}",
            x,
            z,
            level_json(old),
            level_json(new),
        );
        js_mods::js_reply("chunk_ticket_level_updated", payload);
    }
}
