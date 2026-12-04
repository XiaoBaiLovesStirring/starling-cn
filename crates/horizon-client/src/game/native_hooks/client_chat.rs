use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// NeoForge's `ClientChatEvent`: a client is about to send `message`.
    /// `original_message` is immutable; change `message` or set `cancel` to
    /// prevent sending.
    pub(in crate::game) fn native_client_chat(
        &mut self,
        player_id: i32,
        player_uuid: u128,
        original_message: &str,
        message: &mut String,
        cancel: &mut bool,
    ) {
        self.fire_client_chat(player_id, player_uuid, original_message, message, cancel);
        // JS mods: `starlingOn("client_chat", …)`. The handler's JSON return may
        // set `{"cancel":true}` or rewrite `{"message":"…"}`.
        let payload = format!(
            "{{\"player_id\":{},\"original_message\":{},\"message\":{}}}",
            player_id,
            js_json_str(original_message),
            js_json_str(message),
        );
        if let Some(reply) = horizon_mod_js::dispatch("client_chat", &payload)
            && let Ok(value) = serde_json::from_str::<serde_json::Value>(&reply)
        {
            if value.get("cancel").and_then(|c| c.as_bool()) == Some(true) {
                *cancel = true;
            }
            if let Some(new) = value.get("message").and_then(|m| m.as_str()) {
                *message = new.to_owned();
            }
        }
    }
}

/// One JSON string literal: escapes the control characters JS parsing trips on.
fn js_json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

