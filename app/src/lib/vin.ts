// What stays of a VIN once it leaves the program, and how to tell such a
// shortened one. The one place for it in the window; the same rule as
// VIN_HIDDEN and mask_private in caruspex-record.

// The end of a VIN is hidden: it tells one car from another.
export const VIN_HIDDEN = 7;
// Maker, model and year stay.
export const VIN_KEEP = 17 - VIN_HIDDEN;

// Of a Japanese frame number the model in front of the dash stays.
export function shortVin(vin: string): string {
  const dash = vin.indexOf("-");
  const keep = dash > 0 ? dash + 1 : Math.min(VIN_KEEP, vin.length - VIN_HIDDEN);
  return vin.slice(0, Math.max(0, keep)).padEnd(vin.length, "*");
}

// A VIN out of something shared: stars in a text, zeros in a recording. Every
// car of the same model and year has the same one, so it names no car.
export function isShortVin(vin: string): boolean {
  const clean = vin.trim();
  return clean.includes("*") || (clean.length === 17 && clean.endsWith("0".repeat(VIN_HIDDEN)));
}

const vinLike = (run: string) => /^[A-HJ-NPR-Z0-9]{17}$/i.test(run) && /[0-9]/.test(run) && /[A-Z]/i.test(run);

// The same masking as mask_private in caruspex-record: a VIN keeps 10
// characters, a VAG immobiliser id 7, and the block with the coding,
// "[00 36 C0 18 BF]", loses the workshop code at its end.
export function maskPrivate(text: string): string {
  const open = text.replace(/\[(00(?: [0-9A-F]{2}){1,2})(?: [0-9A-F]{2}){2}\]/gi, "[$1 ** **]");
  return open.replace(/[A-Z0-9]{14,}/gi, (run) => {
    let keep = run.length;
    if (vinLike(run)) keep = VIN_KEEP;
    else if (run.length > 17 && !/^[0-9A-F]+$/i.test(run)) {
      // A VIN with other characters next to it ends in a number. All hex is a
      // checksum or a random id.
      for (let at = 0; at + 17 <= run.length && keep === run.length; at++) {
        const part = run.slice(at, at + 17);
        if (vinLike(part) && /[0-9]{4}$/.test(part)) keep = at + VIN_KEEP;
      }
    } else if (run.length === 14 && /^[A-Z]{2}Z/i.test(run) && (run.match(/[0-9]/g) ?? []).length >= 6) keep = 7;
    return run.slice(0, keep) + "*".repeat(run.length - keep);
  });
}
