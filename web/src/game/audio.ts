import type { Snapshot } from '../engine/types';
export class GameAudio {
  private context?: AudioContext; private musicTimer?: number; private step=0; muted=false;
  private ensure(){this.context??=new AudioContext();if(this.context.state==='suspended')void this.context.resume();return this.context;}
  tone(freq:number,duration=.06,type:OscillatorType='square',volume=.035){if(this.muted)return;const c=this.ensure(),o=c.createOscillator(),g=c.createGain();o.type=type;o.frequency.setValueAtTime(freq,c.currentTime);o.frequency.exponentialRampToValueAtTime(Math.max(40,freq*.65),c.currentTime+duration);g.gain.setValueAtTime(volume,c.currentTime);g.gain.exponentialRampToValueAtTime(.0001,c.currentTime+duration);o.connect(g).connect(c.destination);o.start();o.stop(c.currentTime+duration);}
  consume(snapshot:Snapshot){for(const e of snapshot.events){if(e.kind==='shot')this.tone(snapshot.player.weapon==='spread'?180:260,.045,'sawtooth',.025);if(e.kind==='hit')this.tone(100,.04);if(e.kind==='explosion')this.tone(65,.2,'sawtooth',.06);if(e.kind==='pickup'||e.kind==='checkpoint'){this.tone(660,.12);setTimeout(()=>this.tone(880,.14),90)}if(e.kind==='victory'){[523,659,784,1046].forEach((f,i)=>setTimeout(()=>this.tone(f,.25,'triangle',.05),i*140))}}}
  startMusic(){if(this.musicTimer)return;const bass=[55,55,65.4,55,73.4,65.4,49,55];this.musicTimer=window.setInterval(()=>{if(!this.muted){this.tone(bass[this.step%bass.length],.16,'triangle',.025);if(this.step%2===0)this.tone(110,.035,'square',.009);this.step++;}},240)}
  stop(){if(this.musicTimer)clearInterval(this.musicTimer);this.musicTimer=undefined;}
}
