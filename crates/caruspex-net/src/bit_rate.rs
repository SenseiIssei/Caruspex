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
    /// It listened, nothing at all was on the bus, and nobody had chosen a
    /// bit rate. Asking again with [`RateWish::Chosen`] is worth a try: many
    /// cars are silent at the socket until they are asked.
    pub silent: bool,
}

impl From<String> for NoRate {
    fn from(text: String) -> Self {
        NoRate {
            text,
            silent: false,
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
}

/// The bit rates of cars, trucks and motorcycles, the most common first.
const RATES: [u32; 6] = [500_000, 250_000, 125_000, 1_000_000, 100_000, 83_333];
/// How long the first bit rate is listened to: status frames of a bus that
/// is awake come at least every 200 ms.
const FIRST_LISTEN_MS: u64 = 250;
/// Each further one.
const NEXT_LISTEN_MS: u64 = 130;

/// Listens for the bit rate of the bus and opens the interface for sending.
/// Returns the bit rate, or the reason why nothing may be sent.
pub fn settle(link: &mut dyn RateLink, wish: RateWish) -> Result<u32, NoRate> {
    let first = match wish {
        RateWish::Chosen(rate) => rate,
        RateWish::Heard => RATES[0],
    };
    let mut damaged = false;
    let mut listened = false;
    let rates = std::iter::once(first).chain(RATES.into_iter().filter(|r| *r != first));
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
        let wait = if n == 0 {
            FIRST_LISTEN_MS
        } else {
            NEXT_LISTEN_MS
        };
        if link.receive(wait).is_some() {
            link.start(rate, false).map_err(StartError::text)?;
            return Ok(rate);
        }
        match link.bus_errors() {
            Some(true) => damaged = true,
            // Neither frames nor errors: the bus sleeps, and it sleeps at
            // every other bit rate as well.
            Some(false) if n == 0 => break,
            _ => {}
        }
    }
    if damaged {
        return Err(l(
            "Auf dem CAN-Bus ist Verkehr, aber mit keiner bekannten Bitrate lesbar. Caruspex sendet deshalb nichts. Sind CAN-H und CAN-L richtig angeschlossen, und steckt kein zweites Gerät am Bus?",
            "There is traffic on the CAN bus, but it cannot be read at any known bit rate. So Caruspex sends nothing. Are CAN-H and CAN-L connected the right way round, and is no second device on the bus?",
        )
        .into());
    }
    match wish {
        RateWish::Chosen(rate) => {
            link.start(rate, false).map_err(StartError::text)?;
            Ok(rate)
        }
        RateWish::Heard if listened => Err(NoRate {
            text: l(
                "CAN-Stick gefunden, aber auf dem Bus ist nichts zu hören. Ohne bekannte Bitrate sendet Caruspex nichts. Zündung einschalten, oder unter \"CAN-Interface\" den Stick und die Bitrate selbst wählen (fast alle Autos: 500 kbit/s).",
                "Found a CAN stick, but nothing can be heard on the bus. Caruspex sends nothing without a known bit rate. Switch the ignition on, or choose the stick and the bit rate yourself under \"CAN interface\" (nearly all cars: 500 kbit/s).",
            )
            .into(),
            silent: true,
        }),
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
