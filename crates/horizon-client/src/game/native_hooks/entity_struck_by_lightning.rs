use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// A lightning bolt is about to hit `entity` (NeoForge's
    /// `EntityStruckByLightningEvent`, before `Entity.thunderHit`): once per
    /// bolt strike for each entity whose box meets the strike box (3 blocks
    /// around, 9 up), players included. `bolt` is the lightning bolt. Set
    /// `cancel` to spare the entity: no fire or damage, and no conversion
    /// (pig, villager, mooshroom, creeper, copper golem). It still counts
    /// as struck for Channeling's advancement. Not asked for a visual-only
    /// bolt, which hits nothing. Server-side.
    pub(in crate::game) fn native_entity_struck_by_lightning(
        &mut self,
        entity: EntityRef,
        bolt: EntityRef,
        cancel: &mut bool,
    ) {
        self.fire_entity_struck_by_lightning(entity, bolt, cancel);
        // JS mods: `starlingOn("entity_struck_by_lightning", …)`, listen
        // only: the handler's JSON return may set `{"cancel":true}` to spare
        // the entity fire, damage and conversion.
        if !*cancel {
            let payload = format!(
                "{{\"entity\":{},\"bolt\":{}}}",
                entity.id(),
                bolt.id(),
            );
            if let Some(reply) = js_mods::js_reply("entity_struck_by_lightning", payload)
                && reply.get("cancel").and_then(|c| c.as_bool()) == Some(true)
            {
                *cancel = true;
            }
        }
    }
}
