use std::fmt::Display;
use bevy::prelude::*;
use crate::config::AnimationConfig;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, spawn_player)
            .add_systems(Update, (move_player, update_player_animation));
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Facing {
    Up,
    Down,
    Left,
    Right
}

impl Display for Facing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Facing::Up => write!(f, "up"),
            Facing::Down => write!(f, "down"),
            Facing::Left => write!(f, "left"),
            Facing::Right => write!(f, "right"),
        }
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlayerState {
    Idle,
    Walk
}

impl Display for PlayerState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PlayerState::Idle => write!(f, "idle"),
            PlayerState::Walk => write!(f, "walk"),
        }
    }
}

#[derive(Component)]
pub struct Player {
    pub current_animation_key: String
}

#[derive(Component)]
pub struct PlayerSprite;

const PLAYER_SPEED: f32 = 300.0;

fn spawn_player(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    animation_config: Res<AnimationConfig>,
    mut texture_atlas_layouts: ResMut<Assets<TextureAtlasLayout>>
) {
    let texture_body = asset_server.load("player_base.png");
    let texture_hand = asset_server.load("player_hand.png");

    let layout = TextureAtlasLayout::from_grid(UVec2::splat(64), 9, 56, None, None);
    let texture_atlas_layout = texture_atlas_layouts.add(layout);

    let initial_key = "player_idle_down".to_string();
    let animation = animation_config.get(&initial_key).unwrap();

    commands.spawn((
        Player { current_animation_key: initial_key },
        Transform::from_scale(Vec3::splat(3.0)),
        InheritedVisibility::VISIBLE,
        Facing::Down,
        PlayerState::Idle
    ))
    .with_children(|parent| {
        parent.spawn((
            Sprite::from_atlas_image(
                texture_body,
                TextureAtlas {
                    layout: texture_atlas_layout.clone(),
                    index: animation.get_frame_idx()
                }
            ),
            Transform::IDENTITY,
            PlayerSprite,
            animation.clone()
        ));

        parent.spawn((
            Sprite::from_atlas_image(
                texture_hand,
                TextureAtlas {
                    layout: texture_atlas_layout,
                    index: animation.get_frame_idx()
                }
            ),
            Transform::from_xyz(0.0, 0.0, 1.0),
            PlayerSprite,
            animation
        ));
    });
}

fn move_player(
    time: Res<Time>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut query_player: Query<(&mut Transform, &mut Facing, &mut PlayerState), With<Player>>
) {
    if let Ok((mut transform, mut facing, mut state)) = query_player.single_mut() {
        let mut direction = Vec3::ZERO;

        if keyboard_input.pressed(KeyCode::KeyW) {
            *facing = Facing::Up;
            direction.y += 1.0; 
        }
        if keyboard_input.pressed(KeyCode::KeyS) { 
            *facing = Facing::Down;
            direction.y -= 1.0; 
        }

        if keyboard_input.pressed(KeyCode::KeyA) { 
            *facing = Facing::Left;
            direction.x -= 1.0; 
        }
        if keyboard_input.pressed(KeyCode::KeyD) { 
            *facing = Facing::Right;
            direction.x += 1.0; 
        }

        let is_moving = direction.length_squared() > 0.0;

        if is_moving {
            *state = PlayerState::Walk;
            direction = direction.normalize();
            transform.translation += direction * PLAYER_SPEED * time.delta_secs();
        }
        else {
            *state = PlayerState::Idle;
        }
    }
}

fn get_animation_key(state: &PlayerState, facing: &Facing) -> String {
    format!("player_{}_{}", state, facing)
}

fn update_player_animation(
    animation_config: Res<AnimationConfig>,
    mut query_player: Query<(&mut Player, &Facing, &PlayerState, &Children), Or<(Changed<Facing>, Changed<PlayerState>)>>,
    mut query_children: Query<&mut crate::animation::Animation, With<PlayerSprite>>,
) {
    for (mut player, facing, state, children) in &mut query_player {
        let requested_key = get_animation_key(state, facing);
        
        if requested_key == player.current_animation_key {
            continue; 
        }

        let Some(new_animation) = animation_config.get(&requested_key) else {
            warn!("Animation non trouvée pour la clé : {}", requested_key);
            continue;
        };

        for child in children.iter() {
            if let Ok(mut animation_comp) = query_children.get_mut(child) {
                // Remplacer le composant Animation entier (réinitialise le timer et la frame)
                *animation_comp = new_animation.clone();
            }
        }
        
        // 5. Mettre à jour la clé d'animation stockée sur le joueur (Parent)
        player.current_animation_key = requested_key;
    }
}
