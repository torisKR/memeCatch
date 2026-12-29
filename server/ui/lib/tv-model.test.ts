import { Mesh, Scene, Texture } from "three";
import { describe, expect, it } from "vitest";
import { buildTelevision, curvedScreen } from "./tv-model";

describe("the receiver", () => {
  it("bows the glass while keeping the whole CRT texture inside the rounded bezel", () => {
    const shape = curvedScreen(2.89, 2.035, 0.355);
    const { position, uv, normal } = shape.attributes;
    let highest = 0, lowest = Infinity, furthest = 0, error = 0;
    for (let i = 0; i < position.count; i++) {
      const x = position.getX(i), y = position.getY(i), z = position.getZ(i);
      const u = uv.getX(i), v = uv.getY(i);
      highest = Math.max(highest, z);
      lowest = Math.min(lowest, z);
      const dx = Math.max(0, Math.abs(x) - 2.89 / 2 + 0.355);
      const dy = Math.max(0, Math.abs(y) - 2.035 / 2 + 0.355);
      furthest = Math.max(furthest, Math.hypot(dx, dy));
      error = Math.max(error, -u, u - 1, -v, v - 1, Math.abs(x / 2.89 + 0.5 - u), Math.abs(y / 2.035 + 0.5 - v));
    }
    expect(highest).toBeCloseTo(0.133, 4);
    expect(lowest).toBeCloseTo(0, 5);
    expect(furthest).toBeCloseTo(0.355, 5);
    expect(error).toBeLessThan(1e-6);
    expect(normal.array.every(Number.isFinite)).toBe(true);
    shape.dispose();
  });

  it("moves the knobs independently and reuses the channel texture", () => {
    const scene = new Scene();
    const picture = new Texture();
    const { cabinet, dials, props } = buildTelevision(scene, picture);
    const screen = cabinet.getObjectByName("screen") as Mesh;
    expect(screen.material).toHaveProperty("map", picture);
    expect(dials[0].parent?.name).toBe("tuner");
    expect(dials[1].parent?.name).toBe("volume");
    dials[0].rotation.z += 0.45;
    expect(dials[1].rotation.z).toBe(0);
    const laugh = props.getObjectByName("LOL")!;
    expect(laugh.children).toHaveLength(3);
    expect((laugh.children[1] as Mesh).geometry.attributes.position.array.every(Number.isFinite)).toBe(true);
    expect(props.parent).toBe(scene);
    expect(cabinet.parent).toBe(scene);
    scene.traverse((node) => {
      if (node instanceof Mesh) {
        node.geometry.dispose();
        for (const mat of [node.material].flat()) mat.dispose();
      }
    });
    picture.dispose();
  });
});
