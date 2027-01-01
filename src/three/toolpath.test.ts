import { Box3, Vector3 } from "three";
import { describe, expect, it } from "vitest";
import { normalize } from "./loaders";
import { toolpathObject } from "./toolpath";

describe("toolpathObject", () => {
  it("wird eingepasst und steht auf dem Druckbett", () => {
    const lines = toolpathObject(new Float32Array([100, 100, 5, 120, 100, 5, 120, 100, 15, 120, 140, 15]).buffer);
    const model = normalize(lines);
    const size = new Box3().setFromObject(model.object).getSize(new Vector3());
    expect(size.toArray().map(Math.round)).toEqual([20, 10, 40]);
    expect(model.center.y).toBeCloseTo(5);
    expect(model.triangles).toBe(0);
  });
});
