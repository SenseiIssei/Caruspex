//! The one way of the driver to write to a car: an entry of the fixed list in
//! [`crate::writes`], once.

use caruspex_i18n::l;

use super::{Elm327, answered_ok, raised, split_messages};
use crate::writes::{WriteAnswer, WriteId, WriteValue};

const WRITE_TIMEOUT_MS: u64 = 2000;

impl Elm327 {
    /// Whether [`Elm327::write_to_car`] can do anything on this connection.
    pub fn can_write(&self) -> bool {
        self.on_demo_car() && self.connected() && self.is_can() && !self.can_29bit()
    }

    /// Writes one entry of the list, once. The request is never repeated: a
    /// control unit that does not answer may have done it all the same.
    ///
    /// Everything about whether the user wants it, whether it is the right
    /// car and whether the old value is saved happens above
    /// (`caruspex_protocols::car_write`). What this function makes sure of is
    /// that nothing but the list gets out, whoever calls it.
    pub fn write_to_car(&mut self, id: WriteId, value: WriteValue) -> WriteAnswer {
        let entry = id.entry();
        if !self.can_write() {
            return WriteAnswer::NotSent(
                l(
                    "Nicht gesendet: Schreiben geht bisher nur am Demo-Auto.",
                    "Not sent: so far, writing only works on the demo car.",
                )
                .to_string(),
            );
        }
        let bytes = match value {
            WriteValue::Reset => entry.reset,
            WriteValue::PutBack(old) if entry.in_range(old) => old,
            WriteValue::PutBack(_) => {
                return WriteAnswer::NotSent(
                    l(
                        "Nicht gesendet: Der gesicherte Wert liegt außerhalb des erlaubten Bereichs.",
                        "Not sent: the saved value is outside the permitted range.",
                    )
                    .to_string(),
                );
            }
        };
        // The target is set here, not trusted from an earlier command.
        for command in [
            "ATCAF1".to_string(),
            format!("ATSH{:03X}", entry.request),
            format!("ATCRA{:03X}", entry.response),
        ] {
            if !answered_ok(&self.send(&command, WRITE_TIMEOUT_MS)) {
                // Back to where everything else is asked.
                self.send("ATSH7DF", WRITE_TIMEOUT_MS);
                self.send("ATCRA", WRITE_TIMEOUT_MS);
                return WriteAnswer::NotSent(
                    l(
                        "Nicht gesendet: Der Adapter nimmt die Adresse des Steuergeräts nicht an.",
                        "Not sent: the adapter does not take the address of the control unit.",
                    )
                    .to_string(),
                );
            }
        }
        if raised(self.interrupt.as_deref()) || self.link_lost() {
            return WriteAnswer::NotSent(
                l("Kein Adapter verbunden.", "No adapter connected.").to_string(),
            );
        }
        let mut line = format!("2E{:02X}{:02X}", entry.did[0], entry.did[1]);
        for byte in bytes {
            line.push_str(&format!("{byte:02X}"));
        }
        let answer = self.send_line(&line, WRITE_TIMEOUT_MS);
        let unit = format!("{:03X}", entry.response);
        for message in split_messages(&answer.lines, self.header_format()) {
            // Another unit's word does not count.
            if !message.source.is_empty() && message.source != unit {
                continue;
            }
            match message.bytes.as_slice() {
                [0x6E, high, low, ..] if [*high, *low] == entry.did => {
                    return WriteAnswer::Confirmed;
                }
                // Still working on it: how it ends, only reading tells.
                [0x7F, 0x2E, 0x78, ..] => {}
                [0x7F, 0x2E, code, ..] => return WriteAnswer::Refused(*code),
                _ => {}
            }
        }
        WriteAnswer::Unknown
    }
}
