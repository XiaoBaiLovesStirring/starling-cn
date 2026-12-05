use super::*;
use super::js_mods;

impl Game<'_> {
    /// `IBlockExtension.getEnchantPowerBonus`: the power `state` at `pos` gives the enchanting
    /// table at `table_pos`. `power` is the block's own answer, which its parts may change.
    pub(in crate::game) fn native_enchant_power_bonus(
        &self,
        state: BlockStateId,
        pos: BlockPos,
        table_pos: BlockPos,
        power: &mut f32,
    ) {
        self.fire_enchant_power_bonus(state, pos, table_pos, power);
        // JS mods: `starlingOn("enchant_power_bonus", …)`. The handler's
        // JSON return may set `{"new_power":n}` for that power instead.
        let payload = format!(
            "{{\"pos\":[{},{},{}],\"state\":{},\"table_pos\":[{},{},{}],\"power\":{}}}",
            pos.x, pos.y, pos.z, state.0, table_pos.x, table_pos.y, table_pos.z, power,
        );
        if let Some(reply) = js_mods::js_reply("enchant_power_bonus", payload)
            && let Some(bonus) = reply.get("new_power").and_then(|p| p.as_f64())
        {
            *power = bonus as f32;
        }
    }
}
