use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `BonemealEvent`: bone meal from `stack` used on the block `state` at
    /// `pos` (`BoneMealItem.growCrop`), by `player` or, when it is `None`, by
    /// a dispenser or a villager. `valid_bonemeal_target` is the block's
    /// `isValidBonemealTarget`. Cancel skips vanilla's growth, the block's
    /// own bone meal Parts and the meal's use: `growCrop` then answers
    /// `successful` (`setSuccessful`), which is `false` unless a mod sets it.
    /// Fired on both sides; changes to `stack` stay.
    pub(in crate::game) fn native_bonemeal(&mut self, call: super::fire::BonemealCall<'_>) {
        let super::fire::BonemealCall {
            dimension,
            player,
            player_entity_id,
            pos,
            state,
            source,
            stack,
            valid_bonemeal_target,
            successful,
            canceled,
        } = call;
        self.fire_bonemeal(super::fire::BonemealCall {
            dimension,
            player,
            player_entity_id,
            pos,
            state,
            source,
            stack,
            valid_bonemeal_target,
            successful,
            canceled,
        });
        // JS mods: `starlingOn("bonemeal", …)`. The handler's JSON return may
        // set `{"cancel":true}` (skip vanilla's growth and the meal's use) or
        // `{"successful":true}` (the meal worked, for the player's hand).
        let source = match source {
            BonemealSource::Interaction => "interaction",
            _ => "mob",
        };
        let payload = format!(
            "{{\"dimension\":{},\"pos\":[{},{},{}],\"state\":{},\"source\":{},\"player\":{},\"item\":{}}}",
            js_mods::js_json_str(dimension.key().id()),
            pos.x,
            pos.y,
            pos.z,
            state.0,
            js_mods::js_json_str(source),
            player
                .map(|p| format!("\"{p:032x}\""))
                .unwrap_or_else(|| "null".to_owned()),
            stack
                .as_ref()
                .map(|s| js_mods::js_json_str(&s.item))
                .unwrap_or_else(|| "null".to_owned()),
        );
        if let Some(reply) = js_mods::js_reply("bonemeal", payload) {
            if reply.get("cancel").and_then(|c| c.as_bool()) == Some(true) {
                *canceled = true;
            }
            if let Some(worked) = reply.get("successful").and_then(|s| s.as_bool()) {
                *successful = worked;
            }
        }
    }
}
