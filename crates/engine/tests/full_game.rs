use micro_ue_engine::{
    steel_breakout_level, BossPhase, EntityKind, GameMode, InputFrame, Scene, Tile, World,
};

fn danger_ahead(scene: &Scene, x: f32, bottom: f32) -> bool {
    let map = &scene.tile_map;
    let column = ((x + 52.0) / map.tile_size).floor() as isize;
    let ground_row = ((bottom + 8.0) / map.tile_size).floor() as isize;
    if map.get(column, ground_row - 1) == Some(Tile::Hazard)
        || map.get(column, ground_row) == Some(Tile::Hazard)
    {
        return true;
    }
    !matches!(
        map.get(column, ground_row),
        Some(Tile::Solid | Tile::OneWay)
    )
}

#[test]
fn input_only_bot_can_reach_checkpoint_and_finish_the_level() {
    let scene = steel_breakout_level();
    let mut world = World::from_scene(scene.clone()).unwrap();
    let boss_id = world
        .entities()
        .iter()
        .find(|entity| entity.kind == EntityKind::Boss)
        .unwrap()
        .id;
    let boss_x = world
        .entities()
        .iter()
        .find(|entity| entity.id == boss_id)
        .unwrap()
        .position
        .x;
    let mut activated_checkpoint = false;
    let mut saw_phase_two = false;
    let mut jump_ticks: u8 = 0;

    for _ in 0..30_000 {
        let player = world.player();
        let ground_threat = world.entities().iter().any(|entity| {
            entity.active
                && matches!(entity.kind, EntityKind::Soldier | EntityKind::Turret)
                && entity.position.x > player.position.x
                && entity.position.x - player.position.x < 390.0
                && (entity.position.y - player.position.y).abs() < 90.0
        });
        let danger = danger_ahead(
            &scene,
            player.position.x + player.size.x,
            player.position.y + player.size.y,
        );
        if player.grounded && danger && jump_ticks == 0 {
            jump_ticks = 22;
        }
        let jump = jump_ticks > 0;
        jump_ticks = jump_ticks.saturating_sub(1);
        let in_boss_arena = player.position.x > boss_x - 620.0;
        let move_right =
            (!in_boss_arena || player.position.x < boss_x - 300.0) && (!ground_threat || danger);
        world.tick(InputFrame {
            right: move_right,
            jump,
            fire: true,
            ..InputFrame::default()
        });
        activated_checkpoint |= world
            .entities()
            .iter()
            .any(|entity| entity.kind == EntityKind::Checkpoint && entity.activated);
        let boss = world
            .entities()
            .iter()
            .find(|entity| entity.id == boss_id)
            .unwrap();
        saw_phase_two |= boss.boss_phase == BossPhase::PhaseTwo;
        if world.mode() == GameMode::Won {
            break;
        }
    }

    assert!(
        activated_checkpoint,
        "bot never activated the mid-level checkpoint: {:?}",
        world.player().position
    );
    assert!(
        saw_phase_two,
        "boss did not reach phase two: {:?}",
        world.player().position
    );
    assert_eq!(
        world.mode(),
        GameMode::Won,
        "bot did not finish: player={:?}, boss={:?}",
        world.player().position,
        world
            .entities()
            .iter()
            .find(|entity| entity.id == boss_id)
            .unwrap()
    );
    assert!(world.score() >= 2000);
}
