use bevy::{platform::collections::HashMap, prelude::*};

use crate::animation::{Animation, AnimationFrame};

#[derive(Resource)]
pub struct AnimationConfig(HashMap<String, Animation>);

impl AnimationConfig {
    pub fn new() -> Self {
        let mut animations = HashMap::new();

        animations.insert("player_idle_down".to_string(), Animation {
            frames: vec![
                AnimationFrame::new(0, 0),
                AnimationFrame::new(0, 1),
                AnimationFrame::new(0, 2),
                AnimationFrame::new(0, 3),
                AnimationFrame::new(0, 4),
                AnimationFrame::new(0, 5),
            ],
            flip_x: false,
            flip_y: false,
            columns_count: 9,
            current_frame: 0,
            timer: Timer::from_seconds(0.1, TimerMode::Repeating),
        });

        animations.insert("player_idle_right".to_string(), Animation {
            frames: vec![
                AnimationFrame::new(1, 0),
                AnimationFrame::new(1, 1),
                AnimationFrame::new(1, 2),
                AnimationFrame::new(1, 3),
                AnimationFrame::new(1, 4),
                AnimationFrame::new(1, 5),
            ],
            flip_x: false,
            flip_y: false,
            columns_count: 9,
            current_frame: 0,
            timer: Timer::from_seconds(0.1, TimerMode::Repeating)
        });

        animations.insert("player_idle_left".to_string(), Animation {
            frames: vec![
                AnimationFrame::new(1, 0),
                AnimationFrame::new(1, 1),
                AnimationFrame::new(1, 2),
                AnimationFrame::new(1, 3),
                AnimationFrame::new(1, 4),
                AnimationFrame::new(1, 5),
            ],
            flip_x: true,
            flip_y: false,
            columns_count: 9,
            current_frame: 0,
            timer: Timer::from_seconds(0.1, TimerMode::Repeating)
        });
        
        animations.insert("player_idle_up".to_string(), Animation {
            frames: vec![
                AnimationFrame::new(2, 0),
                AnimationFrame::new(2, 1),
                AnimationFrame::new(2, 2),
                AnimationFrame::new(2, 3),
                AnimationFrame::new(2, 4),
                AnimationFrame::new(2, 5),
            ],
            flip_x: false,
            flip_y: false,
            columns_count: 9,
            current_frame: 0,
            timer: Timer::from_seconds(0.1, TimerMode::Repeating)
        });

        animations.insert("player_walk_down".to_string(), Animation {
            frames: vec![
                AnimationFrame::new(3, 0),
                AnimationFrame::new(3, 1),
                AnimationFrame::new(3, 2),
                AnimationFrame::new(3, 3),
                AnimationFrame::new(3, 4),
                AnimationFrame::new(3, 5),
            ],
            flip_x: false,
            flip_y: false,
            columns_count: 9,
            current_frame: 0,
            timer: Timer::from_seconds(0.1, TimerMode::Repeating),
        });

        animations.insert("player_walk_right".to_string(), Animation {
            frames: vec![
                AnimationFrame::new(4, 0),
                AnimationFrame::new(4, 1),
                AnimationFrame::new(4, 2),
                AnimationFrame::new(4, 3),
                AnimationFrame::new(4, 4),
                AnimationFrame::new(4, 5),
            ],
            flip_x: false,
            flip_y: false,
            columns_count: 9,
            current_frame: 0,
            timer: Timer::from_seconds(0.1, TimerMode::Repeating)
        });

        animations.insert("player_walk_left".to_string(), Animation {
            frames: vec![
                AnimationFrame::new(4, 0),
                AnimationFrame::new(4, 1),
                AnimationFrame::new(4, 2),
                AnimationFrame::new(4, 3),
                AnimationFrame::new(4, 4),
                AnimationFrame::new(4, 5),
            ],
            flip_x: true,
            flip_y: false,
            columns_count: 9,
            current_frame: 0,
            timer: Timer::from_seconds(0.1, TimerMode::Repeating)
        });
        
        animations.insert("player_walk_up".to_string(), Animation {
            frames: vec![
                AnimationFrame::new(5, 0),
                AnimationFrame::new(5, 1),
                AnimationFrame::new(5, 2),
                AnimationFrame::new(5, 3),
                AnimationFrame::new(5, 4),
                AnimationFrame::new(5, 5),
            ],
            flip_x: false,
            flip_y: false,
            columns_count: 9,
            current_frame: 0,
            timer: Timer::from_seconds(0.1, TimerMode::Repeating)
        });

        Self(animations)
    }

    pub fn get(&self, name: &str) -> Option<Animation> {
        if let Some(animation_ref) = self.0.get(name) {
            Some(animation_ref.clone())
        } else {
            None
        }
    }
}
