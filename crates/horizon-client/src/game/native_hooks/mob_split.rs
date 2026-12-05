use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// A slime, magma cube or sulfur cube is dying and about to split into
    /// smaller ones (NeoForge's `MobSplitEvent`, vanilla's
    /// `AbstractCubeMob.remove`): `parent` is its entity id, `kind` its type,
    /// `size` its size, `child_size` the size of the children (half of it)
    /// and `count` how many vanilla made (2 to 4 for a slime or magma cube,
    /// 2 for a sulfur cube; a primed one makes none and isn't asked). A mod
    /// may change `count` (0 spawns none, at most 64) or set `cancel` to
    /// spawn no children. Only for a parent above size 1, once the child
    /// count is drawn. NeoForge's list of child mobs is this count:
    /// changing a child or adding one of another kind needs a handle to a
    /// mob not yet in the world, which Horizon doesn't have yet. On the
    /// server. API 396.
    pub(in crate::game) fn native_mob_split(
        &mut self,
        parent: u32,
        kind: &str,
        size: i32,
        child_size: i32,
        count: &mut u32,
        cancel: &mut bool,
    ) {
        self.fire_mob_split(parent, kind, size, child_size, count, cancel);
        // JS mods: `starlingOn("mob_split", …)`. The handler's JSON return
        // may set `{"count":n}` (0 to 64: how many children spawn) or
        // `{"cancel":true}` (no children).
        let payload = format!(
            "{{\"parent\":{},\"kind\":{},\"size\":{},\"child_size\":{},\"count\":{}}}",
            parent,
            js_mods::js_json_str(kind),
            size,
            child_size,
            count,
        );
        if let Some(reply) = js_mods::js_reply("mob_split", payload) {
            if reply.get("cancel").and_then(|c| c.as_bool()) == Some(true) {
                *cancel = true;
            }
            if let Some(new_count) = reply.get("count").and_then(|c| c.as_u64()) {
                *count = new_count.min(64) as u32;
            }
        }
    }
}
