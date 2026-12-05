use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// A server player enchanted `item` at an enchanting table
    /// (`EnchantmentMenu.clickMenuButton`): `enchantments` are the ones it was
    /// given, in order, as (id, level). `item` is the enchanted stack (an
    /// enchanted book for a book). Fires after the levels are paid, before
    /// `enchant_item`. Server-side.
    pub(in crate::game) fn native_player_enchant_item(
        &mut self,
        player: u128,
        player_entity_id: i32,
        item: &ItemStack,
        enchantments: &[(std::sync::Arc<str>, u32)],
    ) {
        self.fire_player_enchant_item(player, player_entity_id, item, enchantments);
        // JS mods: `starlingOn("player_enchant_item", …)` — listen only: the
        // levels are already paid and the enchantments applied.
        let listed: Vec<String> = enchantments
            .iter()
            .map(|(id, level)| {
                format!("{{\"id\":{},\"level\":{}}}", js_mods::js_json_str(id), level)
            })
            .collect();
        let payload = format!(
            "{{\"player\":\"{player:032x}\",\"item\":{},\"count\":{},\"enchantments\":[{}]}}",
            js_mods::js_json_str(&item.item),
            item.count,
            listed.join(","),
        );
        horizon_mod_js::dispatch("player_enchant_item", &payload);
    }
}
