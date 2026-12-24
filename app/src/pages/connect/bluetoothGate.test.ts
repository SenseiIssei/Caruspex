import { expect, test, vi } from "vitest";
import type { BluetoothAccess } from "../../api";
import { bluetoothBlocked, bluetoothGate } from "./bluetoothGate";

const allowed: BluetoothAccess = { available: true, needsPermission: true, granted: true, enabled: true, locationNeeded: false, settingsOnly: false };
const missing: BluetoothAccess = { ...allowed, granted: false };
const forGood: BluetoothAccess = { ...missing, settingsOnly: true };
// Android 11: Bluetooth comes with the app, the search needs the location.
const noLocation: BluetoothAccess = { ...allowed, needsPermission: false, locationNeeded: true };

// A phone in the state `now`; `answer` is its state after the question.
function phone(now: BluetoothAccess, answer: BluetoothAccess = now) {
  const system = {
    now,
    answer,
    status: vi.fn(async () => system.now),
    ask: vi.fn(async () => (system.now = system.answer)),
    openSettings: vi.fn(async () => undefined),
  };
  const shown: BluetoothAccess[] = [];
  const refused = vi.fn();
  const go = vi.fn();
  return { system, shown, refused, go, gate: bluetoothGate(system, (a) => shown.push(a), refused) };
}

test("connecting without the permission asks for it and goes on (issue 302)", async () => {
  const { system, shown, refused, go, gate } = phone(missing, allowed);
  await gate.run(false, go);
  expect(system.ask).toHaveBeenCalledTimes(1);
  expect(go).toHaveBeenCalledTimes(1);
  expect(refused).not.toHaveBeenCalled();
  // The page says why while the question is on the screen.
  expect(shown.map(bluetoothBlocked)).toEqual([true, false]);
});

test("with the permission nothing is asked", async () => {
  const { system, go, gate } = phone(allowed);
  await gate.run(true, go);
  expect(system.ask).not.toHaveBeenCalled();
  expect(go).toHaveBeenCalledTimes(1);
});

test("a refusal stops the attempt, the next one asks again", async () => {
  const { system, refused, go, gate } = phone(missing);
  await gate.run(false, go);
  await gate.run(false, go);
  expect(system.ask).toHaveBeenCalledTimes(2);
  expect(refused).toHaveBeenCalledTimes(2);
  expect(go).not.toHaveBeenCalled();
});

test("refused for good: allowed in the settings, the attempt goes on once", async () => {
  const { system, go, gate } = phone(missing, forGood);
  const search = vi.fn();
  await gate.run(false, go);
  await gate.openSettings(search);
  expect(system.openSettings).toHaveBeenCalledTimes(1);
  system.now = allowed;
  await gate.back();
  await gate.back();
  expect(go).toHaveBeenCalledTimes(1);
  expect(search).not.toHaveBeenCalled();
});

test("back from the settings without the permission nothing starts, nor later by itself", async () => {
  const { system, go, gate } = phone(forGood);
  await gate.run(false, go);
  await gate.openSettings(go);
  await gate.back();
  system.now = allowed;
  await gate.back();
  expect(go).not.toHaveBeenCalled();
});

test("another adapter chosen meanwhile: the old attempt is forgotten", async () => {
  const { system, go, gate } = phone(forGood);
  await gate.run(false, go);
  await gate.openSettings(go);
  gate.forget();
  system.now = allowed;
  await gate.back();
  expect(go).not.toHaveBeenCalled();
});

test("Android 11: the search asks for the location once and goes on without it", async () => {
  const { system, refused, go, gate } = phone(noLocation);
  await gate.run(true, go);
  await gate.run(true, go);
  expect(system.ask).toHaveBeenCalledTimes(1);
  expect(refused).toHaveBeenCalledTimes(1);
  expect(go).toHaveBeenCalledTimes(2);
  // Its own button asks again.
  await gate.run(true, go, true);
  expect(system.ask).toHaveBeenCalledTimes(2);
});

test("Android 11: a chosen adapter needs no location", async () => {
  const { system, go, gate } = phone(noLocation);
  await gate.run(false, go);
  expect(system.ask).not.toHaveBeenCalled();
  expect(go).toHaveBeenCalledTimes(1);
});

test("no Bluetooth or no answer: the attempt itself says what is wrong", async () => {
  const none = phone({ ...missing, available: false });
  await none.gate.run(false, none.go);
  expect(none.system.ask).not.toHaveBeenCalled();
  expect(none.go).toHaveBeenCalledTimes(1);

  const broken = phone(missing);
  broken.system.status.mockRejectedValue(new Error("AdapterPlugin"));
  await broken.gate.run(false, broken.go);
  expect(broken.go).toHaveBeenCalledTimes(1);
});

test("pressed twice, only the last attempt goes on", async () => {
  const { system, go, gate } = phone(missing);
  const answers: ((a: BluetoothAccess) => void)[] = [];
  system.ask.mockImplementation(() => new Promise<BluetoothAccess>((done) => answers.push(done)));
  const first = gate.run(false, go);
  await vi.waitFor(() => expect(answers.length).toBe(1));
  const second = gate.run(false, go);
  await vi.waitFor(() => expect(answers.length).toBe(2));
  for (const done of answers) done(allowed);
  await Promise.all([first, second]);
  expect(go).toHaveBeenCalledTimes(1);
});
