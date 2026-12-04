use super::*;

impl HitLevel<'_> {
    /// NeoForge's `LivingDamageEvent.Pre`: `LivingEntity.actuallyHurt` of entity `entity` of
    /// type `kind` (`minecraft:player`, `minecraft:zombie`) by `source` (named as
    /// `native_living_incoming_damage` names it) has taken armor and magic, and the absorption
    /// hearts are next: `container` holds the damage it started with, what it is now
    /// (`new_damage`, which may be 0) and each reduction so far (armor, enchantments, mob
    /// effects). Change its
    /// `new_damage` and the health takes that; set its post-attack invulnerability ticks and the
    /// entity keeps them instead of vanilla's. A value that is not a number is put back as it
    /// was. It fires for players, mobs and the ender dragon; a wolf whose armor takes the hit and
    /// armor stands do not fire it. The level is the hit's: its blocks, random and own
    /// attachments; the hurt entity is in the middle of its hit.
    pub(in crate::game) fn native_living_damage_pre(
        &mut self,
        entity: i32,
        kind: &str,
        source: &HurtSource<'_>,
        container: &mut mod_api::DamageContainer,
    ) {
        self.fire_living_damage_pre(entity, kind, source, container);
        // JS mods: `starlingOn("living_damage_pre", …)`. The handler's JSON
        // return may set `{"cancel":true}` (the hit deals no damage) or
        // `{"new_damage":n}` to take that damage instead.
        let payload = format!(
            "{{\"entity\":{},\"kind\":{},\"new_damage\":{}}}",
            entity,
            js_json_str(kind),
            container.new_damage(),
        );
        if let Some(reply) = horizon_mod_js::dispatch("living_damage_pre", &payload)
            && let Ok(value) = serde_json::from_str::<serde_json::Value>(&reply)
        {
            if value.get("cancel").and_then(|c| c.as_bool()) == Some(true) {
                container.set_new_damage(0.0);
            }
            if let Some(damage) = value.get("new_damage").and_then(|d| d.as_f64()) {
                container.set_new_damage(damage as f32);
            }
        }
    }
}

/// One JSON string literal: escapes the control characters JS parsing trips on.
fn js_json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

