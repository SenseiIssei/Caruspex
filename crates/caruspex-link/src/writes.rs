//! The fixed list of what Caruspex may write to a car, and the only way
//! there: [`Elm327::write_to_car`].
//!
//! The list is part of the program. There is no file for it, nothing loads
//! into it, and nobody can hand over an identifier or a value: a caller names
//! an entry, and the address and the bytes come from here. Everything else
//! that could change something in a car is refused by [`Elm327::send`]
//! ([`crate::guard::may_leave`]), whoever asks.
//!
//! **Today nothing is written to a real car.** The list has one entry, made
//! up for the demo car, and [`Elm327::write_to_car`] only works while the
//! transport says that it is the demo car ([`Transport::is_demo_car`]). Only
//! the demo car says so; the tests hold on to both.
//!
//! **Before the first entry for a real car**, every place that sends a lone
//! carriage return has to go or to be shown harmless. An ELM327 repeats its
//! last command on one, and the adapter keeps that command, because it has
//! its power from the car: a write that was the last command would go out a
//! second time. The app begins a connection with ATI while a saved write is
//! open ([`Elm327::set_unfinished_write`]). Still open are:
//!
//! - a connection that knows nothing of that record: the command line
//!   (`find_baud` and connecting), another installation, another program;
//! - the search for SLCAN adapters (`probe_slcan` in caruspex-net), which
//!   begins with three of them;
//! - the end of listening ([`Elm327::monitor_lines`], J1939) and of a frame
//!   (`elm_can` in caruspex-net), when the adapter was done just before.
//!
//! A protocol on which the adapter sends the typed bytes as they are (the user
//! protocols B and C, some presets of an STN chip) is refused by
//! [`Elm327::send`]: what looks like a request that reads could be a whole
//! frame with another service there.
//!
//! What may never get into the list: mileage, immobiliser and keys, airbag
//! and crash data, coding of brakes and steering, switching off emission
//! control, flashing, and any way around a protected gateway or an access
//! code.
//!
//! [`Transport::is_demo_car`]: crate::Transport::is_demo_car
//! [`Elm327::send`]: crate::Elm327::send
//! [`Elm327::set_unfinished_write`]: crate::Elm327::set_unfinished_write
//! [`Elm327::monitor_lines`]: crate::Elm327::monitor_lines
//! [`Elm327::write_to_car`]: crate::Elm327::write_to_car

/// What an entry of the list is called.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WriteId {
    /// The service reminder of the demo car, an invented control unit.
    DemoServiceReminder,
}

/// One permitted write.
#[derive(Debug)]
pub struct CarWrite {
    pub id: WriteId,
    /// The name in settings and saved files, never shown.
    pub key: &'static str,
    /// The one car it is for.
    pub vin: &'static str,
    /// The control unit, by its request and answer id and its part number
    /// (22 F187).
    pub request: u32,
    pub response: u32,
    pub part_number: &'static str,
    /// The identifier that is read (22) and written (2E).
    pub did: [u8; 2],
    /// The bytes a reset writes: kilometres and days until the next service.
    pub reset: [u8; 4],
    /// The highest kilometres and days a value may have that is put back.
    pub most: [u16; 2],
    /// Where the entry comes from.
    pub source: &'static str,
    /// A test report from a real car, if there is one.
    pub seen_on_a_car: Option<&'static str>,
}

/// The whole list.
pub const WRITES: &[CarWrite] = &[CarWrite {
    id: WriteId::DemoServiceReminder,
    key: "demo-service-reminder",
    vin: "YCXDE15C7MC048217",
    request: 0x690,
    response: 0x698,
    part_number: "CX9 000 001 S",
    did: [0xFD, 0x10],
    // 15000 km, 365 days
    reset: [0x3A, 0x98, 0x01, 0x6D],
    most: [30_000, 730],
    source: "made up for the demo car of this project (MIT)",
    seen_on_a_car: None,
}];

impl WriteId {
    pub fn entry(self) -> &'static CarWrite {
        match self {
            WriteId::DemoServiceReminder => &WRITES[0],
        }
    }

    pub fn from_key(key: &str) -> Option<WriteId> {
        WRITES.iter().find(|w| w.key == key).map(|w| w.id)
    }
}

impl CarWrite {
    /// Whether these four bytes are a value this control unit may have.
    pub fn in_range(&self, value: [u8; 4]) -> bool {
        let [km_high, km_low, days_high, days_low] = value;
        u16::from_be_bytes([km_high, km_low]) <= self.most[0]
            && u16::from_be_bytes([days_high, days_low]) <= self.most[1]
    }

    /// The request that reads the value.
    pub fn read_request(&self) -> [u8; 3] {
        [0x22, self.did[0], self.did[1]]
    }
}

/// What to write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriteValue {
    /// The fixed bytes of the entry.
    Reset,
    /// A value that was read and saved before; only within the range of the
    /// entry.
    PutBack([u8; 4]),
}

/// How a write ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WriteAnswer {
    /// Nothing left the program, and why.
    NotSent(String),
    /// The control unit confirmed it. What it holds now has to be read.
    Confirmed,
    /// The control unit refused it, with its negative response code.
    Refused(u8),
    /// No usable answer: it may have been written or not. Only reading tells.
    Unknown,
}
