use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `PlayLevelSoundEvent.AtPosition` before server broadcast or client playback.
    pub(in crate::game) fn native_play_level_sound_at_position(
        &mut self,
        call: mod_api::__private::PlayLevelSoundAtPositionCall<'_>,
    ) {
        // JS mods: `starlingOn("level_sounds", …)`. The handler's JSON return
        // may set `{"cancel":true}` (the sound does not play), a
        // `{"new_volume":n}` or a `{"new_pitch":n}`; anything else is
        // vanilla's. The call is consumed by the native dispatch, so JS is
        // asked first and its answer folds into the call.
        let payload = format!(
            "{{\"position\":[{},{},{}],\"sound\":{},\"source\":{},\"volume\":{},\"pitch\":{}}}",
            call.position[0],
            call.position[1],
            call.position[2],
            js_mods::js_json_str(&call.sound.to_string()),
            js_mods::js_json_str(sound_source_name(call.source)),
            *call.volume,
            *call.pitch,
        );
        if let Some(reply) = js_mods::js_reply("level_sounds", payload) {
            if reply.get("cancel").and_then(|c| c.as_bool()) == Some(true) {
                *call.cancel = true;
            }
            if let Some(volume) = reply.get("new_volume").and_then(|v| v.as_f64()) {
                *call.volume = volume as f32;
            }
            if let Some(pitch) = reply.get("new_pitch").and_then(|p| p.as_f64()) {
                *call.pitch = pitch as f32;
            }
        }
        self.fire_play_level_sound_at_position(call);
    }
    /// `PlayLevelSoundEvent.AtEntity` for a sound following an entity on either side.
    pub(in crate::game) fn native_play_level_sound_at_entity(
        &mut self,
        call: mod_api::__private::PlayLevelSoundAtEntityCall<'_>,
    ) {
        // JS mods: `starlingOn("level_sounds", …)`, the same answer keys as
        // the at-position variant, with `entity` instead of `position`.
        let payload = format!(
            "{{\"entity\":{},\"sound\":{},\"source\":{},\"volume\":{},\"pitch\":{}}}",
            call.entity.id(),
            js_mods::js_json_str(&call.sound.to_string()),
            js_mods::js_json_str(sound_source_name(call.source)),
            *call.volume,
            *call.pitch,
        );
        if let Some(reply) = js_mods::js_reply("level_sounds", payload) {
            if reply.get("cancel").and_then(|c| c.as_bool()) == Some(true) {
                *call.cancel = true;
            }
            if let Some(volume) = reply.get("new_volume").and_then(|v| v.as_f64()) {
                *call.volume = volume as f32;
            }
            if let Some(pitch) = reply.get("new_pitch").and_then(|p| p.as_f64()) {
                *call.pitch = pitch as f32;
            }
        }
        self.fire_play_level_sound_at_entity(call);
    }
}

/// A `SoundSource`'s lowercase name (`master`, `music`, …).
fn sound_source_name(source: &mod_api::SoundSource) -> &'static str {
    match source {
        mod_api::SoundSource::Master => "master",
        mod_api::SoundSource::Music => "music",
        mod_api::SoundSource::Records => "records",
        mod_api::SoundSource::Weather => "weather",
        mod_api::SoundSource::Blocks => "blocks",
        mod_api::SoundSource::Hostile => "hostile",
        mod_api::SoundSource::Neutral => "neutral",
        mod_api::SoundSource::Players => "players",
        mod_api::SoundSource::Ambient => "ambient",
        mod_api::SoundSource::Voice => "voice",
        mod_api::SoundSource::Ui => "ui",
        _ => "other",
    }
}
