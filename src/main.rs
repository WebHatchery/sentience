//! Sentience: a morality-driven stealth puzzle-platformer.

use macroquad::prelude::*;
use macroquad_toolkit::capture;
use macroquad_toolkit::menu::{self, PauseAction};
use macroquad_toolkit::settings::SettingsFeatures;

mod data;
mod entities;
mod game;
mod geometry;
mod level_guards;
mod level_guards_late;
mod level_platforms;
mod level_setpieces;
mod level_setpieces_late;
mod levels;
#[cfg(test)]
mod map_spec_late_tests;
#[cfg(test)]
mod map_spec_tests;
mod progression;
mod render_textures;
#[cfg(test)]
mod route_tests;
mod state;
mod ui;
mod world_airlock_setpieces;
mod world_command_setpieces;
mod world_core_lift_setpieces;
mod world_cryo_setpieces;
mod world_early_setpieces;
mod world_effects;
mod world_firewall_setpieces;
mod world_hydroponic_setpieces;
mod world_life_support_setpieces;
mod world_map_art;
mod world_med_setpieces;
mod world_observatory_setpieces;
mod world_reactor_setpieces;
mod world_render;
mod world_security_setpieces;
mod world_services_setpieces;
mod world_setpieces;

use game::Game;

fn window_conf() -> Conf {
    capture::capture_window_conf("SENTIENCE", "Sentience", 1920, 1080)
}

#[macroquad::main(window_conf)]
async fn main() {
    menu::install(
        "sentience",
        SettingsFeatures {
            fullscreen: true,
            ..Default::default()
        },
    );
    if capture::capture_requested("SENTIENCE") {
        set_fullscreen(false);
    }
    menu::set_menu_actions(&[
        PauseAction {
            id: "save",
            label: "Save",
        },
        PauseAction {
            id: "load",
            label: "Load",
        },
        PauseAction {
            id: "retry",
            label: "Retry Level",
        },
    ]);
    let mut game = Game::new().await;

    // Screenshot harness: when SENTIENCE_CAPTURE_PATH is set, seed a scene,
    // simulate deterministic frames, write a PNG, and exit.
    if let Some(configs) = capture::CaptureConfig::all_from_env("SENTIENCE") {
        for config in configs {
            game.begin_capture_scene(&config.scene);
            capture::run_capture_once(&config, |dt| frame(&mut game, dt)).await;
        }
        return;
    }

    let mut analytics = macroquad_toolkit::analytics::GameAnalytics::start(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/analytics.json")),
        env!("CARGO_PKG_VERSION"),
        true,
        option_env!("WEBHATCHERY_ANALYTICS_SOURCE"),
    )
    .await;

    loop {
        frame(&mut game, get_frame_time().min(0.1));
        let run = game.analytics_run_state();
        analytics.observe_run(run);
        analytics.update(
            matches!(run, macroquad_toolkit::analytics::RunState::Playing { .. })
                && !menu::is_open(),
        );
        next_frame().await;
    }
}

/// One frame of the game under the shared menu.
fn frame(game: &mut Game, dt: f32) {
    if menu::begin_frame() {
        game.update(dt);
        game.draw();
        menu::end_frame();
    }
    while let Some(event) = menu::take_event() {
        game.handle_menu(event);
    }
}
