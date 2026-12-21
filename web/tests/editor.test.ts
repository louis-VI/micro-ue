import { describe, expect, it } from 'vitest';
import { EditorStore } from '../src/editor/state';
import type { Scene } from '../src/engine/types';
const scene: Scene = { name: 'Test', tile_map: { width: 3, height: 2, tile_size: 32, tiles: ['empty','empty','empty','empty','empty','empty'] }, entities: [{ id: 1, kind: 'player', position: {x:0,y:0}, size:{x:24,y:44} }] };
describe('editor commands', () => {
 it('paints tiles without mutating the previous scene', () => { const store = new EditorStore(scene); const before = JSON.stringify(scene); store.paint(1, 1, 'solid'); expect(store.scene.tile_map.tiles[4]).toBe('solid'); expect(JSON.stringify(scene)).toBe(before); expect(() => store.paint(99, 1, 'solid')).toThrow(/outside/); });
 it('adds duplicates and deletes with valid selection', () => { const store = new EditorStore(scene); const id = store.addEntity('soldier', {x:64,y:32}); expect(id).toBe(2); store.select(id); store.duplicateSelected(); expect(store.scene.entities).toHaveLength(3); expect(store.selectedId).toBe(3); store.deleteSelected(); expect(store.scene.entities).toHaveLength(2); store.deleteSelected(); expect(store.selectedId).toBe(1); store.deleteSelected(); expect(store.scene.entities).toHaveLength(1); });
 it('supports undo and redo', () => { const store = new EditorStore(scene); store.paint(0,0,'hazard'); store.undo(); expect(store.scene.tile_map.tiles[0]).toBe('empty'); store.redo(); expect(store.scene.tile_map.tiles[0]).toBe('hazard'); });
});
