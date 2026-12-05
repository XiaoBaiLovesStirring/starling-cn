use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// The player `tamer` (UUID) and `tamer_entity_id` is about to tame the
    /// mob `entity` of `kind` (`AnimalTameEvent`): its taming roll succeeded
    /// (a wolf's bone, a cat's fish, a parrot's seeds or a nautilus's food;
    /// a horse, donkey, mule or llama the player rides). Set `cancel` for the
    /// attempt to fail instead, as a failed roll does: smoke for a pet, and
    /// a horse bucks its rider off. Before `entity_tame`. Server-side.
    pub(in crate::game) fn native_animal_tame(
        &mut self,
        tamer: u128,
        tamer_entity_id: i32,
        entity: u32,
        kind: &str,
        cancel: &mut bool,
    ) {
        self.fire_animal_tame(tamer, tamer_entity_id, entity, kind, cancel);
        // JS mods: `starlingOn("animal_tame", …)`. The handler's JSON return
        // may set `{"cancel":true}`: the attempt fails as a failed roll does.
        if !*cancel {
            let payload = format!(
                "{{\"tamer\":\"{tamer:032x}\",\"entity\":{},\"kind\":{}}}",
                entity,
                js_mods::js_json_str(kind),
            );
            if let Some(reply) = js_mods::js_reply("animal_tame", payload)
                && reply.get("cancel").and_then(|c| c.as_bool()) == Some(true)
            {
                *cancel = true;
            }
        }
    }
}
