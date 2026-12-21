use crate::scene::{EntityDef, EntityKind, Scene, Tile, TileMap};

fn fill(map: &mut TileMap, x: usize, y: usize, width: usize, height: usize, tile: Tile) {
    for row in y..(y + height).min(map.height) {
        for column in x..(x + width).min(map.width) {
            map.set(column, row, tile);
        }
    }
}

pub fn steel_breakout_level() -> Scene {
    let mut map = TileMap::new(220, 18, 32.0);
    for (start, end) in [(0, 74), (80, 132), (138, 220)] {
        fill(&mut map, start, 14, end - start, 4, Tile::Solid);
    }
    fill(&mut map, 74, 17, 6, 1, Tile::Hazard);
    fill(&mut map, 132, 17, 6, 1, Tile::Hazard);
    fill(&mut map, 0, 0, 1, 14, Tile::Solid);
    fill(&mut map, 219, 0, 1, 14, Tile::Solid);

    for (x, y, width) in [
        (18, 11, 6),
        (36, 10, 6),
        (55, 12, 5),
        (74, 12, 6),
        (88, 11, 6),
        (104, 9, 6),
        (116, 12, 5),
        (132, 11, 6),
        (150, 10, 6),
        (166, 12, 5),
    ] {
        fill(&mut map, x, y, width, 1, Tile::OneWay);
    }
    fill(&mut map, 48, 13, 2, 1, Tile::Hazard);
    fill(&mut map, 110, 13, 2, 1, Tile::Hazard);

    let ground_y = 14.0 * 32.0;
    let mut entities = vec![EntityDef::new(
        1,
        EntityKind::Player,
        96.0,
        ground_y - 46.0,
        26.0,
        46.0,
    )];
    for (index, tile_x) in [26, 43, 62, 91, 121, 153].into_iter().enumerate() {
        entities.push(EntityDef::new(
            10 + index as u32,
            EntityKind::Soldier,
            tile_x as f32 * 32.0,
            ground_y - 42.0,
            28.0,
            42.0,
        ));
    }
    for (index, tile_x) in [52, 100, 160].into_iter().enumerate() {
        entities.push(EntityDef::new(
            30 + index as u32,
            EntityKind::Turret,
            tile_x as f32 * 32.0,
            ground_y - 34.0,
            38.0,
            34.0,
        ));
    }
    for (index, tile_x) in [70, 115, 172].into_iter().enumerate() {
        entities.push(EntityDef::new(
            40 + index as u32,
            EntityKind::Drone,
            tile_x as f32 * 32.0,
            250.0,
            38.0,
            28.0,
        ));
    }
    entities.push(EntityDef::new(
        90,
        EntityKind::SpreadPickup,
        41.0 * 32.0,
        9.0 * 32.0,
        26.0,
        26.0,
    ));
    entities.push(EntityDef::new(
        91,
        EntityKind::HealthPickup,
        120.0 * 32.0,
        11.0 * 32.0,
        26.0,
        26.0,
    ));
    entities.push(EntityDef::new(
        100,
        EntityKind::Checkpoint,
        141.0 * 32.0,
        ground_y - 76.0,
        32.0,
        76.0,
    ));
    entities.push(EntityDef::new(
        200,
        EntityKind::Boss,
        205.0 * 32.0,
        ground_y - 112.0,
        96.0,
        112.0,
    ));

    Scene {
        name: "Steel Breakout".into(),
        tile_map: map,
        entities,
    }
}
