mod world;
mod components;
mod resources;
mod constants;
mod util;
mod welcome;
mod ingame;
mod settings;
mod net;

use bevy::prelude::*;
use avian2d::prelude::*;
use bevy::sprite::*;
use bevy::camera::*;
use components::*;
use resources::*;
use welcome::welcome_screen::*;
use ingame::ingame_screen::*;
use settings::settings::*;
use ingame::items::structs::*;
use ingame::recipes::structs::*;
use ingame::entity::structs::*;
use ingame::entity::enemy_waves::*;

fn setup_cam(
    mut commands: Commands,
    s: Res<GameSettings>,
) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMax {
                max_width: s.derived.camera_width,
                max_height: s.derived.camera_height,
            },
            ..OrthographicProjection::default_2d()
        }),
        Transform::from_xyz(0.0, 0.0, ZLayer::Camera.z()),
        Velocity {x: 0.0, y: 0.0 },
        Anchor::CENTER,
    ));
}

fn update_cam(
    s: Res<GameSettings>,
    mut cameras: Query<&mut Projection, With<Camera2d>>,
) {
    if !s.is_changed() {
        return;
    }
    for mut projection in &mut cameras {
        if let Projection::Orthographic(ortho) = &mut *projection {
            ortho.scaling_mode = ScalingMode::AutoMax {
                max_width: s.derived.camera_width,
                max_height: s.derived.camera_height,
            }
        }
    }
}

fn track_previous_state(
    mut reader: MessageReader<StateTransitionEvent<GameState>>,
    mut previous: ResMut<LastState>,
) {
    for event in reader.read() {
        previous.0 = event.exited.clone();
    }
}

fn main() {

    App::new()
        .add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()))
        .add_plugins(PhysicsPlugins::default().with_length_unit(32.0))
        .init_state::<GameState>()
        .add_sub_state::<InGameState>()
        .init_resource::<Items>()
        .init_resource::<Recipes>()
        .init_resource::<GameSettings>()
        .init_resource::<LastState>()
        .init_resource::<ChunkPool>()
        .init_resource::<RegionPool>()
        .init_resource::<Enemies>()
        .insert_resource(WorldSeed{ seed: 3 })
        .insert_resource(Gravity(Vec2::ZERO))
        .add_systems(Startup, setup_cam)
        .add_systems(StateTransition, track_previous_state.before(EnterSchedules::<GameState>::default()),)
        .add_systems(Update, (update_cam, track_previous_state))
        .add_plugins((welcome_plugin, ingame_plugin, settings_plugin, net::net_plugin))
        .run();
}
