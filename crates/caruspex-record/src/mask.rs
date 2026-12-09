//! Shortens the VIN and the immobiliser id that some control units put into
//! their identification, for logs and reports that get posted in public.

/// Characters kept of a VIN: maker, model and model year, as the test
/// report form asks.
const VIN_KEEP: usize = 11;
/// Characters kept of an immobiliser id (VWZ7Z0..., AUZ7Z0...).
const IMMO_KEEP: usize = 7;

fn vin_char(c: char) -> bool {
    (c.is_ascii_uppercase() && !matches!(c, 'I' | 'O' | 'Q')) || c.is_ascii_digit()
}

fn masks(run: &str) -> Option<usize> {
    let digits = run.chars().filter(char::is_ascii_digit).count();
    let letters = run.chars().filter(char::is_ascii_uppercase).count();
    if run.len() == 17 && run.chars().all(vin_char) && digits > 0 && letters > 0 {
        return Some(VIN_KEEP);
    }
    // VAG immobiliser ids: 14 characters, the maker's letters, Z, then
    // mostly digits.
    let b = run.as_bytes();
    if run.len() == 14
        && b[0].is_ascii_uppercase()
        && b[1].is_ascii_uppercase()
        && b[2] == b'Z'
        && digits >= 6
    {
        return Some(IMMO_KEEP);
    }
    None
}

/// The text with every VIN and immobiliser id shortened.
pub fn mask_private(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut run = String::new();
    let flush = |run: &mut String, out: &mut String| {
        match masks(run) {
            Some(keep) => {
                out.push_str(&run[..keep]);
                out.push_str(&"*".repeat(run.len() - keep));
            }
            None => out.push_str(run),
        }
        run.clear();
    };
    for c in text.chars() {
        if c.is_ascii_uppercase() || c.is_ascii_digit() {
            run.push(c);
        } else {
            flush(&mut run, &mut out);
            out.push(c);
        }
    }
    flush(&mut run, &mut out);
    out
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
            "WAUZZZ8Z01N****** | AUZ7Z0A******* | 8Z0920900F  KOMBI"
        );
        // Part numbers and ordinary words stay.
        assert_eq!(
            mask_private("036906034AM MARELLI 4LV"),
            "036906034AM MARELLI 4LV"
        );
    }
}
