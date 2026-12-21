import type { InputFrame, MicroGame, Scene, Snapshot } from '../engine/types';
import { createInput, inputFrame, mapKey, type InputState } from './input';
export class GameRuntime {
  input:InputState=createInput();snapshot:Snapshot;running=false;private frame=0;private previous=0;private accumulator=0;private abort=new AbortController();
  constructor(public game:MicroGame,public scene:Scene,private onFrame:(snapshot:Snapshot)=>void,private audio?:{consume(s:Snapshot):void}){this.snapshot=JSON.parse(game.snapshot_json())as Snapshot;}
  attach(target:Window=window){const opts={signal:this.abort.signal};target.addEventListener('keydown',e=>{if((e.target as HTMLElement)?.matches('input,textarea,select'))return;if(['Space','ArrowUp','ArrowDown','ArrowLeft','ArrowRight'].includes(e.code))e.preventDefault();this.input=mapKey(this.input,e.code,true);if(e.code==='KeyR')this.reset();},opts);target.addEventListener('keyup',e=>{this.input=mapKey(this.input,e.code,false)},opts);target.addEventListener('blur',()=>{this.input=createInput()},opts);}
  start(){if(this.running)return;this.running=true;this.previous=performance.now();this.frame=requestAnimationFrame(this.loop)}
  stop(){this.running=false;cancelAnimationFrame(this.frame)}
  private loop=(now:number)=>{if(!this.running)return;this.accumulator+=Math.min(100,now-this.previous);this.previous=now;let steps=0;while(this.accumulator>=1000/60&&steps<6){this.step(inputFrame(this.input));this.accumulator-=1000/60;steps++;}this.onFrame(this.snapshot);this.frame=requestAnimationFrame(this.loop)};
  step(input:InputFrame){this.snapshot=JSON.parse(this.game.tick(JSON.stringify(input)))as Snapshot;this.audio?.consume(this.snapshot);}
  togglePause(){const empty={left:false,right:false,up:false,down:false,jump:false,fire:false};this.step({...empty,pause:true});this.step({...empty,pause:false});this.onFrame(this.snapshot)}  reset(){this.game.reset();this.snapshot=JSON.parse(this.game.snapshot_json())as Snapshot;this.input=createInput();this.accumulator=0;this.onFrame(this.snapshot)}
  destroy(){this.stop();this.abort.abort();this.game.free()}
}

