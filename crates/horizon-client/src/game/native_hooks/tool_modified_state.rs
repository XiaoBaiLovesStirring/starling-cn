use super::*;
use super::js_mods;

impl Game<'_> {
    /// The state the block `state` becomes under the tool action `tool` of the
    /// held `stack` (`IBlockExtension.getToolModifiedState`): `final_state`
    /// starts with vanilla's answer and the block's parts may allow, replace
    /// or, with `cancel`, deny it. Asked before the global
    /// `block_tool_modification`.
    #[inline(always)]
    pub(in crate::game) fn native_tool_modified_state(
        &self,
        state: BlockStateId,
        stack: &ItemStack,
        tool: &ToolUse,
        final_state: &mut Option<BlockStateId>,
        cancel: &mut bool,
    ) {
        self.fire_tool_modified_state(state, stack, tool, final_state, cancel);
        // JS mods: `starlingOn("tool_modified_state", …)`. The handler's JSON
        // return may set `{"cancel":true}` (deny) or `{"new_state":n}`.
        let payload = format!(
            "{{\"pos\":[{},{},{}],\"state\":{},\"item\":{},\"ability\":{}}}",
            tool.pos[0],
            tool.pos[1],
            tool.pos[2],
            state.0,
            js_mods::js_json_str(&stack.item),
            js_mods::js_json_str(match tool.ability {
                mod_api::ToolAbility::AxeStrip => "axe_strip",
                mod_api::ToolAbility::AxeScrape => "axe_scrape",
                mod_api::ToolAbility::AxeWaxOff => "axe_wax_off",
                mod_api::ToolAbility::ShovelFlatten => "shovel_flatten",
                mod_api::ToolAbility::ShovelDouse => "shovel_douse",
                mod_api::ToolAbility::HoeTill => "hoe_till",
                _ => "unknown",
            }),
        );
        if let Some(reply) = js_mods::js_reply("tool_modified_state", payload) {
            if reply.get("cancel").and_then(|c| c.as_bool()) == Some(true) {
                *cancel = true;
            }
            if let Some(new) = reply.get("new_state").and_then(|s| s.as_u64()) {
                *final_state = Some(BlockStateId(new as u32));
            }
        }
    }
}
