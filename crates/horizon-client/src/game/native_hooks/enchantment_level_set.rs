use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// An enchanting table at `pos` drew the level of one offer
    /// (`EnchantmentMenu.slotsChanged`, after `getEnchantmentCost`): `offer`
    /// holds the server player whose table it is, the row (0 to 2), the
    /// power (bookshelves counted), the item and the level drawn. Change
    /// `level` to change the offer; a level below `row + 1` offers nothing,
    /// as vanilla's. Asked for each row in order, before
    /// `prepare_item_enchant`. Server-side.
    pub(in crate::game) fn native_enchantment_level_set(
        &mut self,
        pos: [i32; 3],
        offer: &mod_api::item::stations::EnchantmentRow<'_>,
        level: &mut i32,
    ) {
        self.fire_enchantment_level_set(pos, offer, level);
        // JS mods: `starlingOn("enchantment_level_set", …)`. The handler's
        // JSON return may set `{"new_level":n}` (a level below row + 1
        // offers nothing).
        let item = mod_api::__private::item_key_id(offer.item.item()).unwrap_or("unknown");
        let payload = format!(
            "{{\"pos\":[{},{},{}],\"row\":{},\"power\":{},\"item\":{},\"level\":{}}}",
            pos[0],
            pos[1],
            pos[2],
            offer.row,
            offer.power,
            js_mods::js_json_str(item),
            *level,
        );
        if let Some(reply) = js_mods::js_reply("enchantment_level_set", payload)
            && let Some(new) = reply.get("new_level").and_then(|l| l.as_i64())
        {
            *level = new as i32;
        }
    }
}
