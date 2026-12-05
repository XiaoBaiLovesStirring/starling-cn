use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IItemExtension.getHighlightTip`: the name drawn above the hotbar for
    /// the selected `stack`. `name` arrives with vanilla's styled hover name;
    /// the parts of `stack`'s item may replace it. Client-side.
    #[inline(never)]
    pub(in crate::game) fn native_highlight_tip(&self, stack: &ItemStack, name: &mut Text) {
        self.fire_highlight_tip(stack, name);
        // JS mods: `starlingOn("highlight_tip", …)`. The handler's JSON
        // return may set `{"new_tip":"…"}` to replace the plain text (it is
        // shown literally); anything else keeps vanilla's.
        let payload = format!("{{\"tip\":{}}}", js_mods::js_json_str(&name.plain()));
        if let Some(reply) = js_mods::js_reply("highlight_tip", payload)
            && let Some(new) = reply.get("new_tip").and_then(|t| t.as_str())
        {
            *name = Text::literal(new);
        }
    }
}
