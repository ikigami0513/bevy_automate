mod animation;
mod player;
mod config;

use bevy::prelude::*;
use animation::AnimationPlugin;
use player::PlayerPlugin;
use config::AnimationConfig;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins
            .set(ImagePlugin::default_nearest())
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Bevy Game".into(),
                    present_mode: bevy::window::PresentMode::AutoNoVsync,
                    ..default()
                }),
                ..default()
            })
        )
        .insert_resource(AnimationConfig::new())
        .add_plugins((AnimationPlugin, PlayerPlugin))
        .add_systems(Startup, setup_camera)
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}
