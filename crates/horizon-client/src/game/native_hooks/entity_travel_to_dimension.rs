use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `EntityTravelToDimensionEvent`: `entity` is about to travel to the level
    /// `dimension` because of `cause` (`nether_portal`, `end_portal`,
    /// `end_gateway` or `teleport`), before it moves. Set `cancel` to keep it
    /// where it is (`server_travel.rs`).
    pub(in crate::game) fn native_entity_travel_to_dimension(
        &mut self,
        entity: EntityRef,
        dimension: &str,
        cause: &str,
        cancel: &mut bool,
    ) {
        self.fire_entity_travel_to_dimension(entity, dimension, cause, cancel);
        // JS mods: `starlingOn("entity_travel_to_dimension", …)`. The
        // handler's JSON return may set `{"cancel":true}`: the entity stays
        // where it is.
        if !*cancel {
            let payload = format!(
                "{{\"entity\":{},\"dimension\":{},\"cause\":{}}}",
                entity.id(),
                js_mods::js_json_str(dimension),
                js_mods::js_json_str(cause),
            );
            if let Some(reply) = js_mods::js_reply("entity_travel_to_dimension", payload)
                && reply.get("cancel").and_then(|c| c.as_bool()) == Some(true)
            {
                *cancel = true;
            }
        }
    }
}
