use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IItemExtension.canPerformAction`: can `stack` perform the item ability
    /// `ability` (`shield_block`, `shears_harvest`...)?
    /// `can_perform` arrives with vanilla's answer; the parts of the stack's
    /// item may set it. Both sides.
    #[inline(never)]
    pub(in crate::game) fn native_can_perform_action(
        &self,
        stack: &ItemStack,
        ability: &str,
        can_perform: &mut bool,
    ) {
        self.fire_can_perform_action(stack, ability, can_perform);
        // JS mods: `starlingOn("can_perform_action", …)`. The handler's JSON
        // return may set `{"can_perform":true}` or `{"can_perform":false}`.
        let payload = format!(
            "{{\"item\":{},\"ability\":{},\"can_perform\":{}}}",
            js_mods::js_json_str(&stack.item),
            js_mods::js_json_str(ability),
            can_perform,
        );
        if let Some(reply) = js_mods::js_reply("can_perform_action", payload)
            && let Some(answer) = reply.get("can_perform").and_then(|a| a.as_bool())
        {
            *can_perform = answer;
        }
    }
}
