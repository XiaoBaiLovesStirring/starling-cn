use super::*;

/// The `starling.spawnParticle` options string as engine options: a vanilla
/// particle type's name (`minecraft:heart`) as the simple options, any other
/// name as a mod's own type (`mymod:spark`), which `native_send_particles`
/// checks (a non-namespaced name drops).
fn particle_options(name: &str) -> Option<horizon_client::particles::ParticleOptions> {
    use horizon_client::particles::{ParticleOptions, ParticleType};
    Some(match ParticleType::from_name(name) {
        Some(ty) => ParticleOptions::simple(ty),
        None => ParticleOptions::named(name.to_owned()),
    })
}

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// Once a client tick, before the window's tick runs (`ClientTickEvent.Pre`).
    pub(in crate::game) fn native_client_tick_pre(&mut self) {
        self.fire_client_tick_pre();
        // JS mods: drain the `starling.*` actions queued since last tick —
        // `openScreen`/`closeScreen` open and close the JS mods' own screen
        // here, where a screen may open.
        for command in horizon_mod_js::drain_commands() {
            match command {
                horizon_mod_js::Command::OpenScreen => {
                    self.mod_screen_open("js");
                }
                horizon_mod_js::Command::CloseScreen => {
                    self.mod_screen_close("js");
                }
                // The model registry is global state the renderer reads, so
                // the switch needs no level round.
                horizon_mod_js::Command::SetEntityModel { kind, model } => {
                    if !horizon_client::mobs::bedrock::set_model(&kind, &model) {
                        log::warn!("JS mod: setEntityModel({kind:?}, {model:?}): no such type or model");
                    }
                }
                // Sounds and particles play inside a level round (`GameLevel`,
                // which `with_level` builds), not on the bare `Game`: stash
                // them for the round below.
                other => self.js_mod_actions.push(other),
            }
        }
        if !self.js_mod_actions.is_empty() {
            let actions = std::mem::take(&mut self.js_mod_actions);
            self.with_level(|_, level, _| {
                for action in actions {
                    match action {
                        // An empty sound plays nothing; `native_play_sound`
                        // drops the rest silently when this game isn't the
                        // authoritative level (a client on a server).
                        horizon_mod_js::Command::PlaySound { sound, at, volume, pitch } => {
                            if !sound.is_empty() {
                                // Source 0 is `master`.
                                let _ = level.native_play_sound(&sound, at, 0, volume, pitch);
                            }
                        }
                        horizon_mod_js::Command::SpawnParticle { options, at, count } => {
                            if let Some(options) = particle_options(&options) {
                                let _ = level.native_send_particles(
                                    &options,
                                    None,
                                    at,
                                    [0.0; 3],
                                    0.0,
                                    count,
                                );
                            }
                        }
                        _ => {}
                    }
                }
            });
        }
    }
}
