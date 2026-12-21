use crate::math::Vec2;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tile {
    Empty,
    Solid,
    OneWay,
    Hazard,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TileMap {
    pub width: usize,
    pub height: usize,
    pub tile_size: f32,
    pub tiles: Vec<Tile>,
}

impl TileMap {
    pub fn new(width: usize, height: usize, tile_size: f32) -> Self {
        Self {
            width,
            height,
            tile_size,
            tiles: vec![Tile::Empty; width * height],
        }
    }

    pub fn get(&self, x: isize, y: isize) -> Option<Tile> {
        if x < 0 || y < 0 || x >= self.width as isize || y >= self.height as isize {
            return None;
        }
        self.tiles
            .get(y as usize * self.width + x as usize)
            .copied()
    }

    pub fn set(&mut self, x: usize, y: usize, tile: Tile) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }
        let index = y * self.width + x;
        self.tiles[index] = tile;
        true
    }

    pub fn pixel_width(&self) -> f32 {
        self.width as f32 * self.tile_size
    }

    pub fn pixel_height(&self) -> f32 {
        self.height as f32 * self.tile_size
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityKind {
    Player,
    Soldier,
    Turret,
    Drone,
    SpreadPickup,
    HealthPickup,
    Checkpoint,
    Boss,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntityDef {
    pub id: u32,
    pub kind: EntityKind,
    pub position: Vec2,
    pub size: Vec2,
}

impl EntityDef {
    pub fn new(id: u32, kind: EntityKind, x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            id,
            kind,
            position: Vec2::new(x, y),
            size: Vec2::new(width, height),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub name: String,
    pub tile_map: TileMap,
    pub entities: Vec<EntityDef>,
}

impl Scene {
    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();
        if self.tile_map.width == 0 || self.tile_map.height == 0 {
            errors.push("tile map dimensions must be non-zero".into());
        }
        if !self.tile_map.tile_size.is_finite() || self.tile_map.tile_size <= 0.0 {
            errors.push("tile size must be finite and positive".into());
        }
        let expected = self.tile_map.width.saturating_mul(self.tile_map.height);
        if self.tile_map.tiles.len() != expected {
            errors.push(format!(
                "tile count must be {expected}, got {}",
                self.tile_map.tiles.len()
            ));
        }

        let mut ids = HashSet::new();
        let mut player_count = 0;
        for entity in &self.entities {
            if !ids.insert(entity.id) {
                errors.push(format!("duplicate entity id {}", entity.id));
            }
            if entity.kind == EntityKind::Player {
                player_count += 1;
            }
            if !entity.position.x.is_finite()
                || !entity.position.y.is_finite()
                || !entity.size.x.is_finite()
                || !entity.size.y.is_finite()
                || entity.size.x <= 0.0
                || entity.size.y <= 0.0
            {
                errors.push(format!(
                    "entity {} must have finite position and positive size",
                    entity.id
                ));
            }
        }
        if player_count != 1 {
            errors.push(format!(
                "scene requires exactly one player, got {player_count}"
            ));
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}
