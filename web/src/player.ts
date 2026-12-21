import { loadEngine, defaultScene } from './engine/loader';
import type { Scene } from './engine/types';
import { Renderer } from './game/renderer';
import { GameRuntime } from './game/runtime';
import { GameAudio } from './game/audio';
async function start(){const canvas=document.querySelector<HTMLCanvasElement>('#game')!,renderer=new Renderer(canvas),audio=new GameAudio();const embedded=document.querySelector('#micro-ue-scene');const scene:Scene=embedded?JSON.parse(embedded.textContent!):await defaultScene();const wasm=await loadEngine();let runtime:GameRuntime;runtime=new GameRuntime(new wasm.MicroGame(JSON.stringify(scene)),scene,s=>renderer.render(scene,s,{time:performance.now()/1000}),audio);runtime.attach();runtime.start();audio.startMusic();document.querySelector('#boot')!.remove();document.querySelector('#sound')!.addEventListener('click',e=>{audio.muted=!audio.muted;(e.target as HTMLButtonElement).textContent=audio.muted?'SOUND OFF':'SOUND ON'});window.addEventListener('beforeunload',()=>runtime.destroy());}
start().catch(e=>{document.querySelector('#boot')!.textContent=`MISSION LOAD FAILED: ${e}`});
