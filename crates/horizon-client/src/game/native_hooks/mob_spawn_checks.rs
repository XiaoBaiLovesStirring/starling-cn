use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `MobSpawnEvent.SpawnPlacementCheck`: the entity type `kind` may spawn
    /// at `pos` in `level` for `reason` (light, ground, biome:
    /// `SpawnPlacements.checkSpawnRules`). `default_result` is what vanilla's
    /// predicate answered; `spawner` is the block that asked, if one did;
    /// `result` starts as `Default` (vanilla's answer stands). Server-side.
    pub(in crate::game) fn native_mob_spawn_placement_check(
        &self,
        call: mod_api::__private::MobSpawnPlacementCheckCall<'_>,
    ) {
        // Take the fields apart (every one but `result` is `Copy`), so the
        // payload can be built after the fire and the mutable `result` stays
        // reachable: the fire answers through a shadow that is copied back.
        let mod_api::__private::MobSpawnPlacementCheckCall {
            dimension,
            kind,
            reason,
            pos,
            default_result,
            level,
            spawner,
            result,
        } = call;
        let mut shadow = mod_api::SpawnCheck::Default;
        self.fire_mob_spawn_placement_check(mod_api::__private::MobSpawnPlacementCheckCall {
            dimension,
            kind,
            reason,
            pos,
            default_result,
            level,
            spawner,
            result: &mut shadow,
        });
        // JS mods: `starlingOn("mob_spawn_placement_check", …)`. The
        // handler's JSON return may set `{"result":"succeed"}` (the check
        // passes) or `{"result":"fail"}` (it fails); anything else is
        // vanilla's answer.
        if shadow == mod_api::SpawnCheck::Default {
            let payload = format!(
                "{{\"dimension\":{},\"kind\":{},\"reason\":{},\"pos\":[{},{},{}],\"default\":{}}}",
                js_mods::js_json_str(dimension),
                js_mods::js_json_str(kind),
                js_mods::js_json_str(spawn_reason(reason)),
                pos.x,
                pos.y,
                pos.z,
                default_result,
            );
            if let Some(reply) = js_mods::js_reply("mob_spawn_placement_check", payload)
                && let Some(answer) = reply.get("result").and_then(|r| r.as_str())
            {
                match answer {
                    "succeed" => shadow = mod_api::SpawnCheck::Succeed,
                    "fail" => shadow = mod_api::SpawnCheck::Fail,
                    _ => {}
                }
            }
        }
        *result = shadow;
    }
    /// `MobSpawnEvent.PositionCheck`: the freshly created mob of type `kind`
    /// may stand at `pos` in `level` for `reason` (`Mob.checkSpawnRules` and
    /// `checkSpawnObstruction`). `spawner` is the block that asked, if one
    /// did; `mob` is the mob itself, lent for the call. `result` starts as
    /// `Default`: vanilla's two checks decide; `Succeed` or `Fail` skips them.
    /// Server-side.
    pub(in crate::game) fn native_mob_spawn_position_check(
        &self,
        call: mod_api::__private::MobSpawnPositionCheckCall<'_>,
    ) {
        let mod_api::__private::MobSpawnPositionCheckCall {
            dimension,
            kind,
            reason,
            pos,
            level,
            spawner,
            mob,
            result,
        } = call;
        let mut shadow = mod_api::SpawnCheck::Default;
        self.fire_mob_spawn_position_check(mod_api::__private::MobSpawnPositionCheckCall {
            dimension,
            kind,
            reason,
            pos,
            level,
            spawner,
            mob,
            result: &mut shadow,
        });
        // JS mods: `starlingOn("mob_spawn_position_check", …)`. The handler's
        // JSON return may set `{"result":"succeed"}` (the check passes) or
        // `{"result":"fail"}` (it fails); anything else is vanilla's.
        if shadow == mod_api::SpawnCheck::Default {
            let payload = format!(
                "{{\"dimension\":{},\"kind\":{},\"reason\":{},\"pos\":[{},{},{}]}}",
                js_mods::js_json_str(dimension),
                js_mods::js_json_str(kind),
                js_mods::js_json_str(spawn_reason(reason)),
                pos[0],
                pos[1],
                pos[2],
            );
            if let Some(reply) = js_mods::js_reply("mob_spawn_position_check", payload)
                && let Some(answer) = reply.get("result").and_then(|r| r.as_str())
            {
                match answer {
                    "succeed" => shadow = mod_api::SpawnCheck::Succeed,
                    "fail" => shadow = mod_api::SpawnCheck::Fail,
                    _ => {}
                }
            }
        }
        *result = shadow;
    }
}

/// The spawn reason, as a snake-case string (`"natural"`, `"chunk_generation"`).
pub(super) fn spawn_reason(reason: mod_api::SpawnReason) -> &'static str {
    use mod_api::SpawnReason::*;
    match reason {
        Natural => "natural",
        ChunkGeneration => "chunk_generation",
        Spawner => "spawner",
        TrialSpawner => "trial_spawner",
        Reinforcement => "reinforcement",
        Patrol => "patrol",
        Structure => "structure",
        Event => "event",
        Command => "command",
        SpawnItemUse => "spawn_item_use",
        MobSummoned => "mob_summoned",
        Conversion => "conversion",
        Breeding => "breeding",
        Triggered => "triggered",
        Jockey => "jockey",
        Dispenser => "dispenser",
        Bucket => "bucket",
        Load => "load",
        DimensionTravel => "dimension_travel",
        _ => "other",
    }
}
