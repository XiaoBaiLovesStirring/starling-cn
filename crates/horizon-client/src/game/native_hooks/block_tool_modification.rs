use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// A tool is about to transform a block. Cancel or replace the final state;
    /// `None` suppresses the transformation. The block's own `tool_modified_state` part answers
    /// first, and a block whose part cancelled the action never reaches this hook.
    #[inline(never)]
    pub(in crate::game) fn native_block_tool_modification(
        &self,
        stack: &ItemStack,
        tool: &ToolUse,
        final_state: &mut Option<BlockStateId>,
        cancel: &mut bool,
    ) {
        self.fire_block_tool_modification(stack, tool, final_state, cancel);
        // JS mods: `starlingOn("block_tool_modification", …)`. The handler's
        // JSON return may set `{"cancel":true}` (no transformation) or
        // `{"new_state":n}` (that state id instead).
        let payload = format!(
            "{{\"item\":{},\"pos\":[{},{},{}],\"ability\":{},\"final_state\":{}}}",
            js_mods::js_json_str(&stack.item),
            tool.pos[0],
            tool.pos[1],
            tool.pos[2],
            js_mods::js_json_str(match tool.ability {
                mod_api::ToolAbility::AxeStrip => "axe_strip",
                mod_api::ToolAbility::AxeScrape => "axe_scrape",
                mod_api::ToolAbility::AxeWaxOff => "axe_wax_off",
                mod_api::ToolAbility::ShovelFlatten => "shovel_flatten",
                mod_api::ToolAbility::ShovelDouse => "shovel_douse",
                mod_api::ToolAbility::HoeTill => "hoe_till",
                _ => "unknown",
            }),
            final_state.map(|s| s.0.to_string()).unwrap_or_else(|| "null".to_owned()),
        );
        if let Some(reply) = js_mods::js_reply("block_tool_modification", payload) {
            if reply.get("cancel").and_then(|c| c.as_bool()) == Some(true) {
                *cancel = true;
            }
            if let Some(state) = reply.get("new_state").and_then(|s| s.as_u64()) {
                *final_state = Some(BlockStateId(state as u32));
            }
        }
    }
}
