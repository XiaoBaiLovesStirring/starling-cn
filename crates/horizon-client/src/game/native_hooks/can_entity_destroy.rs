use super::*;
use super::js_mods;

impl Game<'_> {
    /// `IBlockExtension.canEntityDestroy`: the parts of `state` at `pos` may answer whether
    /// `entity` may destroy it. The host is read-only.
    #[inline(always)]
    pub(in crate::game) fn native_can_entity_destroy(
        &self,
        pos: BlockPos,
        state: BlockStateId,
        entity: EntityRef,
        may_destroy: &mut Option<bool>,
    ) {
        self.fire_can_entity_destroy(pos, state, entity, may_destroy);
        // JS mods: `starlingOn("can_entity_destroy", …)`. The handler's JSON
        // return may set `{"may_destroy":true|false}`; anything else leaves
        // the parts' own answer standing.
        if may_destroy.is_none() {
            let payload = format!(
                "{{\"pos\":[{},{},{}],\"state\":{},\"entity\":{}}}",
                pos.x, pos.y, pos.z,
                state.0,
                entity.id(),
            );
            if let Some(reply) = js_mods::js_reply("can_entity_destroy", payload)
                && let Some(answer) = reply.get("may_destroy").and_then(|m| m.as_bool())
            {
                *may_destroy = Some(answer);
            }
        }
    }
}
