// The owner's own 3D model in place of the drawn shell.
import { carValue } from "../../state/carAccess";
import { useEffect, useRef, useState, type RefObject } from "react";
import { call } from "../../api";
import type { VehicleGenerationInfo } from "../../api";
import { translator } from "../../i18n";
import { carKey, findCar, setXrayModel, useGarage } from "../../state/garage";
import type { CarLayout } from "../../xray/layout";
import type { XrayScene } from "../../xray/scene";
import { readModel } from "./support";

const tr = translator("caruspex::XrayPage");

export function useOwnModel({
  carId,
  shown,
  sceneRef,
  mode,
  layout,
}: {
  /** The car in the garage, or its VIN as long as it has no id yet. */
  carId: string;
  shown: VehicleGenerationInfo | null;
  sceneRef: RefObject<XrayScene | null>;
  mode: "idle" | "loading" | "3d" | "2d";
  layout: CarLayout | null;
}) {
  // Kept per car in the garage; a car that is not in the garage keeps it for
  // this session only.
  const garageCar = useGarage(() => findCar(carId) ?? null);
  const [sessionModel, setSessionModel] = useState<{ path: string; turned: boolean } | null | undefined>(undefined);
  useEffect(() => setSessionModel(undefined), [carId]);
  const storedPath = carValue("XrayModel", garageCar);
  const savedModel = storedPath ? { path: storedPath, turned: !!carValue("XrayModelTurned", garageCar) } : null;
  const ownModel = shown ? (sessionModel ?? null) : sessionModel === undefined ? savedModel : sessionModel;
  const [modelState, setModelState] = useState<{ path: string; state: "loading" | "shown" | "error"; error?: string } | null>(null);
  const loadedPath = useRef("");
  // Counts the changes of the model: a big file may be read to the end after
  // it was taken out again or another car was picked.
  const turn = useRef(0);
  useEffect(() => {
    const scene = sceneRef.current;
    // A new scene starts without the model.
    if (!scene || mode !== "3d") loadedPath.current = "";
    if (!scene || mode !== "3d" || !layout) return;
    if (loadedPath.current !== ownModel?.path) turn.current++;
    const mine = turn.current;
    if (!ownModel) {
      if (loadedPath.current) scene.clearShell();
      loadedPath.current = "";
      setModelState(null);
      return;
    }
    if (loadedPath.current === ownModel.path) {
      scene.turnShell(ownModel.turned);
      return;
    }
    loadedPath.current = ownModel.path;
    setModelState({ path: ownModel.path, state: "loading" });
    void readModel(ownModel.path)
      .then(({ data, files }) => (mine === turn.current ? scene.loadShell(data, { turned: ownModel.turned, files, wanted: () => mine === turn.current }) : null))
      .then(
        () => mine === turn.current && setModelState({ path: ownModel.path, state: "shown" }),
        (e: unknown) => {
          if (mine !== turn.current) return;
          loadedPath.current = "";
          setModelState({ path: ownModel.path, state: "error", error: e instanceof Error ? e.message : String(e) });
        },
      );
    // layout is only needed to be there; the scene re-places the model itself.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [ownModel?.path, ownModel?.turned, mode, layout !== null]);
  const keepModel = (model: { path: string; turned: boolean } | null) => {
    setSessionModel(model);
    if (garageCar && !shown) setXrayModel(carKey(garageCar), model?.path ?? "", model?.turned ?? false);
  };
  const pickModel = async () => {
    const path = await call("pick_open_path", {
      title: tr("Eigenes 3D-Modell laden"),
      filters: [{ name: tr("3D-Modell (glTF)"), extensions: ["glb", "gltf"] }],
    }).catch(() => null);
    if (path) keepModel({ path, turned: false });
  };

  return { garageCar, setSessionModel, ownModel, modelState, keepModel, pickModel };
}
