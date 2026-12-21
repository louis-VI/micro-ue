use micro_ue_engine::steel_breakout_level;
use micro_ue_wasm::MicroGame;

fn input(right: bool) -> &'static str {
    if right {
        r#"{"left":false,"right":true,"up":false,"down":false,"jump":false,"fire":true,"pause":false}"#
    } else {
        r#"{"left":false,"right":false,"up":false,"down":false,"jump":false,"fire":false,"pause":false}"#
    }
}

#[test]
fn adapter_loads_ticks_and_returns_snapshots() {
    let scene = serde_json::to_string(&steel_breakout_level()).unwrap();
    let mut game = MicroGame::new(&scene).unwrap();
    let snapshot = game.tick(input(true)).unwrap();
    let value: serde_json::Value = serde_json::from_str(&snapshot).unwrap();
    assert_eq!(value["tick"], 1);
    assert!(value["player"]["position"]["x"].as_f64().unwrap() > 96.0);
    assert!(value["entities"].is_array());
    assert!(game.scene_json().unwrap().contains("Steel Breakout"));
}

#[test]
fn adapter_rejects_invalid_scene_and_input_json() {
    assert!(MicroGame::new("{}").is_err());
    let scene = serde_json::to_string(&steel_breakout_level()).unwrap();
    let mut game = MicroGame::new(&scene).unwrap();
    assert!(game.tick("{").is_err());
    assert_eq!(game.snapshot_json().unwrap(), game.snapshot_json().unwrap());
}

#[test]
fn reset_restores_initial_simulation_state() {
    let scene = serde_json::to_string(&steel_breakout_level()).unwrap();
    let mut game = MicroGame::new(&scene).unwrap();
    game.tick(input(true)).unwrap();
    game.reset();
    let value: serde_json::Value = serde_json::from_str(&game.snapshot_json().unwrap()).unwrap();
    assert_eq!(value["tick"], 0);
    assert_eq!(value["player"]["position"]["x"], 96.0);
    game.tick(input(false)).unwrap();
}
