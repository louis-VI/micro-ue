//! Deterministic simulation for Micro UE.

mod level;
mod math;
mod physics;
mod scene;
mod world;

pub use level::steel_breakout_level;
pub use math::{Aabb, Vec2};
pub use scene::{EntityDef, EntityKind, Scene, Tile, TileMap};
pub use world::{InputFrame, PlayerState, Snapshot, World, FIXED_DT};
