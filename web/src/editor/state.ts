import type { EntityKind, Scene, Vec2 } from '../engine/types';
import { cloneScene } from '../engine/loader';
export type Tool = 'select' | 'paint' | 'erase' | 'place';
export class EditorStore {
  scene: Scene; selectedId: number; tool: Tool = 'select'; tile: 'solid' | 'one_way' | 'hazard' = 'solid'; entityKind: EntityKind = 'soldier';
  private past: Scene[] = []; private future: Scene[] = [];
  constructor(scene: Scene) { this.scene = cloneScene(scene); this.selectedId = this.scene.entities.find(e => e.kind === 'player')?.id ?? this.scene.entities[0]?.id ?? 0; }
  get selected() { return this.scene.entities.find(e => e.id === this.selectedId); }
  private commit(next: Scene) { this.past.push(this.scene); if (this.past.length > 50) this.past.shift(); this.scene = next; this.future = []; }
  select(id: number) { if (this.scene.entities.some(e => e.id === id)) this.selectedId = id; }
  paint(x: number, y: number, tile: 'solid' | 'one_way' | 'hazard' | 'empty') {
    const map = this.scene.tile_map;
    if (!Number.isInteger(x) || !Number.isInteger(y) || x < 0 || y < 0 || x >= map.width || y >= map.height) throw new Error('Tile is outside the map');
    const index = y * map.width + x; if (map.tiles[index] === tile) return;
    const next = cloneScene(this.scene); next.tile_map.tiles[index] = tile; this.commit(next);
  }
  addEntity(kind: EntityKind, position: Vec2): number {
    const id = Math.max(0, ...this.scene.entities.map(e => e.id)) + 1;
    const sizes: Record<EntityKind, Vec2> = { player:{x:26,y:46},soldier:{x:30,y:44},turret:{x:38,y:34},drone:{x:38,y:28},spread_pickup:{x:26,y:26},health_pickup:{x:26,y:26},checkpoint:{x:32,y:76},boss:{x:96,y:112} };
    const next = cloneScene(this.scene); next.entities.push({ id, kind, position:{...position}, size:{...sizes[kind]} }); this.commit(next); this.selectedId = id; return id;
  }
  duplicateSelected() { const entity = this.selected; if (!entity || entity.kind === 'player') return; const id = this.addEntity(entity.kind, {x:entity.position.x+32,y:entity.position.y}); const next = cloneScene(this.scene); next.entities[next.entities.length-1].size = {...entity.size}; this.scene = next; this.selectedId = id; }
  deleteSelected() { const entity = this.selected; if (!entity || entity.kind === 'player') return; const next = cloneScene(this.scene); next.entities = next.entities.filter(e => e.id !== this.selectedId); this.commit(next); this.selectedId = next.entities[next.entities.length-1]?.id ?? 0; }
  updateSelected(patch: { name?: string; x?: number; y?: number; width?: number; height?: number; kind?: EntityKind }) {
    if (patch.name !== undefined) { const next=cloneScene(this.scene); next.name=patch.name; this.commit(next); return; }
    const entity=this.selected; if(!entity) return; const next=cloneScene(this.scene); const target=next.entities.find(e=>e.id===this.selectedId)!;
    if(patch.x!==undefined && Number.isFinite(patch.x)) target.position.x=patch.x; if(patch.y!==undefined && Number.isFinite(patch.y)) target.position.y=patch.y;
    if(patch.width!==undefined && Number.isFinite(patch.width) && patch.width>0) target.size.x=patch.width; if(patch.height!==undefined && Number.isFinite(patch.height) && patch.height>0) target.size.y=patch.height;
    if(patch.kind && entity.kind!=='player') target.kind=patch.kind; this.commit(next);
  }
  undo() { const previous=this.past.pop(); if(!previous)return; this.future.push(this.scene); this.scene=previous; this.ensureSelection(); }
  redo() { const next=this.future.pop(); if(!next)return; this.past.push(this.scene); this.scene=next; this.ensureSelection(); }
  replace(scene:Scene) { this.commit(cloneScene(scene)); this.ensureSelection(); }
  private ensureSelection(){if(!this.selected)this.selectedId=this.scene.entities.find(e=>e.kind==='player')?.id??this.scene.entities[0]?.id??0;}
}

