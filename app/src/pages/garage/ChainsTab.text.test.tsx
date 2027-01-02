import { isValidElement, type ReactElement, type ReactNode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { PidInfo } from "../../api";

// The tests have no browser window, so the state and effects of the chain
// editor are kept here and the component is called directly.
const hooks = vi.hoisted(() => ({
  index: 0,
  slots: [] as { value: unknown; deps?: readonly unknown[] }[],
  effects: [] as (() => void)[],
}));

vi.mock("react", async (original) => {
  const real = await original<typeof import("react")>();
  return {
    ...real,
    useState: (initial: unknown) => {
      const i = hooks.index++;
      if (!hooks.slots[i]) hooks.slots[i] = { value: typeof initial === "function" ? (initial as () => unknown)() : initial };
      const slot = hooks.slots[i]!;
      return [
        slot.value,
        (next: unknown) => {
          slot.value = typeof next === "function" ? (next as (v: unknown) => unknown)(slot.value) : next;
        },
      ];
    },
    useMemo: (make: () => unknown) => make(),
    useEffect: (effect: () => void | (() => void), deps?: readonly unknown[]) => {
      const i = hooks.index++;
      const before = hooks.slots[i];
      if (!before || !deps || !before.deps || deps.length !== before.deps.length || deps.some((d, j) => !Object.is(d, before.deps![j]))) {
        hooks.slots[i] = { value: undefined, deps };
        hooks.effects.push(() => {
          effect();
        });
      }
    },
  };
});

vi.mock("../../api", async (original) => ({
  ...(await original<object>()),
  call: vi.fn(),
  on: () => () => undefined,
}));

vi.mock("../../state/ownValues", async (original) => {
  const real = await original<typeof import("../../state/ownValues")>();
  return { ...real, loadPackSources: async () => [], useImported: () => [] };
});

import { call } from "../../api";
import { Button, Check, Select, TextInput } from "../../components/ui";
import { createManualCar, findCar, garageStore, setOwnValues } from "../../state/garage";
import { cleanOwnValues } from "../../state/ownValues";
import { carValue } from "../../state/carAccess";
import { ChainsTab } from "./ChainsTab";

type Props = {
  children?: ReactNode;
  id?: string;
  value?: string;
  disabled?: boolean;
  onClick?: () => unknown;
  onChange?: (value: any) => unknown;
  options?: readonly { value: string; label: string }[];
  "aria-label"?: string;
};
type El = ReactElement<Props>;

const info = (pid: number, name: string, isText: boolean, sub = 0): PidInfo => ({
  key: pid + sub * 256,
  pid,
  sub,
  name,
  unit: "",
  category: 0,
  categoryName: "",
  displayMin: 0,
  displayMax: 0,
  warnLow: 0,
  warnHigh: 0,
  isText,
});

// [0103] fuel system status answers with text, [012F] and [0142] with a number.
const table = [
  info(0x03, "Kraftstoffsystem-Status", true),
  info(0x2f, "Tankfüllstand", false),
  info(0x42, "Steuerspannung", false, 0),
  info(0x42, "Weiterer Wert", true, 1),
];
const warning = "Dieser Wert ist ein Text, eine Kette braucht eine Zahl.";
const none = cleanOwnValues({});
const stage = (id: string) => ({ id, owner: "user", formula: "7", factor: 1, offset: 0, enabled: true });

let id = "";
let tree: ReactNode = null;
let failTable = false;

function render() {
  hooks.index = 0;
  tree = ChainsTab({ car: findCar(id)! });
  const effects = hooks.effects.splice(0);
  for (const effect of effects) effect();
}

async function settle() {
  for (let i = 0; i < 10; i++) await Promise.resolve();
  render();
  for (let i = 0; i < 10; i++) await Promise.resolve();
  render();
}

function collect(node: ReactNode, out: El[] = []): El[] {
  if (Array.isArray(node)) {
    for (const n of node) collect(n, out);
  } else if (isValidElement<Props>(node)) {
    out.push(node);
    collect(node.props.children, out);
  }
  return out;
}

function textOf(node: ReactNode): string {
  if (Array.isArray(node)) return node.map(textOf).join("");
  if (isValidElement<Props>(node)) return textOf(node.props.children);
  return typeof node === "string" || typeof node === "number" ? String(node) : "";
}

function find(test: (el: El) => boolean): El {
  const found = collect(tree).find(test);
  if (!found) throw new Error("Element not found");
  return found;
}

const button = (label: string) => find((el) => el.type === Button && textOf(el.props.children) === label);
const buttons = (label: string) => collect(tree).filter((el) => el.type === Button && textOf(el.props.children) === label);
const target = () => find((el) => el.type === Select && el.props.id === "chain-target");
const input = () => find((el) => el.type === TextInput && el.props["aria-label"] === "Anderer Zielwert");
const saved = () => cleanOwnValues(carValue("OwnValues", findCar(id)!)).chains;
const warnings = () => textOf(tree).split(warning).length - 1;

async function choose(value: string) {
  input().props.onChange!(value);
  render();
  button("Zielwert wählen").props.onClick!();
  await settle();
}

async function select(value: string) {
  target().props.onChange!(value);
  await settle();
}

async function addStage() {
  find((el) => el.type === TextInput && el.props.id === "chain-formula").props.onChange!("8");
  render();
  await button("Stufe hinzufügen").props.onClick!();
  await settle();
}

describe("ChainsTab text-valued standard PIDs", () => {
  beforeEach(() => {
    hooks.index = 0;
    hooks.slots = [];
    hooks.effects = [];
    failTable = false;
    garageStore.set({ cars: [], loaded: true, locked: false, fuelSearch: {} });
    id = createManualCar("Van", "");
    vi.mocked(call).mockImplementation((async (name: string) => {
      if (name === "pid_table") {
        if (failTable) throw new Error("PID table unavailable");
        return table;
      }
      return null;
    }) as typeof call);
  });

  it("chooses a text-valued standard PID such as [0103] and saves a stage on it", async () => {
    render();
    await settle();
    expect(warnings()).toBe(0);
    await choose("pid:0103");
    expect(target().props.value).toBe("pid:0103");
    expect(warnings()).toBe(0);
    await addStage();
    expect(saved()["pid:0103"]?.map((s) => s.formula)).toEqual(["8"]);

    await choose("pid:03");
    expect(target().props.value).toBe("pid:03");
    expect(warnings()).toBe(0);

    await choose("pid:0142");
    expect(target().props.value).toBe("pid:0142");
    expect(warnings()).toBe(0);
    await addStage();
    expect(saved()["pid:0142"]?.map((s) => s.formula)).toEqual(["8"]);
  });

  it("chooses a text-valued standard PID before the PID table has loaded", async () => {
    render();
    // Choose before running any further render with the loaded table.
    await choose("pid:0103");
    expect(target().props.value).toBe("pid:0103");
    expect(warnings()).toBe(0);
    await addStage();
    expect(saved()["pid:0103"]?.map((s) => s.formula)).toEqual(["8"]);
  });

  it("keeps a saved chain on a text-valued standard PID and lets the user change it", async () => {
    setOwnValues(id, { ...none, chains: { "pid:0103": [stage("a"), stage("b")] } });
    render();
    await settle();
    expect(warnings()).toBe(0);
    // The editor opens on [012F]; the saved chain is an option of the target selector.
    expect(target().props.options).toContainEqual({ value: "pid:0103", label: "Kraftstoffsystem-Status [0103]" });
    expect(saved()["pid:0103"]?.map((s) => [s.id, s.formula])).toEqual([["a", "7"], ["b", "7"]]);

    await select("pid:0103");
    expect(warnings()).toBe(0);
    expect(collect(tree).filter((el) => el.type === "strong").map((el) => textOf(el))).toEqual(["7", "7"]);
    expect(textOf(tree)).not.toContain("Für diesen Wert gibt es noch keine Stufe.");
    expect(button("Stufe hinzufügen").props.disabled).not.toBe(true);
    for (const b of buttons("Bearbeiten")) expect(b.props.disabled).not.toBe(true);
    for (const c of collect(tree).filter((el) => el.type === Check)) {
      if (textOf(c.props.children) === "Aktiv") expect(c.props.disabled).not.toBe(true);
    }
    await addStage();
    // A formula that does not read INPUT() is put at the start of the chain.
    expect(saved()["pid:0103"]?.map((s) => s.formula)).toEqual(["8", "7", "7"]);

    // Switching a stage off is saved.
    for (const c of collect(tree).filter((el) => el.type === Check)) {
      if (textOf(c.props.children) === "Aktiv") {
        c.props.onChange!(false);
        break;
      }
    }
    await settle();
    expect(saved()["pid:0103"]?.map((s) => s.enabled)).toEqual([false, true, true]);

    // Editing another chain keeps the saved text chain.
    await select("pid:012F");
    await addStage();
    expect(saved()["pid:012F"]).toHaveLength(1);
    expect(saved()["pid:0103"]).toHaveLength(3);

    // The user can remove the saved chain.
    await select("pid:0103");
    for (let i = 0; i < 3; i++) {
      buttons("Entfernen")[0]!.props.onClick!();
      await settle();
    }
    expect(saved()["pid:0103"]).toBeUndefined();
    expect(saved()["pid:012F"]).toHaveLength(1);
  });

  it("saves a PID chain when the PID table cannot be read", async () => {
    failTable = true;
    render();
    await settle();
    await choose("pid:0103");
    expect(target().props.value).toBe("pid:0103");
    await addStage();
    expect(saved()["pid:0103"]?.map((s) => s.formula)).toEqual(["8"]);
    expect(warnings()).toBe(0);
  });
});
