//! The JS mods' shared helpers (`js_reply`), and the HUI renderer: the
//! documents a JS mod registered through `starling.registerHui(name, file)`
//! draw over the JS mods' own screen (`starling.openScreen()`), and their
//! buttons click through the screen's mouse hooks back into JS (`hui_click`).
//!
//! A `.hui` file is JSON: `{"elements":[…]}`, each element one of
//! - `{"type":"rect","x":…,"y":…,"w":…,"h":…,"color":"#AARRGGBB"}`
//! - `{"type":"text","x":…,"y":…,"text":"…","color":"#…","shadow":true}`
//! - `{"type":"item","item":"minecraft:stick","x":…,"y":…,"size":16}`
//! - `{"type":"sprite","name":"gui/…","src":[x,y,w,h],"dst":[x,y,w,h],"tint":"#…"}`
//! - `{"type":"button","id":"ok","x":…,"y":…,"w":…,"h":…,"label":"OK","color":"#…","text_color":"#…"}`
//!
//! Every string may hold `{{key}}` placeholders, filled from the document's
//! `starling.setHui(name, data)` values (a JSON object). Coordinates are GUI
//! pixels; colors `#RRGGBB` (opaque) or `#AARRGGBB`.

use super::*;

/// One JSON string literal: escapes the control characters JS parsing trips on.
pub(in crate::game) fn js_json_str(s: &str) -> String {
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

/// Dispatch `event` with `payload` at the JS side and parse the last handler's
/// JSON return, if one came back. `None` when nothing answered.
pub(in crate::game) fn js_reply(event: &str, payload: String) -> Option<serde_json::Value> {
    horizon_mod_js::dispatch(event, &payload)
        .and_then(|reply| serde_json::from_str::<serde_json::Value>(&reply).ok())
}

/// An `#RRGGBB` or `#AARRGGBB` color, as `argb` (`0xAARRGGBB`); `None` when it
/// is neither.
pub(in crate::game) fn js_color(text: &str) -> Option<u32> {
    let hex = text.strip_prefix('#')?;
    match hex.len() {
        6 => u32::from_str_radix(hex, 16).ok().map(|rgb| 0xFF000000 | rgb),
        8 => u32::from_str_radix(hex, 16).ok(),
        _ => None,
    }
}

/// The `{{key}}` placeholders in `text`, filled from `data` (a JSON object
/// string). A missing key stays as it is.
fn hui_template(text: &str, data: Option<&serde_json::Value>) -> String {
    let Some(data) = data else {
        return text.to_owned();
    };
    let mut out = text.to_owned();
    while let Some(start) = out.find("{{") {
        let Some(end) = out[start..].find("}}").map(|end| start + end) else {
            break;
        };
        let key = out[start + 2..end].trim();
        let value = data
            .get(key)
            .map(|value| match value {
                serde_json::Value::String(text) => text.clone(),
                other => other.to_string(),
            })
            .unwrap_or_else(|| out[start..end + 2].to_owned());
        out.replace_range(start..end + 2, &value);
    }
    out
}

/// One element of a parsed HUI document.
#[derive(Clone, Debug)]
struct HuiElement {
    kind: String,
    id: Option<String>,
    rect: [f32; 4],
    text: Option<String>,
    color: Option<u32>,
    text_color: Option<u32>,
    shadow: bool,
    item: Option<String>,
    sprite: Option<String>,
    src: Option<[f32; 4]>,
}

/// Parse one HUI document (a JSON object with `elements`), `data` filling the
/// `{{key}}` placeholders. Elements that fail to parse are skipped: one bad
/// line never blanks the whole UI.
fn hui_parse(document: &str, data: Option<&serde_json::Value>) -> Vec<HuiElement> {
    let Ok(parsed) = serde_json::from_str::<serde_json::Value>(document) else {
        return Vec::new();
    };
    let Some(elements) = parsed.get("elements").and_then(|e| e.as_array()) else {
        return Vec::new();
    };
    elements
        .iter()
        .filter_map(|element| {
            let object = element.as_object()?;
            let kind = object.get("type")?.as_str()?.to_owned();
            let number = |key: &str| object.get(key).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            let rect = [number("x"), number("y"), number("w").max(number("size")), number("h").max(number("size"))];
            let template = |key: &str| {
                object
                    .get(key)
                    .and_then(|v| v.as_str())
                    .map(|text| hui_template(text, data))
            };
            let color = |key: &str| object.get(key).and_then(|v| v.as_str()).and_then(js_color);
            Some(HuiElement {
                kind,
                id: template("id"),
                rect,
                text: template("text").or_else(|| template("label")),
                color: color("color").or(Some(0x80000000)),
                text_color: color("text_color").or(Some(0xFFFFFFFF)),
                shadow: object.get("shadow").and_then(|v| v.as_bool()).unwrap_or(true),
                item: template("item"),
                sprite: template("name"),
                src: object.get("src").and_then(|v| v.as_array()).map(|a| {
                    [
                        a.first().and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                        a.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                        a.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                        a.get(3).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                    ]
                }),
            })
        })
        .collect()
}

impl Game<'_> {
    /// Draw every registered HUI document, load order, over the JS mods' own
    /// screen. Called from `native_screen_render_post` while the screen is the
    /// JS mods' (a HUI never draws over the world or another screen).
    pub(in crate::game) fn js_hui_draw(&self, batch: &mut HudBatch) {
        for hui in horizon_mod_js::huis() {
            let data = hui
                .data
                .as_deref()
                .and_then(|data| serde_json::from_str::<serde_json::Value>(data).ok());
            for element in hui_parse(&hui.document, data.as_ref()) {
                match element.kind.as_str() {
                    "rect" => {
                        let color = element.color.unwrap_or(0x80000000);
                        self.native_fill(batch, element.rect, color);
                    }
                    "text" => {
                        let Some(text) = element.text.as_deref() else { continue };
                        self.native_text(
                            batch,
                            text,
                            [element.rect[0], element.rect[1]],
                            element.text_color.unwrap_or(0xFFFFFFFF),
                            element.shadow,
                        );
                    }
                    "item" => {
                        let Some(item) = element.item.as_deref() else { continue };
                        self.native_item(
                            batch,
                            item,
                            [element.rect[0], element.rect[1]],
                            element.rect[2].max(16.0),
                        );
                    }
                    "sprite" => {
                        let Some(name) = element.sprite.as_deref() else { continue };
                        let src = element.src.unwrap_or([0.0, 0.0, 16.0, 16.0]);
                        self.native_sprite(batch, name, src, element.rect, None);
                    }
                    "button" => {
                        let color = element.color.unwrap_or(0x80333344);
                        self.native_fill(batch, element.rect, color);
                        if let Some(label) = element.text.as_deref() {
                            // Center the label in the button, a text line's
                            // height below its middle (a glyph's ascent).
                            let width = self.native_text_width(batch, label);
                            let x = element.rect[0] + (element.rect[2] - width) / 2.0;
                            let y = element.rect[1] + (element.rect[3] - 8.0) / 2.0;
                            self.native_text(
                                batch,
                                label,
                                [x, y],
                                element.text_color.unwrap_or(0xFFFFFFFF),
                                element.shadow,
                            );
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    /// A press over the JS mods' own screen: hit-test the HUI documents'
    /// buttons, topmost first, and tell JS (`hui_click`) which one it hit. The
    /// first hit wins; nothing behind a hit answers.
    pub(in crate::game) fn js_hui_click(&self, at: [f32; 2], button: i32) {
        if button != 0 {
            return;
        }
        for hui in horizon_mod_js::huis().into_iter().rev() {
            let data = hui
                .data
                .as_deref()
                .and_then(|data| serde_json::from_str::<serde_json::Value>(data).ok());
            for element in hui_parse(&hui.document, data.as_ref()).into_iter().rev() {
                if element.kind != "button" {
                    continue;
                }
                let [x, y, w, h] = element.rect;
                let inside =
                    at[0] >= x && at[0] < x + w && at[1] >= y && at[1] < y + h;
                if !inside {
                    continue;
                }
                let Some(id) = element.id.as_deref() else { continue };
                let payload = format!(
                    "{{\"hui\":{},\"id\":{},\"x\":{},\"y\":{},\"button\":{}}}",
                    js_json_str(&hui.name),
                    js_json_str(id),
                    at[0],
                    at[1],
                    button,
                );
                horizon_mod_js::dispatch("hui_click", &payload);
                return;
            }
        }
    }
}
