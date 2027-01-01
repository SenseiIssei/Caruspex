//! Shortens VINs and immobiliser ids and hides workshop codes in text that
//! keeps the rest: part numbers and names of control units in the report of the KKL test, on the
//! command line and in the answers for an AI. A log of the traffic goes
//! through [`crate::LogView`] instead, and a problem report through
//! [`crate::clean_text`], which take out much more.

/// Characters kept of a VIN: maker and model (1 to 9) and the model year
/// (10). They tell which car it is, not whose.
pub const VIN_KEEP: usize = 10;
pub(crate) const VIN_LENGTH: usize = 17;
/// Characters kept of an immobiliser id (VWZ7Z0..., AUZ7Z0...).
const IMMO_KEEP: usize = 7;

fn vin_char(c: char) -> bool {
    let c = c.to_ascii_uppercase();
    (c.is_ascii_uppercase() && !matches!(c, 'I' | 'O' | 'Q')) || c.is_ascii_digit()
}

fn digits(run: &[char]) -> usize {
    run.iter().filter(|c| c.is_ascii_digit()).count()
}

/// A VIN with other letters or digits right next to it ends in a number.
fn vin_within(run: &[char]) -> bool {
    run.iter().all(|&c| vin_char(c))
        && run.iter().any(char::is_ascii_alphabetic)
        && digits(&run[VIN_LENGTH - 4..]) == 4
}

/// From where on a run of letters and digits has to go.
fn hidden_from(run: &[char]) -> Option<usize> {
    let count = digits(run);
    if run.len() == VIN_LENGTH && run.iter().all(|&c| vin_char(c)) && count > 0 && count < 17 {
        return Some(VIN_KEEP);
    }
    if run.len() > VIN_LENGTH {
        // A checksum or a random id, like that of a connection of the MCP
        // server. A VIN in hex is found by mask_hex.
        if run.iter().all(char::is_ascii_hexdigit) {
            return None;
        }
        return run
            .windows(VIN_LENGTH)
            .position(vin_within)
            .map(|at| at + VIN_KEEP);
    }
    // VAG immobiliser ids: 14 characters, the maker's letters, Z, then
    // mostly digits.
    let letter = |i: usize| run[i].is_ascii_alphabetic();
    (run.len() == 14 && letter(0) && letter(1) && run[2].eq_ignore_ascii_case(&'Z') && count >= 6)
        .then_some(IMMO_KEEP)
}

/// Hides a VIN written as hex digits, with or without spaces.
fn mask_hex(chars: &mut [char]) {
    let mut from = 0;
    while from < chars.len() {
        let part = |c: char| c.is_ascii_hexdigit() || c == ' ';
        let to = chars[from..]
            .iter()
            .position(|&c| !part(c))
            .map_or(chars.len(), |n| from + n);
        let places: Vec<usize> = (from..to).filter(|&i| chars[i] != ' ').collect();
        for start in 0..places.len().saturating_sub(2 * VIN_LENGTH - 1) {
            let window = &places[start..start + 2 * VIN_LENGTH];
            let vin: Vec<char> = window
                .as_chunks::<2>()
                .0
                .iter()
                .filter_map(|pair| {
                    let high = chars[pair[0]].to_digit(16)?;
                    char::from_u32(high * 16 + chars[pair[1]].to_digit(16)?)
                })
                .collect();
            if vin.len() == VIN_LENGTH && vin_within(&vin) {
                for &i in &window[2 * VIN_KEEP..] {
                    chars[i] = '*';
                }
            }
        }
        from = to + 1;
    }
}

/// Hides the workshop code in the block with the coding, as the drivers
/// write it: "Coding 07008 [00 36 C0 18 BF]", or without the zero in front.
/// Its last two bytes say who coded the unit.
fn mask_workshop(chars: &mut [char]) {
    for from in 0..chars.len() {
        for bytes in [4, 5] {
            // Two digits and what stands behind them, a space or the bracket.
            let Some(block) = chars.get_mut(from..=from + 3 * bytes) else {
                continue;
            };
            let fits = block.iter().enumerate().all(|(i, c)| match i {
                0 => *c == '[',
                1 | 2 => *c == '0',
                _ if i == 3 * bytes => *c == ']',
                _ if i % 3 == 0 => *c == ' ',
                _ => c.is_ascii_hexdigit(),
            });
            if fits {
                for i in [5, 4, 2, 1] {
                    block[3 * bytes - i] = '*';
                }
            }
        }
    }
}

/// The text with every VIN and immobiliser id shortened, and without the
/// workshop code behind a coding.
pub fn mask_private(text: &str) -> String {
    let mut chars: Vec<char> = text.chars().collect();
    let mut from = 0;
    while from < chars.len() {
        let to = chars[from..]
            .iter()
            .position(|c| !c.is_ascii_alphanumeric())
            .map_or(chars.len(), |n| from + n);
        if let Some(keep) = hidden_from(&chars[from..to]) {
            chars[from + keep..to].fill('*');
        }
        from = to + 1;
    }
    mask_hex(&mut chars);
    mask_workshop(&mut chars);
    chars.into_iter().collect()
}

/// Whether the name of a port says nothing but which one it is. On macOS and
/// Linux it may hold the serial number of the cable
/// (/dev/cu.usbserial-A50285BI) or the name of a Bluetooth device.
pub fn plain_port(name: &str) -> bool {
    [
        "COM",
        "/dev/ttyUSB",
        "/dev/ttyACM",
        "/dev/ttyS",
        "/dev/rfcomm",
    ]
    .iter()
    .filter_map(|start| name.strip_prefix(start))
    .any(|number| (1..=3).contains(&number.len()) && number.bytes().all(|b| b.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vin_and_immobiliser_id_are_masked() {
        let text = "WAUZZZ8Z01N000417 | AUZ7Z0A0000417 | 8Z0920900F  KOMBI";
        let masked = mask_private(text);
        assert_eq!(
            masked,
            "WAUZZZ8Z01******* | AUZ7Z0A******* | 8Z0920900F  KOMBI"
        );
        // Part numbers and ordinary words stay.
        for text in [
            "036906034AM MARELLI 4LV",
            "SearchingForTheCar",
            "12345678901234567",
            "9f86d081884c7d6592ad1234cafe0815",
            "",
        ] {
            assert_eq!(mask_private(text), text);
        }
    }

    #[test]
    fn a_vin_is_masked_in_any_spelling() {
        for (text, masked) in [
            ("wauzzz8z01n000417", "wauzzz8z01*******"),
            ("vinWAUZZZ8Z01N000417", "vinWAUZZZ8Z0********"),
            ("WAUZZZ8Z01N0004172026", "WAUZZZ8Z01***********"),
            (
                "5A 90 57 41 55 5A 5A 5A 38 5A 30 31 4E 30 30 30 34 31 37 E1",
                "5A 90 57 41 55 5A 5A 5A 38 5A 30 31 ** ** ** ** ** ** ** E1",
            ),
        ] {
            assert_eq!(mask_private(text), masked);
        }
        let masked = mask_private("<62F19057 41555A5A5A385A30314E303030343137>");
        assert!(masked.starts_with("<62F19057 41555A5A5A"), "{masked}");
        assert!(!masked.contains("3034"), "{masked}");
    }

    #[test]
    fn the_workshop_code_behind_a_coding_is_masked() {
        for (text, masked) in [
            (
                "KOMBI | Coding 07008 [00 36 C0 18 BF] | V01",
                "KOMBI | Coding 07008 [00 36 C0 ** **] | V01",
            ),
            (
                "Codierung 00031 [00 3E 04 D4]",
                "Codierung 00031 [00 3E ** **]",
            ),
        ] {
            assert_eq!(mask_private(text), masked);
            assert_eq!(mask_private(masked), masked);
        }
        // Other bytes stay.
        for text in ["[01 02 03 04 05]", "[00 36 C0]", "00 36 C0 18 BF", "["] {
            assert_eq!(mask_private(text), text);
        }
    }

    #[test]
    fn a_port_with_a_serial_number_is_not_plain() {
        for port in ["COM5", "COM12", "/dev/ttyUSB0", "/dev/rfcomm1"] {
            assert!(plain_port(port), "{port}");
        }
        for port in [
            "/dev/cu.usbserial-A50285BI",
            "/dev/serial/by-id/usb-FTDI_FT232R_A50285BI-if00-port0",
            "/dev/cu.OBDIIvonJakob",
            "COM",
            "COM5 von Jakob",
            "",
        ] {
            assert!(!plain_port(port), "{port}");
        }
    }
}
