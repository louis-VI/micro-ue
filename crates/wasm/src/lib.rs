use micro_ue_engine::{steel_breakout_level, InputFrame, Scene, World};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct MicroGame {
    world: World,
}

#[wasm_bindgen]
impl MicroGame {
    #[wasm_bindgen(constructor)]
    pub fn new(scene_json: &str) -> Result<MicroGame, String> {
        let scene: Scene = serde_json::from_str(scene_json)
            .map_err(|error| format!("Invalid scene JSON: {error}"))?;
        let world = World::from_scene(scene).map_err(|errors| errors.join("\n"))?;
        Ok(Self { world })
    }

    pub fn tick(&mut self, input_json: &str) -> Result<String, String> {
        let input: InputFrame = serde_json::from_str(input_json)
            .map_err(|error| format!("Invalid input JSON: {error}"))?;
        self.world.tick(input);
        self.snapshot_json()
    }

    pub fn snapshot_json(&self) -> Result<String, String> {
        serde_json::to_string(&self.world.snapshot()).map_err(|error| error.to_string())
    }

    pub fn scene_json(&self) -> Result<String, String> {
        serde_json::to_string(self.world.scene()).map_err(|error| error.to_string())
    }

    pub fn reset(&mut self) {
        self.world.reset();
    }
}

#[wasm_bindgen]
pub fn default_scene() -> Result<String, String> {
    serde_json::to_string(&steel_breakout_level()).map_err(|error| error.to_string())
}

#[wasm_bindgen]
pub fn validate_scene(scene_json: &str) -> Result<String, String> {
    let scene: Scene =
        serde_json::from_str(scene_json).map_err(|error| format!("Invalid scene JSON: {error}"))?;
    scene.validate().map_err(|errors| errors.join("\n"))?;
    serde_json::to_string(&scene).map_err(|error| error.to_string())
}
