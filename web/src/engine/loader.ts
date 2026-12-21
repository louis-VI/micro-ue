import type { Scene, WasmModule } from './types';

let modulePromise: Promise<WasmModule> | undefined;
export function loadEngine(): Promise<WasmModule> {
  modulePromise ??= (async () => {
    const root = new URL(import.meta.env.BASE_URL, window.location.href);
    const moduleUrl = new URL('wasm/micro_ue_wasm.js', root).href;
    const wasm = await import(/* @vite-ignore */ moduleUrl) as WasmModule;
    await wasm.default(new URL('wasm/micro_ue_wasm_bg.wasm', root).href);
    return wasm;
  })();
  return modulePromise;
}
export async function defaultScene(): Promise<Scene> {
  return JSON.parse((await loadEngine()).default_scene()) as Scene;
}
export function cloneScene(scene: Scene): Scene { return JSON.parse(JSON.stringify(scene)) as Scene; }
