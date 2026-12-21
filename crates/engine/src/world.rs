use crate::combat::{EntityState, GameEvent, GameEventKind, Projectile, ProjectileOwner};
use crate::{Aabb, BossPhase, EntityKind, GameMode, Tile, Vec2, WeaponKind};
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
const MAX_PROJECTILES: usize = 256;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputFrame {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub jump: bool,
    pub fire: bool,
    pub pause: bool,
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
    pub weapon: WeaponKind,
    pub spread_ammo: u16,
    pub invulnerability_ticks: u16,
    pub(crate) coyote_ticks: u8,
    pub(crate) jump_buffer_ticks: u8,
    pub(crate) fire_cooldown: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub tick: u64,
    pub mode: GameMode,
    pub score: u32,
    pub player: PlayerState,
    pub entities: Vec<EntityState>,
    pub projectiles: Vec<Projectile>,
    pub events: Vec<GameEvent>,
    pub world_width: f32,
    pub world_height: f32,
}

#[derive(Debug, Clone)]
pub struct World {
    pub(crate) scene: crate::Scene,
    pub(crate) player: PlayerState,
    pub(crate) player_spawn: Vec2,
    pub(crate) previous_input: InputFrame,
    pub(crate) tick_count: u64,
    entities: Vec<EntityState>,
    projectiles: Vec<Projectile>,
    events: Vec<GameEvent>,
    next_projectile_id: u32,
    score: u32,
    mode: GameMode,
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
            weapon: WeaponKind::Rifle,
            spread_ammo: 0,
            invulnerability_ticks: 0,
            coyote_ticks: COYOTE_TICKS,
            jump_buffer_ticks: 0,
            fire_cooldown: 0,
        };
        let entities = scene
            .entities
            .iter()
            .filter(|entity| entity.kind != EntityKind::Player)
            .map(EntityState::from_definition)
            .collect();
        Ok(Self {
            player_spawn: definition.position,
            scene,
            player,
            previous_input: InputFrame::default(),
            tick_count: 0,
            entities,
            projectiles: Vec::new(),
            events: Vec::new(),
            next_projectile_id: 1,
            score: 0,
            mode: GameMode::Playing,
        })
    }

    pub fn player(&self) -> &PlayerState {
        &self.player
    }
    pub fn scene(&self) -> &crate::Scene {
        &self.scene
    }
    pub fn entities(&self) -> &[EntityState] {
        &self.entities
    }
    pub fn projectiles(&self) -> &[Projectile] {
        &self.projectiles
    }
    pub fn mode(&self) -> GameMode {
        self.mode
    }
    pub fn score(&self) -> u32 {
        self.score
    }

    pub fn reset(&mut self) {
        let deaths = self.player.deaths;
        *self = Self::from_scene(self.scene.clone()).expect("existing world scene remains valid");
        self.player.deaths = deaths;
    }

    pub fn tick(&mut self, input: InputFrame) {
        self.events.clear();
        let pause_pressed = input.pause && !self.previous_input.pause;
        if pause_pressed {
            self.mode = match self.mode {
                GameMode::Playing => GameMode::Paused,
                GameMode::Paused => GameMode::Playing,
                GameMode::Won => GameMode::Won,
            };
        }
        if self.mode == GameMode::Paused || self.mode == GameMode::Won {
            self.previous_input = input;
            return;
        }

        self.update_player(input);
        self.update_entities();
        self.update_projectiles();
        self.resolve_projectile_collisions();
        self.resolve_interactions();

        let collision = crate::physics::integrate_actor(
            &self.scene.tile_map,
            self.player.position,
            self.player.size,
            Vec2::default(),
            0.0,
        );
        if collision.hazard || self.player.position.y > self.scene.tile_map.pixel_height() + 64.0 {
            self.events.push(GameEvent {
                kind: GameEventKind::PlayerDied,
                position: self.player.position,
            });
            self.respawn();
        }

        self.previous_input = input;
        self.tick_count += 1;
    }

    fn update_player(&mut self, input: InputFrame) {
        self.player.invulnerability_ticks = self.player.invulnerability_ticks.saturating_sub(1);
        self.player.fire_cooldown = self.player.fire_cooldown.saturating_sub(1);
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

        if input.fire && self.player.fire_cooldown == 0 {
            self.fire_player(input);
        }
    }

    fn fire_player(&mut self, input: InputFrame) {
        let mut direction = aim_direction(input, self.player.facing, self.player.grounded);
        if direction.length_squared() == 0.0 {
            direction = Vec2::new(self.player.facing as f32, 0.0);
        }
        let origin = Vec2::new(
            self.player.position.x + self.player.size.x * 0.5,
            self.player.position.y + self.player.size.y * 0.42,
        );
        match self.player.weapon {
            WeaponKind::Rifle => {
                self.spawn_projectile(ProjectileOwner::Player, origin, scale(direction, 720.0), 1);
                self.player.fire_cooldown = 7;
            }
            WeaponKind::Spread => {
                for angle in [-0.24, 0.0, 0.24] {
                    let rotated = rotate(direction, angle);
                    self.spawn_projectile(
                        ProjectileOwner::Player,
                        origin,
                        scale(rotated, 650.0),
                        1,
                    );
                }
                self.player.spread_ammo = self.player.spread_ammo.saturating_sub(1);
                if self.player.spread_ammo == 0 {
                    self.player.weapon = WeaponKind::Rifle;
                }
                self.player.fire_cooldown = 13;
            }
        }
        self.events.push(GameEvent {
            kind: GameEventKind::Shot,
            position: origin,
        });
    }

    fn update_entities(&mut self) {
        let player_center = center(self.player.position, self.player.size);
        let mut shots = Vec::new();
        for entity in &mut self.entities {
            if !entity.active {
                continue;
            }
            entity.cooldown_ticks = entity.cooldown_ticks.saturating_sub(1);
            let entity_center = center(entity.position, entity.size);
            let dx = player_center.x - entity_center.x;
            let dy = player_center.y - entity_center.y;
            match entity.kind {
                EntityKind::Soldier => {
                    entity.facing = if dx >= 0.0 { 1 } else { -1 };
                    if dx.abs() < 480.0 && dy.abs() < 180.0 {
                        entity.velocity.x = 0.0;
                        if entity.cooldown_ticks == 0 {
                            shots.push((entity_center, normalized(Vec2::new(dx, dy)), 250.0));
                            entity.cooldown_ticks = 105;
                        }
                    } else {
                        if (entity.position.x - entity.origin.x).abs() > 72.0 {
                            entity.facing *= -1;
                        }
                        entity.velocity.x = entity.facing as f32 * 38.0;
                    }
                    entity.velocity.y =
                        (entity.velocity.y + GRAVITY * FIXED_DT).min(MAX_FALL_SPEED);
                    let collision = crate::physics::integrate_actor(
                        &self.scene.tile_map,
                        entity.position,
                        entity.size,
                        entity.velocity,
                        FIXED_DT,
                    );
                    entity.position = collision.position;
                    entity.velocity = collision.velocity;
                }
                EntityKind::Turret => {
                    entity.facing = if dx >= 0.0 { 1 } else { -1 };
                    if dx.abs() < 620.0 && entity.cooldown_ticks == 0 {
                        shots.push((entity_center, normalized(Vec2::new(dx, dy)), 230.0));
                        entity.cooldown_ticks = 110;
                    }
                }
                EntityKind::Drone => {
                    let time = self.tick_count as f32 + entity.id as f32 * 13.0;
                    entity.position.x = entity.origin.x + (time * 0.025).sin() * 52.0;
                    entity.position.y = entity.origin.y + (time * 0.055).sin() * 26.0;
                    if dx.abs() < 560.0 && entity.cooldown_ticks == 0 {
                        shots.push((entity_center, normalized(Vec2::new(dx, dy)), 240.0));
                        entity.cooldown_ticks = 130;
                    }
                }
                EntityKind::Boss => {
                    if entity.boss_phase == BossPhase::Dormant
                        && player_center.x + 480.0 >= entity.position.x
                    {
                        entity.boss_phase = BossPhase::PhaseOne;
                        entity.cooldown_ticks = 50;
                        self.events.push(GameEvent {
                            kind: GameEventKind::BossActivated,
                            position: entity.position,
                        });
                    }
                    if matches!(entity.boss_phase, BossPhase::PhaseOne | BossPhase::PhaseTwo) {
                        entity.boss_phase = if entity.health <= entity.max_health / 2 {
                            BossPhase::PhaseTwo
                        } else {
                            BossPhase::PhaseOne
                        };
                        if entity.telegraph_ticks > 0 {
                            entity.telegraph_ticks -= 1;
                            if entity.telegraph_ticks == 0 {
                                let speed = if entity.boss_phase == BossPhase::PhaseTwo {
                                    320.0
                                } else {
                                    270.0
                                };
                                if entity.attack_pattern % 2 == 0 {
                                    let base = normalized(Vec2::new(dx, dy));
                                    for angle in [-0.16, 0.0, 0.16] {
                                        shots.push((entity_center, rotate(base, angle), speed));
                                    }
                                } else {
                                    let count = if entity.boss_phase == BossPhase::PhaseTwo {
                                        12
                                    } else {
                                        8
                                    };
                                    for index in 0..count {
                                        let angle =
                                            index as f32 * std::f32::consts::TAU / count as f32;
                                        shots.push((
                                            entity_center,
                                            Vec2::new(angle.cos(), angle.sin()),
                                            speed * 0.8,
                                        ));
                                    }
                                }
                                entity.attack_pattern += 1;
                            }
                        } else if entity.cooldown_ticks == 0 {
                            entity.telegraph_ticks = 30;
                            entity.cooldown_ticks = if entity.boss_phase == BossPhase::PhaseTwo {
                                82
                            } else {
                                120
                            };
                        }
                    }
                }
                _ => {}
            }
        }
        for (origin, direction, speed) in shots {
            self.spawn_projectile(ProjectileOwner::Enemy, origin, scale(direction, speed), 1);
        }
    }

    fn update_projectiles(&mut self) {
        for projectile in &mut self.projectiles {
            projectile.position.x += projectile.velocity.x * FIXED_DT;
            projectile.position.y += projectile.velocity.y * FIXED_DT;
            projectile.life_ticks = projectile.life_ticks.saturating_sub(1);
            if projectile.life_ticks == 0
                || projectile.position.x < -32.0
                || projectile.position.y < -64.0
                || projectile.position.x > self.scene.tile_map.pixel_width() + 32.0
                || projectile.position.y > self.scene.tile_map.pixel_height() + 64.0
            {
                projectile.dead = true;
                continue;
            }
            let column = (projectile.position.x / self.scene.tile_map.tile_size).floor() as isize;
            let row = (projectile.position.y / self.scene.tile_map.tile_size).floor() as isize;
            if self.scene.tile_map.get(column, row) == Some(Tile::Solid) {
                projectile.dead = true;
            }
        }
    }

    fn resolve_projectile_collisions(&mut self) {
        let player_bounds = bounds(self.player.position, self.player.size);
        let mut player_damage = 0;
        for projectile in &mut self.projectiles {
            if projectile.dead {
                continue;
            }
            let projectile_bounds = bounds(projectile.position, projectile.size);
            match projectile.owner {
                ProjectileOwner::Player => {
                    for entity in &mut self.entities {
                        if !entity.active || !entity.is_enemy() {
                            continue;
                        }
                        if projectile_bounds.intersects(bounds(entity.position, entity.size)) {
                            projectile.dead = true;
                            entity.health = entity.health.saturating_sub(projectile.damage as u16);
                            self.events.push(GameEvent {
                                kind: GameEventKind::Hit,
                                position: projectile.position,
                            });
                            if entity.health == 0 {
                                entity.active = false;
                                self.score += match entity.kind {
                                    EntityKind::Soldier => 100,
                                    EntityKind::Turret => 175,
                                    EntityKind::Drone => 150,
                                    EntityKind::Boss => 2000,
                                    _ => 0,
                                };
                                self.events.push(GameEvent {
                                    kind: GameEventKind::Explosion,
                                    position: entity.position,
                                });
                                if entity.kind == EntityKind::Boss {
                                    entity.boss_phase = BossPhase::Defeated;
                                    self.mode = GameMode::Won;
                                    self.events.push(GameEvent {
                                        kind: GameEventKind::Victory,
                                        position: entity.position,
                                    });
                                }
                            }
                            break;
                        }
                    }
                }
                ProjectileOwner::Enemy => {
                    if projectile_bounds.intersects(player_bounds) {
                        projectile.dead = true;
                        player_damage += projectile.damage;
                    }
                }
            }
        }
        if player_damage > 0 {
            self.damage_player(player_damage);
        }
        self.projectiles.retain(|projectile| !projectile.dead);
    }

    fn resolve_interactions(&mut self) {
        let player_bounds = bounds(self.player.position, self.player.size);
        let mut contact_damage = false;
        let mut spread_pickup = false;
        let mut health_pickup = false;
        for entity in &mut self.entities {
            if !entity.active || !player_bounds.intersects(bounds(entity.position, entity.size)) {
                continue;
            }
            match entity.kind {
                EntityKind::Soldier | EntityKind::Turret | EntityKind::Drone | EntityKind::Boss => {
                    contact_damage = true
                }
                EntityKind::SpreadPickup => {
                    entity.active = false;
                    spread_pickup = true;
                    self.events.push(GameEvent {
                        kind: GameEventKind::Pickup,
                        position: entity.position,
                    });
                }
                EntityKind::HealthPickup => {
                    entity.active = false;
                    health_pickup = true;
                    self.events.push(GameEvent {
                        kind: GameEventKind::Pickup,
                        position: entity.position,
                    });
                }
                EntityKind::Checkpoint if !entity.activated => {
                    entity.activated = true;
                    self.player_spawn = Vec2::new(
                        entity.position.x,
                        entity.position.y + entity.size.y - self.player.size.y,
                    );
                    self.events.push(GameEvent {
                        kind: GameEventKind::Checkpoint,
                        position: entity.position,
                    });
                }
                _ => {}
            }
        }
        if spread_pickup {
            self.player.weapon = WeaponKind::Spread;
            self.player.spread_ammo = 36;
        }
        if health_pickup {
            self.player.health = 3;
        }
        if contact_damage {
            self.damage_player(1);
        }
    }

    fn damage_player(&mut self, amount: u8) {
        if self.player.invulnerability_ticks > 0 || self.mode == GameMode::Won {
            return;
        }
        self.player.health = self.player.health.saturating_sub(amount);
        self.player.invulnerability_ticks = 90;
        self.events.push(GameEvent {
            kind: GameEventKind::Hit,
            position: self.player.position,
        });
        if self.player.health == 0 {
            self.events.push(GameEvent {
                kind: GameEventKind::PlayerDied,
                position: self.player.position,
            });
            self.respawn();
        }
    }

    fn respawn(&mut self) {
        self.player.position = self.player_spawn;
        self.player.velocity = Vec2::default();
        self.player.health = 3;
        self.player.grounded = true;
        self.player.coyote_ticks = COYOTE_TICKS;
        self.player.jump_buffer_ticks = 0;
        self.player.weapon = WeaponKind::Rifle;
        self.player.spread_ammo = 0;
        self.player.invulnerability_ticks = 90;
        self.player.deaths += 1;
        self.projectiles
            .retain(|projectile| projectile.owner == ProjectileOwner::Player);
    }

    fn spawn_projectile(
        &mut self,
        owner: ProjectileOwner,
        position: Vec2,
        velocity: Vec2,
        damage: u8,
    ) {
        if self.projectiles.len() >= MAX_PROJECTILES {
            return;
        }
        self.projectiles.push(Projectile {
            id: self.next_projectile_id,
            position,
            velocity,
            size: Vec2::new(8.0, 6.0),
            owner,
            damage,
            life_ticks: 150,
            dead: false,
        });
        self.next_projectile_id = self.next_projectile_id.wrapping_add(1);
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            tick: self.tick_count,
            mode: self.mode,
            score: self.score,
            player: self.player.clone(),
            entities: self.entities.clone(),
            projectiles: self
                .projectiles
                .iter()
                .filter(|projectile| !projectile.dead)
                .cloned()
                .collect(),
            events: self.events.clone(),
            world_width: self.scene.tile_map.pixel_width(),
            world_height: self.scene.tile_map.pixel_height(),
        }
    }
}

fn bounds(position: Vec2, size: Vec2) -> Aabb {
    Aabb::from_xywh(position.x, position.y, size.x, size.y)
}
fn center(position: Vec2, size: Vec2) -> Vec2 {
    Vec2::new(position.x + size.x * 0.5, position.y + size.y * 0.5)
}
fn scale(vector: Vec2, scalar: f32) -> Vec2 {
    Vec2::new(vector.x * scalar, vector.y * scalar)
}
fn normalized(vector: Vec2) -> Vec2 {
    let length = vector.length_squared().sqrt();
    if length <= f32::EPSILON {
        Vec2::new(-1.0, 0.0)
    } else {
        scale(vector, 1.0 / length)
    }
}
fn rotate(vector: Vec2, angle: f32) -> Vec2 {
    Vec2::new(
        vector.x * angle.cos() - vector.y * angle.sin(),
        vector.x * angle.sin() + vector.y * angle.cos(),
    )
}
fn aim_direction(input: InputFrame, facing: i8, grounded: bool) -> Vec2 {
    let horizontal = i8::from(input.right) - i8::from(input.left);
    let x = if horizontal != 0 {
        horizontal as f32
    } else if input.up || (input.down && !grounded) {
        0.0
    } else {
        facing as f32
    };
    let y = if input.up {
        -1.0
    } else if input.down && !grounded {
        1.0
    } else {
        0.0
    };
    normalized(Vec2::new(x, y))
}
fn approach(value: f32, target: f32, amount: f32) -> f32 {
    if value < target {
        (value + amount).min(target)
    } else {
        (value - amount).max(target)
    }
}
