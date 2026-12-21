use micro_ue_engine::{
    steel_breakout_level, EntityDef, EntityKind, InputFrame, Scene, Tile, TileMap, Vec2, World,
};

fn flat_scene(width: usize) -> Scene {
    let mut map = TileMap::new(width, 12, 32.0);
    for x in 0..width {
        for y in 10..12 {
            map.set(x, y, Tile::Solid);
        }
    }
    Scene {
        name: "physics test".into(),
        tile_map: map,
        entities: vec![EntityDef::new(
            1,
            EntityKind::Player,
            64.0,
            274.0,
            26.0,
            46.0,
        )],
    }
}

fn ticks(world: &mut World, count: usize, input: InputFrame) {
    for _ in 0..count {
        world.tick(input);
    }
}

#[test]
fn player_accelerates_runs_and_stops() {
    let mut world = World::from_scene(flat_scene(30)).unwrap();
    let start = world.player().position.x;
    ticks(
        &mut world,
        30,
        InputFrame {
            right: true,
            ..InputFrame::default()
        },
    );
    assert!(world.player().position.x > start + 70.0);
    ticks(&mut world, 45, InputFrame::default());
    assert_eq!(world.player().velocity.x, 0.0);
    assert!(world.player().grounded);
}

#[test]
fn solid_walls_stop_horizontal_motion() {
    let mut scene = flat_scene(30);
    for y in 8..10 {
        scene.tile_map.set(5, y, Tile::Solid);
    }
    let mut world = World::from_scene(scene).unwrap();
    ticks(
        &mut world,
        60,
        InputFrame {
            right: true,
            ..InputFrame::default()
        },
    );
    assert!((world.player().position.x + world.player().size.x - 160.0).abs() < 0.01);
}

#[test]
fn jump_buffer_fires_when_player_lands() {
    let mut scene = flat_scene(30);
    scene.entities[0].position.y -= 42.0;
    let mut world = World::from_scene(scene).unwrap();
    let mut pressed = false;
    for _ in 0..30 {
        let close_to_floor = world.player().position.y + world.player().size.y > 308.0;
        let input = InputFrame {
            jump: close_to_floor && !pressed,
            ..InputFrame::default()
        };
        if input.jump {
            pressed = true;
        }
        world.tick(input);
        if pressed && world.player().velocity.y < 0.0 {
            return;
        }
    }
    panic!("buffered jump did not fire on landing");
}

#[test]
fn coyote_time_allows_a_jump_just_after_a_ledge() {
    let mut scene = flat_scene(10);
    for x in 5..10 {
        for y in 10..12 {
            scene.tile_map.set(x, y, Tile::Empty);
        }
    }
    scene.entities[0].position.x = 112.0;
    let mut world = World::from_scene(scene).unwrap();
    ticks(&mut world, 3, InputFrame::default());
    for _ in 0..30 {
        world.tick(InputFrame {
            right: true,
            ..InputFrame::default()
        });
        if !world.player().grounded {
            break;
        }
    }
    assert!(!world.player().grounded);
    world.tick(InputFrame {
        right: true,
        jump: true,
        ..InputFrame::default()
    });
    assert!(world.player().velocity.y < 0.0, "coyote jump was rejected");
}

#[test]
fn one_way_platform_is_crossed_from_below_and_landed_on() {
    let mut scene = flat_scene(20);
    for x in 1..6 {
        scene.tile_map.set(x, 8, Tile::OneWay);
    }
    let mut world = World::from_scene(scene).unwrap();
    ticks(
        &mut world,
        20,
        InputFrame {
            jump: true,
            ..InputFrame::default()
        },
    );
    ticks(&mut world, 100, InputFrame::default());
    assert!(world.player().grounded);
    assert!((world.player().position.y + world.player().size.y - 256.0).abs() < 0.01);
}

#[test]
fn hazards_respawn_the_player_and_count_a_death() {
    let mut scene = flat_scene(30);
    scene.tile_map.set(5, 9, Tile::Hazard);
    let spawn = scene.entities[0].position;
    let mut world = World::from_scene(scene).unwrap();
    for _ in 0..120 {
        world.tick(InputFrame {
            right: true,
            ..InputFrame::default()
        });
        if world.player().deaths > 0 {
            break;
        }
    }
    assert_eq!(world.player().deaths, 1);
    assert!(world.player().position.x <= spawn.x + 1.0);
    assert_eq!(world.player().health, 3);
}

#[test]
fn built_in_level_remains_valid_simulation_input() {
    let mut world = World::from_scene(steel_breakout_level()).unwrap();
    ticks(
        &mut world,
        120,
        InputFrame {
            right: true,
            ..InputFrame::default()
        },
    );
    assert!(world.player().position.x > 96.0);
    assert!(world.player().position.y.is_finite());
    assert_eq!(world.player().size, Vec2::new(26.0, 46.0));
}
