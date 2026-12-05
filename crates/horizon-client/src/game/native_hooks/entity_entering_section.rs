use super::*;
use super::js_mods;

impl Game<'_> {
    /// `EntityEvent.EnteringSection`: `entity` is in the section `new_section`, no longer in
    /// `old_section`; `chunk_changed` when their x or z differ (`modding/entity_sections.rs`).
    /// This runs synchronously after the position write and section filing, before that write
    /// returns. A listener should defer moving or removing the entity until the write completes.
    pub(in crate::game) fn native_entity_entering_section(
        &mut self,
        entity: EntityRef,
        old_section: [i32; 3],
        new_section: [i32; 3],
        chunk_changed: bool,
    ) {
        self.fire_entity_entering_section(entity, old_section, new_section, chunk_changed);
        // JS mods: `starlingOn("entity_entering_section", …)`, listen only:
        // a listener must not move or remove the entity mid-write.
        let payload = format!(
            "{{\"entity\":{},\"old_section\":[{},{},{}],\"new_section\":[{},{},{}],\"chunk_changed\":{}}}",
            entity.id(),
            old_section[0], old_section[1], old_section[2],
            new_section[0], new_section[1], new_section[2],
            chunk_changed,
        );
        js_mods::js_reply("entity_entering_section", payload);
    }
}
