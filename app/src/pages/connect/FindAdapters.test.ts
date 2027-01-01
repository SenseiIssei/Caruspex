import { expect, test } from "vitest";
import { foundRows, onlyAdapter } from "./FindAdapters";

const port = (device: string, description: string, likelyAdapter: boolean, chipGuess = "") => ({ device, description, likelyAdapter, chipGuess });
const device = (id: string, name: string, adapter?: boolean, rssi = 0) => ({ id, name, kinds: 1, label: name, adapter, rssi });

test("one list of USB, paired and Bluetooth adapters, Wi-Fi last", () => {
  const rows = foundRows(
    [port("COM3", "USB-SERIAL CH340", true, "CH340"), port("COM5", "Standard Serial over Bluetooth link", true)],
    [device("", "auto"), device("D2:5C", "IOS-Vlink", true, -58)],
    "192.168.0.10:35000",
  );
  expect(rows.map((r) => [r.icon, r.name, r.choice])).toEqual([
    ["usb", "COM3", { mode: "cable", port: "COM3" }],
    ["bluetooth", "COM5", { mode: "cable", port: "COM5" }],
    ["bluetooth", "IOS-Vlink", { mode: "ble", bleId: "D2:5C" }],
    ["wifi", rows[3]!.name, { mode: "wifi" }],
  ]);
  expect(rows[0]!.about).toContain("CH340");
  expect(rows[3]!.about).toContain("192.168.0.10:35000");
});

test("an adapter that is not paired yet says that Android will ask for its PIN", () => {
  const [obd, paired] = foundRows([], [{ ...device("AA", "OBDII", true, -60), unpaired: true }, device("BB", "V-LINK", true)], "x");
  expect(obd!.about).toMatch(/-60 dBm · .*1234.*0000/);
  expect(paired!.about).toBe("Bluetooth");
});

test("a lamp or a printer port is not offered for a click", () => {
  const rows = foundRows([port("COM1", "Communications Port", false)], [device("AA", "Govee_H6008", false, -40), device("BB", "")], "x");
  expect(rows.map((r) => r.key)).toEqual(["wifi"]);
});

test("a CAN stick that is plugged in is a row, a driver without a device is not", () => {
  const can = [
    { label: "CANable / candleLight · canable gs_usb", spec: "gsusb:0031" },
    { label: "J2534 · OpenPort", spec: "j2534:C:\\op20pt32.dll" },
    { label: "COM4", spec: "stick:COM4" },
    { label: "Wi-Fi", spec: "net:" },
  ];
  const rows = foundRows([], [], "x", can);
  expect(rows.map((r) => r.key)).toEqual(["can:gsusb:0031", "wifi"]);
  expect(rows[0]!.choice).toEqual({ mode: "can", canSpec: "gsusb:0031" });
});

test("without the figures in simple mode", () => {
  const [ble, wifi] = foundRows([], [device("D2:5C", "IOS-Vlink", true, -58)], "192.168.0.10:35000", [], true);
  expect(ble!.about).toBe("Bluetooth");
  expect(wifi!.about).not.toMatch(/\d/);
});

test("connects by itself only to the one adapter there is", () => {
  const one = [port("COM3", "USB-SERIAL CH340", true, "CH340")];
  expect(onlyAdapter(foundRows(one, [], "x"))?.choice).toEqual({ mode: "cable", port: "COM3" });
  expect(onlyAdapter(foundRows(one, [device("D2:5C", "IOS-Vlink", true)], "x"))).toBeNull();
  // Nothing found but the Wi-Fi adapter no search can see.
  expect(onlyAdapter(foundRows([], [], "x"))).toBeNull();
});
