use crate::{EntityDef, EntityKind, Vec2};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WeaponKind {
    Rifle,
    Spread,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameMode {
    Playing,
    Paused,
    Won,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BossPhase {
    Dormant,
    PhaseOne,
    PhaseTwo,
    Defeated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectileOwner {
    Player,
    Enemy,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Projectile {
    pub id: u32,
    pub position: Vec2,
    pub velocity: Vec2,
    pub size: Vec2,
    pub owner: ProjectileOwner,
    pub damage: u8,
    pub life_ticks: u16,
    pub dead: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntityState {
    pub id: u32,
    pub kind: EntityKind,
    pub position: Vec2,
    pub velocity: Vec2,
    pub size: Vec2,
    pub health: u16,
    pub max_health: u16,
    pub active: bool,
    pub activated: bool,
    pub facing: i8,
    pub boss_phase: BossPhase,
    pub telegraph_ticks: u16,
    pub(crate) origin: Vec2,
    pub(crate) cooldown_ticks: u16,
    pub(crate) attack_pattern: u32,
}

impl EntityState {
    pub fn from_definition(definition: &EntityDef) -> Self {
        let health = match definition.kind {
            EntityKind::Soldier => 3,
            EntityKind::Turret => 5,
            EntityKind::Drone => 2,
            EntityKind::Boss => 80,
            _ => 1,
        };
        let boss_phase = if definition.kind == EntityKind::Boss {
            BossPhase::Dormant
        } else {
            BossPhase::Defeated
        };
        Self {
            id: definition.id,
            kind: definition.kind,
            position: definition.position,
            velocity: Vec2::default(),
            size: definition.size,
            health,
            max_health: health,
            active: true,
            activated: false,
            facing: -1,
            boss_phase,
            telegraph_ticks: 0,
            origin: definition.position,
            cooldown_ticks: 35 + (definition.id % 45) as u16,
            attack_pattern: 0,
        }
    }

    pub fn is_enemy(&self) -> bool {
        matches!(
            self.kind,
            EntityKind::Soldier | EntityKind::Turret | EntityKind::Drone | EntityKind::Boss
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameEventKind {
    Shot,
    Hit,
    Explosion,
    Pickup,
    Checkpoint,
    BossActivated,
    PlayerDied,
    Victory,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameEvent {
    pub kind: GameEventKind,
    pub position: Vec2,
}
