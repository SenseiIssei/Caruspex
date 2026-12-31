//! A KKL cable that answers like an ELM327. The cable has no chip of its
//! own for OBD: whoever holds the session with the engine unit gives the
//! answers ([`ObdSource`]), and [`KlineElm`] puts them into the lines an
//! ELM327 on the K-line would show.
//!
//! Only reads. Everything but the reading services stops here, whatever the
//! source would do with it.

use std::sync::{Arc, Mutex, MutexGuard};

use caruspex_link::{ObdSource, Transport};

use crate::elm_front::{self, ElmBackend, ElmFront};

/// Recordings and other programs that borrow the connection show it, so it
/// says what the cable is. The driver looks for "ELM" in it.
const BANNER: &str = "KKL cable (answers like ELM327 v2.1)";
/// Live values, freeze frame, stored and pending codes, vehicle data.
const READING_SERVICES: [u8; 5] = [0x01, 0x02, 0x03, 0x07, 0x09];
/// "Service not supported" (ISO 14230-3).
const NOT_SUPPORTED: u8 = 0x11;
/// SAE J1979 on the K-line: answer to the tester (48 6B), from the engine.
const ANSWER_HEADER: [u8; 3] = [0x48, 0x6B, 0x10];

/// The ELM327 front end. The source is shared: the owner of the connection
/// keeps the session alive between two requests and lends the line to
/// another page.
pub struct KlineElm<S: ObdSource + ?Sized> {
    source: Arc<Mutex<S>>,
    name: String,
    front: ElmFront,
}

impl<S: ObdSource + ?Sized> KlineElm<S> {
    pub fn new(source: Arc<Mutex<S>>, name: impl Into<String>) -> Self {
        Self {
            source,
            name: name.into(),
            front: ElmFront::new(),
        }
    }

    fn source(&self) -> MutexGuard<'_, S> {
        self.source.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn line(&self, data: &[u8]) -> String {
        if !self.front.headers {
            return self.front.hex(data);
        }
        let mut frame = ANSWER_HEADER.to_vec();
        frame.extend_from_slice(data);
        let sum = frame.iter().fold(0u8, |sum, b| sum.wrapping_add(*b));
        frame.push(sum);
        self.front.hex(&frame)
    }
}

impl<S: ObdSource + ?Sized> ElmBackend for KlineElm<S> {
    fn front(&mut self) -> &mut ElmFront {
        &mut self.front
    }

    fn at(&mut self, command: &str) -> Vec<String> {
        let line = |text: &str| vec![text.to_string()];
        match command {
            "Z" | "WS" => {
                self.front.reset();
                return line(BANNER);
            }
            "D" => {
                self.front.reset();
                return line("OK");
            }
            "I" => return line(BANNER),
            "@1" => return line("Caruspex KKL"),
            "DP" => return vec![self.source().protocol()],
            // ISO 9141-2: the K-line with the 5-baud wake-up.
            "DPN" => return line("3"),
            "RV" => {
                let volts = self.source().voltage();
                return vec![volts.map_or("?".into(), |v| format!("{v:.1}V"))];
            }
            _ => {}
        }
        // Settings that change nothing here. No header: requests go to the
        // engine unit only, and one for another unit must not end there.
        const ACCEPTED: [&str; 11] = [
            "SP", "TP", "AT", "ST", "PC", "M0", "AL", "NL", "R1", "SW", "KW",
        ];
        if ACCEPTED.iter().any(|a| command.starts_with(a)) {
            return line("OK");
        }
        line("?")
    }

    fn formatted(&mut self, bytes: &[u8]) -> Vec<String> {
        let Some(&service) = bytes.first() else {
            return vec!["?".into()];
        };
        if !READING_SERVICES.contains(&service) {
            return vec![self.line(&[0x7F, service, NOT_SUPPORTED])];
        }
        let answers = self.source().request(bytes);
        if answers.is_empty() {
            return vec!["NO DATA".into()];
        }
        answers.iter().map(|a| self.line(a)).collect()
    }

    /// Raw frames are a matter of CAN.
    fn raw(&mut self, _bytes: &[u8]) -> Vec<String> {
        vec!["?".into()]
    }
}

impl<S: ObdSource + ?Sized> Transport for KlineElm<S> {
    fn write(&mut self, data: &[u8]) -> bool {
        elm_front::respond(self, data);
        true
    }

    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        // The answer is complete when write returns.
        if self.front.pending.is_empty() {
            caruspex_link::timing::sleep_ms(timeout_ms.min(20));
        }
        std::mem::take(&mut self.front.pending)
    }

    fn flush_input(&mut self) {
        self.front.pending.clear();
    }

    fn name(&self) -> String {
        self.name.clone()
    }

    fn lost(&mut self) -> bool {
        self.source().lost()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use caruspex_link::Elm327;

    #[derive(Default)]
    struct Car {
        asked: Vec<Vec<u8>>,
    }

    impl ObdSource for Car {
        fn request(&mut self, request: &[u8]) -> Vec<Vec<u8>> {
            self.asked.push(request.to_vec());
            match request {
                [0x01, 0x00] => vec![vec![0x41, 0x00, 0x08, 0x10, 0, 0]],
                [0x01, 0x0C] => vec![vec![0x41, 0x0C, 0x11, 0xF8]],
                [0x03] => vec![vec![0x43, 0x15, 0x64, 0, 0, 0, 0]],
                _ => Vec::new(),
            }
        }
        fn voltage(&mut self) -> Option<f64> {
            Some(13.8)
        }
        fn protocol(&self) -> String {
            "KWP1281".into()
        }
    }

    fn connected() -> (Elm327, Arc<Mutex<Car>>) {
        let car = Arc::new(Mutex::new(Car::default()));
        let mut elm = Elm327::new();
        elm.connect(Box::new(KlineElm::new(car.clone(), "KKL")), "3")
            .expect("connects");
        car.lock().unwrap().asked.clear();
        (elm, car)
    }

    #[test]
    fn the_elm327_driver_connects_and_reads_through_it() {
        let (mut elm, _car) = connected();
        assert!(!elm.is_can());
        assert_eq!(elm.protocol_text(), "KWP1281");
        assert_eq!(elm.send("ATRV", 1000).lines, ["13.8V"]);
        let rpm = elm.request("010C", 0x01, 1000);
        assert!(rpm.ok());
        assert_eq!(rpm.messages, [vec![0x0C, 0x11, 0xF8]]);
        assert!(!elm.request("0142", 0x01, 1000).ok());
        assert!(elm.set_headers(true));
        let rpm = elm.request("010C", 0x01, 1000);
        assert_eq!(rpm.messages, [vec![0x0C, 0x11, 0xF8]]);
    }

    #[test]
    fn nothing_but_reading_reaches_the_car() {
        let (_, car) = connected();
        let mut front = KlineElm::new(car.clone(), "KKL");
        for service in 0x00..=0xFFu8 {
            let line = format!("{service:02X}00\r");
            elm_front::handle(&mut front, line.as_bytes());
        }
        elm_front::handle(&mut front, b"ATCAF0\r");
        elm_front::handle(&mut front, b"0100\r");
        let services: Vec<u8> = car.lock().unwrap().asked.iter().map(|r| r[0]).collect();
        assert_eq!(services, READING_SERVICES);
    }

    #[test]
    fn a_header_for_another_unit_is_refused() {
        let (_, car) = connected();
        let mut front = KlineElm::new(car, "KKL");
        assert_eq!(elm_front::handle(&mut front, b"ATSH7E0\r"), ["?"]);
        assert_eq!(elm_front::handle(&mut front, b"ATSP3\r"), ["OK"]);
    }
}
