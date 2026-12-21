import type { InputFrame } from '../engine/types';
export type InputState = InputFrame & { keys: Record<string, boolean> };
export function createInput(): InputState { return { left: false, right: false, up: false, down: false, jump: false, fire: false, pause: false, keys: {} }; }
const groups: Record<string, (keyof InputFrame)[]> = {
  ArrowLeft: ['left'], KeyA: ['left'], ArrowRight: ['right'], KeyD: ['right'], ArrowUp: ['up'], KeyW: ['up'], ArrowDown: ['down'], KeyS: ['down'], Space: ['jump'], KeyJ: ['fire'], KeyK: ['fire'], Escape: ['pause'], KeyP: ['pause'],
};
export function mapKey(input: InputState, code: string, pressed: boolean): InputState {
  const next = { ...input, keys: { ...input.keys, [code]: pressed } };
  for (const field of ['left','right','up','down','jump','fire','pause'] as const) next[field] = Object.entries(groups).some(([key, mapped]) => mapped.includes(field) && next.keys[key]);
  return next;
}
export function inputFrame(input: InputState): InputFrame { return {left:input.left,right:input.right,up:input.up,down:input.down,jump:input.jump,fire:input.fire,pause:input.pause}; }
