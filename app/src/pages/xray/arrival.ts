// What the X-ray view looks at when a car has just been put into a new
// scene: the zone another page asked for, else where one looked before the
// scene was given back, else the whole car. A zone can be asked for long
// before there is a scene, so the wish waits here.
import type { CarZone, FaultPart } from "../../api";
import { partTarget } from "../../xray/faultParts";
import { zoneAnchor, type CarLayout } from "../../xray/layout";
import type { XrayScene, XrayView } from "../../xray/scene";

type Camera = Pick<XrayScene, "flyTo" | "lookFrom">;

// Where a fault sits: its zone and, where it is known, the part.
export interface FaultPlace {
  zone: CarZone;
  part?: FaultPart | null;
  brand?: string;
}

export class Arrival {
  private place: FaultPlace | null = null;

  want(place: FaultPlace): void {
    this.place = place;
  }

  // The page was left before anything could be shown.
  forget(): void {
    this.place = null;
  }

  // Only once the car stands in the scene: putting it there sets the camera.
  look(scene: Camera, layout: CarLayout, before?: XrayView): void {
    if (this.place !== null) {
      const { zone, part, brand } = this.place;
      scene.flyTo((part && partTarget(layout, part, brand)?.anchor) ?? zoneAnchor(layout, zone));
      this.place = null;
    } else if (before) scene.lookFrom(before);
  }
}
