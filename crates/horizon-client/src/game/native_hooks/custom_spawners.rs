use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `ModifyCustomSpawnersEvent`: the level `dimension` builds its custom spawners. `spawners`
    /// starts as vanilla's list; a mod takes spawners out or adds its own by key.
    pub(in crate::game) fn native_modify_custom_spawners(
        &self,
        dimension: &str,
        spawners: &mut mod_api::CustomSpawners,
    ) {
        self.fire_modify_custom_spawners(dimension, spawners);
        // JS mods: `starlingOn("modify_custom_spawners", …)`. The handler's
        // JSON return may set `{"remove":"minecraft:phantom"}` (a vanilla
        // spawner's short name: taken out) or `{"add":"mymod:rat_swarm"}` (a
        // namespaced mod spawner key: ticked through `custom_spawner_tick`).
        let entries: Vec<String> = spawners
            .entries()
            .iter()
            .map(|entry| match entry {
                mod_api::SpawnerEntry::Builtin(kind) => {
                    format!("{:?}", kind).to_ascii_lowercase()
                }
                mod_api::SpawnerEntry::Mod(key) => js_mods::js_json_str(key.as_str()),
                _ => "\"other\"".to_owned(),
            })
            .collect();
        let payload = format!(
            "{{\"dimension\":{},\"spawners\":[{}]}}",
            js_mods::js_json_str(dimension),
            entries.join(","),
        );
        if let Some(reply) = js_mods::js_reply("modify_custom_spawners", payload) {
            if let Some(remove) = reply.get("remove").and_then(|r| r.as_str()) {
                let entry = match remove {
                    "phantom" => Some(mod_api::SpawnerEntry::Builtin(mod_api::SpawnerKind::Phantom)),
                    "patrol" => Some(mod_api::SpawnerEntry::Builtin(mod_api::SpawnerKind::Patrol)),
                    "cat" => Some(mod_api::SpawnerEntry::Builtin(mod_api::SpawnerKind::Cat)),
                    "village_siege" => {
                        Some(mod_api::SpawnerEntry::Builtin(mod_api::SpawnerKind::VillageSiege))
                    }
                    "wandering_trader" => {
                        Some(mod_api::SpawnerEntry::Builtin(mod_api::SpawnerKind::WanderingTrader))
                    }
                    _ => None,
                };
                if let Some(entry) = entry {
                    spawners.remove(&entry);
                }
            }
            if let Some(add) = reply.get("add").and_then(|a| a.as_str())
                && let Some(key) = mod_api::SpawnerKey::new(add)
            {
                spawners.add(key);
            }
        }
    }
    /// `CustomSpawner.tick` for a mod's spawner `key` in the level `dimension`, with
    /// `spawn_enemies` as `ServerLevel.isSpawningMonsters`.
    pub(in crate::game) fn native_custom_spawner_tick(
        &mut self,
        dimension: &str,
        key: mod_api::SpawnerKey,
        spawn_enemies: bool,
    ) {
        // JS mods: `starlingOn("custom_spawner_tick", …)`, listen only: the
        // tick does its spawning through the mod's own helpers, not JSON.
        let payload = format!(
            "{{\"dimension\":{},\"key\":{},\"spawn_enemies\":{}}}",
            js_mods::js_json_str(dimension),
            js_mods::js_json_str(key.as_str()),
            spawn_enemies,
        );
        self.fire_custom_spawner_tick(dimension, key, spawn_enemies);
        js_mods::js_reply("custom_spawner_tick", payload);
    }
}
