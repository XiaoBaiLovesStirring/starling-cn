use super::*;
use super::js_mods;

impl HitLevel<'_> {
    /// NeoForge's `LivingUseTotemEvent`: a killing blow on entity `entity` of type `kind`
    /// from `source` (named as `native_living_incoming_damage` names it) would be taken by the
    /// `death_protection` item `item` in its `hand` (main or off;
    /// `LivingEntity.checkTotemDeathProtection`). Set `cancel` and the entity gets no
    /// protection: it dies and the item is kept. A player or a mob holding a totem fires it; a
    /// source that bypasses invulnerability never reaches it. `native_player_totem` still
    /// hears a server player's totem that did save them, after this. The level is the hit's: its blocks, random and own
    /// attachments.
    pub(in crate::game) fn native_living_use_totem(
        &mut self,
        entity: i32,
        kind: &str,
        source: &HurtSource<'_>,
        hand: Hand,
        item: &str,
        cancel: &mut bool,
    ) {
        self.fire_living_use_totem(entity, kind, source, hand, item, cancel);
        // JS mods: `starlingOn("living_use_totem", …)`. The handler's JSON
        // return may set `{"cancel":true}`: no protection, the entity dies
        // and the item is kept.
        if !*cancel {
            let payload = format!(
                "{{\"entity\":{},\"kind\":{},\"damage_type\":{},\"hand\":\"{:?}\",\"item\":{}}}",
                entity,
                js_mods::js_json_str(kind),
                js_mods::js_json_str(source.damage_type),
                hand,
                js_mods::js_json_str(item),
            );
            if let Some(reply) = js_mods::js_reply("living_use_totem", payload)
                && reply.get("cancel").and_then(|c| c.as_bool()) == Some(true)
            {
                *cancel = true;
            }
        }
    }
}
