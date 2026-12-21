use micro_ue_engine::{steel_breakout_level, Aabb, EntityKind, Scene, Tile, Vec2};

#[test]
fn aabb_intersection_includes_touching_edges_but_not_separation() {
    let player = Aabb::from_xywh(0.0, 0.0, 10.0, 10.0);
    assert!(player.intersects(Aabb::from_xywh(10.0, 2.0, 4.0, 4.0)));
    assert!(!player.intersects(Aabb::from_xywh(10.1, 2.0, 4.0, 4.0)));
    assert!(player.contains(Vec2::new(5.0, 5.0)));
}

#[test]
fn scene_round_trips_as_stable_json() {
    let scene = steel_breakout_level();
    scene.validate().expect("built-in level must be valid");
    let encoded = serde_json::to_string(&scene).unwrap();
    let decoded: Scene = serde_json::from_str(&encoded).unwrap();
    assert_eq!(decoded.name, "Steel Breakout");
    assert_eq!(decoded.tile_map.width, scene.tile_map.width);
    assert_eq!(decoded.entities.len(), scene.entities.len());
}

#[test]
fn scene_validation_rejects_bad_geometry_and_duplicate_ids() {
    let mut scene = steel_breakout_level();
    scene.tile_map.tiles.pop();
    scene.entities[1].id = scene.entities[0].id;
    scene.entities[2].size.x = -1.0;
    let errors = scene.validate().unwrap_err().join("\n");
    assert!(errors.contains("tile count"), "{errors}");
    assert!(errors.contains("duplicate entity id"), "{errors}");
    assert!(errors.contains("positive size"), "{errors}");
}

#[test]
fn built_in_level_is_a_complete_run_and_gun_space() {
    let scene = steel_breakout_level();
    assert!(scene.tile_map.width >= 200);
    assert!(scene.tile_map.height >= 16);
    for expected in [
        EntityKind::Player,
        EntityKind::Soldier,
        EntityKind::Turret,
        EntityKind::Drone,
        EntityKind::Checkpoint,
        EntityKind::Boss,
    ] {
        assert!(
            scene.entities.iter().any(|entity| entity.kind == expected),
            "missing {expected:?}"
        );
    }
    assert!(scene.tile_map.tiles.contains(&Tile::Solid));
    assert!(scene.tile_map.tiles.contains(&Tile::OneWay));
    assert!(scene.tile_map.tiles.contains(&Tile::Hazard));
}
