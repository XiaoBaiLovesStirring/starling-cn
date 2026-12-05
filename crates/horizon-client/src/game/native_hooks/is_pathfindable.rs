use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `BlockBehaviour.isPathfindable`: set `pathfindable` to change whether a path of `kind`
    /// may go through `state`. It starts with the block's own answer and depends on the state
    /// and the type alone, so the game asks once per state when the parts resolve (at load and on
    /// every `/reload`) and path finding and spawning read the answers. Server-side.
    pub(in crate::game) fn native_is_pathfindable(
        &self,
        state: BlockStateId,
        kind: PathComputationType,
        pathfindable: &mut bool,
    ) {
        self.fire_is_pathfindable(state, kind, pathfindable);
        // JS mods: `starlingOn("is_pathfindable", …)`. The handler's JSON
        // return may set `{"pathfindable":true|false}`: whether a path of
        // `kind` may go through the block `state` (its numeric id).
        let payload = format!(
            "{{\"state\":{},\"kind\":\"{:?}\",\"pathfindable\":{}}}",
            state.0,
            kind,
            pathfindable,
        );
        if let Some(reply) = js_mods::js_reply("is_pathfindable", payload)
            && let Some(answer) = reply.get("pathfindable").and_then(|p| p.as_bool())
        {
            *pathfindable = answer;
        }
    }
}
