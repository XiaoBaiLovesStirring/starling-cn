use super::*;

impl GameLevel<'_> {
    /// Liquid at `liquid_pos` is about to place `state` at `pos`. Set
    /// `cancel` to prevent placement or change `new_state` to replace it.
    /// Server-side.
    #[inline(always)]
    pub(in crate::game) fn native_fluid_place_block(
        &self,
        dimension: LevelDimension,
        pos: BlockPos,
        liquid_pos: BlockPos,
        state: BlockStateId,
        new_state: &mut BlockStateId,
        cancel: &mut bool,
    ) {
        self.fire_fluid_place_block(dimension, pos, liquid_pos, state, new_state, cancel);
        // JS mods: `starlingOn("fluid_place_block", …)`. The handler's JSON
        // return may set `{"cancel":true}` (no placement) or
        // `{"new_state":n}` for the state placed instead.
        let payload = format!(
            "{{\"pos\":[{},{},{}],\"liquid_pos\":[{},{},{}],\"state\":{}}}",
            pos.x, pos.y, pos.z, liquid_pos.x, liquid_pos.y, liquid_pos.z, state.0,
        );
        if let Some(reply) = js_mods::js_reply("fluid_place_block", payload) {
            if reply.get("cancel").and_then(|c| c.as_bool()) == Some(true) {
                *cancel = true;
            }
            if let Some(place) = reply.get("new_state").and_then(|s| s.as_u64()) {
                *new_state = BlockStateId(place as u32);
            }
        }
    }
}
