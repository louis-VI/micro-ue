import type { PlayerState } from '../engine/types';
export function playerAnimation(player: Pick<PlayerState, 'grounded' | 'crouching' | 'velocity'>): 'idle' | 'run' | 'jump' | 'crouch' {
  if (player.crouching) return 'crouch';
  if (!player.grounded) return 'jump';
  if (Math.abs(player.velocity.x) > 5) return 'run';
  return 'idle';
}
