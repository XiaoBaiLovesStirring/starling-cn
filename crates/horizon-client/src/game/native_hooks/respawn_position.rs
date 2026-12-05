use super::*;
use super::js_mods;

impl Game<'_> {
    /// `IBlockExtension.getRespawnPosition`: where an entity of type `entity_type` whose
    /// respawn point is `state` at `pos`, saved facing `orientation`, stands up. `position` is
    /// vanilla's answer (position, yaw, pitch), which the block's parts may change.
    pub(in crate::game) fn native_respawn_position(
        &self,
        state: BlockStateId,
        pos: BlockPos,
        entity_type: &str,
        orientation: f32,
        position: &mut Option<([f64; 3], f32, f32)>,
    ) {
        self.fire_respawn_position(state, pos, entity_type, orientation, position);
        // JS mods: `starlingOn("respawn_position", …)`. The handler's JSON
        // return may set `{"new_position":[x,y,z]}` (yaw and pitch keep
        // vanilla's); anything else keeps vanilla's answer.
        let at = pos;
        let payload = format!(
            "{{\"pos\":[{},{},{}],\"entity_type\":{},\"position\":{}}}",
            at.x, at.y, at.z,
            js_mods::js_json_str(entity_type),
            position
                .map(|p| format!("[{},{},{}]", p.0[0], p.0[1], p.0[2]))
                .unwrap_or_else(|| "null".into()),
        );
        if let Some(reply) = js_mods::js_reply("respawn_position", payload)
            && let Some(new) = reply.get("new_position").and_then(|p| p.as_array())
            && new.len() == 3
            && let (Some(x), Some(y), Some(z)) = (
                new[0].as_f64(),
                new[1].as_f64(),
                new[2].as_f64(),
            )
            && let Some((at, yaw, pitch)) = position.as_mut()
        {
            *at = [x, y, z];
            let _ = (yaw, pitch);
        }
    }
}
