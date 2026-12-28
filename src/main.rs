mod sim;

use std::{collections::HashMap, f32::consts::FRAC_PI_2};

use bevy::{log::LogPlugin, prelude::*, winit::WinitWindows};
use bevy_embedded_assets::EmbeddedAssetPlugin;
use bevy_pancam::*;
use clap::Parser;
use winit::window::Icon;

use sim::{Direction, Pattern, Simulation};

const TILE_SIZE: f32 = 20.;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct AntApp {
    /// Simulation speed, in steps per second
    #[arg(short, long, default_value_t = 60, value_parser = clap::value_parser!(u32).range(1..=10_000))]
    rate: u32,
    /// Turns to make on each cell state, a sequence of L and R
    #[arg(short, long, default_value = "RL")]
    pattern: Pattern,
}

fn main() -> AppExit {
    let ant_app = AntApp::parse();

    App::new()
        .add_plugins((
            DefaultPlugins
                .set(LogPlugin {
                    level: bevy::log::Level::WARN,
                    ..Default::default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Langton's ant".to_owned(),
                        ..Default::default()
                    }),
                    ..Default::default()
                }),
            PanCamPlugin,
            EmbeddedAssetPlugin::default(),
        ))
        .init_state::<AppState>()
        .insert_resource(Time::<Fixed>::from_hz(ant_app.rate.into()))
        .insert_resource(Palette::new(ant_app.pattern.states()))
        .insert_resource(AntWorld(Simulation::new(ant_app.pattern)))
        .init_resource::<Tiles>()
        .insert_resource(ClearColor(Color::WHITE))
        .add_systems(Startup, (set_window_icon, setup))
        .add_systems(Update, (pause, move_ant))
        .add_systems(FixedUpdate, step.run_if(in_state(AppState::Running)))
        .run()
}

#[derive(Resource)]
struct AntWorld(Simulation);

/// Tile entities by grid position, one for each visited cell.
#[derive(Resource, Default)]
struct Tiles(HashMap<IVec2, Entity>);

/// Color of each cell state.
#[derive(Resource)]
struct Palette(Vec<Color>);

impl Palette {
    /// State 0 is white like the unvisited cells, the rest are evenly spaced hues.
    fn new(states: usize) -> Self {
        let hue_step = 360. / (states - 1) as f32;
        let hues = (0..states - 1).map(|i| (210. + i as f32 * hue_step) % 360.);

        Self(
            std::iter::once(Color::WHITE)
                .chain(hues.map(|hue| Color::hsl(hue, 0.7, 0.45)))
                .collect(),
        )
    }
}

#[derive(Component)]
struct Ant;

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
enum AppState {
    Paused,
    #[default]
    Running,
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((Camera2dBundle::default(), PanCam::default()));

    commands.spawn((
        SpriteBundle {
            texture: asset_server.load("embedded://ant.png"),
            ..default()
        },
        Ant,
    ));
}

/// Advance the simulation and update the one tile that changed.
fn step(
    mut commands: Commands,
    mut world: ResMut<AntWorld>,
    mut tiles: ResMut<Tiles>,
    palette: Res<Palette>,
    mut sprites: Query<&mut Sprite>,
) {
    let painted = world.0.step();
    let color = palette.0[painted.state];

    if let Some(&tile) = tiles.0.get(&painted.pos) {
        if let Ok(mut sprite) = sprites.get_mut(tile) {
            sprite.color = color;
        }
        return;
    }

    let tile = commands
        .spawn(SpriteBundle {
            sprite: Sprite {
                color,
                custom_size: Some(Vec2::splat(TILE_SIZE)),
                ..default()
            },
            transform: Transform::from_translation(translation(painted.pos, -1.)),
            ..default()
        })
        .id();
    tiles.0.insert(painted.pos, tile);
}

fn move_ant(world: Res<AntWorld>, mut ant: Query<&mut Transform, With<Ant>>) {
    let mut transform = ant.single_mut();
    // The sprite faces north.
    let quarter_turns = match world.0.ant_dir {
        Direction::North => 0.,
        Direction::West => 1.,
        Direction::South => 2.,
        Direction::East => 3.,
    };

    transform.translation = translation(world.0.ant_pos, 0.);
    transform.rotation = Quat::from_rotation_z(quarter_turns * FRAC_PI_2);
}

fn translation(pos: IVec2, z: f32) -> Vec3 {
    (pos.as_vec2() * TILE_SIZE).extend(z)
}

fn pause(
    game_state: Res<State<AppState>>,
    mut next_game_state: ResMut<NextState<AppState>>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    if keys.just_pressed(KeyCode::Space) {
        match *game_state.get() {
            AppState::Paused => next_game_state.set(AppState::Running),
            AppState::Running => next_game_state.set(AppState::Paused),
        }
    }
}

fn set_window_icon(windows: NonSend<WinitWindows>) {
    let image = image::load_from_memory(include_bytes!("../assets/ant.png"))
        .expect("embedded icon is a valid image")
        .into_rgba8();
    let (width, height) = image.dimensions();
    let icon = Icon::from_rgba(image.into_raw(), width, height)
        .expect("RGBA data matches the icon dimensions");

    for window in windows.windows.values() {
        window.set_window_icon(Some(icon.clone()));
    }
}
