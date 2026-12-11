import { describe, expect, it } from "vitest";
import { assignPlates, buildObjectIds, platesByObject } from "./plates";

const model = `<?xml version="1.0"?>
<model xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">
  <resources/>
  <build>
    <item objectid="2" transform="1 0 0 0 1 0 0 0 1 0 0 0"/>
    <item objectid="4"/>
    <item objectid="2"/>
  </build>
</model>`;

const settings = `<?xml version="1.0"?>
<config>
  <object id="2"><metadata key="name" value="Benchy"/></object>
  <plate>
    <metadata key="plater_id" value="1"/>
    <model_instance><metadata key="object_id" value="2"/><metadata key="instance_id" value="0"/></model_instance>
  </plate>
  <plate>
    <metadata key="plater_id" value="2"/>
    <model_instance><metadata key="object_id" value="4"/></model_instance>
    <model_instance><metadata key="object_id" value="2"/><metadata key="instance_id" value="1"/></model_instance>
  </plate>
</config>`;

describe("3MF-Platten", () => {
  it("liest Build-Einträge und Platten", () => {
    expect(buildObjectIds(model)).toEqual(["2", "4", "2"]);
    const by = platesByObject(settings);
    expect(by.get("2")).toEqual([1, 2]);
    expect(by.get("4")).toEqual([2]);
  });
  it("verteilt gleiche Objekte der Reihe nach", () => {
    expect(assignPlates(buildObjectIds(model), platesByObject(settings))).toEqual([1, 2, 2]);
  });
  it("unbekannte Objekte bekommen keine Platte", () => {
    expect(assignPlates(["9"], new Map())).toEqual([null]);
  });
});
