use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `EntityMobGriefingEvent` (`EventHooks.canEntityGrief`): may `entity`
    /// change the world? `can_grief` starts as the `mob_griefing` rule.
    pub(in crate::game) fn native_entity_mob_griefing(
        &self,
        entity: EntityRef,
        can_grief: &mut bool,
    ) {
        self.fire_entity_mob_griefing(entity, can_grief);
        // JS mods: `starlingOn("entity_mob_griefing", …)`. The handler's
        // JSON return may set `{"can_grief":true|false}`, overriding the
        // `mob_griefing` rule.
        let payload = format!(
            "{{\"entity\":{},\"can_grief\":{}}}",
            entity.id(),
            can_grief,
        );
        if let Some(reply) = js_mods::js_reply("entity_mob_griefing", payload)
            && let Some(answer) = reply.get("can_grief").and_then(|g| g.as_bool())
        {
            *can_grief = answer;
        }
    }
}
