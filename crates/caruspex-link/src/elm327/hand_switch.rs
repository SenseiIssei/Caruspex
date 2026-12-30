//! Adapters with a switch marked HS/MS, which puts an ELM327 on pins 3 and 11
//! of the OBD socket by hand. The adapter does not know where it stands, so it
//! is found out by listening.
//!
//! 125 kbit is no protocol of its own on an ELM327. After its data sheet (ELM
//! Electronics, "Programmable Parameters", 2C and 2D) `ATPB 81 04` makes the
//! user protocol B one: 81 is 11 bit ids, eight bytes and the format of
//! ISO 15765-4, 04 divides 500 kbit by four. With that format the adapter puts
//! the length in front by itself as in protocol 6, so every request is checked
//! as before ([`crate::guard`]). [`Elm327::send`] goes on refusing `ATPB`; only
//! this file sends this one setting. `ATTP` does not store the protocol, the
//! next program finds the adapter as it was.
//!
//! At a wrong bit rate a request would disturb what the units say to each
//! other. While listening the adapter is silent (`ATCSM1`), and at 125 kbit
//! nothing is asked before the car was heard there.

use caruspex_i18n::l;

use super::stn::is_message;
use super::{DEFAULT_SEND_TIMEOUT_MS, Elm327, SECOND_PAIR_RATES, answered_ok};

const SLOW_PAIR: &str = "ATPB8104";
const LISTEN_MS: u64 = 400;
const LISTEN_MESSAGES: usize = 8;

/// Where the switch of the adapter stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandSwitch {
    /// On HS: the engine answers.
    FirstPair,
    /// On MS. `heard` is false when nobody speaks there unasked; the adapter
    /// is at 500 kbit then.
    SecondPair { rate: u32, heard: bool },
}

impl Elm327 {
    /// Whether an adapter like this one may have the switch: any plain
    /// ELM327 at a car with 11 bit ids at 500 kbit. An OBDLink has none.
    pub fn may_have_hand_switch(&self) -> bool {
        self.connected
            && self.protocol_id == '6'
            && !self.listen_only
            && !self.network_car()
            && !self.stn
    }

    /// Finds out where the switch stands and leaves the adapter at the bit
    /// rate of that pair.
    pub fn read_hand_switch(&mut self) -> Result<HandSwitch, String> {
        // Not sure to be silent, it must not listen at a wrong bit rate.
        if !self.may_have_hand_switch() || !answered_ok(&self.at("CSM1", DEFAULT_SEND_TIMEOUT_MS)) {
            return Err(cannot_do_it());
        }
        self.at("AR", DEFAULT_SEND_TIMEOUT_MS);
        self.slow_pair()?;
        if self.hears_the_car() {
            return Ok(HandSwitch::SecondPair {
                rate: SECOND_PAIR_RATES[0],
                heard: true,
            });
        }
        self.leave_slow_pair()?;
        let heard = self.hears_the_car();
        if self.request("0100", 0x01, 2000).ok() || self.interrupted() || self.link_lost() {
            return Ok(HandSwitch::FirstPair);
        }
        Ok(HandSwitch::SecondPair {
            rate: SECOND_PAIR_RATES[1],
            heard,
        })
    }

    fn hears_the_car(&mut self) -> bool {
        let heard = self.monitor_lines(LISTEN_MS, LISTEN_MESSAGES);
        // A single one may be noise that looks like a message.
        heard.iter().filter(|line| is_message(line)).count() >= 2
    }

    fn slow_pair(&mut self) -> Result<(), String> {
        self.at("PC", DEFAULT_SEND_TIMEOUT_MS);
        // Not through `send`, which refuses both.
        if !answered_ok(&self.send_line(SLOW_PAIR, DEFAULT_SEND_TIMEOUT_MS)) {
            return Err(cannot_do_it());
        }
        self.on_slow_pair = true;
        if !answered_ok(&self.send_line("ATTPB", DEFAULT_SEND_TIMEOUT_MS)) {
            self.leave_slow_pair()?;
            return Err(cannot_do_it());
        }
        Ok(())
    }

    /// Back to 500 kbit. An adapter that does not confirm it gets no request
    /// any more.
    pub fn leave_slow_pair(&mut self) -> Result<(), String> {
        if !self.on_slow_pair {
            return Ok(());
        }
        self.at("PC", DEFAULT_SEND_TIMEOUT_MS);
        let back = ["TP6", "SP6"]
            .iter()
            .any(|command| answered_ok(&self.at(command, DEFAULT_SEND_TIMEOUT_MS)));
        if !back {
            self.give_up();
            return Err(cannot_do_it());
        }
        self.on_slow_pair = false;
        Ok(())
    }
}

fn cannot_do_it() -> String {
    l(
        "Der Adapter kann die Geschwindigkeit dieses CAN-Busses nicht einstellen.",
        "The adapter cannot set the speed of this CAN bus.",
    )
    .to_string()
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;
    use crate::Transport;

    /// An adapter whose switch stands on one of the pairs of a car.
    struct Switched {
        /// The bit rate of the pair in kbit and whether units speak there.
        pair: (u32, bool),
        engine: bool,
        refuses: &'static str,
        slow: bool,
        pending: Vec<u8>,
        sent: Arc<Mutex<Vec<String>>>,
    }

    impl Transport for Switched {
        fn write(&mut self, data: &[u8]) -> bool {
            let line = String::from_utf8_lossy(data).trim().to_string();
            if line.is_empty() {
                self.pending.extend(b"STOPPED\r\r>");
                return true;
            }
            let fits = self.pair.0 == if self.slow { 125 } else { 500 };
            let answer = match line.as_str() {
                refused if refused == self.refuses => "?",
                "ATTPB" => {
                    self.slow = true;
                    "OK"
                }
                "ATTP6" | "ATSP6" => {
                    self.slow = false;
                    "OK"
                }
                "ATMA" if fits && self.pair.1 => "3B 3 40 00\r3B 3 41 00\r3B 3 42 00",
                "ATMA" if !fits && self.pair.1 => "CAN ERROR",
                "ATMA" => "",
                "0100" if fits && self.engine => "41 00 BE 1F A8 13",
                "0100" => "NO DATA",
                _ => "OK",
            };
            self.sent.lock().unwrap().push(line.clone());
            self.pending.extend(answer.as_bytes());
            if line != "ATMA" || answer == "CAN ERROR" {
                self.pending.extend(b"\r\r>");
            } else if !answer.is_empty() {
                self.pending.push(b'\r');
            }
            true
        }
        fn read(&mut self, _: u64) -> Vec<u8> {
            if self.pending.is_empty() {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            std::mem::take(&mut self.pending)
        }
        fn flush_input(&mut self) {
            self.pending.clear();
        }
        fn name(&self) -> String {
            "switched".into()
        }
    }

    type Outcome = (Result<HandSwitch, String>, Vec<String>, bool);

    fn read(pair: (u32, bool), engine: bool, refuses: &'static str) -> Outcome {
        let sent = Arc::new(Mutex::new(Vec::new()));
        let mut elm = Elm327::new();
        elm.transport = Some(Box::new(Switched {
            pair,
            engine,
            refuses,
            slow: false,
            pending: Vec::new(),
            sent: sent.clone(),
        }));
        elm.connected = true;
        elm.protocol_id = '6';
        let found = elm.read_hand_switch();
        let sent = sent.lock().unwrap().clone();
        (found, sent, elm.known_lost())
    }

    /// The requests sent while the adapter was at 125 kbit.
    fn asked_slowly(sent: &[String]) -> usize {
        let mut slow = false;
        let mut asked = 0;
        for line in sent {
            match line.as_str() {
                "ATTPB" => slow = true,
                "ATTP6" | "ATSP6" => slow = false,
                other if slow && !other.starts_with("AT") => asked += 1,
                _ => {}
            }
        }
        asked
    }

    #[test]
    fn the_switch_is_read_by_listening_before_anything_is_asked() {
        let second = |rate, heard| Ok(HandSwitch::SecondPair { rate, heard });
        for (pair, engine, want) in [
            ((500, true), true, Ok(HandSwitch::FirstPair)),
            // A newer Ford behind its gateway: nobody speaks unasked.
            ((500, false), true, Ok(HandSwitch::FirstPair)),
            ((125, true), false, second(125_000, true)),
            ((500, true), false, second(500_000, true)),
            ((125, false), false, second(500_000, false)),
        ] {
            let (found, sent, lost) = read(pair, engine, "");
            assert_eq!(found, want, "{pair:?}");
            assert_eq!(asked_slowly(&sent), 0, "{sent:?}");
            assert!(!lost);
            let silent = sent.iter().position(|c| c == "ATCSM1").unwrap();
            assert!(silent < sent.iter().position(|c| c == "ATMA").unwrap());
            if pair == (125, true) {
                assert!(!sent.iter().any(|c| c == "0100"), "{sent:?}");
            }
        }
    }

    #[test]
    fn an_adapter_that_cannot_do_it_listens_and_asks_nothing() {
        for refuses in ["ATCSM1", "ATPB8104", "ATTPB"] {
            let (found, sent, lost) = read((500, true), true, refuses);
            assert!(found.is_err(), "{refuses}");
            assert!(!lost);
            assert!(!sent.iter().any(|c| c == "ATMA" || c == "0100"), "{sent:?}");
        }
    }

    #[test]
    fn only_this_way_sets_the_user_protocol() {
        let sent = Arc::new(Mutex::new(Vec::new()));
        let mut elm = Elm327::new();
        elm.transport = Some(Box::new(Switched {
            pair: (500, true),
            engine: true,
            refuses: "",
            slow: false,
            pending: Vec::new(),
            sent: sent.clone(),
        }));
        elm.connected = true;
        elm.protocol_id = '6';
        for command in ["ATPB8104", "ATPBC004", "ATTPB", "ATSPB"] {
            assert!(!elm.send(command, 500).ok(), "{command}");
            assert!(elm.send_by_hand(command, 500).is_err(), "{command}");
        }
        assert!(sent.lock().unwrap().is_empty());
    }
}
