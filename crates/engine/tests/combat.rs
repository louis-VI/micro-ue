use micro_ue_engine::{
    BossPhase, EntityDef, EntityKind, GameMode, InputFrame, Scene, Tile, TileMap, WeaponKind, World,
};

fn combat_scene(width: usize) -> Scene {
    let mut map = TileMap::new(width, 12, 32.0);
    for x in 0..width {
        for y in 10..12 {
            map.set(x, y, Tile::Solid);
        }
    }
    Scene {
        name: "combat test".into(),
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

fn fire() -> InputFrame {
    InputFrame {
        fire: true,
        ..InputFrame::default()
    }
}

#[test]
fn rifle_fires_bounded_cooled_down_projectiles() {
    let mut world = World::from_scene(combat_scene(30)).unwrap();
    world.tick(fire());
    assert_eq!(world.projectiles().len(), 1);
    let initial_x = world.projectiles()[0].position.x;
    world.tick(fire());
    assert_eq!(
        world.projectiles().len(),
        1,
        "cooldown must prevent immediate refire"
    );
    assert!(world.projectiles()[0].position.x > initial_x);
    for _ in 0..600 {
        world.tick(fire());
    }
    assert!(
        world.projectiles().len() < 40,
        "projectile lifetime or cap was not enforced"
    );
}

#[test]
fn spread_pickup_fires_three_rounds_and_consumes_ammo() {
    let mut scene = combat_scene(30);
    scene.entities.push(EntityDef::new(
        2,
        EntityKind::SpreadPickup,
        64.0,
        280.0,
        30.0,
        30.0,
    ));
    let mut world = World::from_scene(scene).unwrap();
    world.tick(InputFrame::default());
    assert_eq!(world.player().weapon, WeaponKind::Spread);
    assert_eq!(world.player().spread_ammo, 36);
    world.tick(fire());
    assert_eq!(world.projectiles().len(), 3);
    assert_eq!(world.player().spread_ammo, 35);
}

#[test]
fn player_shots_kill_soldiers_and_award_score() {
    let mut scene = combat_scene(30);
    scene.entities.push(EntityDef::new(
        2,
        EntityKind::Soldier,
        260.0,
        278.0,
        28.0,
        42.0,
    ));
    let mut world = World::from_scene(scene).unwrap();
    for _ in 0..90 {
        world.tick(fire());
    }
    let soldier = world
        .entities()
        .iter()
        .find(|entity| entity.id == 2)
        .unwrap();
    assert!(!soldier.active);
    assert!(world.score() >= 100);
}

#[test]
fn contact_damage_respects_invulnerability_frames() {
    let mut scene = combat_scene(30);
    scene.entities.push(EntityDef::new(
        2,
        EntityKind::Soldier,
        82.0,
        278.0,
        28.0,
        42.0,
    ));
    let mut world = World::from_scene(scene).unwrap();
    world.tick(InputFrame::default());
    assert_eq!(world.player().health, 2);
    for _ in 0..10 {
        world.tick(InputFrame::default());
    }
    assert_eq!(
        world.player().health,
        2,
        "invulnerability window was ignored"
    );
}

#[test]
fn checkpoint_changes_respawn_and_preserves_score() {
    let mut scene = combat_scene(30);
    scene.entities.push(EntityDef::new(
        2,
        EntityKind::Checkpoint,
        128.0,
        244.0,
        32.0,
        76.0,
    ));
    scene.tile_map.set(7, 9, Tile::Hazard);
    let mut world = World::from_scene(scene).unwrap();
    for _ in 0..180 {
        world.tick(InputFrame {
            right: true,
            ..InputFrame::default()
        });
        if world.player().deaths > 0 {
            break;
        }
    }
    assert_eq!(world.player().deaths, 1);
    assert!(world.player().position.x >= 128.0);
    assert_eq!(world.player().health, 3);
    let checkpoint = world
        .entities()
        .iter()
        .find(|entity| entity.id == 2)
        .unwrap();
    assert!(checkpoint.activated);
}

#[test]
fn soldier_patrols_turret_fires_and_drone_moves_in_a_wave() {
    let mut scene = combat_scene(50);
    scene.entities.push(EntityDef::new(
        2,
        EntityKind::Soldier,
        1000.0,
        278.0,
        28.0,
        42.0,
    ));
    scene.entities.push(EntityDef::new(
        3,
        EntityKind::Turret,
        400.0,
        286.0,
        38.0,
        34.0,
    ));
    scene.entities.push(EntityDef::new(
        4,
        EntityKind::Drone,
        600.0,
        150.0,
        38.0,
        28.0,
    ));
    let mut world = World::from_scene(scene).unwrap();
    let soldier_x = world
        .entities()
        .iter()
        .find(|entity| entity.id == 2)
        .unwrap()
        .position
        .x;
    let drone_y = world
        .entities()
        .iter()
        .find(|entity| entity.id == 4)
        .unwrap()
        .position
        .y;
    for _ in 0..100 {
        world.tick(InputFrame::default());
    }
    assert_ne!(
        world
            .entities()
            .iter()
            .find(|entity| entity.id == 2)
            .unwrap()
            .position
            .x,
        soldier_x
    );
    assert_ne!(
        world
            .entities()
            .iter()
            .find(|entity| entity.id == 4)
            .unwrap()
            .position
            .y,
        drone_y
    );
    assert!(world
        .projectiles()
        .iter()
        .any(|projectile| projectile.owner == micro_ue_engine::ProjectileOwner::Enemy));
}

#[test]
fn boss_telegraphs_phases_and_can_be_defeated() {
    let mut scene = combat_scene(30);
    scene.entities.push(EntityDef::new(
        200,
        EntityKind::Boss,
        500.0,
        208.0,
        96.0,
        112.0,
    ));
    let mut world = World::from_scene(scene).unwrap();
    let mut saw_phase_two = false;
    let mut saw_telegraph = false;
    for _ in 0..6000 {
        let player_x = world.player().position.x;
        world.tick(InputFrame {
            right: player_x < 250.0,
            fire: true,
            ..InputFrame::default()
        });
        let boss = world
            .entities()
            .iter()
            .find(|entity| entity.id == 200)
            .unwrap();
        saw_phase_two |= boss.boss_phase == BossPhase::PhaseTwo;
        saw_telegraph |= boss.telegraph_ticks > 0;
        if world.mode() == GameMode::Won {
            break;
        }
    }
    assert!(saw_telegraph, "boss attacked without a telegraph");
    assert!(saw_phase_two, "boss never entered phase two");
    assert_eq!(world.mode(), GameMode::Won);
    let boss = world
        .entities()
        .iter()
        .find(|entity| entity.id == 200)
        .unwrap();
    assert_eq!(boss.boss_phase, BossPhase::Defeated);
}

#[test]
fn pause_freezes_simulation_until_pressed_again() {
    let mut world = World::from_scene(combat_scene(30)).unwrap();
    world.tick(InputFrame {
        pause: true,
        ..InputFrame::default()
    });
    assert_eq!(world.mode(), GameMode::Paused);
    let position = world.player().position;
    world.tick(InputFrame {
        right: true,
        ..InputFrame::default()
    });
    assert_eq!(world.player().position, position);
    world.tick(InputFrame {
        right: true,
        pause: true,
        ..InputFrame::default()
    });
    assert_eq!(world.mode(), GameMode::Playing);
}
