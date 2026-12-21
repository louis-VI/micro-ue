import { describe, expect, it } from 'vitest';
import { Camera } from '../src/game/camera';

describe('Camera', () => {
  it('clamps to both world edges and follows with look ahead', () => {
    const camera = new Camera(960, 540);
    camera.snapTo({ x: 20, y: 300 }, { x: 1, y: 0 }, { width: 4000, height: 576 });
    expect(camera.x).toBe(0);
    camera.snapTo({ x: 3900, y: 300 }, { x: 1, y: 0 }, { width: 4000, height: 576 });
    expect(camera.x).toBe(3040);
    expect(camera.y).toBe(36);
  });

  it('centers worlds smaller than the viewport without negative origins', () => {
    const camera = new Camera(960, 540);
    camera.snapTo({ x: 100, y: 100 }, { x: 0, y: 0 }, { width: 500, height: 400 });
    expect(camera.x).toBe(-230);
    expect(camera.y).toBe(-70);
  });
});
