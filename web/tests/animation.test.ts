import { describe, expect, it } from 'vitest';
import { playerAnimation } from '../src/game/animation';

const player = { grounded: true, crouching: false, velocity: { x: 0, y: 0 } };

describe('player animation state', () => {
  it('prioritizes crouch then air then run', () => {
    expect(playerAnimation({ ...player, crouching: true })).toBe('crouch');
    expect(playerAnimation({ ...player, grounded: false })).toBe('jump');
    expect(playerAnimation({ ...player, velocity: { x: 100, y: 0 } })).toBe('run');
    expect(playerAnimation(player)).toBe('idle');
  });
});
