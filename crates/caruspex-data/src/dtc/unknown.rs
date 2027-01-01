//! What to say about a code whose meaning no free source gives: which control
//! unit reported it, what kind of failure it is, and that the exact meaning is
//! not known. Nothing here guesses a part.

use caruspex_i18n::l;

use super::help::FaultUnit;
use crate::ecu_addresses::{EcuKind, ecu_kind_name};
use crate::failure_types::failure_type_text;

/// "Airbag control unit reports: circuit open". `None` for a unit whose job
/// is not known. `said` is what else is known, each part in the active
/// language.
pub(super) fn report_of(unit: FaultUnit, said: &[String]) -> Option<String> {
    if unit.kind == EcuKind::Other {
        return None;
    }
    let name = ecu_kind_name(unit.kind);
    Some(if said.is_empty() {
        l(
            "Steuergerät %1 meldet einen Fehler",
            "%1 control unit reports a fault",
        )
        .replace("%1", name)
    } else {
        // The name last: no text of `said` is searched for a placeholder.
        l("Steuergerät %1 meldet: %2", "%1 control unit reports: %2")
            .replace("%2", &said.join(", "))
            .replacen("%1", name, 1)
    })
}

/// The failure type in words, where it says something: 00 means "no
/// subtype", A0 to EF are reserved and F0 to FF belong to the maker.
pub(super) fn failure_words(byte: Option<u8>) -> Option<String> {
    byte.filter(|b| (0x01..0xA0).contains(b))
        .map(|b| failure_type_text(i32::from(b)))
}

pub(super) fn not_published() -> &'static str {
    l(
        " - genaue Bedeutung nicht frei veröffentlicht",
        " - exact meaning not published freely",
    )
}
