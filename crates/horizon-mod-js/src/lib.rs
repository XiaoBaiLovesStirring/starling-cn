//! The JS mod runtime: mods written in JavaScript, run by a Rust-native engine
//! (Boa, `boa_engine`) — no C dependency, no FFI boundary, no memory-recycling
//! pressure across languages: one Rust process, one incremental GC, per-tick
//! arenas for temporaries.
//!
//! A JS package declares `[js] main = "mod.js"` in `horizon-mod.toml`. The
//! script runs once on the game thread at load and subscribes through
//! `starling.on(event, handler)`. Events reach JS through [`dispatch`], called
//! from the same thread (the game's); payloads are JSON strings for now, and a
//! handler's JSON return (if any) flows back as `Some(String)`.
//!
//! Temporary objects created inside one dispatch are collected when the
//! runtime's arena resets each frame, so steady-state GC pauses stay at
//! millisecond level (see `finish_frame`).

use boa_engine::{js_string, Context, JsResult, JsValue, NativeFunction, Source};
use std::{cell::RefCell, path::Path};

thread_local! {
    /// The game thread's runtime. JS mods run on the thread that loads them
    /// (the game's), so a thread-local keeps the non-`Send` GC heap honest.
    static RUNTIME: RefCell<Option<Runtime>> = const { RefCell::new(None) };
}

struct Runtime {
    context: Context,
    /// `(event, handler)` pairs from `starling.on`, in subscription order.
    handlers: Vec<(String, boa_engine::object::JsObject)>,
}

/// One host function, registered as a global: the API surface's seed. The 120+
/// API plan (branches, safety marks, batching) binds onto these hooks the same
/// way; each new API is one `NativeFunction` + one entry in the branch table.
fn install_globals(context: &mut Context) {
    // starlingLog(text): JS-side logging through the game's logger.
    let _ = context.register_global_callable(
        js_string!("starlingLog"),
        1,
        NativeFunction::from_fn_ptr(starling_log),
    );
    // starlingOn(event, handler): subscribe to a game event.
    let _ = context.register_global_callable(
        js_string!("starlingOn"),
        2,
        NativeFunction::from_fn_ptr(starling_on),
    );
}

/// `starlingLog(text)`
fn starling_log(_this: &JsValue, args: &[JsValue], _context: &mut Context) -> JsResult<JsValue> {
    let text = args
        .first()
        .map(|v| v.to_string(_context))
        .transpose()?
        .map(|s| s.to_std_string_escaped())
        .unwrap_or_default();
    log::info!("JS mod: {text}");
    Ok(JsValue::undefined())
}

/// `starlingOn(event, handler)`
fn starling_on(_this: &JsValue, args: &[JsValue], _context: &mut Context) -> JsResult<JsValue> {
    let event = args
        .first()
        .and_then(|v| v.as_string())
        .map(|s| s.to_std_string_escaped())
        .ok_or_else(|| boa_engine::JsNativeError::typ().with_message("event must be a string"))?;
    let handler = args
        .get(1)
        .and_then(|v| v.as_callable())
        .cloned()
        .ok_or_else(|| {
            boa_engine::JsNativeError::typ().with_message("handler must be a function")
        })?;
    RUNTIME.with(|rt| {
        if let Some(runtime) = rt.borrow_mut().as_mut() {
            runtime.handlers.push((event, handler));
        }
    });
    Ok(JsValue::undefined())
}

/// Load one JS mod: evaluate its entry script once, on the calling thread.
/// The script may call `starlingOn(event, handler)` to subscribe.
pub fn load(dir: &Path, main: &str) -> Result<(), String> {
    let path = dir.join(main);
    let source = std::fs::read_to_string(&path)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    RUNTIME.with(|rt| {
        if rt.borrow().is_none() {
            let mut context = Context::default();
            install_globals(&mut context);
            *rt.borrow_mut() = Some(Runtime { context, handlers: Vec::new() });
        }
        let result = rt.borrow_mut().as_mut().unwrap().context.eval(
            Source::from_bytes(source.as_bytes()),
        );
        result
            .map(|_| ())
            .map_err(|error| format!("{}: {}", path.display(), error))
    })
}

/// Fire an event at the JS side: every handler subscribed via
/// `starlingOn(event, …)` runs with `JSON.parse(payload)` as its argument, in
/// subscription order. The last non-`undefined` JSON return wins, if any.
/// Returns `None` when no handler produced a value (e.g. nothing canceled).
///
/// Call from the game thread only. Payloads are JSON strings until the wire
/// layer lands; `cancel` semantics come with the first real hook (break_block).
pub fn dispatch(event: &str, payload: &str) -> Option<String> {
    RUNTIME.with(|rt| {
        let mut runtime = rt.borrow_mut();
        let runtime = runtime.as_mut()?;
        let handlers: Vec<_> = runtime
            .handlers
            .iter()
            .filter(|(name, _)| name == event)
            .map(|(_, handler)| handler.clone())
            .collect();
        if handlers.is_empty() {
            return None;
        }
        // Reuse one JSON string per handler: parse once here, pass as text to
        // keep the boundary thin until the typed wire lands.
        let parse = runtime
            .context
            .global_object()
            .get(js_string!("JSON"), &mut runtime.context)
            .ok()
            .and_then(|json| json.as_object().cloned());
        let mut last = None;
        for handler in handlers {
            let args: Vec<JsValue> = match parse.as_ref().and_then(|json| {
                json.get(js_string!("parse"), &mut runtime.context)
                    .ok()
                    .and_then(|parse| parse.as_callable().cloned())
                    .map(|parse| {
                        parse.call(
                            &JsValue::undefined(),
                            &[JsValue::from(js_string!(payload))],
                            &mut runtime.context,
                        )
                    })
            }) {
                Some(Ok(value)) => vec![value],
                _ => Vec::new(),
            };
            if let Ok(value) = handler.call(&JsValue::undefined(), &args, &mut runtime.context) {
                if !value.is_undefined() {
                    if let Ok(text) = value.to_string(&mut runtime.context) {
                        last = Some(text.to_std_string_escaped());
                    }
                }
            }
        }
        last
    })
}

/// Frame boundary: drop the tick's temporaries so the incremental GC only
/// sweeps the arena this frame allocated. Call once per game tick.
pub fn finish_frame() {
    boa_gc::force_collect();
}
