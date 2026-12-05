use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// A server player `player` (UUID) and `player_entity_id` reels in a catch:
    /// `ItemFishedEvent` in `FishingHook.retrieve`, after fishing loot and its modifiers roll.
    /// `fished` holds the bobber's id and position; listeners may change `drops` and set
    /// absolute non-negative `rod_damage` (`damageRodBy`): vanilla uses 1, or 2 with the
    /// bobber on the ground. After `player_fish`'s reel-in, before rewards. Server-side.
    /// The final list reaches `fishing_rod_hooked`, then each stack spawns its item,
    /// one experience orb, and its fish statistic if it belongs to `#minecraft:fishes`.
    /// Empty stacks are removed. A cancel removes the bobber and skips the trigger,
    /// items, experience and statistic; the rod still takes `rod_damage` last.
    /// An emptied list without cancel gives no items, experience or statistic; the trigger
    /// still fires with an empty list and the rod is still damaged.
    /// An invalid `drops` write (a stack the game refuses, such as a count over the item's
    /// maximum) discards the whole event's write-back, every listener's `cancel` and
    /// `rod_damage` included, and logs a warning naming the hook and the conversion error.
    /// Diverges: Horizon lets a listener change the drop list itself; the reference lets a
    /// listener change the stacks but not the list.
    pub(in crate::game) fn native_item_fished(
        &mut self,
        player: u128,
        player_entity_id: i32,
        fished: &ItemFished,
        drops: &mut Vec<ItemStack>,
        rod_damage: &mut i32,
        cancel: &mut bool,
    ) {
        self.fire_item_fished(player, player_entity_id, fished, drops, rod_damage, cancel);
        // JS mods: `starlingOn("item_fished", …)`. The handler's JSON return
        // may set `{"cancel":true}` (no items, no experience, no statistic),
        // `{"rod_damage":n}` or `{"drops":[{"item":"…","count":n},…]}` to
        // replace the list (plain stacks, without components).
        let listed: Vec<String> = drops
            .iter()
            .map(|stack| {
                format!(
                    "{{\"item\":{},\"count\":{}}}",
                    js_mods::js_json_str(&stack.item),
                    stack.count,
                )
            })
            .collect();
        let payload = format!(
            "{{\"player\":\"{player:032x}\",\"hook\":{},\"drops\":[{}],\"rod_damage\":{}}}",
            fished.hook,
            listed.join(","),
            rod_damage,
        );
        if let Some(reply) = js_mods::js_reply("item_fished", payload) {
            if reply.get("cancel").and_then(|c| c.as_bool()) == Some(true) {
                *cancel = true;
            }
            if let Some(damage) = reply.get("rod_damage").and_then(|d| d.as_i64()) {
                *rod_damage = damage.clamp(0, i32::MAX as i64) as i32;
            }
            if let Some(list) = reply.get("drops").and_then(|d| d.as_array()) {
                *drops = list
                    .iter()
                    .filter_map(|stack| {
                        let item = stack.get("item")?.as_str()?;
                        let count = stack
                            .get("count")
                            .and_then(|c| c.as_u64())
                            .unwrap_or(1)
                            .max(1) as u32;
                        Some(ItemStack::new(item, count))
                    })
                    .collect();
            }
        }
        drops.retain(|stack| stack.count > 0);
    }
}
