// For the tests: is a mesh closed?
export interface Mesh {
  tri: ArrayLike<number>;
  pos: ArrayLike<number>;
}

// Edges with other than two triangles, away from the middle (z = 0) where
// the other half goes on.
export function openEdges({ tri, pos }: Mesh): number {
  const count = new Map<number, number>();
  for (let i = 0; i < tri.length; i += 3) {
    for (let e = 0; e < 3; e++) {
      const a = tri[i + e]!;
      const b = tri[i + ((e + 1) % 3)]!;
      if (Math.abs(pos[3 * a + 2]!) < 0.001 && Math.abs(pos[3 * b + 2]!) < 0.001) continue;
      const key = Math.min(a, b) * 4194304 + Math.max(a, b);
      count.set(key, (count.get(key) ?? 0) + 1);
    }
  }
  let open = 0;
  for (const n of count.values()) if (n !== 2) open++;
  return open;
}
