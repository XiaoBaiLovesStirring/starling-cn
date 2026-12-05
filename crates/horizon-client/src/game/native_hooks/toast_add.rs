use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `ToastAddEvent`: admit one client toast before it enters a visible queue.
    pub(in crate::game) fn native_toast_add(
        &self,
        kind: mod_api::ToastKind,
        title: &mut Text,
        description: &mut Option<Text>,
        cancel: &mut bool,
    ) {
        self.fire_toast_add(kind, title, description, cancel);
        // JS mods: `starlingOn("toast_add", …)`. The handler's JSON return
        // may set `{"cancel":true}`: the toast never enters the queue.
        let kind_name = match kind {
            mod_api::ToastKind::Advancement => "advancement",
            mod_api::ToastKind::Recipe => "recipe",
            mod_api::ToastKind::Tutorial => "tutorial",
            mod_api::ToastKind::System => "system",
            _ => "other",
        };
        let payload = format!("{{\"kind\":{}}}", js_mods::js_json_str(kind_name));
        if let Some(reply) = js_mods::js_reply("toast_add", payload)
            && reply.get("cancel").and_then(|c| c.as_bool()) == Some(true)
        {
            *cancel = true;
        }
    }
}
