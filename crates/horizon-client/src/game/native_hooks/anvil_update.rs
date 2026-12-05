use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// An anvil at `pos` made vanilla's result with a left input, for
    /// `player` (UUID) and `player_entity_id` (`AnvilUpdateEvent`, after
    /// `AnvilMenu.createResult`), whenever an input or the name changed:
    /// `update` holds the inputs (the right one may be empty, for a rename),
    /// the rename text and vanilla's result, and its `output`, `xp_cost`
    /// and `material_cost` start at vanilla's for the mods to change; set
    /// `cancel` for no result. The signed XP cost is preserved; a cost of
    /// zero or less prevents taking the output, not a level refund. Negative
    /// material costs are clamped to zero. Both sides: the server's menu,
    /// and a server's client menu with the local player.
    pub(in crate::game) fn native_anvil_update(
        &mut self,
        player: u128,
        player_entity_id: i32,
        pos: [i32; 3],
        update: &mut mod_api::item::menu::AnvilUpdate,
        cancel: &mut bool,
    ) {
        self.fire_anvil_update(player, player_entity_id, pos, update, cancel);
        // JS mods: `starlingOn("anvil_update", …)`. The handler's JSON
        // return may set `{"cancel":true}` (no result), `{"xp_cost":n}` or
        // `{"material_cost":n}`. The output stack is not expressible as
        // JSON, so a JS mod cannot replace it.
        let item = |stack: &mod_api::ItemStack| {
            js_mods::js_json_str(mod_api::__private::item_key_id(stack.item()).unwrap_or("unknown"))
        };
        let payload = format!(
            "{{\"pos\":[{},{},{}],\"left\":{},\"right\":{},\"name\":{},\"xp_cost\":{},\"material_cost\":{}}}",
            pos[0],
            pos[1],
            pos[2],
            item(&update.left),
            update
                .right
                .as_ref()
                .map(|s| item(s))
                .unwrap_or_else(|| "null".to_owned()),
            update
                .name
                .as_deref()
                .map(js_mods::js_json_str)
                .unwrap_or_else(|| "null".to_owned()),
            update.xp_cost,
            update.material_cost,
        );
        if let Some(reply) = js_mods::js_reply("anvil_update", payload) {
            if reply.get("cancel").and_then(|c| c.as_bool()) == Some(true) {
                *cancel = true;
            }
            if let Some(cost) = reply.get("xp_cost").and_then(|c| c.as_i64()) {
                update.xp_cost = cost as i32;
            }
            if let Some(cost) = reply.get("material_cost").and_then(|c| c.as_i64()) {
                update.material_cost = cost.clamp(0, i32::MAX as i64) as i32;
            }
        }
    }
}
