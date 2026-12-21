//! Deterministic simulation for Micro UE.

mod combat;
mod level;
mod math;
mod physics;
mod scene;
mod world;

pub use combat::{
    BossPhase, EntityState, GameEvent, GameEventKind, GameMode, Projectile, ProjectileOwner,
    WeaponKind,
};
pub use level::steel_breakout_level;
pub use math::{Aabb, Vec2};
pub use scene::{EntityDef, EntityKind, Scene, Tile, TileMap};
pub use world::{InputFrame, PlayerState, Snapshot, World, FIXED_DT};
