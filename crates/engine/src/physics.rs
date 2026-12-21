use crate::{Tile, TileMap, Vec2};

const EPSILON: f32 = 0.001;

#[derive(Debug, Clone, Copy)]
pub(crate) struct CollisionResult {
    pub position: Vec2,
    pub velocity: Vec2,
    pub grounded: bool,
    pub hazard: bool,
}

pub(crate) fn integrate_actor(
    map: &TileMap,
    start: Vec2,
    size: Vec2,
    start_velocity: Vec2,
    dt: f32,
) -> CollisionResult {
    let tile_size = map.tile_size;
    let mut position = start;
    let mut velocity = start_velocity;

    position.x += velocity.x * dt;
    if velocity.x > 0.0 {
        let column = ((position.x + size.x - EPSILON) / tile_size).floor() as isize;
        for row in tile_rows(map, position.y, size.y) {
            if map.get(column, row) == Some(Tile::Solid) {
                position.x = column as f32 * tile_size - size.x;
                velocity.x = 0.0;
                break;
            }
        }
    } else if velocity.x < 0.0 {
        let column = ((position.x + EPSILON) / tile_size).floor() as isize;
        for row in tile_rows(map, position.y, size.y) {
            if map.get(column, row) == Some(Tile::Solid) {
                position.x = (column + 1) as f32 * tile_size;
                velocity.x = 0.0;
                break;
            }
        }
    }
    position.x = position.x.clamp(0.0, map.pixel_width() - size.x);

    let previous_bottom = position.y + size.y;
    position.y += velocity.y * dt;
    let mut grounded = false;
    if velocity.y > 0.0 {
        let row = ((position.y + size.y - EPSILON) / tile_size).floor() as isize;
        for column in tile_columns(map, position.x, size.x) {
            let tile = map.get(column, row);
            let platform_top = row as f32 * tile_size;
            let lands_on_one_way =
                tile == Some(Tile::OneWay) && previous_bottom <= platform_top + 0.5;
            if tile == Some(Tile::Solid) || lands_on_one_way {
                position.y = platform_top - size.y;
                velocity.y = 0.0;
                grounded = true;
                break;
            }
        }
    } else if velocity.y < 0.0 {
        let row = ((position.y + EPSILON) / tile_size).floor() as isize;
        for column in tile_columns(map, position.x, size.x) {
            if map.get(column, row) == Some(Tile::Solid) {
                position.y = (row + 1) as f32 * tile_size;
                velocity.y = 0.0;
                break;
            }
        }
    }

    let hazard = tile_rows(map, position.y, size.y).any(|row| {
        tile_columns(map, position.x, size.x)
            .any(|column| map.get(column, row) == Some(Tile::Hazard))
    });

    CollisionResult {
        position,
        velocity,
        grounded,
        hazard,
    }
}

fn tile_rows(map: &TileMap, y: f32, height: f32) -> impl Iterator<Item = isize> {
    let start = ((y + EPSILON) / map.tile_size).floor() as isize;
    let end = ((y + height - EPSILON) / map.tile_size).floor() as isize;
    start..=end
}

fn tile_columns(map: &TileMap, x: f32, width: f32) -> impl Iterator<Item = isize> {
    let start = ((x + EPSILON) / map.tile_size).floor() as isize;
    let end = ((x + width - EPSILON) / map.tile_size).floor() as isize;
    start..=end
}
