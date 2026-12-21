import { describe, expect, it } from 'vitest';
import { createInput, mapKey } from '../src/game/input';

describe('keyboard input', () => {
  it('supports arrows and WASD without stuck opposite keys', () => {
    let input = createInput();
    input = mapKey(input, 'KeyD', true);
    input = mapKey(input, 'KeyA', true);
    expect(input.left).toBe(true);
    expect(input.right).toBe(true);
    input = mapKey(input, 'KeyD', false);
    expect(input.right).toBe(false);
    expect(input.left).toBe(true);
  });

  it('maps jump fire aim and pause controls', () => {
    let input = createInput();
    for (const code of ['Space', 'KeyJ', 'KeyW', 'ArrowDown', 'Escape']) input = mapKey(input, code, true);
    expect(input).toMatchObject({ jump: true, fire: true, up: true, down: true, pause: true });
  });
});
