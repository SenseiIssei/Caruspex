//! Simulated KWP1281 control unit for the tests (tests/FakeEcu.*).
//!
//! Reproduces the byte-by-byte rhythm of the real protocol: everything the
//! tester sends comes back as an echo (single-wire line), data bytes are
//! acknowledged with their one's complement, the block end 0x03 is not. This
//! way the state machine can be checked without a car and without a cable.

use std::collections::VecDeque;

use caruspex_link::ByteStream;
use caruspex_protocols::kwp1281::block;

pub(crate) struct FakeEcu {
    // What the simulated device returns on request.
    pub fault_payload: Vec<u8>,
    pub group_payload: Vec<u8>,
    pub supports_basic_setting: bool,
    pub supports_adaptation: bool,
    pub supports_actuator_test: bool,
    /// The data bytes the output test has to carry.
    pub actuator_test_data: Vec<u8>,
    pub adaptation_value: i32,
    /// Title and payload instead of the usual answer.
    pub adaptation_reply: Option<(u8, Vec<u8>)>,
    pub actuator_name: String,
    /// The steps of an output test as an ME7 names them, one block F5 with
    /// a number each, then the end; empty for a unit that sends
    /// `actuator_name`. The next step only comes once the last answer was
    /// acknowledged.
    pub actuator_steps: Vec<u16>,
    /// How long the unit takes before it answers a step.
    pub actuator_delay_ms: u64,
    actuator_unconfirmed: bool,
    /// The next byte takes this long.
    delay_ms: u64,
    pub last_adaptation_channel: i32,
    pub actuator_test_count: i32,
    pub clear_was_called: bool,
    /// Answer the clearing with the list as it is afterwards (these bytes)
    /// instead of a bare acknowledgement.
    pub list_after_clear: Option<Vec<u8>>,
    pub last_group_requested: i32,
    pub last_basic_setting_group: i32,
    pub end_output_count: i32,
    /// Header+body measuring blocks (title 0x02, then 0xF4) instead of
    /// 0xE7, as the ME7 does: set the header to switch it on.
    pub group_header: Vec<u8>,
    pub group_body: Vec<u8>,
    /// Issue 132: a serial port that hands over one more 0x00 after every
    /// 0x00 data byte of the control unit (a break or framing error), in
    /// front of the echo of the tester's acknowledgement.
    pub stray_zero_after_zero: bool,
    /// Issue 69: how often the unit breaks off after length and counter and
    /// starts the block anew, one entry per block it sends (the Climatronic
    /// of the Audi A6 C5). Blocks past the end of the list come cleanly.
    pub repeated_starts: VecDeque<usize>,
    /// Every byte the unit itself has put on the line.
    pub sent: Vec<u8>,
    /// The group whose header went out last.
    /// Groups whose header went out in this session: like some units, the
    /// header comes only on the first read of a group.
    headers_sent: Vec<u8>,

    identification: Vec<String>,
    /// Waiting to be read.
    to_tester: VecDeque<u8>,
    /// Rest of the block we are sending.
    pending_block: VecDeque<u8>,
    incoming: Vec<u8>,
    expected_length: i32,
    /// We have sent and are waiting for the acknowledgement.
    awaiting_ack: bool,
    last_sent: u8,
    /// Next byte is the reply to KW2.
    handshake_pending: bool,
    address: u8,
    counter: u8,
    awake: bool,
    identification_index: usize,
}

impl Default for FakeEcu {
    fn default() -> Self {
        Self::with_identification(&["1C0906032AA ", "SIMOS 1.0 "])
    }
}

impl FakeEcu {
    pub(crate) fn with_identification(identification: &[&str]) -> Self {
        Self {
            fault_payload: vec![0x11, 0x1B, 0x24, 0x00, 0x77, 0xA4],
            group_payload: vec![
                0x01, 0x40, 0x64, 0x05, 0x28, 0x8C, 0x21, 0x00, 0x50, 0x00, 0x00, 0x00,
            ],
            supports_basic_setting: true,
            supports_adaptation: true,
            supports_actuator_test: true,
            actuator_test_data: vec![0x00],
            adaptation_value: 128,
            adaptation_reply: None,
            actuator_name: "Tankentlueftungsventil N80".into(),
            actuator_steps: Vec::new(),
            actuator_delay_ms: 0,
            actuator_unconfirmed: false,
            delay_ms: 0,
            last_adaptation_channel: -1,
            actuator_test_count: 0,
            clear_was_called: false,
            list_after_clear: None,
            last_group_requested: -1,
            last_basic_setting_group: -1,
            end_output_count: 0,
            group_header: Vec::new(),
            group_body: Vec::new(),
            stray_zero_after_zero: false,
            repeated_starts: VecDeque::new(),
            sent: Vec::new(),
            headers_sent: Vec::new(),
            identification: identification.iter().map(|s| s.to_string()).collect(),
            to_tester: VecDeque::new(),
            pending_block: VecDeque::new(),
            incoming: Vec::new(),
            expected_length: -1,
            awaiting_ack: false,
            last_sent: 0,
            handshake_pending: false,
            address: 0,
            counter: 0,
            awake: false,
            identification_index: 0,
        }
    }

    pub(crate) fn woken_address(&self) -> u8 {
        self.address
    }

    fn queue(&mut self, value: u8) {
        self.to_tester.push_back(value);
    }

    fn next_identification_or_ack(&mut self) {
        if self.identification_index < self.identification.len() {
            let text = self.identification[self.identification_index].clone();
            self.identification_index += 1;
            // One character is one byte, also above 7F.
            let bytes: Vec<u8> = text.chars().map(|c| c as u8).collect();
            self.begin_block(block::ASCII_DATA, &bytes);
        } else {
            self.begin_block(block::ACK, &[]);
        }
    }

    fn begin_block(&mut self, title: u8, payload: &[u8]) {
        self.counter = self.counter.wrapping_add(1);
        self.pending_block.clear();
        let start = [(payload.len() + 3) as u8, self.counter];
        for _ in 0..=self.repeated_starts.pop_front().unwrap_or(0) {
            self.pending_block.extend(start);
        }
        self.pending_block.push_back(title);
        self.pending_block.extend(payload.iter().copied());
        self.pending_block.push_back(0x03);
        self.pump_out();
    }

    fn pump_out(&mut self) {
        if self.awaiting_ack {
            return;
        }
        let Some(next) = self.pending_block.pop_front() else {
            return;
        };
        self.queue(next);
        self.sent.push(next);
        if next == 0x00 && self.stray_zero_after_zero {
            self.queue(0x00);
        }
        self.last_sent = next;
        // No acknowledgement follows the block end.
        self.awaiting_ack = next != 0x03 || !self.pending_block.is_empty();
    }

    fn handle_complete_block(&mut self) {
        if self.incoming.len() < 3 {
            return;
        }
        self.counter = self.incoming[1];
        let title = self.incoming[2];
        let payload: Vec<u8> = self.incoming[3..self.incoming.len() - 1].to_vec();
        let first = payload.first().map(|&b| i32::from(b)).unwrap_or(-1);

        match title {
            // During the introduction: next identification block, otherwise
            // done.
            block::ACK => {
                self.actuator_unconfirmed = false;
                self.next_identification_or_ack();
            }
            // Busy with the step before: no answer.
            block::ACTUATOR_TEST if self.actuator_unconfirmed => {}
            block::READ_FAULTS => {
                let faults = self.fault_payload.clone();
                self.begin_block(block::FAULT_LIST, &faults);
            }
            block::CLEAR_FAULTS => {
                self.clear_was_called = true;
                self.fault_payload.clear();
                match self.list_after_clear.clone() {
                    Some(list) => self.begin_block(block::FAULT_LIST, &list),
                    None => self.begin_block(block::ACK, &[]),
                }
            }
            block::READ_GROUP => {
                self.last_group_requested = first;
                if !self.group_header.is_empty() {
                    if !self.headers_sent.contains(&(first as u8)) {
                        self.headers_sent.push(first as u8);
                        let header = self.group_header.clone();
                        self.begin_block(block::GROUP_HEADER, &header);
                    } else {
                        let body = self.group_body.clone();
                        self.begin_block(block::GROUP_BODY, &body);
                    }
                    return;
                }
                let group = self.group_payload.clone();
                self.begin_block(block::GROUP_READING, &group);
            }
            block::BASIC_SETTING => {
                self.last_basic_setting_group = first;
                if self.supports_basic_setting {
                    let group = self.group_payload.clone();
                    self.begin_block(block::GROUP_READING, &group);
                } else {
                    self.begin_block(block::NOT_SUPPORTED, &[]);
                }
            }
            block::READ_ADAPTATION => {
                self.last_adaptation_channel = first;
                if !self.supports_adaptation {
                    self.begin_block(block::NOT_SUPPORTED, &[]);
                    return;
                }
                if let Some((title, reply)) = self.adaptation_reply.clone() {
                    self.begin_block(title, &reply);
                    return;
                }
                let [high, low] = (self.adaptation_value as u16).to_be_bytes();
                self.begin_block(block::ADAPTATION_VALUE, &[first as u8, high, low]);
            }
            block::ACTUATOR_TEST => {
                self.actuator_test_count += 1;
                if !self.supports_actuator_test || payload != self.actuator_test_data {
                    self.begin_block(block::NOT_SUPPORTED, &[]);
                } else if !self.actuator_steps.is_empty() {
                    self.delay_ms = self.actuator_delay_ms;
                    match self
                        .actuator_steps
                        .get(self.actuator_test_count as usize - 1)
                    {
                        Some(number) => {
                            self.actuator_unconfirmed = true;
                            let number = number.to_be_bytes();
                            self.begin_block(0xF5, &number);
                        }
                        None => self.begin_block(block::ACK, &[]),
                    }
                } else {
                    let name = self.actuator_name.clone();
                    self.begin_block(block::ASCII_DATA, name.as_bytes());
                }
            }
            block::END_OUTPUT => {
                self.end_output_count += 1;
                self.awake = false;
            }
            _ => self.begin_block(block::NOT_SUPPORTED, &[]),
        }
    }
}

impl ByteStream for FakeEcu {
    fn slow_init(&mut self, address: u8) -> bool {
        self.address = address;
        self.awake = true;
        self.headers_sent.clear();
        self.counter = 0;
        self.identification_index = 0;
        self.to_tester.clear();
        self.pending_block.clear();
        self.incoming.clear();
        self.expected_length = -1;
        self.awaiting_ack = false;

        // Sync byte and the two key bytes of a typical VAG engine control
        // unit.
        self.queue(0x55);
        self.queue(0x01);
        self.queue(0x8A);
        self.handshake_pending = true;
        true
    }

    fn read_byte(&mut self, timeout_ms: u64) -> Option<u8> {
        // Only what the unit says after the echo is late.
        if self.to_tester.len() == 1 && std::mem::take(&mut self.delay_ms) > timeout_ms {
            return None;
        }
        self.to_tester.pop_front()
    }

    fn write_byte(&mut self, value: u8) -> bool {
        if !self.awake {
            return false;
        }

        // On the single-wire line the tester always hears itself.
        self.queue(value);

        // Reply to the key bytes: just swallow it, then the control unit
        // introduces itself with its identification blocks.
        if self.handshake_pending {
            self.handshake_pending = false;
            self.next_identification_or_ack();
            return true;
        }

        // Acknowledgement of a byte we have sent.
        if self.awaiting_ack {
            if value != !self.last_sent {
                return false;
            }
            self.awaiting_ack = false;
            self.pump_out();
            return true;
        }

        // From here on these are the tester's data bytes.
        self.incoming.push(value);
        if self.incoming.len() == 1 {
            self.expected_length = i32::from(value);
            self.queue(!value);
            return true;
        }
        if self.incoming.len() as i32 == self.expected_length + 1 {
            // The block end is not acknowledged.
            self.handle_complete_block();
            self.incoming.clear();
            self.expected_length = -1;
            return true;
        }
        self.queue(!value);
        true
    }

    fn echoes_own_bytes(&self) -> bool {
        true
    }
}
