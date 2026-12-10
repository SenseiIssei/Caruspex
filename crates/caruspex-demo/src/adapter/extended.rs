//! Control units behind extended addressing: a byte in front of every frame
//! names the unit. The demo car has a few values of BMW's units at 6F1 and
//! the tire unit of Toyota at 750, so the live values of those makes can be
//! tried without a car. The units answer nothing else, not even the tester
//! present: a search for control units does not find them.

use super::*;

/// The unit a request goes to: header and target byte, then the id of its
/// answers and the byte in front of them.
struct ExtendedUnit {
    request: i32,
    target: u8,
    response: i32,
    tester: u8,
}

const UNITS: &[ExtendedUnit] = &[
    // BMW: engine and instrument cluster, the answers name the tester.
    ExtendedUnit {
        request: 0x6F1,
        target: 0x12,
        response: 0x612,
        tester: 0xF1,
    },
    ExtendedUnit {
        request: 0x6F1,
        target: 0x60,
        response: 0x660,
        tester: 0xF1,
    },
    // Toyota: the tire unit, the answers repeat its own byte.
    ExtendedUnit {
        request: 0x750,
        target: 0x2A,
        response: 0x758,
        tester: 0x2A,
    },
];

/// Tire pressure in bar as Toyota's unit codes it.
fn toyota_pressure(bar: f64) -> u8 {
    ((bar + 0.5) * 58.0).round() as u8
}

impl Impl {
    /// A raw frame (ATCAF0) to a header with extended addressing; None for
    /// every other request.
    pub(super) fn extended_frame(&mut self, frame: &[u8]) -> Option<Response> {
        if self.auto_format || !self.active || !UNITS.iter().any(|u| u.request == self.header) {
            return None;
        }
        let held = std::mem::take(&mut self.held_frames);
        let no_data = Some(Response::new(&["NO DATA"], 40.0));
        let &[target, pci, ref rest @ ..] = frame else {
            return no_data;
        };
        let unit = UNITS
            .iter()
            .find(|u| u.request == self.header && u.target == target);
        let Some(unit) = unit.filter(|u| self.bus == Bus::High && self.passes_filter(u.response))
        else {
            return no_data;
        };
        let frames = if pci >> 4 == 3 {
            held // flow control: the rest of a long answer
        } else {
            let request = rest.get(..usize::from(pci)).unwrap_or(&[]);
            let Some(payload) = self.extended_value(target, request) else {
                return no_data;
            };
            let mut frames = extended_frames(unit.tester, &payload);
            if frames.len() > 1 {
                self.held_frames = frames.split_off(1);
            }
            frames
        };
        if frames.is_empty() {
            return no_data;
        }
        let gap = if self.spaces { " " } else { "" };
        let lines = frames.iter().map(|f| {
            let id = if self.headers {
                hex3(unit.response) + gap
            } else {
                String::new()
            };
            id + &self.byte_text(f)
        });
        Some(Response {
            lines: lines.collect(),
            delay_ms: 18.0 + frames.len() as f64,
            prompt: true,
        })
    }

    fn extended_value(&self, target: u8, request: &[u8]) -> Option<Bytes> {
        let s = simulate(self.now(), self.options.engine_start_seconds);
        let (mut out, value): (Bytes, Bytes) = match (target, request) {
            // Engine oil temperature
            (0x12, [0x22, 0x44, 0x02]) => (
                vec![0x62, 0x44, 0x02],
                vec![0x00, (s.oil * 2.0).clamp(0.0, 255.0).round() as u8],
            ),
            // Speed, odometer (twice) and outside temperature
            (0x60, [0x22, 0xD1, 0x07]) => (
                vec![0x62, 0xD1, 0x07],
                ((s.speed * 10.0).round() as u16).to_be_bytes().to_vec(),
            ),
            (0x60, [0x22, 0xD1, 0x0D]) => {
                let km = (s.odometer as u32).to_be_bytes();
                (vec![0x62, 0xD1, 0x0D], [km, km].concat())
            }
            (0x60, [0x22, 0xD1, 0x12]) => (vec![0x62, 0xD1, 0x12], vec![(18 + 40) * 2]),
            // Four tires and the spare one, whose sensor has not reported:
            // the unit says "no value" with a zero.
            (0x2A, [0x21, 0x30]) => (
                vec![0x61, 0x30],
                [2.4, 2.4, 2.3, 2.3]
                    .map(toyota_pressure)
                    .into_iter()
                    .chain([0])
                    .collect(),
            ),
            _ => return None,
        };
        out.extend(value);
        Some(out)
    }
}

/// ISO-TP with the address byte in front of every frame.
fn extended_frames(tester: u8, payload: &[u8]) -> Vec<[u8; 8]> {
    let frame = |pci: &[u8], data: &[u8]| {
        let mut f = [0xFF; 8];
        f[0] = tester;
        f[1..1 + pci.len()].copy_from_slice(pci);
        f[1 + pci.len()..1 + pci.len() + data.len()].copy_from_slice(data);
        f
    };
    let length = payload.len();
    if length <= 6 {
        return vec![frame(&[length as u8], payload)];
    }
    let (first, rest) = payload.split_at(5);
    let mut out = vec![frame(&[0x10 | (length >> 8) as u8, length as u8], first)];
    for (i, part) in rest.chunks(6).enumerate() {
        out.push(frame(&[0x20 | ((i + 1) & 0x0F) as u8], part));
    }
    out
}
