use crate::{EntityKind, Vec2};
use serde::{Deserialize, Serialize};

pub const FIXED_DT: f32 = 1.0 / 60.0;
const GRAVITY: f32 = 1500.0;
const RUN_SPEED: f32 = 220.0;
const GROUND_ACCEL: f32 = 1800.0;
const AIR_ACCEL: f32 = 1050.0;
const JUMP_SPEED: f32 = 560.0;
const MAX_FALL_SPEED: f32 = 820.0;
const COYOTE_TICKS: u8 = 6;
const JUMP_BUFFER_TICKS: u8 = 7;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputFrame {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub jump: bool,
    pub fire: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerState {
    pub position: Vec2,
    pub velocity: Vec2,
    pub size: Vec2,
    pub facing: i8,
    pub grounded: bool,
    pub crouching: bool,
    pub health: u8,
    pub deaths: u32,
    pub(crate) coyote_ticks: u8,
    pub(crate) jump_buffer_ticks: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub tick: u64,
    pub player: PlayerState,
}

#[derive(Debug, Clone)]
pub struct World {
    pub(crate) scene: crate::Scene,
    pub(crate) player: PlayerState,
    pub(crate) player_spawn: Vec2,
    pub(crate) previous_input: InputFrame,
    pub(crate) tick_count: u64,
}

impl World {
    pub fn from_scene(scene: crate::Scene) -> Result<Self, Vec<String>> {
        scene.validate()?;
        let definition = scene
            .entities
            .iter()
            .find(|entity| entity.kind == EntityKind::Player)
            .expect("validated scene has one player");
        let player = PlayerState {
            position: definition.position,
            velocity: Vec2::default(),
            size: definition.size,
            facing: 1,
            grounded: true,
            crouching: false,
            health: 3,
            deaths: 0,
            coyote_ticks: COYOTE_TICKS,
            jump_buffer_ticks: 0,
        };
        Ok(Self {
            player_spawn: definition.position,
            scene,
            player,
            previous_input: InputFrame::default(),
            tick_count: 0,
        })
    }

    pub fn player(&self) -> &PlayerState {
        &self.player
    }

    pub fn scene(&self) -> &crate::Scene {
        &self.scene
    }

    pub fn tick(&mut self, input: InputFrame) {
        let jump_pressed = input.jump && !self.previous_input.jump;
        if jump_pressed {
            self.player.jump_buffer_ticks = JUMP_BUFFER_TICKS;
        } else {
            self.player.jump_buffer_ticks = self.player.jump_buffer_ticks.saturating_sub(1);
        }

        if self.player.grounded {
            self.player.coyote_ticks = COYOTE_TICKS;
        } else {
            self.player.coyote_ticks = self.player.coyote_ticks.saturating_sub(1);
        }

        if self.player.jump_buffer_ticks > 0 && self.player.coyote_ticks > 0 {
            self.player.velocity.y = -JUMP_SPEED;
            self.player.grounded = false;
            self.player.coyote_ticks = 0;
            self.player.jump_buffer_ticks = 0;
        }

        let direction = i8::from(input.right) - i8::from(input.left);
        if direction != 0 {
            self.player.facing = direction;
            let acceleration = if self.player.grounded {
                GROUND_ACCEL
            } else {
                AIR_ACCEL
            };
            self.player.velocity.x = approach(
                self.player.velocity.x,
                direction as f32 * RUN_SPEED,
                acceleration * FIXED_DT,
            );
        } else {
            let acceleration = if self.player.grounded {
                GROUND_ACCEL
            } else {
                AIR_ACCEL * 0.25
            };
            self.player.velocity.x = approach(self.player.velocity.x, 0.0, acceleration * FIXED_DT);
        }

        self.player.crouching = input.down && self.player.grounded;
        if !input.jump && self.player.velocity.y < -180.0 {
            self.player.velocity.y += GRAVITY * 2.0 * FIXED_DT;
        }
        self.player.velocity.y = (self.player.velocity.y + GRAVITY * FIXED_DT).min(MAX_FALL_SPEED);

        let collision = crate::physics::integrate_actor(
            &self.scene.tile_map,
            self.player.position,
            self.player.size,
            self.player.velocity,
            FIXED_DT,
        );
        self.player.position = collision.position;
        self.player.velocity = collision.velocity;
        self.player.grounded = collision.grounded;

        if collision.hazard || self.player.position.y > self.scene.tile_map.pixel_height() + 64.0 {
            self.respawn();
        }

        self.previous_input = input;
        self.tick_count += 1;
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            tick: self.tick_count,
            player: self.player.clone(),
        }
    }

    pub(crate) fn respawn(&mut self) {
        self.player.position = self.player_spawn;
        self.player.velocity = Vec2::default();
        self.player.health = 3;
        self.player.grounded = true;
        self.player.coyote_ticks = COYOTE_TICKS;
        self.player.jump_buffer_ticks = 0;
        self.player.deaths += 1;
    }
}

fn approach(value: f32, target: f32, amount: f32) -> f32 {
    if value < target {
        (value + amount).min(target)
    } else {
        (value - amount).max(target)
    }
}
