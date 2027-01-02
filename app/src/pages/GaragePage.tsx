// The garage (GaragePage.cpp): every car seen so far, each with its file:
// checks with their score trend, service plan, trips, fuel log and a note.
// The rules live in state/garage.ts (Garage.cpp); this page only shows them.
import { carValue } from "../state/carAccess";
import { lazy, useEffect, useMemo, useState } from "react";
import { call } from "../api";
import { confirm } from "../components/Modal";
import { toast } from "../components/Toast";
import { Button, Card, Check, EmptyState, Note, Page, PageHeader, Tabs } from "../components/ui";
import { VehicleDiagram } from "../components/VehicleDiagram";
import { translator } from "../i18n";
import { useAppEvent } from "../lib/hooks";
import { navigate, openGarageReport, openReport } from "../shell/nav";
import { canSaveConnectedAsNewCar, cannotConfirmAutomatically, carKey, isoDate, latestOdometer, removeCar, removeDedicatedAdapter, replaceDedicatedAdapters, setDedicatedAdapter, updateCarFingerprint, useGarage } from "../state/garage";
import { useLiveValues } from "../state/liveView";
import { selectGarageCar, useSession } from "../state/session";
import { CarCard } from "./garage/CarCard";
import { ManualCarDialog, UNCONFIRMABLE_TEXT } from "./garage/dialogs";
import { FuelTab } from "./garage/FuelTab";
import { HistoryTab } from "./garage/HistoryTab";
import { loadGarageBackup } from "./garage/loadBackup";
import { LimitsTab } from "./garage/LimitsTab";
const NoteTab = lazy(() => import("./garage/NoteTab").then((m) => ({ default: m.NoteTab })));
const CalibrationTab = lazy(() => import("./garage/CalibrationTab").then((m) => ({ default: m.CalibrationTab })));
const ChainsTab = lazy(() => import("./garage/ChainsTab").then((m) => ({ default: m.ChainsTab })));
const FuelDataSettings = lazy(() => import("./garage/ChainsTab").then((m) => ({ default: m.FuelDataSettings })));
import { ScansTab } from "./garage/ScansTab";
import { ServicesTab } from "./garage/ServicesTab";
import { TripsTab } from "./garage/TripsTab";
import { cancelText, shortDate } from "./garage/shared";
import "./GaragePage.css";

const tr = translator("caruspex::GaragePage");
const td = translator("caruspex::DeleteData");
const ODOMETER = [0xa6];

// --- Page -------------------------------------------------------------------------------------------

export default function GaragePage() {
  const cars = useGarage((s) => s.cars);
  const locked = useGarage((s) => s.locked);
  const connected = useSession((s) => s.connected);
  const route = useSession((s) => s.route);
  const lastFingerprint = useSession((s) => s.lastFingerprint);
  const sessionCarId = useSession((s) => s.carId || s.vin);
  const detectedVin = useSession((s) => s.vin);
  const identity = useSession((s) => s.identity);
  const [selected, setSelected] = useState("");
  const [current, setCurrent] = useState("");
  const [tab, setTab] = useState(0);
  const [adding, setAdding] = useState(false);
  const [savingAsNew, setSavingAsNew] = useState(false);

  // The connected car is marked and picked once it is recognised and in the
  // garage (MainWindow called setCurrentVin right after Garage::touch).
  useEffect(() => {
    if (!sessionCarId) {
      setCurrent("");
      return;
    }
    setCurrent(sessionCarId);
    setSelected(sessionCarId);
  }, [sessionCarId, identity]);

  // The copy of a damaged garage file, until the notice is read.
  const [damaged, setDamaged] = useState<string | null>(null);
  useEffect(() => {
    if (!locked) void call("garage_damaged").then(setDamaged, () => undefined);
  }, [locked]);
  const damagedRead = () => {
    setDamaged(null);
    void call("garage_damaged_seen").catch(() => undefined);
  };

  // Odometer of the connected car, for the service plan.
  const currentKm = useLiveValues(ODOMETER)[0] ?? -1;

  useAppEvent<string>("dev:page", (name) => {
    if (!name.startsWith("garage:")) return;
    navigate("garage");
    const index = Number.parseInt(name.slice(7), 10);
    if (index >= 0 && index <= 7) setTab(index);
  });

  // Most recently seen first.
  const sorted = useMemo(() => [...cars].sort((a, b) => (a.lastSeen > b.lastSeen ? -1 : a.lastSeen < b.lastSeen ? 1 : 0)), [cars]);
  const car = cars.find((c) => carKey(c) === selected) ?? cars[cars.length - 1];
  const selectedKey = car ? carKey(car) : "";
  const odometer = car ? (selectedKey === current && currentKm >= 0 ? currentKm : latestOdometer(selectedKey)) : -1;

  const exportGarage = async () => {
    try {
      const { serialiseGarage } = await import("../state/garageBackup");
      const path = await call("save_text_file", {
        title: tr("Garage sichern"),
        suggestedName: `caruspex-garage-${isoDate()}.json`,
        filters: [{ name: tr("Garage (*.json)"), extensions: ["json"] }],
        content: serialiseGarage(),
      });
      if (path) toast(tr("Garage gesichert: %1", path), "success");
    } catch {
      toast(tr("Sichern hat nicht geklappt."), "error");
    }
  };

  const importFile = async () => {
    let file;
    try {
      file = await call("open_text_file", { title: tr("Sicherung laden"), filters: [{ name: tr("Garage (*.json)"), extensions: ["json"] }] });
    } catch (error) {
      toast(tr("Laden hat nicht geklappt: %1", String(error)), "error");
      return;
    }
    if (!file) return;
    try {
      await loadGarageBackup(file.content);
    } catch (error) {
      toast(tr("Laden hat nicht geklappt: %1", error instanceof Error ? error.message : String(error)), "error");
    }
  };

  const remove = async () => {
    if (!car) return;
    const ok = await confirm({
      title: tr("Entfernen"),
      text: tr("Das Auto und seinen ganzen Verlauf aus der Garage entfernen? Das lässt sich nicht rückgängig machen."),
      confirm: tr("Entfernen"),
      cancel: cancelText(),
      danger: true,
    });
    if (!ok) return;
    const id = carKey(car);
    setSelected("");
    removeCar(id);
  };

  const meta: string[] = [];
  if (car) {
    if (carValue("Description", car)) meta.push(carValue("Description", car));
    meta.push(car.vin && car.vinUnit ? tr("VIN %1, gelesen aus: %2", car.vin, car.vinUnit) : car.vin ? tr("VIN %1", car.vin) : tr("Ohne Fahrgestellnummer"));
    if (cannotConfirmAutomatically(car)) meta.push(tr("wird nicht von selbst erkannt"));
    meta.push(tr("zuerst gesehen %1", shortDate(car.firstSeen)));
  }
  const isCurrent = !!car && selectedKey === current;
  const currentAdapter = connected && route?.kind && route?.device ? { kind: route.kind, device: route.device } : null;
  const isDedicatedHere =
    !!car &&
    !!currentAdapter &&
    (carValue("DedicatedAdapters", car) ?? []).some((a) => a.kind === currentAdapter.kind && a.device === currentAdapter.device);

  const linkConnected = () => {
    if (!car) return;
    if (lastFingerprint) updateCarFingerprint(selectedKey, lastFingerprint, true);
    selectGarageCar(selectedKey);
  };

  return (
    <Page>
      <PageHeader
        eyebrow={tr("Garage")}
        title={tr("Deine Fahrzeuge")}
        subtitle={tr(
          "Jedes Auto, das Caruspex einmal gesehen hat, erkannt an seiner Fahrgestellnummer. Mit allen Prüfungen und Kilometerständen. Bleibt auf diesem Gerät.",
        )}
        actions={
          <>
            <Button icon="car" onClick={() => setAdding(true)}>
              {tr("Auto anlegen")}
            </Button>
            <Button variant="ghost" icon="download" disabled={locked} onClick={() => void exportGarage()}>
              {tr("Garage sichern")}
            </Button>
            <Button variant="ghost" icon="refresh" onClick={() => void importFile()}>
              {tr("Sicherung laden")}
            </Button>
          </>
        }
      />

      {locked ? (
        <Note icon="alert" tone="var(--warn)" title={tr("Die gespeicherte Garage lässt sich gerade nicht öffnen")}>
          {tr(
            "Vielleicht hält ein anderes Programm die Datei fest, etwa eine Datensicherung. Es geht nichts verloren: Caruspex versucht es wieder und trägt dann nach, was in dieser Sitzung dazukommt.",
          )}
        </Note>
      ) : null}

      {damaged ? (
        <Note icon="alert" tone="var(--warn)" title={td("Die gespeicherte Garage war beschädigt")}>
          <p>{td("Caruspex konnte sie nicht ganz lesen. Deshalb können Autos fehlen. Hast du eine Sicherung, lade sie hier oben, dann sind die Autos wieder da.")}</p>
          <p>{td("Die alte Datei ist noch da:")}</p>
          <p className="mono small selectable ltr">{damaged}</p>
          <Button small onClick={damagedRead}>
            {td("Verstanden")}
          </Button>
        </Note>
      ) : null}

      {car ? (
        <div className="garage-columns">
          <div className="garage-list">
            {sorted.map((c) => {
              const k = carKey(c);
              return <CarCard key={k} car={c} selected={k === selectedKey} current={k === current} onClick={() => setSelected(k)} />;
            })}
          </div>

          <Card className="garage-detail">
            <div className="garage-head">
              <VehicleDiagram className="garage-picture" body={carValue("BodyStyle", car)} />
              <div className="garage-head-text">
                <h2 className="page-title selectable">{carValue("Name", car) || tr("Unbekanntes Fahrzeug")}</h2>
                <div className="subtle selectable">{meta.join(" · ")}</div>
                <div className="row wrap-row garage-actions">
                  {connected && !isCurrent && !sessionCarId ? (
                    <Button variant="primary" icon="plug" onClick={linkConnected}>
                      {tr("Verbundenes Auto zuordnen")}
                    </Button>
                  ) : null}
                  <Button icon="file" disabled={!isCurrent} title={isCurrent ? undefined : tr("Der Bericht braucht das verbundene Auto.")} onClick={openReport}>
                    {tr("Prüfbericht")}
                  </Button>
                  <Button
                    icon="printer"
                    title={tr("Prüfungen, Wartung, Fahrten und Tankbuch, auch ohne verbundenes Auto")}
                    onClick={() => openGarageReport(selectedKey)}
                  >
                    {tr("Akte als PDF")}
                  </Button>
                  <Button variant="ghost" icon="trash" title={tr("Aus der Garage entfernen")} onClick={() => void remove()}>
                    {tr("Entfernen")}
                  </Button>
                </div>
                {currentAdapter ? (
                  <div className="garage-actions">
                    <Check
                      checked={isDedicatedHere}
                      onChange={(on) =>
                        on ? setDedicatedAdapter(selectedKey, currentAdapter) : removeDedicatedAdapter(selectedKey, currentAdapter)
                      }
                    >
                      {tr("Fester Adapter für dieses Fahrzeug")}
                    </Check>
                  </div>
                ) : null}
                {canSaveConnectedAsNewCar(connected, isCurrent, detectedVin) ? (
                  <div className="garage-actions">
                    <Button small icon="car" onClick={() => setSavingAsNew(true)}>
                      {tr("Nicht dieses Fahrzeug: als neues Auto speichern")}
                    </Button>
                  </div>
                ) : null}
                {cannotConfirmAutomatically(car) ? (
                  <Note icon="alert" tone="var(--warn)">
                    {tr(UNCONFIRMABLE_TEXT)}
                  </Note>
                ) : null}
                {currentAdapter &&
                (carValue("DedicatedAdapters", car) ?? []).length > 0 &&
                !isDedicatedHere ? (
                  <div className="garage-actions">
                    <Button small icon="refresh" onClick={() => replaceDedicatedAdapters(selectedKey, currentAdapter)}>
                      {tr("Festen Adapter durch den verbundenen Adapter ersetzen")}
                    </Button>
                  </div>
                ) : null}
                {(carValue("DedicatedAdapters", car) ?? []).length > 0 ? (
                  <div className="row wrap-row small subtle garage-actions">
                    <span>{tr("Feste Adapter")}:</span>
                    {(carValue("DedicatedAdapters", car) ?? []).map((a) => (
                      <Button
                        key={a.kind + ":" + a.device}
                        small
                        variant="ghost"
                        icon="x"
                        title={tr("Adapter-Zuordnung entfernen")}
                        onClick={() => removeDedicatedAdapter(selectedKey, a)}
                      >
                        {a.kind}:{a.device}
                      </Button>
                    ))}
                  </div>
                ) : null}
              </div>
            </div>

            <Tabs
              value={tab}
              onChange={setTab}
              tabs={[
                { value: 0, label: tr("Verlauf") },
                { value: 1, label: tr("Wartung") },
                { value: 2, label: tr("Fahrten") },
                { value: 3, label: tr("Tankbuch") },
                { value: 5, label: tr("Suchläufe") },
                { value: 6, label: tr("Bauteilprüfungen") },
                { value: 4, label: tr("Notiz") },
                { value: 7, label: tr("Kalibrierung") },
                { value: 8, label: tr("Ersatzwert-Ketten") },
              ]}
            />
            {tab === 0 ? <HistoryTab car={car} /> : null}
            {tab === 1 ? <ServicesTab car={car} odometer={odometer} /> : null}
            {tab === 2 ? <TripsTab car={car} /> : null}
            {tab === 3 ? <FuelTab car={car} odometer={odometer} /> : null}
            {tab === 4 ? <NoteTab key={selectedKey} car={car} /> : null}
            {tab === 5 ? <ScansTab key={selectedKey} car={car} /> : null}
            {tab === 6 ? <LimitsTab car={car} /> : null}
            {tab === 7 ? <CalibrationTab key={selectedKey} car={car} /> : null}
            {tab === 8 ? (
              <>
                <ChainsTab car={car} />
                <FuelDataSettings car={car} />
              </>
            ) : null}
          </Card>
        </div>
      ) : (
        <Card className="garage-empty">
          <EmptyState icon="garage" title={tr("Die Garage ist noch leer")}>
            <div className="subtle garage-empty-text">
              {tr(
                "Sobald ein Auto verbunden ist, erscheint es hier. Fahrzeuge ohne Fahrgestellnummer kannst du auch von Hand anlegen.",
              )}
            </div>
            <Button variant="primary" icon="car" onClick={() => setAdding(true)}>
              {tr("Auto ohne Fahrgestellnummer anlegen")}
            </Button>
          </EmptyState>
        </Card>
      )}
      {adding ? (
        <ManualCarDialog
          onClose={() => setAdding(false)}
          onCreated={(id) => {
            setSelected(id);
            setAdding(false);
          }}
        />
      ) : null}
      {savingAsNew ? (
        <ManualCarDialog
          fingerprint={lastFingerprint ?? undefined}
          onClose={() => setSavingAsNew(false)}
          onCreated={(id) => {
            // The new car becomes the car of this connection, so later checks
            // and sessions are stored under it.
            selectGarageCar(id);
            setSelected(id);
            setSavingAsNew(false);
          }}
        />
      ) : null}
    </Page>
  );
}
