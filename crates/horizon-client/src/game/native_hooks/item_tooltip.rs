use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `ItemTooltipEvent`: the whole tooltip of `stack` (`ItemStack.getTooltipLines`),
    /// once its name, the item's own lines, the components' lines, the
    /// advanced lines and the operator warning are in `lines`, each with a
    /// colour as `rgba` packs it (`u32::MAX` keeps the text's own). Add,
    /// change, reorder or remove lines. `player` and `player_entity_id` are
    /// the local player's, `display` the stack's `minecraft:tooltip_display`,
    /// `advanced` (F3+H) and `creative` (a creative tab's own slot) its
    /// `TooltipFlag`. Asked each frame the tooltip shows, never for one the
    /// stack hides or a crossbow's loaded projectile. Client-side.
    pub(in crate::game) fn native_item_tooltip(
        &self,
        call: mod_api::__private::ItemTooltipCall<'_>,
    ) {
        let mod_api::__private::ItemTooltipCall {
            player,
            player_entity_id,
            stack,
            display,
            advanced,
            creative,
            lines,
        } = call;
        self.fire_item_tooltip(mod_api::__private::ItemTooltipCall {
            player,
            player_entity_id,
            stack,
            display,
            advanced,
            creative,
            lines,
        });
        // JS mods: `starlingOn("item_tooltip", …)` — listen only: the lines
        // carry layout-ready `Text` values a JSON handler cannot rebuild. A
        // per-frame event: the payload stays minimal.
        let item = mod_api::__private::item_key_id(stack.item()).unwrap_or("unknown");
        let payload = format!(
            "{{\"item\":{},\"count\":{},\"lines\":{}}}",
            js_mods::js_json_str(item),
            stack.count(),
            lines.len(),
        );
        horizon_mod_js::dispatch("item_tooltip", &payload);
    }
}
