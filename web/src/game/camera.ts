import type { Vec2 } from '../engine/types';
export class Camera {
  x = 0; y = 0;
  constructor(public width: number, public height: number) {}
  snapTo(target: Vec2, velocity: Vec2, world: { width: number; height: number }) {
    const desiredX = target.x - this.width * 0.38 + velocity.x * 0.3;
    const desiredY = target.y - this.height * 0.35;
    this.x = world.width <= this.width ? (world.width - this.width) / 2 : Math.max(0, Math.min(world.width - this.width, desiredX));
    this.y = world.height <= this.height ? (world.height - this.height) / 2 : Math.max(0, Math.min(world.height - this.height, desiredY));
  }
}

