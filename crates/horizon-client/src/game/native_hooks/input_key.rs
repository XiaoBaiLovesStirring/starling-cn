use super::*;

impl Game<'_> {
    /// A key event after handling, the window's or the control socket's `key` (one press, then
    /// one release for a tap), including repeats and consumed shortcuts (`InputEvent.Key`). `key` is vanilla's name for the physical key (`key.keyboard.a`,
    /// `key.keyboard.unknown` for one it doesn't name; `getKey`), `layout_key` its name
    /// for the key the keyboard layout produced (`getKeycode`: AZERTY's key at QWERTY's
    /// W gives `key.keyboard.z`; a named key such as Enter keeps the physical name;
    /// `None` for a character other than one ASCII letter or digit, a dead key's accent
    /// included since it arrives as its character, and for a key vanilla doesn't name)
    /// and `raw_code` a code telling physical keys apart, named or not (`getScanCode`:
    /// the platform scan code, stable within a platform only). `action` is what it did, and the modifier bits
    /// the screen hooks' GLFW encoding. Not cancellable.
    pub(in crate::game) fn native_input_key(
        &mut self,
        key: &str,
        layout_key: Option<&str>,
        raw_code: u32,
        action: mod_api::KeyAction,
        modifiers: u32,
    ) {
        self.fire_input_key(key, layout_key, raw_code, action, modifiers);
        // JS mods: `starlingOn("input_key", …)`, payload carries the key and
        // what it did (`press` / `release` / `repeat`). Not cancellable.
        let action = match action {
            mod_api::KeyAction::Press => "press",
            mod_api::KeyAction::Release => "release",
            mod_api::KeyAction::Repeat => "repeat",
        };
        let layout = match layout_key {
            Some(k) => format!("\"{}\"", js_json_str(k)),
            None => "null".to_owned(),
        };
        let payload = format!(
            "{{\"key\":\"{}\",\"layout_key\":{},\"raw_code\":{},\"action\":\"{}\",\"modifiers\":{}}}",
            js_json_str(key).trim_matches('"'),
            layout,
            raw_code,
            action,
            modifiers,
        );
        horizon_mod_js::dispatch("input_key", &payload);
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
