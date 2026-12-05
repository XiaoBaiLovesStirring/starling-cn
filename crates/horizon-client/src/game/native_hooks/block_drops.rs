use super::*;
use super::js_mods;

impl GameLevel<'_> {
    /// `Block.dropResources` built the item entities `drops` for the block
    /// `state` broken at `pos` by `breaker` (a player's UUID, none for a
    /// level-side break) with `tool`, and `spawnAfterBreak` would award
    /// `experience` points: NeoForge's `BlockDropsEvent`. Edit the list or the
    /// amount, or set `cancel` for no drops, no experience and no
    /// `spawnAfterBreak` effects. Server-side, authoritative levels only.
    #[inline(always)]
    pub(in crate::game) fn native_block_drops(&self, call: super::fire::BlockDropsCall<'_>) {
        let super::fire::BlockDropsCall {
            dimension,
            pos,
            state,
            breaker,
            block_entity,
            tool,
            drops,
            experience,
            cancel,
        } = call;
        self.fire_block_drops(super::fire::BlockDropsCall {
            dimension,
            pos,
            state,
            breaker,
            block_entity,
            tool,
            drops,
            experience,
            cancel,
        });
        // JS mods: `starlingOn("block_drops", …)`. The handler's JSON return
        // may set `{"cancel":true}` (no drops, no experience) or
        // `{"experience":n}` for that much instead.
        let payload = format!(
            "{{\"dimension\":{},\"pos\":[{},{},{}],\"state\":{},\"breaker\":{},\"tool\":{},\"drops\":{},\"experience\":{}}}",
            js_mods::js_json_str(dimension.key().id()),
            pos.x,
            pos.y,
            pos.z,
            state.0,
            breaker
                .map(|b| format!("\"{b:032x}\""))
                .unwrap_or_else(|| "null".to_owned()),
            tool.map(|t| js_mods::js_json_str(&t.item))
                .unwrap_or_else(|| "null".to_owned()),
            drops.len(),
            *experience,
        );
        if let Some(reply) = js_mods::js_reply("block_drops", payload) {
            if reply.get("cancel").and_then(|c| c.as_bool()) == Some(true) {
                *cancel = true;
            }
            if let Some(amount) = reply.get("experience").and_then(|e| e.as_u64()) {
                *experience = amount.min(u32::MAX as u64) as u32;
            }
        }
    }
}
