//! Vehicle packs behind the simulated adapter.

use super::*;
use crate::pack::{BusReply, PackRuntime, Protocol, Source, j1850_crc, kline_checksum};

impl Impl {
    fn pack_protocol(&self) -> Protocol {
        if let Some(runtime) = &self.pack
            && let Some(opened) = runtime.opened_protocol
        {
            return opened;
        }
        if let Some(runtime) = &self.pack {
            if let Some(p) = Protocol::from_number(self.protocol)
                && runtime.pack.protocols.contains(&p)
            {
                return p;
            }
            return runtime.pack.protocol();
        }
        Protocol::Can11_500
    }

    pub(super) fn pack_shown_protocol(&self) -> i32 {
        if self.active {
            self.pack_protocol().number()
        } else {
            self.protocol
        }
    }

    pub(crate) fn pack_lost(&mut self) -> bool {
        let t = self.now();
        if let Some(runtime) = &mut self.pack {
            return runtime.lost(t);
        }
        false
    }

    pub(super) fn pack_set_header(&mut self, digits: &str) -> bool {
        if self.pack.is_none() {
            return false;
        }
        let protocol = self.pack_protocol();
        let ok = if protocol.is_can11() {
            // Eight digits are a 29 bit id, which no unit here answers.
            matches!(digits.len(), 3 | 6 | 8)
        } else if protocol.is_can29() {
            digits.len() == 8 || digits.len() == 6
        } else {
            digits.len() == 6
        };
        if !ok {
            // Keep the previous header; the command itself is still accepted
            // the way the adapter accepts it.
            return true;
        }
        let padded = if digits.len() % 2 == 1 {
            format!("0{digits}")
        } else {
            digits.to_string()
        };
        let mut bytes = Vec::new();
        let chars: Vec<char> = padded.chars().collect();
        let mut i = 0;
        while i + 1 < chars.len() {
            let hi = hex_value(chars[i]);
            let lo = hex_value(chars[i + 1]);
            bytes.push((hi * 16 + lo) as u8);
            i += 2;
        }
        if protocol.is_can29() && bytes.len() == 3 {
            // The top five bits come from ATCP.
            bytes.insert(0, self.cp as u8);
        }
        if protocol.is_can11() && digits.len() == 6 && bytes.len() == 3 {
            let value = ((bytes[1] as u16) << 8) | bytes[2] as u16;
            let value = value & 0x7FF;
            bytes = vec![(value >> 8) as u8, value as u8];
        }
        if protocol.is_can11() && bytes.len() == 2 {
            let value = (((bytes[0] as u16) << 8) | bytes[1] as u16) & 0x7FF;
            bytes = vec![(value >> 8) as u8, value as u8];
        }
        self.pack_header = bytes;
        self.pack_header_set = true;
        true
    }

    /// ATCP: the top five bits of a 29 bit id, also of the one that is set.
    pub(super) fn set_priority(&mut self, value: i32) {
        self.cp = value & 0x1F;
        if let [priority, _, _, _] = self.pack_header.as_mut_slice() {
            *priority = self.cp as u8;
        }
    }

    fn pack_request_header(&self, protocol: Protocol) -> Vec<u8> {
        if self.pack_header_set {
            return self.pack_header.clone();
        }
        if protocol.is_can11() {
            return vec![0x07, 0xDF];
        }
        protocol.functional_header()
    }

    fn failure_for(protocol: i32) -> Response {
        match protocol {
            3 | 4 => Response::new(&["BUS INIT: ...ERROR"], 300.0),
            5 => Response::new(&["BUS INIT: ERROR"], 200.0),
            8 | 9 | 11 | 12 => Response::new(&["CAN ERROR"], 150.0),
            _ => Response::new(&["NO DATA"], 120.0),
        }
    }

    pub(super) fn pack_obd_request(&mut self, hex: &str) -> Response {
        if self
            .pack
            .as_ref()
            .is_some_and(|p| p.j1939_bitrate().is_some() && p.pack.units.is_empty())
        {
            return Response::new(&["NO DATA"], 120.0);
        }
        let mut hex = hex.to_string();
        let mut response = Response::empty();
        let mut count_hint = 0;
        if hex.len() % 2 == 1 {
            if !self.supports(V13) {
                return self.unknown();
            }
            count_hint = hex_value(hex.chars().last().unwrap_or('0'));
            if count_hint == 0 {
                return self.unknown();
            }
            hex.pop();
        }
        let mut data: Bytes = Vec::new();
        let digits: Vec<char> = hex.chars().collect();
        let mut i = 0;
        while i + 1 < digits.len() {
            data.push((hex_value(digits[i]) * 16 + hex_value(digits[i + 1])) as u8);
            i += 2;
        }

        if self.bus == Bus::Medium && !self.second_pair_rate_fits() {
            return Response::new(&["CAN ERROR"], 60.0);
        }
        let protocols = self
            .pack
            .as_ref()
            .map(|r| r.pack.protocols.clone())
            .unwrap_or_default();
        if !self.active {
            if self.auto_search {
                response.lines.push("SEARCHING...".to_string());
                response.delay_ms += 80.0;
                if let Some(runtime) = &mut self.pack {
                    runtime.opened_protocol = Some(protocols[0]);
                }
                self.active = true;
            } else if let Some(wanted) = Protocol::from_number(self.protocol)
                && protocols.contains(&wanted)
            {
                if let Some(runtime) = &mut self.pack {
                    runtime.opened_protocol = Some(wanted);
                }
                self.active = true;
            } else {
                return Self::failure_for(self.protocol);
            }
        }

        let protocol = self.pack_protocol();
        let header = self.pack_request_header(protocol);
        let active_bus: Option<String> = self.pack.as_ref().and_then(|r| {
            if r.pack.buses.is_empty() {
                return None;
            }
            if self.stp > 0
                && let Some((name, _)) =
                    r.pack.buses.iter().find(|(_, b)| b.stp.contains(&self.stp))
            {
                return Some(name.clone());
            }
            let default_name = match self.bus {
                Bus::High => "high",
                Bus::Medium => "medium",
                Bus::SingleWire => "single",
            };
            Some(default_name.to_string())
        });

        // Raw extended-address CAN frames (ATCAF0): leading address byte + PCI.
        if !self.auto_format
            && protocol.is_can11()
            && self
                .pack
                .as_ref()
                .is_some_and(|r| r.has_extended_header(&header))
        {
            let t = self.now();
            let ext_res = self
                .pack
                .as_mut()
                .and_then(|r| r.extended_request(active_bus.as_deref(), &header, &data, t));
            let Some((resp_id, frames, delay_ms)) = ext_res else {
                response.lines.push("NO DATA".to_string());
                response.delay_ms += 40.0;
                return response;
            };
            if !self.passes_filter(resp_id as i32) {
                response.lines.push("NO DATA".to_string());
                response.delay_ms += 40.0;
                return response;
            }
            let gap = if self.spaces { " " } else { "" };
            for f in &frames {
                let id = if self.headers {
                    hex3(resp_id as i32) + gap
                } else {
                    String::new()
                };
                response.lines.push(id + &self.byte_text(f));
            }
            response.delay_ms += delay_ms;
            return response;
        }

        if !self.auto_format && protocol.is_can11() || !self.auto_format && protocol.is_can29() {
            let length = data.first().map_or(0, |&b| b as usize);
            if !(1..=7).contains(&length) || length + 1 > data.len() {
                return Response::new(&["?"], 2.0);
            }
            data = data[1..1 + length].to_vec();
        }
        if data.is_empty() || ((protocol.is_can11() || protocol.is_can29()) && data.len() > 7) {
            // A classic CAN single frame carries at most seven data bytes.
            return Response::new(&["?"], 2.0);
        }

        let t = self.now();
        if protocol.is_can11() || protocol.is_can29() {
            self.last_frame = vec![0x00; 8];
            self.last_frame[0] = data.len() as u8;
            self.last_frame[1..1 + data.len()].copy_from_slice(&data);
        }
        let replies = match self.pack.as_mut() {
            Some(runtime) => {
                runtime.request_on_bus(protocol, active_bus.as_deref(), &header, &data, t)
            }
            None => {
                let error = self
                    .pack_error
                    .as_deref()
                    .expect("a demo without a pack has a pack error");
                return Response::new(&[error], 2.0);
            }
        };
        // ATCRA / ATCF+ATCM: only answers from matching ids are shown.
        let mut replies = replies;
        replies.retain(|reply| match reply.source {
            Source::Can11(id) => self.passes_filter(i32::from(id)),
            Source::Can29(id) => self.passes_filter(id as i32),
            Source::Legacy(_) => true,
        });
        let raw_pending = if let Some(runtime) = &mut self.pack {
            std::mem::take(&mut runtime.pending_raw)
        } else {
            Vec::new()
        };
        let had_raw = !raw_pending.is_empty();
        response.lines.extend(raw_pending);

        let bus_init = self.pack.as_ref().is_some_and(|r| r.pack.bus_init);
        let already = self.pack.as_ref().is_some_and(|r| r.bus_init_sent);
        if protocol.is_kline() && bus_init && self.headers && !already {
            response.lines.push("BUS INIT: OK".to_string());
            if let Some(runtime) = &mut self.pack {
                runtime.bus_init_sent = true;
            }
        }

        if replies.is_empty() {
            // SEARCHING... may already be in the lines; the request still
            // ends with NO DATA when no unit answers it.
            if !had_raw {
                response.lines.push("NO DATA".to_string());
            }
            response.delay_ms += 40.0;
            return response;
        }

        for (index, reply) in replies.iter().enumerate() {
            if count_hint > 0 && index >= count_hint as usize {
                break;
            }
            self.format_pack_reply(protocol, reply, &mut response.lines);
            response.delay_ms += reply.delay_ms;
        }
        let base_ms = active_bus
            .as_deref()
            .and_then(|b| self.pack.as_ref()?.pack.buses.get(b))
            .map(|bd| bd.response_ms)
            .unwrap_or(8.0);
        response.delay_ms += base_ms;
        response
    }

    fn format_pack_reply(&self, protocol: Protocol, reply: &BusReply, lines: &mut Vec<String>) {
        let before = lines.len();
        if let Some(raw) = &reply.raw_lines {
            lines.extend(raw.iter().cloned());
            if lines.len() > before {
                mark_collision(reply.collision, lines, before);
            }
            return;
        }
        let gap = if self.spaces { " " } else { "" };
        match &reply.source {
            Source::Legacy(header) => {
                // J1850, ISO 9141-2 and KWP carry at most 7 data bytes per
                // message; longer mode 09 and code answers go out as several.
                for payload in legacy_messages(&reply.payload) {
                    let mut frame = header.to_vec();
                    // ISO 9141-2 and KWP2000 with physical or functional
                    // addressing (first byte 0x8X or 0xCX) carry the number of
                    // data bytes in the low six bits of the first header byte.
                    if protocol.is_kline() && matches!(header[0] & 0xC0, 0x80 | 0xC0) {
                        frame[0] = (header[0] & 0xC0) | (payload.len() as u8 & 0x3F);
                    }
                    frame.extend_from_slice(&payload);
                    let check = if protocol.is_j1850() {
                        j1850_crc(&frame)
                    } else {
                        kline_checksum(&frame)
                    };
                    frame.push(check);
                    let line = if self.headers {
                        self.byte_text(&frame)
                    } else {
                        self.byte_text(&payload)
                    };
                    lines.push(line.trim_end().to_string());
                }
            }
            Source::Can11(id) => {
                let formatted = Reply {
                    id: *id as i32,
                    payload: reply.payload.clone(),
                };
                self.format_reply(&formatted, lines);
            }
            Source::Can29(id) => {
                let frames = iso_tp_frames(&reply.payload);
                if self.headers || !self.auto_format {
                    let prefix = if self.headers {
                        format!("{id:08X}{gap}")
                    } else {
                        String::new()
                    };
                    for frame in &frames {
                        lines.push(prefix.clone() + &self.byte_text(frame));
                    }
                } else if frames.len() == 1 {
                    lines.push(self.byte_text(&reply.payload));
                } else {
                    let formatted = Reply {
                        id: 0,
                        payload: reply.payload.clone(),
                    };
                    self.format_reply(&formatted, lines);
                }
            }
        }
        if lines.len() > before {
            mark_collision(reply.collision, lines, before);
        }
    }

    pub(super) fn pack_battery(&self) -> Option<f64> {
        let t = self.now();
        self.pack.as_ref().map(|r| r.battery_volts(t))
    }
}

/// Marks the lines of one answer as a collision of the given kind.
/// Applies to every reply form, including raw lines and legacy or CAN frames.
fn mark_collision(
    collision: Option<crate::pack::Collision>,
    lines: &mut Vec<String>,
    before: usize,
) {
    match collision {
        Some(crate::pack::Collision::DataError) => {
            if let Some(last) = lines.last_mut() {
                last.push_str(" <DATA ERROR");
            }
        }
        Some(crate::pack::Collision::Duplicate) => {
            let copy = lines[before..].to_vec();
            lines.extend(copy);
        }
        Some(crate::pack::Collision::Garbled) => {
            for line in &mut lines[before..] {
                garble(line);
            }
        }
        None => {}
    }
}

/// A garbled answer: every second hex digit could not be read and is
/// printed as "?".
fn garble(line: &mut String) {
    let mut seen = 0;
    *line = line
        .chars()
        .map(|c| {
            if c.is_ascii_hexdigit() {
                seen += 1;
                if seen % 2 == 0 { '?' } else { c }
            } else {
                c
            }
        })
        .collect();
}

pub(super) fn new_runtime(
    pack: std::sync::Arc<crate::pack::VehiclePack>,
    seed: u64,
    engine_start: f64,
) -> PackRuntime {
    PackRuntime::new(pack, seed, engine_start)
}

/// Splits a legacy reply into the messages a legacy car sends.
///
/// Mode 09 answers longer than 7 data bytes become messages
/// "49 <pid> <seq> <4 data bytes>", numbered from 1, the last padded with 00.
/// Answers of modes 03, 07 and 0A become messages with at most three codes,
/// each starting with the service byte and padded with 00 00.
/// Other payloads are sent as they are.
fn legacy_messages(payload: &[u8]) -> Vec<Vec<u8>> {
    if payload.len() <= 7 || payload.is_empty() {
        return vec![payload.to_vec()];
    }
    match payload[0] {
        0x49 if payload.len() >= 3 => {
            let pid = payload[1];
            // The VIN (info type 02) starts after three zero bytes on
            // legacy protocols: "49 02 01 00 00 00 <first VIN byte>".
            let mut data = payload[3..].to_vec();
            if pid == 0x02 {
                let mut padded = vec![0, 0, 0];
                padded.extend_from_slice(&data);
                data = padded;
            }
            let mut out = Vec::new();
            let mut seq = 1u8;
            let mut chunks: Vec<&[u8]> = data.chunks(4).collect();
            if chunks.is_empty() {
                chunks.push(&[]);
            }
            for chunk in chunks {
                let mut msg = vec![0x49, pid, seq];
                msg.extend_from_slice(chunk);
                while msg.len() < 7 {
                    msg.push(0);
                }
                out.push(msg);
                seq = seq.wrapping_add(1);
            }
            out
        }
        0x43 | 0x47 | 0x4A => {
            let sid = payload[0];
            let mut codes = payload[1..].to_vec();
            while codes.len() >= 2 && codes[codes.len() - 2..] == [0, 0] {
                codes.truncate(codes.len() - 2);
            }
            if codes.is_empty() {
                return vec![payload.to_vec()];
            }
            let mut out = Vec::new();
            for group in codes.chunks(6) {
                let mut msg = vec![sid];
                msg.extend_from_slice(group);
                while msg.len() < 7 {
                    msg.push(0);
                }
                out.push(msg);
            }
            out
        }
        _ => vec![payload.to_vec()],
    }
}
