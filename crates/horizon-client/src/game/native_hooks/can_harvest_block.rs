use super::*;
use super::js_mods;

impl Game<'_> {
    /// Whether the player's tool harvests the block `state` at `pos`
    /// (`IBlockExtension.canHarvestBlock`): `can_harvest` starts with
    /// vanilla's answer and the block's parts may change it.
    pub(in crate::game) fn native_can_harvest_block(
        &mut self,
        player: u32,
        pos: [i32; 3],
        state: BlockStateId,
        can_harvest: &mut bool,
    ) {
        self.fire_can_harvest_block(player, pos, state, can_harvest);
        // JS mods: `starlingOn("can_harvest_block", …)`. The handler's JSON
        // return may set `{"can_harvest":true}` or `{"can_harvest":false}`.
        let payload = format!(
            "{{\"pos\":[{},{},{}],\"state\":{},\"can_harvest\":{}}}",
            pos[0], pos[1], pos[2], state.0, can_harvest,
        );
        if let Some(reply) = js_mods::js_reply("can_harvest_block", payload)
            && let Some(harvest) = reply.get("can_harvest").and_then(|h| h.as_bool())
        {
            *can_harvest = harvest;
        }
    }
}
