use super::*;
use super::js_mods;

impl GameLevel<'_> {
    /// A sapling, azalea, mushroom or fungus at `pos` is about to grow into the
    /// configured `feature`, `None` when vanilla has none to place (a lone dark
    /// oak sapling). Set `cancel`, or `feature` to `None`, to keep the block;
    /// set `feature` to another key to grow that one. Server-side.
    /// Mods can use `level.random()` to access the growth random source.
    #[inline(always)]
    pub(in crate::game) fn native_block_grow_feature(
        &mut self,
        dimension: LevelDimension,
        pos: BlockPos,
        feature: &mut Option<String>,
        cancel: &mut bool,
    ) {
        self.fire_block_grow_feature(dimension, pos, feature, cancel);
        // JS mods: `starlingOn("block_grow_feature", …)`. The handler's JSON
        // return may set `{"cancel":true}` (the block stays) or
        // `{"feature":"…"}' (or `{"feature":null}`) to grow that one instead.
        let payload = format!(
            "{{\"dimension\":{},\"pos\":[{},{},{}],\"feature\":{}}}",
            js_mods::js_json_str(dimension.key().id()),
            pos.x,
            pos.y,
            pos.z,
            feature
                .as_deref()
                .map(|f| js_mods::js_json_str(f))
                .unwrap_or_else(|| "null".to_owned()),
        );
        if let Some(reply) = js_mods::js_reply("block_grow_feature", payload) {
            if reply.get("cancel").and_then(|c| c.as_bool()) == Some(true) {
                *cancel = true;
            }
            if let Some(name) = reply.get("feature") {
                *feature = name.as_str().map(str::to_owned);
            }
        }
    }
}
