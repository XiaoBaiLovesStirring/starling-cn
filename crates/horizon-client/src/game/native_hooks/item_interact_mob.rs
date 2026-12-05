use super::*;

impl Game<'_> {
    /// an item fallback after a native mob's ordinary interaction passed.
    pub(in crate::game) fn native_item_interact_mob(
        &mut self,
        hand: Hand,
        entity: i32,
        kind: &str,
        stack: &ItemStack,
        result: &mut Option<mod_api::InteractionResult>,
    ) {
        self.fire_item_interact_mob(hand, entity, kind, stack, result);
        // JS mods: `starlingOn("item_interact_mob", …)`. The handler's JSON
        // return may set `{"result":"success"|"fail"|"pass"}` to answer the
        // interaction; anything else is vanilla's.
        if result.is_none() {
            let payload = format!(
                "{{\"hand\":{},\"entity\":{},\"kind\":{},\"item\":{},\"count\":{}}}",
                js_mods::js_json_str(&format!("{:?}", hand)),
                entity,
                js_mods::js_json_str(kind),
                js_mods::js_json_str(&*stack.item),
                stack.count,
            );
            if let Some(reply) = js_mods::js_reply("item_interact_mob", payload)
                && let Some(res) = reply.get("result").and_then(|r| r.as_str())
            {
                *result = Some(match res {
                    "success" => mod_api::InteractionResult::Success,
                    "fail" => mod_api::InteractionResult::Fail,
                    _ => mod_api::InteractionResult::Pass,
                });
            }
        }
    }
}
