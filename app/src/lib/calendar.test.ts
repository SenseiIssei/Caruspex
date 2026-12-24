import { describe, expect, it } from "vitest";
import type { GarageCar, GarageService } from "../api";
import { serviceCalendar } from "./calendar";
import { setUnits } from "./units";

const service = (over: Partial<GarageService>): GarageService => ({ id: "a1", title: "Oil", intervalKm: 0, intervalMonths: 12, lastDate: "2026-03-31", lastKm: -1, note: "", ...over });
const car = (...services: GarageService[]) => ({ vin: "WVWZZZ1KZAW000001", services }) as unknown as GarageCar;
const now = new Date(2026, 11, 24, 10, 0);
const lines = (text: string) => text.replace(/\r\n /g, "").split("\r\n");

describe("service dates as a calendar file", () => {
  it("writes one whole day with a reminder for every date", () => {
    const { dates, text } = serviceCalendar(car(service({ intervalKm: 15000, lastKm: 60000 })), "Golf", now);
    expect(dates).toBe(1);
    const all = lines(text);
    expect(all).toContain("DTSTART;VALUE=DATE:20270331");
    expect(all).toContain("DTEND;VALUE=DATE:20270401");
    expect(all).toContain("SUMMARY:Oil: Golf");
    expect(all).toContain("UID:a1@caruspex");
    expect(all.find((l) => l.startsWith("DESCRIPTION:") && l.includes("km"))).toMatch(/\\n.*75.000 km/);
    expect(all.filter((l) => l === "BEGIN:VALARM")).toHaveLength(1);
    expect(all.at(-2)).toBe("END:VCALENDAR");
    // Calendars are shared: the VIN is nobody's business there.
    expect(text).not.toContain("WVWZZZ");
  });

  it("writes the mileage in miles where they are usual", () => {
    setUnits({ units: "us" });
    try {
      const { text } = serviceCalendar(car(service({ intervalKm: 15000, lastKm: 60000 })), "", now);
      expect(lines(text).find((l) => l.startsWith("DESCRIPTION:") && l.includes("mi"))).toMatch(/46.603 mi/);
    } finally {
      setUnits({ units: "metric", currency: "EUR" });
    }
  });

  it("puts what is overdue on today and leaves out what has no date", () => {
    const { dates, text } = serviceCalendar(
      car(service({ lastDate: "2025-01-10" }), service({ id: "b2", lastDate: "" }), service({ id: "c3", intervalMonths: 0, intervalKm: 15000, lastKm: 1000 })),
      "",
      now,
    );
    expect(dates).toBe(1);
    expect(text).toContain("DTSTART;VALUE=DATE:20261224");
    expect(serviceCalendar(car(), "", now).dates).toBe(0);
  });

  it("escapes and folds as the standard asks", () => {
    const { text } = serviceCalendar(car(service({ title: "ブレーキ液の交換".repeat(8), note: "a,b;c\\d\ne" })), "", now);
    for (const line of text.split("\r\n")) expect(new TextEncoder().encode(line).length).toBeLessThanOrEqual(75);
    expect(lines(text)).toContain(`SUMMARY:${"ブレーキ液の交換".repeat(8)}`);
    expect(lines(text).find((l) => l.startsWith("DESCRIPTION:") && l.includes("a"))).toContain("\\na\\,b\\;c\\\\d\\ne");
  });
});
