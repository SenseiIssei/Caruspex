// The part of a saved drive that is on screen, in seconds since its start.
export interface Part {
  from: number;
  to: number;
}

// Below this the line is only a handful of readings.
export const SHORTEST = 10;

// Moves the part into the drive without changing its length.
function inside(from: number, length: number, seconds: number): Part {
  const span = Math.min(seconds, Math.max(SHORTEST, length));
  const start = Math.min(Math.max(0, from), seconds - span);
  return { from: start, to: start + span };
}

// Half as long for 0.5, twice as long for 2, around the same middle.
export function scaled(part: Part, by: number, seconds: number): Part {
  const length = Math.max(SHORTEST, (part.to - part.from) * by);
  return inside((part.from + part.to) / 2 - length / 2, length, seconds);
}

// Half a part earlier for -1, later for 1.
export function moved(part: Part, direction: -1 | 1, seconds: number): Part {
  const length = part.to - part.from;
  return inside(part.from + (direction * length) / 2, length, seconds);
}

// The minute around a moment, or less when the part is shorter already.
export function around(part: Part, moment: number, seconds: number): Part {
  const length = Math.min(60, part.to - part.from);
  return inside(moment - length / 2, length, seconds);
}

// 75 is 1:15, 3675 is 1:01:15.
export function clock(seconds: number): string {
  const s = Math.max(0, Math.round(seconds));
  const two = (n: number) => String(n).padStart(2, "0");
  const minutes = Math.floor(s / 60);
  return minutes < 60 ? `${minutes}:${two(s % 60)}` : `${Math.floor(minutes / 60)}:${two(minutes % 60)}:${two(s % 60)}`;
}
