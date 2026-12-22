import { strToU8, zipSync } from 'fflate';
export function injectScene(html: string, scene: unknown): string {
  const json=JSON.stringify(scene).replace(/</g,'\\u003c').replace(/>/g,'\\u003e').replace(/&/g,'\\u0026');
  return html.replace('</body>',`<script id="micro-ue-scene" type="application/json">${json}</script></body>`);
}
interface ManifestChunk {file:string;imports?:string[];css?:string[]}
export async function exportStaticGame(scene: unknown, notify:(message:string)=>void):Promise<Blob>{
  notify('正在收集独立运行资源…');
  const base=new URL(import.meta.env.BASE_URL,window.location.href);
  const manifestResponse=await fetch(new URL('.vite/manifest.json',base));
  if(!manifestResponse.ok)throw new Error('未找到构建清单。请先运行 npm run build，再通过构建版本导出。');
  const manifest=await manifestResponse.json() as Record<string,ManifestChunk>;
  const entry=manifest['player.html'];if(!entry)throw new Error('构建清单缺少 player.html');
  const files=new Map<string,Uint8Array>();const paths=new Set<string>(['player.html',entry.file,'favicon.svg','wasm/micro_ue_wasm.js','wasm/micro_ue_wasm_bg.wasm']);
  for(const chunk of Object.values(manifest)){for(const css of chunk.css??[])paths.add(css);}
  for(const imported of entry.imports??[])paths.add(manifest[imported].file);
  for(const path of paths){const response=await fetch(new URL(path,base));if(!response.ok)throw new Error(`导出资源读取失败: ${path}`);files.set(path,new Uint8Array(await response.arrayBuffer()));}
  const html=new TextDecoder().decode(files.get('player.html'));files.set('player.html',strToU8(injectScene(html,scene)));
  files.set('index.html',files.get('player.html')!);files.set('README.txt',strToU8('STEEL BREAKOUT / Micro UE\nServe this folder over HTTP and open index.html.\nControls: WASD / arrows, Space jump, J fire, Esc pause.\n'));
  notify('正在压缩 ZIP…');return new Blob([zipSync(Object.fromEntries(files),{level:6}).buffer as ArrayBuffer],{type:'application/zip'});
}
