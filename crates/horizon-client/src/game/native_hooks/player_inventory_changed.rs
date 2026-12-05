use super::*;
use super::js_mods;
impl Game<'_> {
    pub(in crate::game) fn native_player_inventory_changed(
        &mut self,
        player: u128,
        stacks: &[Option<ItemStack>],
    ) {
        self.fire_player_inventory_changed(player, stacks);
        // JS mods: `starlingOn("player_inventory_changed", …)`. Listen only.
        let payload = format!("{{\"player\":\"{player:032x}\"}}");
        js_mods::js_reply("player_inventory_changed", payload);
    }
}
