use super::*;
use super::js_mods;

impl HitLevel<'_> {
    /// NeoForge's `LivingShieldBlockEvent`: entity `entity` of type `kind`
    /// (`minecraft:player`, `minecraft:zombie`) is hit for `damage` from `source` (its
    /// type and entities, as `native_living_incoming_damage` names them), and
    /// `LivingEntity.applyItemBlocking` is
    /// about to resolve what a raised `blocks_attacks` item stops. Every hit with damage
    /// asks, raised item or not: `original_blocked` is whether vanilla blocks (only a
    /// player raises one). Change `block`: `blocked` makes the entity block or not (a block
    /// forced on a hit vanilla lets through stops all of it), `blocked_damage` what is
    /// stopped (kept within 0 and `damage`) and `shield_damage` the durability a raised
    /// item loses (below 0: vanilla's `itemDamage` of what is stopped). Set `blocked` to false and nothing is blocked; the event has no cancel. The level is the hit's: its blocks, random and own
    /// attachments.
    pub(in crate::game) fn native_living_shield_block(
        &mut self,
        entity: i32,
        kind: &str,
        source: &HurtSource<'_>,
        damage: f32,
        original_blocked: bool,
        block: &mut ShieldBlock,
    ) {
        self.fire_living_shield_block(entity, kind, source, damage, original_blocked, block);
        // JS mods: `starlingOn("living_shield_block", …)`. The handler's
        // JSON return may set `{"blocked":true|false}` (the entity blocks or
        // not), `{"blocked_damage":n}` (what is stopped, kept within 0 and
        // `damage`) or `{"shield_damage":n}` (the durability the item
        // loses; below 0 vanilla's function applies). The event has no
        // cancel: `{"blocked":false}` is how nothing is blocked.
        let payload = format!(
            "{{\"entity\":{},\"kind\":{},\"damage_type\":{},\"damage\":{},\"blocked\":{},\"blocked_damage\":{},\"shield_damage\":{}}}",
            entity,
            js_mods::js_json_str(kind),
            js_mods::js_json_str(source.damage_type),
            damage,
            block.blocked,
            block.blocked_damage,
            block.shield_damage,
        );
        if let Some(reply) = js_mods::js_reply("living_shield_block", payload) {
            if let Some(blocked) = reply.get("blocked").and_then(|b| b.as_bool()) {
                block.blocked = blocked;
            }
            if let Some(blocked_damage) = reply.get("blocked_damage").and_then(|b| b.as_f64()) {
                block.blocked_damage = blocked_damage.clamp(0.0, damage as f64) as f32;
            }
            if let Some(shield_damage) = reply.get("shield_damage").and_then(|s| s.as_i64()) {
                block.shield_damage = shield_damage as i32;
            }
        }
    }
}
