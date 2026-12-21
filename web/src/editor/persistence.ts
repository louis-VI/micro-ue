import type { EntityKind, Scene, Tile } from '../engine/types';
const kinds = new Set<EntityKind>(['player','soldier','turret','drone','spread_pickup','health_pickup','checkpoint','boss']);
const tiles = new Set<Tile>(['empty','solid','one_way','hazard']);
const key = 'micro-ue.scene.v1';
export function parseScene(json: string): Scene {
  let value: unknown; try { value=JSON.parse(json); } catch(e) { throw new Error(`Invalid scene JSON: ${e instanceof Error?e.message:String(e)}`); }
  if(!value || typeof value!=='object') throw new Error('Invalid scene: expected an object');
  const scene=value as Scene; const map=scene.tile_map;
  if(typeof scene.name!=='string' || !map || !Number.isInteger(map.width) || !Number.isInteger(map.height) || map.width<1 || map.height<1 || !Number.isFinite(map.tile_size) || map.tile_size<=0 || !Array.isArray(map.tiles) || map.tiles.length!==map.width*map.height || !map.tiles.every(t=>tiles.has(t)) || !Array.isArray(scene.entities)) throw new Error('Invalid scene: malformed tile map or entities');
  const ids=new Set<number>(); let players=0;
  for(const e of scene.entities){if(!e||!Number.isInteger(e.id)||ids.has(e.id)||!kinds.has(e.kind)||!e.position||!Number.isFinite(e.position.x)||!Number.isFinite(e.position.y)||!e.size||!Number.isFinite(e.size.x)||!Number.isFinite(e.size.y)||e.size.x<=0||e.size.y<=0)throw new Error('Invalid scene: malformed entity');ids.add(e.id);if(e.kind==='player')players++;}
  if(players!==1)throw new Error('Invalid scene: exactly one player is required'); return JSON.parse(JSON.stringify(scene)) as Scene;
}
interface StorageLike {getItem(key:string):string|null;setItem(key:string,value:string):void}
export function sceneStorage(storage:StorageLike){return{save(scene:Scene){storage.setItem(key,JSON.stringify(scene));},load():Scene|null{const value=storage.getItem(key);return value?parseScene(value):null;}};}
