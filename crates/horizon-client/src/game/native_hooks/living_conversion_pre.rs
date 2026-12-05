use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// A mob is about to convert into another type (NeoForge's
    /// `LivingConversionEvent.Pre`, vanilla's `Mob.convertTo`): a zombie
    /// drowning, a piglin or hoglin in the Overworld, a tadpole growing, a
    /// mooshroom sheared by a dispenser, a pig or villager struck by
    /// lightning. `outcome` is the new type. Set `cancel` to keep the mob as
    /// it is; a drowning zombie starts its timers again. Not told: a
    /// mooshroom a player shears, a zombie villager's cure, a villager turned
    /// by a zombie. API 391.
    pub(in crate::game) fn native_living_conversion_pre(
        &mut self,
        entity: u32,
        kind: &str,
        outcome: &str,
        cancel: &mut bool,
    ) {
        self.fire_living_conversion_pre(entity, kind, outcome, cancel);
        // JS mods: `starlingOn("living_conversion_pre", …)`. The handler's
        // JSON return may set `{"cancel":true}`: the mob stays as it is.
        if !*cancel {
            let payload = format!(
                "{{\"entity\":{},\"kind\":{},\"outcome\":{}}}",
                entity,
                js_mods::js_json_str(kind),
                js_mods::js_json_str(outcome),
            );
            if let Some(reply) = js_mods::js_reply("living_conversion_pre", payload)
                && reply.get("cancel").and_then(|c| c.as_bool()) == Some(true)
            {
                *cancel = true;
            }
        }
    }
}
