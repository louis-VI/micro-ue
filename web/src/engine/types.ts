export interface Vec2 { x: number; y: number }
export type Tile = 'empty' | 'solid' | 'one_way' | 'hazard';
export type EntityKind = 'player' | 'soldier' | 'turret' | 'drone' | 'spread_pickup' | 'health_pickup' | 'checkpoint' | 'boss';
export interface EntityDef { id: number; kind: EntityKind; position: Vec2; size: Vec2 }
export interface Scene { name: string; tile_map: { width: number; height: number; tile_size: number; tiles: Tile[] }; entities: EntityDef[] }
export interface PlayerState { position: Vec2; velocity: Vec2; size: Vec2; facing: number; grounded: boolean; crouching: boolean; health: number; deaths: number; weapon: 'rifle' | 'spread'; spread_ammo: number; invulnerability_ticks: number }
export interface EntityState extends EntityDef { velocity: Vec2; health: number; max_health: number; active: boolean; activated: boolean; facing: number; boss_phase: 'dormant' | 'phase_one' | 'phase_two' | 'defeated'; telegraph_ticks: number }
export interface Snapshot { tick: number; mode: 'playing' | 'paused' | 'won'; score: number; player: PlayerState; entities: EntityState[]; projectiles: { id: number; position: Vec2; velocity: Vec2; size: Vec2; owner: 'player' | 'enemy'; dead: boolean }[]; events: { kind: string; position: Vec2 }[]; world_width: number; world_height: number }
export interface InputFrame { left: boolean; right: boolean; up: boolean; down: boolean; jump: boolean; fire: boolean; pause: boolean }
export interface MicroGame { tick(input: string): string; snapshot_json(): string; scene_json(): string; reset(): void; free(): void }
export interface WasmModule { default(input?: unknown): Promise<unknown>; MicroGame: new(scene: string) => MicroGame; default_scene(): string; validate_scene(scene: string): string }
