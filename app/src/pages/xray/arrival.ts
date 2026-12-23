// What the X-ray view looks at when a car has just been put into a new
// scene: the zone another page asked for, else where one looked before the
// scene was given back, else the whole car. A zone can be asked for long
// before there is a scene, so the wish waits here.
import type { CarZone } from "../../api";
import { zoneAnchor, type CarLayout } from "../../xray/layout";
import type { XrayScene, XrayView } from "../../xray/scene";

type Camera = Pick<XrayScene, "flyTo" | "lookFrom">;

export class Arrival {
  private zone: CarZone | null = null;

  want(zone: CarZone): void {
    this.zone = zone;
  }

  // The page was left before anything could be shown.
  forget(): void {
    this.zone = null;
  }

  // Only once the car stands in the scene: putting it there sets the camera.
  look(scene: Camera, layout: CarLayout, before?: XrayView): void {
    if (this.zone !== null) {
      scene.flyTo(zoneAnchor(layout, this.zone));
      this.zone = null;
    } else if (before) scene.lookFrom(before);
  }
}
