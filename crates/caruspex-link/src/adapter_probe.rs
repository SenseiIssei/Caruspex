//! Adapter test: what the connected ELM327 really is and what it really can do.
//!
//! Nearly every cheap adapter says "ELM327" when asked, and many claim a
//! version that their firmware does not implement. The probe therefore does
//! not trust the version string. It asks a set of commands whose existence
//! depends on the firmware version and checks whether each one is answered
//! the way the original chip answers it. From that it derives the command set
//! the adapter behaves like and compares it with what it claims.
//!
//! Everything sent is either read-only or sets a value that `Elm327::connect`
//! has already set to the same value. Nothing writes to the adapter's
//! non-volatile memory (no ATPP ... SV/ON/OFF, no AT@3, no STSBR).
//!
//! The verdict is worded carefully: from the outside a good clone can look
//! exactly like the original, and the probe says so instead of pretending to
//! know.

use std::time::Instant;

use caruspex_i18n::{Language, Text, l, language};

use crate::elm327::{Elm327, ElmResult, ElmStatus, decode_messages};

/// A value inside a [`BilingualText`].
#[derive(Clone, Debug, PartialEq)]
enum Value {
    /// The same in every language: what the adapter said, a version, a count.
    Plain(String),
    /// With this many decimals, and a decimal comma in German.
    Number(f64, usize),
}

/// A text with the placeholders %1 to %9 and the values for them. They are
/// put in when the text is shown: the catalogs of the other languages know
/// only the pattern, never a finished sentence.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BilingualText {
    pattern: Text,
    values: Vec<Value>,
}

impl BilingualText {
    pub const fn new(de: &'static str, en: &'static str) -> Self {
        Self {
            pattern: Text::new(de, en),
            values: Vec::new(),
        }
    }

    /// The next value, one that reads the same in every language.
    fn with(mut self, value: impl ToString) -> Self {
        self.values.push(Value::Plain(value.to_string()));
        self
    }

    /// The next value, a number.
    fn number(mut self, value: f64, decimals: usize) -> Self {
        self.values.push(Value::Number(value, decimals));
        self
    }

    /// The text in the active language.
    pub fn get(&self) -> String {
        let pattern = l(self.pattern.de, self.pattern.en);
        let mut out = String::with_capacity(pattern.len() + 16);
        let mut rest = pattern;
        // In one pass: what an adapter calls itself may contain a "%1" too.
        while let Some(at) = rest.find('%') {
            let place = rest.as_bytes().get(at + 1).copied().unwrap_or(0);
            let index = usize::from(place.wrapping_sub(b'1'));
            let Some(value) = self.values.get(index) else {
                out.push_str(&rest[..=at]);
                rest = &rest[at + 1..];
                continue;
            };
            out.push_str(&rest[..at]);
            match value {
                Value::Plain(text) => out.push_str(text),
                Value::Number(number, decimals) => {
                    let text = format!("{number:.decimals$}");
                    if language() == Language::German {
                        out.push_str(&text.replace('.', ","));
                    } else {
                        out.push_str(&text);
                    }
                }
            }
            rest = &rest[at + 2..];
        }
        out.push_str(rest);
        out
    }
}

/// One version-dependent command and how the adapter answered it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandCheck {
    /// As sent, e.g. "ATCSM1".
    pub command: String,
    /// ELM327 version level, see [`version_text`].
    pub introduced_in: i32,
    /// Answered like the original chip.
    pub supported: bool,
    /// First response line, as received.
    pub response: String,
    /// What the command is for.
    pub purpose: BilingualText,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AdapterReport {
    /// Answered ATI at all.
    pub reachable: bool,

    /// ATI, e.g. "ELM327 v1.5".
    pub version_text: String,
    /// AT@1
    pub description: String,
    /// Parsed from ATI, 0 if not parseable.
    pub claimed_level: i32,
    /// False for v1.5 and other versions never released.
    pub claimed_version_exists: bool,

    /// STN chip (OBDLink and others).
    pub is_stn: bool,
    /// STI
    pub stn_id: String,
    /// STDI
    pub stn_device: String,

    pub has_voltage: bool,
    /// ATRV, volts.
    pub voltage: f64,

    /// Round trip of "0100", averaged over a few tries, in milliseconds.
    /// Only measured when Elm327 has a connection to a control unit.
    pub round_trip_samples: i32,
    pub round_trip_ms: f64,
    /// The same with the expected number of answers appended ("0100 1").
    pub response_count_hint: bool,
    pub round_trip_with_hint_ms: f64,

    /// Answered "OK" to a command that does not exist.
    pub accepts_unknown_commands: bool,
    pub checks: Vec<CommandCheck>,
    /// Highest command set fully answered.
    pub behaves_like_level: i32,

    /// What was observed, plain sentences.
    pub facts: Vec<BilingualText>,
    /// Settings this adapter allows for more speed.
    pub speed_tips: Vec<BilingualText>,
    /// Hedged conclusion.
    pub verdict: BilingualText,
}

impl Default for AdapterReport {
    fn default() -> Self {
        Self {
            reachable: false,
            version_text: String::new(),
            description: String::new(),
            claimed_level: 0,
            claimed_version_exists: true,
            is_stn: false,
            stn_id: String::new(),
            stn_device: String::new(),
            has_voltage: false,
            voltage: 0.0,
            round_trip_samples: 0,
            round_trip_ms: 0.0,
            response_count_hint: false,
            round_trip_with_hint_ms: 0.0,
            accepts_unknown_commands: false,
            checks: Vec::new(),
            behaves_like_level: 0,
            facts: Vec::new(),
            speed_tips: Vec::new(),
            verdict: BilingualText::default(),
        }
    }
}

/// What a correct answer to a check looks like.
#[derive(Clone, Copy)]
enum Expect {
    /// "OK"
    Ok,
    /// A table of "nn:vv" entries (ATPPS).
    Table,
    /// "ON" or "OFF" (ATIGN).
    OnOff,
    /// One hex byte (ATAMC).
    HexByte,
}

struct CheckSpec {
    command: &'static str,
    level: i32,
    expect: Expect,
    purpose: Text,
}

// Version-dependent commands, oldest first. Every one is read-only or sets
// the value that Elm327::connect (or the power-on default) has already set,
// so running them changes nothing. Versions follow the ELM327 data sheet.
const CHECKS: [CheckSpec; 10] = [
    CheckSpec {
        command: "ATPPS",
        level: 110,
        expect: Expect::Table,
        purpose: Text::new(
            "Übersicht der programmierbaren Parameter (nur lesen)",
            "Summary of the programmable parameters (read only)",
        ),
    },
    CheckSpec {
        command: "ATKW1",
        level: 120,
        expect: Expect::Ok,
        purpose: Text::new(
            "Schlüsselbytes beim K-Line-Aufbau prüfen (Standardwert)",
            "Check key words on K-Line init (default value)",
        ),
    },
    CheckSpec {
        command: "ATS0",
        level: 130,
        expect: Expect::Ok,
        purpose: Text::new(
            "Leerzeichen in Antworten weglassen (schon eingestellt)",
            "Leave out spaces in responses (already set)",
        ),
    },
    CheckSpec {
        command: "ATD0",
        level: 130,
        expect: Expect::Ok,
        purpose: Text::new(
            "CAN-Datenlänge nicht anzeigen (Standardwert)",
            "Do not show the CAN data length (default)",
        ),
    },
    CheckSpec {
        command: "ATFE",
        level: 131,
        expect: Expect::Ok,
        purpose: Text::new("Gemerkte Ereignisse vergessen", "Forget events"),
    },
    CheckSpec {
        command: "ATCSM1",
        level: 140,
        expect: Expect::Ok,
        purpose: Text::new(
            "Stilles Mithören auf dem CAN-Bus (Standardwert)",
            "Silent CAN monitoring (default)",
        ),
    },
    CheckSpec {
        command: "ATIGN",
        level: 140,
        expect: Expect::OnOff,
        purpose: Text::new("Zündungseingang lesen", "Read the ignition input"),
    },
    CheckSpec {
        command: "ATCRA",
        level: 142,
        expect: Expect::Ok,
        purpose: Text::new(
            "CAN-Empfangsfilter zurücksetzen (Standardwert)",
            "Reset the CAN receive filter (default)",
        ),
    },
    CheckSpec {
        command: "ATJHF1",
        level: 142,
        expect: Expect::Ok,
        purpose: Text::new(
            "J1939-Kopfzeilen formatieren (Standardwert)",
            "Format J1939 headers (default)",
        ),
    },
    CheckSpec {
        command: "ATAMC",
        level: 200,
        expect: Expect::HexByte,
        purpose: Text::new(
            "Zähler der Busaktivität anzeigen",
            "Show the activity monitor count",
        ),
    },
];

/// The highest level the checks above can tell apart.
const HIGHEST_TESTED: i32 = 200;

/// Versions ELM Electronics actually released, as far as Caruspex knows.
const RELEASED: [i32; 12] = [100, 110, 120, 121, 130, 131, 140, 142, 200, 210, 220, 230];

fn first_line(result: &ElmResult) -> String {
    result.lines.first().cloned().unwrap_or_default()
}

fn upper(s: &str) -> String {
    s.to_ascii_uppercase()
}

fn answered_as_expected(expect: Expect, line: &str) -> bool {
    let up = upper(line);
    match expect {
        Expect::Ok => up == "OK",
        Expect::Table => up.contains(':'),
        Expect::OnOff => up == "ON" || up == "OFF",
        Expect::HexByte => {
            !up.is_empty() && up.len() <= 2 && up.chars().all(|c| c.is_ascii_hexdigit())
        }
    }
}

/// The leading number of a text like `strtod` reads it ("14.1V" -> 14.1).
fn leading_number(text: &str) -> f64 {
    let t = text.trim_start();
    let mut end = 0;
    let mut seen_dot = false;
    for (i, c) in t.char_indices() {
        let sign = i == 0 && (c == '+' || c == '-');
        if c.is_ascii_digit() || sign || (c == '.' && !seen_dot) {
            seen_dot |= c == '.';
            end = i + c.len_utf8();
        } else {
            break;
        }
    }
    t[..end].parse().unwrap_or(0.0)
}

/// Average round trip of a request, counting only answers that carry data.
fn measure_round_trip(elm: &mut Elm327, command: &str, tries: i32) -> (f64, i32) {
    let mut total = 0.0;
    let mut good = 0;
    for _ in 0..tries {
        let start = Instant::now();
        let raw = elm.send(command, 3000);
        let elapsed = start.elapsed().as_secs_f64() * 1000.0;
        if raw.status == ElmStatus::AdapterError {
            continue;
        }
        // A connected car usually has the headers on.
        if !decode_messages(&raw.lines, 0x01, elm.header_format()).ok() {
            continue;
        }
        total += elapsed;
        good += 1;
    }
    (
        if good > 0 {
            total / f64::from(good)
        } else {
            0.0
        },
        good,
    )
}

/// "v1.4b" for 142, "v2.1" for 210. Levels are major * 100 + minor * 10 +
/// letter (a = 1, b = 2).
pub fn version_text(level: i32) -> String {
    if level <= 0 {
        return "?".to_string();
    }
    let major = level / 100;
    let minor = (level / 10) % 10;
    let letter = level % 10;
    let mut text = format!("v{major}.{minor}");
    if letter > 0 {
        text.push((b'a' + letter as u8 - 1) as char);
    }
    text
}

/// Parses "ELM327 v1.4b" and similar into a level; 0 if no version is found.
pub fn parse_version_level(text: &str) -> i32 {
    let t = text.as_bytes();
    let mut i = 0;
    while i + 2 < t.len() {
        let at_start = i == 0 || t[i - 1] == b'v' || t[i - 1] == b'V' || t[i - 1] == b' ';
        if !at_start || !t[i].is_ascii_digit() || t[i + 1] != b'.' || !t[i + 2].is_ascii_digit() {
            i += 1;
            continue;
        }
        let mut level = i32::from(t[i] - b'0') * 100 + i32::from(t[i + 2] - b'0') * 10;
        if i + 3 < t.len() {
            let letter = t[i + 3].to_ascii_lowercase();
            if (b'a'..=b'i').contains(&letter) {
                level += i32::from(letter - b'a') + 1;
            }
        }
        return level;
    }
    0
}

/// Runs the test over an open Elm327. Best called right after connect, before
/// header or filter settings are changed: the probe resets the CAN receive
/// filter (ATCRA) as part of the test.
pub fn probe_adapter(elm: &mut Elm327) -> AdapterReport {
    let mut report = AdapterReport::default();

    // --- Identity -----------------------------------------------------------
    let id = elm.send("ATI", 2000);
    if id.status == ElmStatus::AdapterError || id.lines.is_empty() {
        report.verdict = BilingualText::new(
            "Der Adapter antwortet nicht. Ein Test ist so nicht möglich.",
            "The adapter does not answer, so it cannot be tested.",
        );
        return report;
    }
    report.reachable = true;
    report.version_text = first_line(&id);
    report.claimed_level = parse_version_level(&report.version_text);
    report
        .facts
        .push(BilingualText::new("ATI meldet: %1", "ATI reports: %1").with(&id.lines[0]));

    let description = first_line(&elm.send("AT@1", 1500));
    if !description.is_empty() && description != "?" {
        report
            .facts
            .push(BilingualText::new("AT@1 meldet: %1", "AT@1 reports: %1").with(&description));
        report.description = description;
    }

    // Over the network cable the "adapter" is Caruspex's own front end
    // (ENET, DoIP): it answers what Caruspex needs and nothing else, which
    // the checks below would take for a clone.
    if elm.network_car() {
        report.verdict = BilingualText::new(
            "Kein Adapter: Das ist die eigene ELM327-Nachbildung von Caruspex für das Netzwerkkabel (ENET, DoIP). Sie beantwortet nur, was Caruspex braucht, ein Urteil über Original oder Nachbau gibt es hier nicht.",
            "No adapter: this is Caruspex's own ELM327 front end for the network cable (ENET, DoIP). It answers only what Caruspex needs, so there is no verdict on genuine or clone here.",
        );
        return report;
    }

    if report.claimed_level > 0 {
        report.claimed_version_exists = RELEASED.contains(&report.claimed_level);
        if report.claimed_level == 150 {
            report.facts.push(BilingualText::new(
                "Die Version v1.5 hat ELM Electronics nie veröffentlicht. Sie steht fast nur auf Nachbauten.",
                "ELM Electronics never released a v1.5. It appears almost only on clones.",
            ));
        } else if !report.claimed_version_exists {
            report.facts.push(BilingualText::new(
                "Die gemeldete Version %1 ist unter den Caruspex bekannten Versionen des Originals nicht dabei.",
                "The reported version %1 is not among the original versions known to Caruspex.",
            ).with(version_text(report.claimed_level)));
        }
    }

    // --- A command that does not exist ---------------------------------------
    // The original chip answers "?". Some clones say "OK" to anything, and
    // then every "OK" below proves nothing.
    let bogus = upper(&first_line(&elm.send("ATQX", 1500)));
    report.accepts_unknown_commands = bogus == "OK";
    if report.accepts_unknown_commands {
        report.facts.push(BilingualText::new(
            "Auf den erfundenen Befehl ATQX antwortet der Adapter mit OK statt mit ?.",
            "The adapter answers the made-up command ATQX with OK instead of ?.",
        ));
    }

    // --- STN chip? -----------------------------------------------------------
    let sti = first_line(&elm.send("STI", 1500));
    if upper(&sti).starts_with("STN") {
        report.is_stn = true;
        report
            .facts
            .push(BilingualText::new("STI meldet: %1", "STI reports: %1").with(&sti));
        report.stn_id = sti;
        let device = first_line(&elm.send("STDI", 1500));
        if !device.is_empty() && device != "?" {
            report
                .facts
                .push(BilingualText::new("STDI meldet: %1", "STDI reports: %1").with(&device));
            report.stn_device = device;
        }
    }

    // --- Voltage -------------------------------------------------------------
    let rv = first_line(&elm.send("ATRV", 1500));
    if rv.as_bytes().first().is_some_and(|c| c.is_ascii_digit()) {
        report.voltage = leading_number(&rv);
        report.has_voltage = true;
        report.facts.push(
            BilingualText::new(
                "Spannung an der OBD-Buchse: %1 V",
                "Voltage at the OBD socket: %1 V",
            )
            .number(report.voltage, 1),
        );
    }

    // --- Version-dependent commands ------------------------------------------
    for spec in &CHECKS {
        let result = elm.send(spec.command, 1500);
        let response = first_line(&result);
        report.checks.push(CommandCheck {
            command: spec.command.to_string(),
            introduced_in: spec.level,
            supported: result.status != ElmStatus::AdapterError
                && answered_as_expected(spec.expect, &response),
            response,
            purpose: BilingualText::new(spec.purpose.de, spec.purpose.en),
        });
    }

    // Highest level up to which every check passed. Version 1.0 commands are
    // what Elm327::connect itself relies on, so they count as present.
    report.behaves_like_level = 100;
    let first_missing = report
        .checks
        .iter()
        .find(|c| !c.supported)
        .map(|c| c.introduced_in)
        .unwrap_or(0);
    for check in &report.checks {
        if first_missing != 0 && check.introduced_in >= first_missing {
            break;
        }
        report.behaves_like_level = report.behaves_like_level.max(check.introduced_in);
    }

    let missing: Vec<String> = report
        .checks
        .iter()
        .filter(|c| !c.supported)
        .map(|c| format!("{} ({})", c.command, version_text(c.introduced_in)))
        .collect();
    let missing = missing.join(", ");
    let behaves = version_text(report.behaves_like_level);
    if missing.is_empty() {
        report.facts.push(BilingualText::new(
            "Alle geprüften Befehle bis v2.0 werden wie beim Original beantwortet.",
            "Every tested command up to v2.0 is answered like the original.",
        ));
    } else {
        report.facts.push(
            BilingualText::new(
                "Befehlssatz wie %1. Nicht wie beim Original beantwortet: %2.",
                "Command set like %1. Not answered like the original: %2.",
            )
            .with(&behaves)
            .with(missing),
        );
    }

    // --- Round trip ----------------------------------------------------------
    if elm.connected() {
        let (ms, good) = measure_round_trip(elm, "0100", 5);
        report.round_trip_ms = ms;
        report.round_trip_samples = good;
        if good > 0 {
            report.facts.push(
                BilingualText::new(
                    "Antwortzeit auf 0100: im Schnitt %1 ms (%2 Versuche)",
                    "Round trip of 0100: %1 ms on average (%2 tries)",
                )
                .number(ms, 0)
                .with(good),
            );
            // The number of expected answers after the request (v1.3 and
            // later) lets the adapter stop waiting after the first answer.
            let (hinted_ms, hinted) = measure_round_trip(elm, "01001", 3);
            report.round_trip_with_hint_ms = hinted_ms;
            report.response_count_hint = hinted > 0;
            if report.response_count_hint {
                report.facts.push(
                    BilingualText::new(
                        "Mit Antwortzahl (0100 1): im Schnitt %1 ms",
                        "With an answer count (0100 1): %1 ms on average",
                    )
                    .number(hinted_ms, 0),
                );
            }
        }
    }

    // --- Settings for more speed ---------------------------------------------
    if report.response_count_hint && report.round_trip_with_hint_ms + 2.0 < report.round_trip_ms {
        report.speed_tips.push(BilingualText::new(
            "Die Zahl der erwarteten Antworten an die Anfrage hängen (etwa 0100 1). Dann wartet der Adapter nicht auf weitere Steuergeräte: hier %1 statt %2 ms.",
            "Append the number of expected answers to a request (such as 0100 1). The adapter then stops waiting for further control units: %1 instead of %2 ms here.",
        )
        .number(report.round_trip_with_hint_ms, 0)
        .number(report.round_trip_ms, 0));
    }
    if report.behaves_like_level >= 120 && !report.accepts_unknown_commands {
        report.speed_tips.push(BilingualText::new(
            "Die schärfere adaptive Zeitsteuerung ATAT2 ist vorhanden und verkürzt die Wartezeit weiter. Bei fehlenden Antworten zurück auf ATAT1.",
            "The more aggressive adaptive timing ATAT2 is available and shortens the waiting further. Go back to ATAT1 if answers go missing.",
        ));
    }
    if report.is_stn {
        report.speed_tips.push(BilingualText::new(
            "STN-Chip: Mit STBR lässt sich die serielle Geschwindigkeit für diese Sitzung erhöhen, bei USB- und seriellen Verbindungen bis in den Megabit-Bereich. Bluetooth und WLAN bestimmen ihr Tempo selbst. Dauerhaft gespeichert wird dabei nichts (das täte erst STSBR). Caruspex stellt das nicht selbst um.",
            "STN chip: STBR raises the serial speed for this session, into the megabit range on USB and serial connections. Bluetooth and Wi-Fi set their own speed. Nothing is stored permanently (STSBR would do that). Caruspex does not change it itself.",
        ));
        report.speed_tips.push(BilingualText::new(
            "STN-Chips verarbeiten Anfragen deutlich schneller als ELM327-Nachbauten und puffern mehr. Kürzere Abfrageintervalle sind hier unbedenklich.",
            "STN chips process requests much faster than ELM327 clones and buffer more. Shorter polling intervals are fine here.",
        ));
    }

    // --- Verdict -------------------------------------------------------------
    let claimed = version_text(report.claimed_level);
    let comparable = report.claimed_level.min(HIGHEST_TESTED);
    report.verdict = if report.accepts_unknown_commands {
        BilingualText::new(
            "Der Adapter nennt sich %1, bestätigt aber auch Befehle, die es nicht gibt. Welche Funktionen er wirklich beherrscht, lässt sich deshalb nicht verlässlich prüfen. Das ist typisch für einfache Nachbauten.",
            "The adapter calls itself %1 but also confirms commands that do not exist. Which functions it really has therefore cannot be tested reliably. This is typical of simple clones.",
        )
        .with(&report.version_text)
    } else if report.is_stn {
        let name = if report.stn_device.is_empty() {
            report.stn_id.clone()
        } else {
            report.stn_device.clone()
        };
        BilingualText::new(
            "STN-Chip (%1): kein ELM327 und auch kein Nachbau, sondern ein eigener, kompatibler Chip von ScanTool.net. Er beantwortet die ELM327-Befehle wie %2.",
            "STN chip (%1): not an ELM327 and not a clone either, but an independent compatible chip by ScanTool.net. It answers the ELM327 commands like %2.",
        )
        .with(name)
        .with(behaves)
    } else if report.claimed_level == 0 {
        BilingualText::new(
            "Der Adapter nennt keine erkennbare ELM327-Version. Er beantwortet die Befehle wie ein ELM327 %1.",
            "The adapter reports no recognizable ELM327 version. It answers the commands like an ELM327 %1.",
        )
        .with(behaves)
    } else if report.claimed_level == 150 {
        BilingualText::new(
            "Wahrscheinlich ein Nachbau: Er meldet v1.5, eine Version, die es vom Original nie gab, und verhält sich wie ein ELM327 %1.",
            "Probably a clone: it reports v1.5, a version the original never had, and behaves like an ELM327 %1.",
        )
        .with(behaves)
    } else if report.behaves_like_level < comparable {
        let from = version_text(first_missing);
        BilingualText::new(
            "Wahrscheinlich ein Nachbau, der sich als %1 ausgibt, sich aber wie %2 verhält: Befehle ab %3 fehlen oder werden anders beantwortet.",
            "Probably a clone that claims %1 but behaves like %2: commands from %3 on are missing or answered differently.",
        )
        .with(claimed)
        .with(behaves)
        .with(from)
    } else if report.behaves_like_level > report.claimed_level {
        BilingualText::new(
            "Der Adapter beherrscht mehr, als seine Angabe %1 erwarten lässt (wie %2). Beim Original wäre das nicht so; vermutlich eine abweichende Firmware.",
            "The adapter can do more than its stated %1 suggests (like %2). The original would not; most likely a different firmware.",
        )
        .with(claimed)
        .with(behaves)
    } else if report.claimed_level > HIGHEST_TESTED {
        BilingualText::new(
            "Das Verhalten passt zu einem echten ELM327 %1 (geprüft wurden Befehle bis v2.0). Ein gut gemachter Nachbau lässt sich von außen allerdings nicht sicher davon unterscheiden.",
            "The behaviour matches a genuine ELM327 %1 (commands up to v2.0 were tested). A well-made clone cannot be told apart from the outside with certainty, though.",
        )
        .with(claimed)
    } else {
        BilingualText::new(
            "Das Verhalten passt zu einem echten ELM327 %1. Ein gut gemachter Nachbau lässt sich von außen allerdings nicht sicher davon unterscheiden.",
            "The behaviour matches a genuine ELM327 %1. A well-made clone cannot be told apart from the outside with certainty, though.",
        )
        .with(claimed)
    };
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use caruspex_i18n::with_language;

    #[test]
    fn elm327_version_strings() {
        assert_eq!(parse_version_level("ELM327 v1.5"), 150);
        assert_eq!(parse_version_level("ELM327 v1.4b"), 142);
        assert_eq!(parse_version_level("ELM327 v2.1"), 210);
        assert_eq!(parse_version_level("ELM327 1.3a"), 131);
        assert_eq!(parse_version_level("OBDII"), 0);
        assert_eq!(version_text(142), "v1.4b");
        assert_eq!(version_text(200), "v2.0");
        assert_eq!(version_text(0), "?");
    }

    #[test]
    fn values_are_put_in_when_the_text_is_shown() {
        let text = BilingualText::new("%2 bei %1 V, 100 %, %3", "%1 V for %2, 100%, %3")
            .number(14.06, 1)
            .with("a%1");
        let shown = |language| with_language(language, || text.get());
        // A value may look like a placeholder, and a lone % stays.
        assert_eq!(shown(Language::German), "a%1 bei 14,1 V, 100 %, %3");
        assert_eq!(shown(Language::English), "14.1 V for a%1, 100%, %3");
        assert_eq!(BilingualText::default().get(), "");
    }

    #[test]
    fn the_leading_number_is_read() {
        assert!((leading_number("14.1V") - 14.1).abs() < 1e-9);
        assert_eq!(leading_number("V"), 0.0);
    }

    #[test]
    fn answers_are_judged_like_the_original() {
        assert!(answered_as_expected(Expect::Ok, "ok"));
        assert!(answered_as_expected(Expect::Table, "00:FF F  01:FF F"));
        assert!(answered_as_expected(Expect::OnOff, "OFF"));
        assert!(answered_as_expected(Expect::HexByte, "0A"));
        assert!(!answered_as_expected(Expect::HexByte, "?"));
        assert!(!answered_as_expected(Expect::HexByte, "ABC"));
    }
}
