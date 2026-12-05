use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `EntityEvent.Size`: the size vanilla's `Entity.refreshDimensions` just computed for
    /// `entity` in `pose`, before its box and eyes use it (`modding/entity_sizes.rs`).
    pub(in crate::game) fn native_entity_size(
        &self,
        entity: EntityRef,
        pose: mod_api::Pose,
        old_size: [f32; 3],
        size: &mut [f32; 3],
    ) {
        self.fire_entity_size(entity, pose, old_size, size);
        // JS mods: `starlingOn("entity_size", …)`. The handler's JSON return
        // may set `{"size":[x,y,z]}` to use that size instead.
        let payload = format!(
            "{{\"entity\":{},\"pose\":{},\"old_size\":[{},{},{}],\"size\":[{},{},{}]}}",
            entity.id(),
            js_mods::js_json_str(pose_name(pose)),
            old_size[0], old_size[1], old_size[2],
            size[0], size[1], size[2],
        );
        if let Some(reply) = js_mods::js_reply("entity_size", payload)
            && let Some(new_size) = reply.get("size").and_then(|s| s.as_array())
            && new_size.len() == 3
        {
            let number = |value: &serde_json::Value| value.as_f64().unwrap_or(0.0) as f32;
            *size = [
                number(&new_size[0]),
                number(&new_size[1]),
                number(&new_size[2]),
            ];
        }
    }
}

/// The pose, as a snake-case string (`"standing"`, `"fall_flying"`).
fn pose_name(pose: mod_api::Pose) -> &'static str {
    use mod_api::Pose::*;
    match pose {
        Standing => "standing",
        FallFlying => "fall_flying",
        Sleeping => "sleeping",
        Swimming => "swimming",
        SpinAttack => "spin_attack",
        Crouching => "crouching",
        LongJumping => "long_jumping",
        Dying => "dying",
        Croaking => "croaking",
        UsingTongue => "using_tongue",
        Sitting => "sitting",
        Roaring => "roaring",
        Sniffing => "sniffing",
        Emerging => "emerging",
        Digging => "digging",
        Sliding => "sliding",
        Shooting => "shooting",
        Inhaling => "inhaling",
        _ => "other",
    }
}
