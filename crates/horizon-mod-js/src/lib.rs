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
//!
//! Beyond the events, a mod may call the action globals: `starling.log`,
//! `starling.openScreen`/`starling.closeScreen` (the JS mods' own screen, drawn
//! from HUI documents), `starling.registerHui(name, file)` (loads a `.hui`
//! JSON document from the mod folder), `starling.setHui(name, data)` (its
//! `{{key}}` template values), `starling.playSound(sound, x, y, z, volume,
//! pitch)` (a sound event at a position) and `starling.spawnParticle(options,
//! x, y, z, count)` (particles at a position). Actions queue as [`Command`]s
//! and [`drain_commands`] hands them to the game thread's tick, which plays
//! them where a screen may open; HUI documents draw from
//! `native_screen_render_post` and their buttons click from the screen's mouse
//! hooks.

use boa_engine::{js_string, Context, JsResult, JsValue, NativeFunction, Source};
use std::{cell::RefCell, path::Path, path::PathBuf};

thread_local! {
    /// The game thread's runtime. JS mods run on the thread that loads them
    /// (the game's), so a thread-local keeps the non-`Send` GC heap honest.
    static RUNTIME: RefCell<Option<Runtime>> = const { RefCell::new(None) };
}

/// An action a JS mod asked for through the `starling.*` globals, queued until
/// the game thread's tick drains it ([`drain_commands`]).
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// Open the JS mods' own screen (`Game::mod_screen_open("js")`), which the
    /// registered HUI documents draw on.
    OpenScreen,
    /// Close it again (`Game::mod_screen_close("js")`).
    CloseScreen,
    /// `starling.playSound(sound, x, y, z, volume, pitch)`: play a sound event
    /// at `at` for the level's players (a `minecraft:` event must be
    /// registered; another namespace's is sent by name).
    PlaySound {
        sound: String,
        at: [f64; 3],
        volume: f32,
        pitch: f32,
    },
    /// `starling.spawnParticle(options, x, y, z, count)`: queue `count`
    /// particles of the named type (`minecraft:heart`, or a mod's own
    /// `mymod:spark`) at `at`.
    SpawnParticle {
        options: String,
        at: [f64; 3],
        count: i32,
    },
    /// `starling.setEntityModel(kind, model)`: the entity type `kind` draws
    /// the Bedrock geometry model `model` (a `render` entry's id) from now on.
    SetEntityModel {
        kind: String,
        model: String,
    },
}

/// A HUI document a mod registered: its name, the `.hui` file's text and the
/// latest `{{key}}` template values (a JSON object string).
#[derive(Clone, Debug)]
pub struct Hui {
    pub name: String,
    /// The file's raw text (JSON `{"elements":[…]}`); parsed where it draws.
    pub document: String,
    /// The template values, a JSON object string (`{"title":"Shop"}`).
    pub data: Option<String>,
}

struct Runtime {
    context: Context,
    /// `(event, handler)` pairs from `starling.on`, in subscription order.
    handlers: Vec<(String, boa_engine::object::JsObject)>,
    /// The mod folder the entry script loaded from: `registerHui`'s files
    /// resolve against it.
    dir: Option<PathBuf>,
    /// Queued `starling.*` actions, drained once a tick.
    commands: Vec<Command>,
    /// Registered HUI documents, load order (later ones draw on top).
    huis: Vec<Hui>,
}

/// One host function, registered as a global: the API surface's seed. The 120+
/// API plan (branches, safety marks, batching) binds onto these hooks the same
/// way; each new API is one `NativeFunction` + one entry in the branch table.
fn install_globals(context: &mut Context) {
    // The `starling` namespace object: every action global hangs off it, so a
    // mod reads `starling.log(…)`, `starling.openScreen()` and so on.
    let _ = context.eval(Source::from_bytes(b"var starling = {};"));
    let starling = context.global_object().get(js_string!("starling"), context);
    if let Ok(starling) = starling
        && let Some(starling) = starling.as_object()
    {
        let realm = context.realm().clone();
        let mut register = |name: &str, function: NativeFunction| {
            let value = function.to_js_function(&realm);
            let _ = starling.set(js_string!(name), value, true, context);
        };
        register("log", NativeFunction::from_fn_ptr(starling_log));
        register("on", NativeFunction::from_fn_ptr(starling_on));
        register("openScreen", NativeFunction::from_fn_ptr(starling_open_screen));
        register("closeScreen", NativeFunction::from_fn_ptr(starling_close_screen));
        register("registerHui", NativeFunction::from_fn_ptr(starling_register_hui));
        register("setHui", NativeFunction::from_fn_ptr(starling_set_hui));
        register("playSound", NativeFunction::from_fn_ptr(starling_play_sound));
        register(
            "spawnParticle",
            NativeFunction::from_fn_ptr(starling_spawn_particle),
        );
        register(
            "setEntityModel",
            NativeFunction::from_fn_ptr(starling_set_entity_model),
        );
    }
    // The bare globals stay too (the first mods used them).
    let _ = context.register_global_callable(
        js_string!("starlingLog"),
        1,
        NativeFunction::from_fn_ptr(starling_log),
    );
    let _ = context.register_global_callable(
        js_string!("starlingOn"),
        2,
        NativeFunction::from_fn_ptr(starling_on),
    );
}

/// `starling.log(text)`: JS-side logging through the game's logger.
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

/// `starling.on(event, handler)`: subscribe to a game event.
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

/// `starling.openScreen()`: ask for the JS mods' own screen, where the
/// registered HUI documents draw. Queued; the tick opens it.
fn starling_open_screen(_this: &JsValue, _args: &[JsValue], _context: &mut Context) -> JsResult<JsValue> {
    RUNTIME.with(|rt| {
        if let Some(runtime) = rt.borrow_mut().as_mut() {
            runtime.commands.push(Command::OpenScreen);
        }
    });
    Ok(JsValue::undefined())
}

/// `starling.closeScreen()`: close the JS mods' own screen again.
fn starling_close_screen(_this: &JsValue, _args: &[JsValue], _context: &mut Context) -> JsResult<JsValue> {
    RUNTIME.with(|rt| {
        if let Some(runtime) = rt.borrow_mut().as_mut() {
            runtime.commands.push(Command::CloseScreen);
        }
    });
    Ok(JsValue::undefined())
}

/// `starling.registerHui(name, file)`: load `file` (relative to the mod
/// folder, usually `ui/main.hui`) as the HUI document `name`. A `.hui` file is
/// JSON: `{"elements":[{"type":"rect"|"text"|"item"|"sprite"|"button",…}]}`.
/// Strings may hold `{{key}}` placeholders that `starling.setHui` fills.
fn starling_register_hui(_this: &JsValue, args: &[JsValue], _context: &mut Context) -> JsResult<JsValue> {
    let name = args
        .first()
        .and_then(|v| v.as_string())
        .map(|s| s.to_std_string_escaped())
        .ok_or_else(|| boa_engine::JsNativeError::typ().with_message("hui name must be a string"))?;
    let file = args
        .get(1)
        .and_then(|v| v.as_string())
        .map(|s| s.to_std_string_escaped())
        .ok_or_else(|| boa_engine::JsNativeError::typ().with_message("hui file must be a string"))?;
    RUNTIME.with(|rt| {
        let mut runtime = rt.borrow_mut();
        let Some(runtime) = runtime.as_mut() else {
            return;
        };
        let Some(dir) = runtime.dir.clone() else {
            log::error!("JS mod: registerHui before load has no mod folder");
            return;
        };
        let path = dir.join(&file);
        match std::fs::read_to_string(&path) {
            Ok(document) => {
                runtime.huis.retain(|hui| hui.name != name);
                runtime.huis.push(Hui { name, document, data: None });
            }
            Err(error) => log::error!("JS mod: registerHui {}: {error}", path.display()),
        }
    });
    Ok(JsValue::undefined())
}

/// `starling.setHui(name, data)`: set the `{{key}}` template values of the
/// HUI `name`, `data` a JSON object (`{"title":"Shop"}`).
fn starling_set_hui(_this: &JsValue, args: &[JsValue], _context: &mut Context) -> JsResult<JsValue> {
    let name = args
        .first()
        .and_then(|v| v.as_string())
        .map(|s| s.to_std_string_escaped())
        .ok_or_else(|| boa_engine::JsNativeError::typ().with_message("hui name must be a string"))?;
    let data = args
        .get(1)
        .map(|v| v.to_string(_context))
        .transpose()?
        .map(|s| s.to_std_string_escaped());
    RUNTIME.with(|rt| {
        let mut runtime = rt.borrow_mut();
        if let Some(runtime) = runtime.as_mut()
            && let Some(hui) = runtime.huis.iter_mut().find(|hui| hui.name == name)
        {
            hui.data = data;
        }
    });
    Ok(JsValue::undefined())
}

/// The numbers `args[start..start + 3]` as a position; 0.0 where a number is
/// missing.
fn position(args: &[JsValue], start: usize) -> [f64; 3] {
    [0, 1, 2].map(|i| {
        args.get(start + i)
            .and_then(|v| v.as_number())
            .unwrap_or(0.0)
    })
}

/// `starling.playSound(sound, x, y, z, volume, pitch)`: queue a sound event to
/// play at the position, `volume` and `pitch` defaulting to 1. Queued; the
/// tick plays it inside a level round.
fn starling_play_sound(_this: &JsValue, args: &[JsValue], _context: &mut Context) -> JsResult<JsValue> {
    let sound = args
        .first()
        .and_then(|v| v.as_string())
        .map(|s| s.to_std_string_escaped())
        .ok_or_else(|| boa_engine::JsNativeError::typ().with_message("sound must be a string"))?;
    let at = position(args, 1);
    let volume = args.get(4).and_then(|v| v.as_number()).unwrap_or(1.0) as f32;
    let pitch = args.get(5).and_then(|v| v.as_number()).unwrap_or(1.0) as f32;
    RUNTIME.with(|rt| {
        if let Some(runtime) = rt.borrow_mut().as_mut() {
            runtime
                .commands
                .push(Command::PlaySound { sound, at, volume, pitch });
        }
    });
    Ok(JsValue::undefined())
}

/// `starling.spawnParticle(options, x, y, z, count)`: queue `count` particles
/// of `options` (a particle type's name, `minecraft:heart` or a mod's own
/// `mymod:spark`) at the position, `count` defaulting to 1. Queued; the tick
/// sends them inside a level round.
fn starling_spawn_particle(_this: &JsValue, args: &[JsValue], _context: &mut Context) -> JsResult<JsValue> {
    let options = args
        .first()
        .and_then(|v| v.as_string())
        .map(|s| s.to_std_string_escaped())
        .ok_or_else(|| {
            boa_engine::JsNativeError::typ().with_message("particle options must be a string")
        })?;
    let at = position(args, 1);
    let count = args.get(4).and_then(|v| v.as_number()).unwrap_or(1.0) as i32;
    RUNTIME.with(|rt| {
        if let Some(runtime) = rt.borrow_mut().as_mut() {
            runtime
                .commands
                .push(Command::SpawnParticle { options, at, count });
        }
    });
    Ok(JsValue::undefined())
}

/// `starling.setEntityModel(kind, model)`: queue a switch of the entity type
/// `kind`'s Bedrock geometry model to `model` (a `render` entry's id of the
/// type's `render` spec). Queued; the tick applies it.
fn starling_set_entity_model(
    _this: &JsValue,
    args: &[JsValue],
    _context: &mut Context,
) -> JsResult<JsValue> {
    let kind = args
        .first()
        .and_then(|v| v.as_string())
        .map(|s| s.to_std_string_escaped())
        .ok_or_else(|| boa_engine::JsNativeError::typ().with_message("kind must be a string"))?;
    let model = args
        .get(1)
        .and_then(|v| v.as_string())
        .map(|s| s.to_std_string_escaped())
        .ok_or_else(|| boa_engine::JsNativeError::typ().with_message("model must be a string"))?;
    RUNTIME.with(|rt| {
        if let Some(runtime) = rt.borrow_mut().as_mut() {
            runtime
                .commands
                .push(Command::SetEntityModel { kind, model });
        }
    });
    Ok(JsValue::undefined())
}

/// Load one JS mod: evaluate its entry script once, on the calling thread.
/// The script may call `starling.on(event, handler)` to subscribe and the
/// `starling.*` action globals to queue commands and register HUI.
pub fn load(dir: &Path, main: &str) -> Result<(), String> {
    let path = dir.join(main);
    let source = std::fs::read_to_string(&path)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    RUNTIME.with(|rt| {
        let needs_runtime = rt.borrow().is_none();
        if needs_runtime {
            let mut context = Context::default();
            install_globals(&mut context);
            *rt.borrow_mut() = Some(Runtime {
                context,
                handlers: Vec::new(),
                dir: None,
                commands: Vec::new(),
                huis: Vec::new(),
            });
        }
        let mut runtime = rt.borrow_mut();
        let runtime = runtime.as_mut().unwrap();
        runtime.dir = Some(dir.to_path_buf());
        let result = runtime
            .context
            .eval(Source::from_bytes(source.as_bytes()));
        result
            .map(|_| ())
            .map_err(|error| format!("{}: {}", path.display(), error))
    })
}

/// Fire an event at the JS side: every handler subscribed via
/// `starling.on(event, …)` runs with `JSON.parse(payload)` as its argument, in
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

/// Take the queued `starling.*` actions. Call once a tick on the game thread,
/// where a screen may open (`native_client_tick_pre`).
pub fn drain_commands() -> Vec<Command> {
    RUNTIME.with(|rt| {
        let mut runtime = rt.borrow_mut();
        runtime
            .as_mut()
            .map(|runtime| std::mem::take(&mut runtime.commands))
            .unwrap_or_default()
    })
}

/// The registered HUI documents, load order. Read where they draw.
pub fn huis() -> Vec<Hui> {
    RUNTIME.with(|rt| {
        rt.borrow()
            .as_ref()
            .map(|runtime| runtime.huis.clone())
            .unwrap_or_default()
    })
}

/// Frame boundary: drop the tick's temporaries so the incremental GC only
/// sweeps the arena this frame allocated. Call once per game tick.
pub fn finish_frame() {
    boa_gc::force_collect();
}
