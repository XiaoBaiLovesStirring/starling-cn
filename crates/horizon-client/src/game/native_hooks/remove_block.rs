use super::*;
use super::js_mods;

impl GameLevel<'_> {
    pub(in crate::game) fn native_remove_block(&self, call: super::fire::RemoveBlockCall<'_>) {
        let super::fire::RemoveBlockCall {
            dimension,
            pos,
            state,
            moved_by_piston,
            answer,
        } = call;
        self.fire_remove_block(super::fire::RemoveBlockCall {
            dimension,
            pos,
            state,
            moved_by_piston,
            answer,
        });
        // JS mods: `starlingOn("remove_block", …)`. The handler's JSON
        // return may set `{"new_state":n}` for the state left behind
        // (vanilla leaves air); `{"new_state":null}` or nothing keeps it.
        let payload = format!(
            "{{\"dimension\":{},\"pos\":[{},{},{}],\"state\":{},\"moved_by_piston\":{}}}",
            js_mods::js_json_str(dimension.key().id()),
            pos.x,
            pos.y,
            pos.z,
            state.0,
            moved_by_piston,
        );
        if let Some(reply) = js_mods::js_reply("remove_block", payload)
            && let Some(state) = reply.get("new_state").and_then(|s| s.as_u64())
        {
            *answer = Some(BlockStateId(state as u32));
        }
    }

    pub(in crate::game) fn removal_replacement(
        &self,
        pos: BlockPos,
        state: BlockStateId,
        moved_by_piston: bool,
        vanilla: BlockStateId,
    ) -> BlockStateId {
        if !self.native_authoritative {
            return vanilla;
        }
        let mut answer = None;
        self.native_remove_block(super::fire::RemoveBlockCall {
            dimension: self.dimension,
            pos,
            state,
            moved_by_piston,
            answer: &mut answer,
        });
        match answer {
            Some(replacement) if self.registry.state(replacement).is_some() => replacement,
            Some(replacement) => {
                log::warn!(
                    "remove_block refused invalid replacement state {}; using vanilla",
                    replacement.0
                );
                vanilla
            }
            None => vanilla,
        }
    }
}
