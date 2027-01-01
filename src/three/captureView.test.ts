import { describe, expect, it } from "vitest";
import { contentBounds } from "./captureView";

describe("contentBounds", () => {
  it("umschließt nur sichtbare Pixel", () => {
    const data = new Uint8ClampedArray(5 * 4 * 4);
    for (const [x, y] of [[1, 1], [3, 2]]) data[(y * 5 + x) * 4 + 3] = 255;
    expect(contentBounds(data, 5, 4)).toEqual({ x: 1, y: 1, width: 3, height: 2 });
  });
  it("liefert nichts bei leerem Bild", () => {
    expect(contentBounds(new Uint8ClampedArray(16), 2, 2)).toBeNull();
  });
});
