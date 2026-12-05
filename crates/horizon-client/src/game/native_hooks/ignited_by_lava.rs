use super::*;
use super::js_mods;

impl GameLevel<'_> {
    /// On an authoritative server, whether lava sets fire beside the block
    /// `state` at `pos` (`LavaFluid.isFlammable`), asked from its side `face`,
    /// the one that faces the air the fire would take: `Some(true)` lets lava
    /// light it, `Some(false)` refuses it, and left `None` the block's own
    /// flag answers. Answer only for your own blocks. The level is read-only.
    #[inline(always)]
    pub(in crate::game) fn native_ignited_by_lava(
        &self,
        dimension: LevelDimension,
        state: BlockStateId,
        pos: BlockPos,
        face: Direction,
        ignites: &mut Option<bool>,
    ) {
        self.fire_ignited_by_lava(dimension, state, pos, face, ignites);
        // JS mods: `starlingOn("ignited_by_lava", …)`. The handler's JSON
        // return may set `{"ignites":true|false}`; anything else leaves the
        // block's own flag standing. `face` is the side facing the air.
        if ignites.is_none() {
            let payload = format!(
                "{{\"dimension\":{},\"state\":{},\"pos\":[{},{},{}],\"face\":\"{:?}\"}}",
                js_mods::js_json_str(dimension_id(dimension)),
                state.0,
                pos.x, pos.y, pos.z,
                face,
            );
            if let Some(reply) = js_mods::js_reply("ignited_by_lava", payload)
                && let Some(answer) = reply.get("ignites").and_then(|i| i.as_bool())
            {
                *ignites = Some(answer);
            }
        }
    }
}
