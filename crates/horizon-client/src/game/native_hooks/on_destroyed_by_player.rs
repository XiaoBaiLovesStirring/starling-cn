use super::*;
use super::js_mods;

impl Game<'_> {
    /// A player removes the block `state` at `pos` with `tool`, the held stack (`None` for a
    /// bare hand)
    /// (`IBlockExtension.onDestroyedByPlayer`): the block's parts may do the
    /// removal themselves, and say whether the block was destroyed. `destroyed`
    /// left `None` keeps vanilla's `playerWillDestroy` and removal.
    pub(in crate::game) fn native_on_destroyed_by_player(
        &mut self,
        player: u128,
        pos: [i32; 3],
        state: BlockStateId,
        tool: Option<&ItemStack>,
        will_harvest: bool,
        destroyed: &mut Option<bool>,
    ) {
        self.fire_on_destroyed_by_player(player, pos, state, tool, will_harvest, destroyed);
        // JS mods: `starlingOn("on_destroyed_by_player", …)`. The handler's
        // JSON return may set `{"destroyed":true}` or `{"destroyed":false}`
        // (the block's parts do the removal themselves).
        let payload = format!(
            "{{\"player\":\"{player:032x}\",\"pos\":[{},{},{}],\"state\":{},\"tool\":{},\"will_harvest\":{}}}",
            pos[0],
            pos[1],
            pos[2],
            state.0,
            tool.map(|t| js_mods::js_json_str(&t.item))
                .unwrap_or_else(|| "null".to_owned()),
            will_harvest,
        );
        if let Some(reply) = js_mods::js_reply("on_destroyed_by_player", payload)
            && let Some(answer) = reply.get("destroyed").and_then(|d| d.as_bool())
        {
            *destroyed = Some(answer);
        }
    }
}
