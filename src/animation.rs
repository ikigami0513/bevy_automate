use bevy::prelude::*;

pub struct AnimationPlugin;

impl Plugin for AnimationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, animate_sprite);
    }
}

#[derive(Clone, Copy)]
pub struct AnimationFrame {
    pub row: usize,
    pub column: usize
}

impl AnimationFrame {
    pub fn new(row: usize, column: usize) -> Self {
        Self {
            row,
            column
        }
    }
}

#[derive(Component, Clone)]
pub struct Animation {
    pub frames: Vec<AnimationFrame>,
    pub current_frame: usize,
    pub flip_x: bool,
    pub flip_y: bool,
    pub columns_count: usize,
    pub timer: Timer
}

impl Animation {
    pub fn get_frame_idx(&self) -> usize {
        let frame = self.frames[self.current_frame];
        frame.row * self.columns_count + frame.column
    }
}

fn animate_sprite(
    time: Res<Time>,
    mut query: Query<(&mut Animation, &mut Sprite)>
) {
    for (mut animation, mut sprite) in &mut query {
        animation.timer.tick(time.delta());

        if animation.timer.just_finished() {
             if let Some(atlas) = &mut sprite.texture_atlas {
                animation.current_frame = (animation.current_frame + 1) % animation.frames.len();
                atlas.index = animation.get_frame_idx();
                sprite.flip_x = animation.flip_x;
                sprite.flip_y = animation.flip_y;
            }
        }
    }
}
