//! Which bit rate a CAN bus runs at, found out by listening.
//!
//! A CAN controller that takes part in a bus at the wrong bit rate destroys
//! the frames of everybody else with its error flags. So a stick that can
//! listen without taking part ("listen only": no acknowledge, no error
//! flags) does that first, at one bit rate after the other, and only opens
//! for sending at the rate it understood something at.

use caruspex_i18n::l;

use crate::can_bus::CanLink;

/// Why a [`RateLink`] did not start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartError {
    /// The interface cannot listen without taking part, or does not confirm
    /// that it does. It is closed then.
    NoListening,
    /// The interface does not have this bit rate.
    BitRate(String),
    /// Anything else; another bit rate will not help.
    Failed(String),
}

impl StartError {
    pub fn text(self) -> String {
        match self {
            StartError::NoListening => l(
                "Dieses CAN-Interface kann nicht nur zuhören.",
                "This CAN interface cannot just listen.",
            )
            .into(),
            StartError::BitRate(text) | StartError::Failed(text) => text,
        }
    }
}

/// Why [`settle`] did not open an interface for sending.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoRate {
    pub text: String,
    /// It listened, nothing at all was on the bus, and that is not enough
    /// for the [`RateWish`]. After [`RateWish::Heard`] asking again with
    /// [`RateWish::Chosen`] is worth a try: many cars are silent at the
    /// socket until they are asked.
    pub silent: bool,
    /// It got as far as listening: the interface works, the bus is the reason.
    pub listened: bool,
}

/// It listened, and what was (not) on the bus is the reason.
fn after_listening(text: String, silent: bool) -> NoRate {
    NoRate {
        text,
        silent,
        listened: true,
    }
}

impl From<String> for NoRate {
    fn from(text: String) -> Self {
        NoRate {
            text,
            silent: false,
            listened: false,
        }
    }
}

impl From<&str> for NoRate {
    fn from(text: &str) -> Self {
        text.to_string().into()
    }
}

impl From<NoRate> for String {
    fn from(no: NoRate) -> Self {
        no.text
    }
}

/// A CAN interface that can change its bit rate and listen without taking
/// part in the bus.
pub trait RateLink: CanLink {
    /// Starts at the bit rate, or starts over at another one. With
    /// `listen_only` nothing at all may go out onto the bus; an interface
    /// that cannot promise that returns [`StartError::NoListening`].
    fn start(&mut self, bitrate: u32, listen_only: bool) -> Result<(), StartError>;
    /// Whether the controller saw damaged frames since the last call; `None`
    /// if it does not tell.
    fn bus_errors(&mut self) -> Option<bool> {
        None
    }
}

/// The bit rate to settle on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RateWish {
    /// Chosen by the user: right unless the bus says otherwise. A car behind
    /// a gateway is silent at the socket until it is asked, so silence is no
    /// reason to refuse.
    Chosen(u32),
    /// Nobody chose one (the search for an adapter): nothing is sent unless
    /// the bus was understood.
    Heard,
    /// A truck (SAE J1939), with the bit rate the user chose. Without one
    /// the interface takes part only in a bus it understood. With one also in
    /// a silent bus, but not when the bus runs at another rate or when what
    /// is on it cannot be read.
    Truck(Option<u32>),
}

/// The bit rates of cars, trucks and motorcycles, the most common first.
const RATES: [u32; 6] = [500_000, 250_000, 125_000, 1_000_000, 100_000, 83_333];
/// How long the first bit rate is listened to: status frames of a bus that
/// is awake come at least every 200 ms.
const FIRST_LISTEN_MS: u64 = 250;
/// Each further one.
const NEXT_LISTEN_MS: u64 = 130;
/// The bit rates of J1939: the black socket (type 1) and the green (type 2).
const TRUCK_RATES: [u32; 2] = [250_000, 500_000];
/// How often [`FIRST_LISTEN_MS`] a truck is listened to at each of them.
/// Three seconds: some units send only every one or two, and with the ignition
/// just on they still start. Damaged frames or a good one end it early.
const TRUCK_LISTENS: u32 = 12;

/// Listens for the bit rate of the bus and opens the interface for sending.
/// Returns the bit rate, or the reason why nothing may be sent.
pub fn settle(link: &mut dyn RateLink, wish: RateWish) -> Result<u32, NoRate> {
    let (first, known): (u32, &[u32]) = match wish {
        RateWish::Chosen(rate) => (rate, &RATES),
        RateWish::Heard => (RATES[0], &RATES),
        RateWish::Truck(rate) => (rate.unwrap_or(TRUCK_RATES[0]), &TRUCK_RATES),
    };
    let truck = matches!(wish, RateWish::Truck(_));
    let mut damaged = false;
    let mut listened = false;
    let rates = std::iter::once(first).chain(known.iter().copied().filter(|r| *r != first));
    for (n, rate) in rates.enumerate() {
        match link.start(rate, true) {
            Ok(()) => {}
            Err(StartError::NoListening) => break,
            Err(StartError::BitRate(text)) if n == 0 => return Err(text.into()),
            Err(StartError::BitRate(_)) => continue,
            Err(StartError::Failed(text)) => return Err(text.into()),
        }
        listened = true;
        link.bus_errors(); // of the rate before
        let (wait, times) = match n {
            _ if truck => (FIRST_LISTEN_MS, TRUCK_LISTENS),
            0 => (FIRST_LISTEN_MS, 1),
            _ => (NEXT_LISTEN_MS, 1),
        };
        let mut errors = None;
        for _ in 0..times {
            if link.receive(wait).is_some() {
                if truck && wish != RateWish::Truck(None) && rate != first {
                    let text = l(
                        "Der Bus des Lkw läuft mit %1 kbit/s, gewählt sind %2 kbit/s. Caruspex hat nur zugehört und nichts gesendet. Bitte %1 kbit/s oder Automatisch wählen.",
                        "The bus of the truck runs at %1 kbit/s, but %2 kbit/s is chosen. Caruspex only listened and sent nothing. Please choose %1 kbit/s or Automatic.",
                    );
                    let text = text.replace("%1", &(rate / 1000).to_string());
                    let text = text.replace("%2", &(first / 1000).to_string());
                    return Err(after_listening(text, false));
                }
                link.start(rate, false).map_err(StartError::text)?;
                return Ok(rate);
            }
            errors = link.bus_errors();
            if errors == Some(true) {
                damaged = true;
                break;
            }
        }
        // Neither frames nor errors: the bus sleeps, and it sleeps at every
        // other bit rate as well. A truck gets the time of both rates, its
        // units may still be waking up.
        if errors == Some(false) && n == 0 && !truck {
            break;
        }
    }
    if damaged && truck {
        return Err(after_listening(l(
            "Auf dem Bus ist Verkehr, aber er ist weder mit 250 noch mit 500 kbit/s lesbar. Caruspex hat nur zugehört und sendet deshalb nichts. Sind CAN-H und CAN-L richtig angeschlossen? Hängt nur ein einziges Steuergerät am Bus, versteht ein zuhörender CAN-Stick nichts, weil niemand die Nachrichten bestätigt.",
            "There is traffic on the bus, but it cannot be read at 250 or 500 kbit/s. Caruspex only listened, so it sends nothing. Are CAN-H and CAN-L connected the right way round? If only a single control unit is on the bus, a listening CAN stick understands nothing, because nobody acknowledges the messages.",
        )
        .into(), false));
    }
    if damaged {
        return Err(after_listening(l(
            "Auf dem CAN-Bus ist Verkehr, aber mit keiner bekannten Bitrate lesbar. Caruspex sendet deshalb nichts. Sind CAN-H und CAN-L richtig angeschlossen, und steckt kein zweites Gerät am Bus?",
            "There is traffic on the CAN bus, but it cannot be read at any known bit rate. So Caruspex sends nothing. Are CAN-H and CAN-L connected the right way round, and is no second device on the bus?",
        )
        .into(), false));
    }
    match wish {
        RateWish::Truck(None) if listened => Err(after_listening(
            l(
                "Auf dem J1939-Bus ist nichts zu hören. Caruspex hat nur zugehört und nichts gesendet: Solange die Bitrate nicht feststeht, könnte der CAN-Stick den Bus stören.\n  - Zündung an? Lkw-Steuergeräte schweigen bei Zündung aus.\n  - Steckt der Adapter über das Adapterkabel in der 9-poligen Diagnosebuchse?",
                "Nothing can be heard on the J1939 bus. Caruspex only listened and sent nothing: as long as the bit rate is not known, the CAN stick could disturb the bus.\n  - Ignition on? Truck control units stay silent with the ignition off.\n  - Is the adapter in the 9-pin diagnostic socket through the adapter cable?",
            )
            .into(),
            true,
        )),
        RateWish::Truck(None) => Err(l(
            "Dieser CAN-Stick kann nicht nur zuhören. Ohne bekannte Bitrate sendet Caruspex nichts. Bitte die Bitrate des Lkw selbst wählen: schwarze Buchse (Typ 1) 250 kbit/s, grüne Buchse (Typ 2) 500 kbit/s.",
            "This CAN stick cannot just listen. Caruspex sends nothing without a known bit rate. Please choose the bit rate of the truck yourself: black socket (type 1) 250 kbit/s, green socket (type 2) 500 kbit/s.",
        )
        .into()),
        RateWish::Chosen(rate) | RateWish::Truck(Some(rate)) => {
            link.start(rate, false).map_err(StartError::text)?;
            Ok(rate)
        }
        RateWish::Heard if listened => Err(after_listening(
            l(
                "CAN-Stick gefunden, aber auf dem Bus ist nichts zu hören. Ohne bekannte Bitrate sendet Caruspex nichts. Zündung einschalten, oder unter \"CAN-Interface\" den Stick und die Bitrate selbst wählen (fast alle Autos: 500 kbit/s).",
                "Found a CAN stick, but nothing can be heard on the bus. Caruspex sends nothing without a known bit rate. Switch the ignition on, or choose the stick and the bit rate yourself under \"CAN interface\" (nearly all cars: 500 kbit/s).",
            )
            .into(),
            true,
        )),
        RateWish::Heard => Err(l(
            "CAN-Stick gefunden, aber er kann nicht nur zuhören. Ohne bekannte Bitrate sendet Caruspex nichts. Bitte unter \"CAN-Interface\" den Stick und die Bitrate selbst wählen (fast alle Autos: 500 kbit/s).",
            "Found a CAN stick, but it cannot just listen. Caruspex sends nothing without a known bit rate. Please choose the stick and the bit rate yourself under \"CAN interface\" (nearly all cars: 500 kbit/s).",
        )
        .into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::can_bus::CanFrame;

    /// A bus at one bit rate and a stick on it.
    struct Stick {
        bus: Option<u32>,
        tells_errors: bool,
        listens: bool,
        at: Option<(u32, bool)>,
        starts: Vec<(u32, bool)>,
    }

    impl Stick {
        fn new(bus: Option<u32>) -> Self {
            Stick {
                bus,
                tells_errors: true,
                listens: true,
                at: None,
                starts: Vec::new(),
            }
        }
        /// Bit rates it took part in the bus at.
        fn sent_at(&self) -> Vec<u32> {
            let open = self.starts.iter().filter(|(_, listen)| !listen);
            open.map(|(rate, _)| *rate).collect()
        }
    }

    impl CanLink for Stick {
        fn send(&mut self, _frame: &CanFrame) -> bool {
            panic!("nothing is sent while the bit rate is looked for");
        }
        fn receive(&mut self, _timeout_ms: u64) -> Option<CanFrame> {
            let (rate, _) = self.at?;
            (self.bus == Some(rate)).then(CanFrame::default)
        }
        fn name(&self) -> String {
            "stick".into()
        }
    }

    impl RateLink for Stick {
        fn start(&mut self, bitrate: u32, listen_only: bool) -> Result<(), StartError> {
            if listen_only && !self.listens {
                self.at = None;
                return Err(StartError::NoListening);
            }
            if bitrate == 83_333 {
                return Err(StartError::BitRate("no such rate".into()));
            }
            self.at = Some((bitrate, listen_only));
            self.starts.push((bitrate, listen_only));
            Ok(())
        }
        fn bus_errors(&mut self) -> Option<bool> {
            let (rate, _) = self.at?;
            self.tells_errors
                .then_some(self.bus.is_some_and(|bus| bus != rate))
        }
    }

    #[test]
    fn the_rate_that_was_heard_wins_over_the_chosen_one() {
        let mut stick = Stick::new(Some(250_000));
        assert_eq!(settle(&mut stick, RateWish::Chosen(500_000)), Ok(250_000));
        assert_eq!(stick.sent_at(), [250_000]);
        let mut stick = Stick::new(Some(125_000));
        assert_eq!(settle(&mut stick, RateWish::Heard), Ok(125_000));
        assert_eq!(stick.sent_at(), [125_000]);
    }

    #[test]
    fn on_a_silent_bus_only_a_chosen_rate_is_used() {
        let mut stick = Stick::new(None);
        assert_eq!(settle(&mut stick, RateWish::Chosen(250_000)), Ok(250_000));
        // No errors either: the other bit rates are not tried.
        assert_eq!(stick.starts, [(250_000, true), (250_000, false)]);

        let mut stick = Stick::new(None);
        assert!(settle(&mut stick, RateWish::Heard).unwrap_err().silent);
        assert!(stick.sent_at().is_empty());

        // One that does not tell about errors listens at every rate it has.
        let mut stick = Stick::new(None);
        stick.tells_errors = false;
        assert_eq!(settle(&mut stick, RateWish::Chosen(500_000)), Ok(500_000));
        assert_eq!(stick.starts.len(), 6);
        assert_eq!(stick.sent_at(), [500_000]);
    }

    #[test]
    fn traffic_nobody_understands_keeps_the_stick_quiet() {
        let mut stick = Stick::new(Some(33_333));
        for wish in [RateWish::Chosen(500_000), RateWish::Heard] {
            // Not silent: a bit rate of one's own would only disturb.
            assert!(!settle(&mut stick, wish).unwrap_err().silent);
        }
        assert!(stick.sent_at().is_empty());
    }

    #[test]
    fn on_a_truck_nothing_is_sent_before_the_bus_was_heard() {
        for tells_errors in [true, false] {
            for bus in [250_000, 500_000] {
                for chosen in [None, Some(bus)] {
                    let mut stick = Stick::new(Some(bus));
                    stick.tells_errors = tells_errors;
                    assert_eq!(settle(&mut stick, RateWish::Truck(chosen)), Ok(bus));
                    assert_eq!(stick.sent_at(), [bus]);
                }
            }
        }
    }

    #[test]
    fn a_truck_that_is_silent_or_runs_at_another_rate() {
        for tells_errors in [true, false] {
            let truck = |bus: Option<u32>, chosen: Option<u32>| {
                let mut stick = Stick::new(bus);
                stick.tells_errors = tells_errors;
                (settle(&mut stick, RateWish::Truck(chosen)), stick)
            };
            // Automatic and silent.
            let (result, stick) = truck(None, None);
            assert!(result.unwrap_err().silent);
            assert_eq!(stick.starts, [(250_000, true), (500_000, true)]);
            // Chosen and silent: it listens at both, then takes part.
            let (result, stick) = truck(None, Some(500_000));
            assert_eq!(result, Ok(500_000));
            let listened = [(500_000, true), (250_000, true)];
            assert_eq!(stick.starts[..2], listened);
            assert_eq!(stick.starts[2..], [(500_000, false)]);
            // Chosen, and the bus runs at the other one.
            let (result, stick) = truck(Some(500_000), Some(250_000));
            let no = result.unwrap_err();
            assert!(no.listened && !no.silent && no.text.contains("500 kbit/s"));
            assert!(stick.sent_at().is_empty());
        }
        // Chosen, and what is on the bus cannot be read.
        let mut stick = Stick::new(Some(125_000));
        let no = settle(&mut stick, RateWish::Truck(Some(250_000))).unwrap_err();
        assert!(no.listened && !no.silent);
        assert!(stick.sent_at().is_empty());
        // Traffic at a rate no truck has.
        let mut stick = Stick::new(Some(125_000));
        let no = settle(&mut stick, RateWish::Truck(None)).unwrap_err();
        assert!(!no.silent);
        assert!(stick.sent_at().is_empty());
        // One that cannot listen needs a choice.
        let mut stick = Stick::new(Some(250_000));
        stick.listens = false;
        assert!(settle(&mut stick, RateWish::Truck(None)).is_err());
        assert!(stick.starts.is_empty());
        let chosen = RateWish::Truck(Some(250_000));
        assert_eq!(settle(&mut stick, chosen), Ok(250_000));
    }

    #[test]
    fn a_stick_that_cannot_listen_opens_only_at_a_chosen_rate() {
        let mut stick = Stick::new(Some(500_000));
        stick.listens = false;
        assert!(!settle(&mut stick, RateWish::Heard).unwrap_err().silent);
        assert!(stick.starts.is_empty());
        assert_eq!(settle(&mut stick, RateWish::Chosen(500_000)), Ok(500_000));
        assert_eq!(stick.sent_at(), [500_000]);
        // A rate it does not have is said, not replaced.
        stick.listens = true;
        assert_eq!(
            settle(&mut stick, RateWish::Chosen(83_333)),
            Err("no such rate".into())
        );
    }
}
