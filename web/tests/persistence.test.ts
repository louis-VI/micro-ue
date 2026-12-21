import { describe, expect, it } from 'vitest';
import { parseScene, sceneStorage } from '../src/editor/persistence';
const valid: import('../src/engine/types').Scene = { name:'X', tile_map:{width:1,height:1,tile_size:32,tiles:['solid']}, entities:[{id:1,kind:'player',position:{x:0,y:0},size:{x:24,y:44}}] };
describe('persistence',()=>{
 it('rejects malformed and structurally invalid imports',()=>{ expect(()=>parseScene('{')).toThrow(/JSON/); expect(()=>parseScene('{"name":"missing"}')).toThrow(/scene/i); });
 it('round trips a valid scene through storage',()=>{ const values = new Map<string,string>(); const storage = { getItem:(k:string)=>values.get(k)??null,setItem:(k:string,v:string)=>values.set(k,v) }; sceneStorage(storage).save(valid); expect(sceneStorage(storage).load()).toEqual(valid); });
});

