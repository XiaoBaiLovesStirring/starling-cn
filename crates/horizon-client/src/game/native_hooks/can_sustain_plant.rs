use super::*;
use super::js_mods;

impl GameLevel<'_> {
    /// On an authoritative server, `IBlockExtension.canSustainPlant` for the
    /// soil `ground` at `ground_pos` and the plant `state` above it, asked
    /// before the plant answers its own `mayPlaceOn`: `Some(true)` lets the
    /// plant stand there, `Some(false)` refuses it, and left `None` the
    /// plant's own rule answers. Answer only for your own soil. The level is
    /// read-only.
    #[inline(always)]
    pub(in crate::game) fn native_can_sustain_plant(
        &self,
        dimension: LevelDimension,
        state: BlockStateId,
        ground: BlockStateId,
        ground_pos: BlockPos,
        sustains: &mut Option<bool>,
    ) {
        self.fire_can_sustain_plant(dimension, state, ground, ground_pos, sustains);
        // JS mods: `starlingOn("can_sustain_plant", …)`. The handler's JSON
        // return may set `{"sustains":true}` or `{"sustains":false}` (or
        // `{"sustains":null}` for the plant's own rule).
        let payload = format!(
            "{{\"dimension\":{},\"pos\":[{},{},{}],\"state\":{},\"ground\":{},\"sustains\":{}}}",
            js_mods::js_json_str(dimension.key().id()),
            ground_pos.x,
            ground_pos.y,
            ground_pos.z,
            state.0,
            ground.0,
            match *sustains {
                Some(true) => "true",
                Some(false) => "false",
                None => "null",
            },
        );
        if let Some(reply) = js_mods::js_reply("can_sustain_plant", payload)
            && let Some(answer) = reply.get("sustains")
        {
            *sustains = answer.as_bool();
        }
    }
}
