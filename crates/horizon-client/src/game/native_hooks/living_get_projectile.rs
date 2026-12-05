use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `LivingEntity.getProjectile(weapon)` (NeoForge's
    /// `LivingGetProjectileEvent`) for a player (`player` and `name`) or a
    /// mob (`entity`, `kind`): a skeleton or illusioner's shot, or the crossbow
    /// load of a pillager or piglin. `projectile` is the vanilla
    /// ammunition; replace it to choose another. A replaced stack is not taken
    /// from the inventory. 376.
    pub(in crate::game) fn native_living_get_projectile(
        &mut self,
        player: Option<u128>,
        name: &str,
        entity: Option<u32>,
        kind: &str,
        weapon: &ItemStack,
        projectile: &mut Option<ItemStack>,
    ) {
        self.fire_living_get_projectile(player, name, entity, kind, weapon, projectile);
        // JS mods: `starlingOn("living_get_projectile", …)`. The handler's
        // JSON return may set `{"item":"minecraft:arrow","count":n}` to
        // replace the ammunition (the replaced stack is not taken from the
        // inventory); anything else keeps vanilla's.
        let payload = format!(
            "{{\"player\":\"{}\",\"name\":{},\"entity\":{},\"kind\":{},\"weapon\":{},\"count\":{}}}",
            player.map_or(String::new(), |player| format!("{player:032x}")),
            js_mods::js_json_str(name),
            entity.map_or(0, |entity| entity),
            js_mods::js_json_str(kind),
            js_mods::js_json_str(&weapon.item),
            weapon.count,
        );
        if let Some(reply) = js_mods::js_reply("living_get_projectile", payload)
            && let Some(item) = reply.get("item").and_then(|i| i.as_str())
        {
            let count = reply.get("count").and_then(|c| c.as_u64()).unwrap_or(1);
            *projectile = Some(ItemStack::new(item, count.max(1) as u32));
        }
    }
}
