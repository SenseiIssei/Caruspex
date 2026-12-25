// A CAN stick on a silent bus: which entry of the CAN list the button takes.
import { expect, it } from "vitest";
import { silentStickChoice } from "./shared";

it("finds the stick in the list, and the address of one on the Wi-Fi", () => {
  expect(silentStickChoice("stick:COM5")).toEqual({ spec: "stick:COM5", address: "" });
  expect(silentStickChoice("gsusb:0031")).toEqual({ spec: "gsusb:0031", address: "" });
  expect(silentStickChoice("net:192.168.4.1:23")).toEqual({ spec: "net:", address: "192.168.4.1:23" });
});
