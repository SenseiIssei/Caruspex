//! The fault list of GM cars, the Saab 9-3 from 2003 on and the Opel Astra H
//! and Zafira B, over GM's older service A9.
//!
//! These cars refuse the UDS service 19. Their control units list the faults
//! on `A9 81 <mask>` instead, in a way of their own: every fault is one CAN
//! frame without ISO-TP, on an id beside the usual answer (547 for 647, 5E8
//! for 7E8), and a frame with an empty code ends the list.
//!
//! ```text
//! 7E0  03 A9 81 12                 which faults are current or stored
//! 7E8  03 7F A9 78                 perhaps: still working
//! 5E8  81 E1 03 5A 10              U2103, failure type 5A, stored
//! 5E8  81 00 00 00 ..              the end
//! ```
//!
//! Two independent sources, both MIT: github.com/roffe/gocan at e0a004e
//! (the engine only) and github.com/jbsanderson92/openLAN93ng at 8d74b22.
//! A third one, github.com/parhipov/OBDScanner at af1ca44 (MIT), reads the
//! units of a Cadillac CTS that way: on that car the body unit listed five
//! faults, and once three of them got lost on the way although the end came.
//! No source shows a recording, and Caruspex has not tested it on a car.
//!
//! Nothing but A9 81 is ever sent here. A9 82 would set up a message the unit
//! keeps sending, so it has no place in Caruspex.

use caruspex_data::ecu_addresses::EcuDefinition;
use caruspex_link::Elm327;
use caruspex_link::elm327::ElmStatus;

use crate::uds::{UdsDtc, at_ok, cut_list_error, decode_uds_dtc, no_data, nrc_text, raw_frame};

/// The bits of the status byte that count here.
const STORED: u8 = 0x10;
const CURRENT: u8 = 0x02;

/// The frames come about 50 ms apart and nothing says how many there are: the
/// adapter listens for half a second after each (`ATST` counts 4 ms steps).
const LISTEN: &str = "ATST7D";
/// A list of a hundred faults takes five seconds.
const LIST_MS: u64 = 10_000;

/// What came back to one request.
#[derive(Default)]
struct FaultList {
    dtcs: Vec<UdsDtc>,
    /// The frame that ends the list was there.
    complete: bool,
    /// A line was no whole frame: it may have been a fault.
    garbled: bool,
    /// The last refusal, 78 (still working) included.
    refusal: Option<u8>,
}

/// Asks the unit the adapter points at (see `Uds::select`) for its faults.
/// `Err` also when the end of the list is missing: then faults may be missing
/// too, and an empty list would look like a car without any.
pub(crate) fn read_fault_list(
    elm: &mut Elm327,
    unit: &EcuDefinition,
) -> Result<Vec<UdsDtc>, String> {
    let mask = unit.gm_fault_mask;
    let list_id = 0x500 | (unit.response & 0xFF);
    // Both ids at once: only the bits in which they differ stay open.
    let open = 0x7FF & !((unit.response ^ list_id) & 0x7FF);
    let headers = elm.headers_on();
    let stn = elm.is_stn();
    let ready = (headers || elm.set_headers(true))
        && at_ok(elm, "ATCAF0")
        && at_ok(elm, &format!("ATCF{:03X}", list_id & open))
        && at_ok(elm, &format!("ATCM{open:03X}"))
        // An STN chip drops raw frames that match no pass filter.
        && (!stn || {
            let filter = format!(" {:04X},{open:04X}", list_id & open);
            at_ok(elm, &format!("STFPA{filter}")) || at_ok(elm, &format!("STFAP{filter}"))
        });

    let result = if ready {
        // Adaptive timing would shorten the wait between two frames.
        at_ok(elm, "ATAT0");
        at_ok(elm, LISTEN);
        let request = raw_frame(&[0x03, 0xA9, 0x81, mask]);
        let mut result = Err(no_data());
        // Every frame is a whole fault, so what a first try heard is right even
        // when the rest of it got lost.
        let mut faults: Vec<UdsDtc> = Vec::new();
        // Asked again once when the end did not come: a unit that was still
        // working, or a lost frame.
        for _ in 0..2 {
            let answer = elm.send(&request, LIST_MS);
            if answer.status == ElmStatus::AdapterError {
                result = Err(answer.message);
                break;
            }
            let list = take_frames(&answer.lines, unit.response, list_id);
            for fault in list.dtcs {
                let same =
                    |d: &UdsDtc| (&d.code, d.failure_type) == (&fault.code, fault.failure_type);
                if !faults.iter().any(same) {
                    faults.push(fault);
                }
            }
            if list.complete && !list.garbled {
                result = Ok(faults);
                break;
            }
            result = Err(match list.refusal {
                Some(nrc) if faults.is_empty() && !list.complete => nrc_text(nrc),
                None if faults.is_empty() && !list.complete => no_data(),
                _ => cut_list_error(faults.iter().map(|d| d.code.as_str())),
            });
            if list.refusal.is_some_and(|nrc| nrc != 0x78) {
                break;
            }
        }
        at_ok(elm, &format!("ATAT{}", elm.adaptive_timing_level().max(1)));
        result
    } else {
        Err(caruspex_i18n::l(
            "Der Adapter kann die Antworten dieses älteren Dienstes nicht empfangen.",
            "The adapter cannot receive the answers of this older service.",
        )
        .to_string())
    };

    // Back to what `Uds::select` set. ATAR also drops the filter of an STN.
    at_ok(elm, "ATCAF1");
    if stn {
        at_ok(elm, "ATAR");
    }
    if !at_ok(elm, &format!("ATCRA{:03X}", unit.response & 0x7FF)) {
        // An adapter without this filter must not keep the mask: the next
        // unit would stay silent.
        at_ok(elm, "ATAR");
    }
    if !headers {
        elm.set_headers(false);
    }
    result
}

/// Sorts the raw lines ("5E8 81 E1 03 5A 10 00 00 00") by their id. Anything
/// that is not a frame of this unit does not count.
fn take_frames(lines: &[String], answer_id: u32, list_id: u32) -> FaultList {
    let mut list = FaultList::default();
    for line in lines {
        let hex: String = line.chars().filter(|c| *c != ' ').collect();
        if hex.len() < 5
            || hex.len().is_multiple_of(2)
            || !hex.bytes().all(|b| b.is_ascii_hexdigit())
        {
            list.garbled = true;
            continue;
        }
        let id = u32::from_str_radix(&hex[..3], 16).unwrap_or(0);
        let bytes: Vec<u8> = (3..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap_or(0))
            .collect();
        match bytes[..] {
            [0x03, 0x7F, 0xA9, nrc, ..] if id == answer_id => list.refusal = Some(nrc),
            [0x81, 0, 0, 0, ..] if id == list_id => {
                list.complete = true;
                break;
            }
            [0x81, high, low, kind, status, ..] if id == list_id => {
                list.dtcs.push(decode_gm_dtc(high, low, kind, status));
            }
            [0x81, ..] if id == list_id => list.garbled = true,
            _ => {}
        }
    }
    list
}

/// GM's status byte and failure type in the terms of UDS. The unit only lists
/// what matches the mask, so a fault without either bit counts as stored.
fn decode_gm_dtc(high: u8, low: u8, kind: u8, status: u8) -> UdsDtc {
    let current = status & CURRENT != 0;
    let stored = status & STORED != 0 || !current;
    let uds_status = u8::from(current) | u8::from(stored) << 3 | status & 0x80;
    let mut dtc = decode_uds_dtc(high, low, uds_kind(kind), uds_status);
    // The number stays the one of the car.
    dtc.failure_type = kind;
    dtc
}

/// The failure types of GM that mean the same as one of UDS, by number. The
/// others get no text: the same number means something else there (02 is a
/// short to ground at GM and a general signal failure in UDS).
fn uds_kind(gm: u8) -> u8 {
    match gm {
        0x01 => 0x12, // short to battery
        0x02 => 0x11, // short to ground
        0x03 => 0x16, // voltage too low
        0x04 => 0x13, // open circuit
        0x05 => 0x15, // short to battery or open
        0x06 => 0x14, // short to ground or open
        0x07 => 0x17, // voltage too high
        0x08 => 0x29, // signal invalid
        0x0B => 0x19, // current too high
        0x0C => 0x18, // current too low
        0x0D => 0x1B, // resistance too high
        0x0E => 0x1A, // resistance too low
        0x31 => 0x41, // checksum
        0x32 => 0x42, // memory
        _ => 0x00,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &[&str]) -> Vec<String> {
        text.iter().map(|l| (*l).to_string()).collect()
    }

    #[test]
    fn only_the_end_frame_makes_a_list_complete() {
        caruspex_i18n::with_language(caruspex_i18n::Language::English, check_lists);
    }

    fn check_lists() {
        let whole = take_frames(
            &lines(&[
                "7E8 03 7F A9 78 00 00 00 00",
                "5E8 81 E1 03 5A 10 00 00 00",
                "5E8 81 01 20 02 82 00 00 00",
                "5E8 81 00 00 00 7E 00 00 00",
            ]),
            0x7E8,
            0x5E8,
        );
        assert!(whole.complete);
        let [bus, throttle] = &whole.dtcs[..] else {
            panic!("two faults");
        };
        assert_eq!(bus.code, "U2103");
        assert!(bus.confirmed && !bus.test_failed && !bus.warning_lamp);
        assert_eq!((bus.failure_type, bus.failure_text.as_str()), (0x5A, ""));
        assert_eq!(throttle.code, "P0120");
        assert!(throttle.test_failed && !throttle.confirmed && throttle.warning_lamp);
        // 02 is a short to ground at GM.
        assert_eq!(throttle.failure_type, 0x02);
        assert_eq!(throttle.failure_text, "circuit short to ground");

        // Without the end the list stays open, also an empty one.
        let cut = take_frames(&lines(&["5E8 81 E1 03 5A 10 00 00 00"]), 0x7E8, 0x5E8);
        assert!(!cut.complete && cut.dtcs.len() == 1);
        assert!(!take_frames(&[], 0x7E8, 0x5E8).complete);
        // A broken line in front of the end may have been a fault.
        let torn = take_frames(
            &lines(&["5E8 81 E1 03 5", "5E8 81 00 00 00 7E 00 00 00"]),
            0x7E8,
            0x5E8,
        );
        assert!(torn.complete && torn.garbled && !whole.garbled);
        // Another unit, a broken line and a message of the adapter.
        let other = take_frames(
            &lines(&["547 81 00 00 00 7E", "5E8 81 00 00 0", "BUFFER FULL"]),
            0x7E8,
            0x5E8,
        );
        assert!(!other.complete && other.dtcs.is_empty());
    }
}
