//! SAE J1939 bus runtime for vehicle packs.
//!
//! Handles scheduled periodic broadcasts, address claims (and competing tool
//! claims), global and direct Request PGN (0xEA00), TP.CM/TP.DT multi-packet
//! transport (BAM for global long payloads, RTS/CTS for direct long payloads),
//! DM1/DM2 fault encoding, and DM11/DM3 clear + acknowledgement.

use std::collections::BTreeMap;

use super::model::{J1939Config, J1939DmMetric, J1939Fault, J1939Node, Reply};
use crate::truck::TimedFrame;

const REQUEST: u32 = 0xEA00;
const ACK: u32 = 0xE800;
const TP_CM: u32 = 0xEC00;
const TP_DT: u32 = 0xEB00;
const CLAIM: u32 = 0xEE00;
const DM1: u32 = 0xFECA;
const DM2: u32 = 0xFECB;
const DM3: u32 = 0xFECC;
const DM11: u32 = 0xFED3;

#[derive(Clone, Debug)]
struct DmState {
    active_lamps: [u8; 2],
    inactive_lamps: [u8; 2],
    active: Vec<J1939Fault>,
    previous: Vec<J1939Fault>,
    cleared: bool,
}

#[derive(Clone, Debug)]
struct Transfer {
    from: u8,
    to: u8,
    pgn: u32,
    payload: Vec<u8>,
}

#[derive(Clone, Debug)]
pub(super) struct J1939Runtime {
    dm: BTreeMap<String, DmState>,
    transfers: Vec<Transfer>,
}

/// The transport protocol counts 255 packets of seven bytes at most.
const MAX_TP_BYTES: usize = 1785;

impl J1939Runtime {
    pub(super) fn new(cfg: &J1939Config) -> Self {
        let mut dm = BTreeMap::new();
        for node in &cfg.nodes {
            if let Some(d) = &node.dm {
                dm.insert(
                    node.name.clone(),
                    DmState {
                        active_lamps: d.active_lamps,
                        inactive_lamps: d.inactive_lamps,
                        active: d.active.clone(),
                        previous: d.previous.clone(),
                        cleared: false,
                    },
                );
            }
        }
        Self {
            dm,
            transfers: Vec::new(),
        }
    }

    pub(super) fn snapshot_dm(&self) -> Self {
        Self {
            dm: self.dm.clone(),
            transfers: Vec::new(),
        }
    }

    pub(super) fn dm_flag(&self, node: &str, metric: J1939DmMetric) -> bool {
        let Some(st) = self.dm.get(node) else {
            return false;
        };
        match metric {
            J1939DmMetric::Active => !st.active.is_empty(),
            J1939DmMetric::Cleared => st.cleared,
        }
    }

    fn dm1(&self, node: &J1939Node) -> Vec<u8> {
        if let Some(st) = self.dm.get(&node.name)
            && !st.active.is_empty()
        {
            return encode_dm(st.active_lamps, &st.active);
        }
        let lamps = self
            .dm
            .get(&node.name)
            .map(|st| st.inactive_lamps)
            .unwrap_or([0x00, 0xFF]);
        encode_dm(lamps, &[])
    }

    fn dm2(&self, node: &J1939Node) -> Vec<u8> {
        if let Some(st) = self.dm.get(&node.name) {
            return encode_dm(st.inactive_lamps, &st.previous);
        }
        encode_dm([0x00, 0xFF], &[])
    }

    fn answer<F>(&self, node: &J1939Node, pgn: u32, t: f64, render: &F) -> Option<Vec<u8>>
    where
        F: Fn(&Reply, f64) -> Option<Vec<u8>>,
    {
        match pgn {
            DM1 => Some(self.dm1(node)),
            DM2 => Some(self.dm2(node)),
            CLAIM => Some(node.identity.to_le_bytes().to_vec()),
            _ => node.pgns.get(&pgn).and_then(|reply| {
                let mut data = render(reply, t)?;
                data.truncate(MAX_TP_BYTES);
                Some(data)
            }),
        }
    }

    pub(super) fn broadcasts<F>(
        &self,
        cfg: &J1939Config,
        from_ms: u64,
        to_ms: u64,
        render: F,
    ) -> Vec<TimedFrame>
    where
        F: Fn(&Reply, f64) -> Option<Vec<u8>>,
    {
        let mut out = Vec::new();
        for (i, node) in cfg.nodes.iter().enumerate() {
            let at = node.claim_at_ms.unwrap_or(200 + 7 * i as u64);
            if at > from_ms && at <= to_ms {
                out.push(TimedFrame {
                    at_ms: at,
                    id: j1939_id(6, CLAIM, 0xFF, node.address),
                    data: node.identity.to_le_bytes().to_vec(),
                });
            }
        }
        for tool in &cfg.tools {
            let at = tool.claim_at_ms;
            if at > from_ms && at <= to_ms {
                out.push(TimedFrame {
                    at_ms: at,
                    id: j1939_id(6, CLAIM, 0xFF, tool.address),
                    data: tool.identity.to_le_bytes().to_vec(),
                });
            }
        }
        for (index, bcast) in cfg.broadcasts.iter().enumerate() {
            let Some(node) = cfg.nodes.iter().find(|n| n.name == bcast.node) else {
                continue;
            };
            if bcast.period_ms == 0 {
                continue;
            }
            let phase = bcast
                .phase_ms
                .unwrap_or(3 * index as u64 + 11 * u64::from(node.address));
            let first = if from_ms < phase {
                0
            } else {
                (from_ms - phase) / bcast.period_ms + 1
            };
            let mut k = first;
            loop {
                let at = phase + k * bcast.period_ms;
                if at > to_ms {
                    break;
                }
                k += 1;
                if at <= from_ms {
                    continue;
                }
                let t = at as f64 / 1000.0;
                let data = if let Some(reply) = &bcast.reply {
                    render(reply, t)
                } else if bcast.pgn == DM1 {
                    Some(self.dm1(node))
                } else {
                    node.pgns.get(&bcast.pgn).and_then(|r| render(r, t))
                };
                let Some(mut data) = data else {
                    continue;
                };
                data.truncate(MAX_TP_BYTES);
                if data.len() > 8 {
                    out.extend(bam(node.address, bcast.pgn, &data, at));
                } else {
                    data.resize(8, 0xFF);
                    out.push(TimedFrame {
                        at_ms: at,
                        id: j1939_id(u32::from(bcast.priority), bcast.pgn, 0xFF, node.address),
                        data,
                    });
                }
            }
        }
        out.sort_by_key(|f| f.at_ms);
        out
    }

    pub(super) fn on_frame<F>(
        &mut self,
        cfg: &J1939Config,
        frame_id: u32,
        data: &[u8],
        at_ms: u64,
        render: F,
    ) -> Vec<TimedFrame>
    where
        F: Fn(&Reply, f64) -> Option<Vec<u8>>,
    {
        let pf = (frame_id >> 16) & 0xFF;
        let destination = ((frame_id >> 8) & 0xFF) as u8;
        let source = (frame_id & 0xFF) as u8;
        let pgn = if pf < 240 {
            (frame_id >> 8) & 0x3_FF00
        } else {
            (frame_id >> 8) & 0x3_FFFF
        };
        let t = at_ms as f64 / 1000.0;
        match pgn {
            REQUEST if data.len() >= 3 => {
                let wanted =
                    u32::from(data[0]) | (u32::from(data[1]) << 8) | (u32::from(data[2]) << 16);
                self.handle_request(cfg, wanted, destination, source, at_ms, t, &render)
            }
            TP_CM if data.len() >= 8 => self.handle_tp_cm(data, destination, source, at_ms),
            CLAIM => {
                let ours = u64::from_le_bytes(
                    data.get(..8)
                        .and_then(|s| s.try_into().ok())
                        .unwrap_or([0xFF; 8]),
                );
                let mut out = Vec::new();
                for tool in &cfg.tools {
                    if tool.address == source && ours > tool.identity {
                        out.push(TimedFrame {
                            at_ms: at_ms + 5,
                            id: j1939_id(6, CLAIM, 0xFF, tool.address),
                            data: tool.identity.to_le_bytes().to_vec(),
                        });
                    }
                }
                out
            }
            _ => Vec::new(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn handle_request<F>(
        &mut self,
        cfg: &J1939Config,
        wanted: u32,
        destination: u8,
        requester: u8,
        at_ms: u64,
        t: f64,
        render: &F,
    ) -> Vec<TimedFrame>
    where
        F: Fn(&Reply, f64) -> Option<Vec<u8>>,
    {
        let global = destination == 0xFF;
        let mut out = Vec::new();
        if wanted == CLAIM && global {
            for tool in &cfg.tools {
                out.push(TimedFrame {
                    at_ms: at_ms + 4,
                    id: j1939_id(6, CLAIM, 0xFF, tool.address),
                    data: tool.identity.to_le_bytes().to_vec(),
                });
            }
        }
        let responders: Vec<&J1939Node> = cfg
            .nodes
            .iter()
            .filter(|n| global || n.address == destination)
            .collect();
        if wanted == DM11 || wanted == DM3 {
            for node in &responders {
                if let Some(st) = self.dm.get_mut(&node.name) {
                    if wanted == DM11 && !st.active.is_empty() {
                        let moved = std::mem::take(&mut st.active);
                        st.previous.extend(moved);
                    }
                    if wanted == DM3 {
                        st.previous.clear();
                    }
                    st.cleared = true;
                }
            }
            for (i, node) in responders.iter().enumerate() {
                out.push(TimedFrame {
                    at_ms: at_ms + 8 + 3 * i as u64,
                    id: j1939_id(6, ACK, 0xFF, node.address),
                    data: vec![
                        0x00,
                        0xFF,
                        0xFF,
                        0xFF,
                        requester,
                        wanted as u8,
                        (wanted >> 8) as u8,
                        (wanted >> 16) as u8,
                    ],
                });
            }
            return out;
        }
        for (i, node) in responders.iter().enumerate() {
            let at = at_ms + 10 + 4 * i as u64;
            match self.answer(node, wanted, t, render) {
                Some(payload) if payload.len() > 8 => {
                    if global {
                        let start = self.bam_slot(cfg, node, at, payload.len().div_ceil(7) as u64);
                        out.extend(bam(node.address, wanted, &payload, start));
                    } else {
                        let packets = payload.len().div_ceil(7) as u8;
                        let size = (payload.len() as u16).to_le_bytes();
                        out.push(TimedFrame {
                            at_ms: at,
                            id: j1939_id(7, TP_CM, requester, node.address),
                            data: vec![
                                16,
                                size[0],
                                size[1],
                                packets,
                                0xFF,
                                wanted as u8,
                                (wanted >> 8) as u8,
                                (wanted >> 16) as u8,
                            ],
                        });
                        self.transfers
                            .retain(|x| !(x.from == node.address && x.to == requester));
                        self.transfers.push(Transfer {
                            from: node.address,
                            to: requester,
                            pgn: wanted,
                            payload,
                        });
                    }
                }
                Some(mut payload) => {
                    let dest = if wanted == CLAIM { 0xFF } else { requester };
                    payload.resize(8, 0xFF);
                    out.push(TimedFrame {
                        at_ms: at,
                        id: j1939_id(6, wanted, dest, node.address),
                        data: payload,
                    });
                }
                None if !global => {
                    out.push(TimedFrame {
                        at_ms: at,
                        id: j1939_id(6, ACK, 0xFF, node.address),
                        data: vec![
                            0x01,
                            0xFF,
                            0xFF,
                            0xFF,
                            requester,
                            wanted as u8,
                            (wanted >> 8) as u8,
                            (wanted >> 16) as u8,
                        ],
                    });
                }
                None => {}
            }
        }
        out
    }

    /// A unit runs one BAM at a time: an answer in packets waits until any
    /// multi-packet periodic DM1 BAM from the same node is through.
    fn bam_slot(&self, cfg: &J1939Config, node: &J1939Node, at_ms: u64, packets: u64) -> u64 {
        let dm1_len = self.dm1(node).len();
        if dm1_len <= 8 {
            return at_ms;
        }
        let Some((index, bcast)) = cfg
            .broadcasts
            .iter()
            .enumerate()
            .find(|(_, b)| b.node == node.name && b.pgn == DM1 && b.period_ms > 0)
        else {
            return at_ms;
        };
        let phase = bcast
            .phase_ms
            .unwrap_or(3 * index as u64 + 11 * u64::from(node.address));
        let dm1_packets = dm1_len.div_ceil(7) as u64;
        let dm1_span = 50 * dm1_packets;
        let mut start = at_ms;
        for _ in 0..3 {
            let k = start.saturating_sub(phase) / bcast.period_ms;
            let clash = [k, k + 1].into_iter().find(|&k| {
                let dm1 = phase + k * bcast.period_ms;
                start <= dm1 + dm1_span && dm1 <= start + 50 * packets
            });
            match clash {
                Some(k) => start = phase + k * bcast.period_ms + dm1_span + 5,
                None => break,
            }
        }
        start
    }

    fn handle_tp_cm(&mut self, data: &[u8], unit: u8, tester: u8, at_ms: u64) -> Vec<TimedFrame> {
        let pgn = u32::from(data[5]) | (u32::from(data[6]) << 8) | (u32::from(data[7]) << 16);
        let Some(index) = self
            .transfers
            .iter()
            .position(|x| x.from == unit && x.to == tester && x.pgn == pgn)
        else {
            return Vec::new();
        };
        match data[0] {
            17 => {
                let transfer = &self.transfers[index];
                let packets: Vec<&[u8]> = transfer.payload.chunks(7).collect();
                let count = usize::from(data[1]);
                let next = usize::from(data[2]).max(1);
                (next..next + count)
                    .filter(|n| *n <= packets.len())
                    .enumerate()
                    .map(|(i, n)| {
                        let mut frame = vec![n as u8];
                        frame.extend_from_slice(packets[n - 1]);
                        frame.resize(8, 0xFF);
                        TimedFrame {
                            at_ms: at_ms + 5 + 2 * i as u64,
                            id: j1939_id(7, TP_DT, tester, unit),
                            data: frame,
                        }
                    })
                    .collect()
            }
            19 | 255 => {
                self.transfers.remove(index);
                Vec::new()
            }
            _ => Vec::new(),
        }
    }
}

fn j1939_id(priority: u32, pgn: u32, destination: u8, source: u8) -> u32 {
    let pf = (pgn >> 8) & 0xFF;
    let ps = if pf < 240 {
        u32::from(destination)
    } else {
        pgn & 0xFF
    };
    (priority << 26) | (((pgn >> 8) & 0x3FF) << 16) | (ps << 8) | u32::from(source)
}

fn encode_dm(lamps: [u8; 2], faults: &[J1939Fault]) -> Vec<u8> {
    let mut out = lamps.to_vec();
    if faults.is_empty() {
        out.extend_from_slice(&[0, 0, 0, 0]);
    }
    for f in faults {
        out.extend_from_slice(&[
            f.spn as u8,
            (f.spn >> 8) as u8,
            (((f.spn >> 16) as u8) << 5) | (f.fmi & 0x1F),
            f.count & 0x7F,
        ]);
    }
    out.resize(out.len().max(8), 0xFF);
    out
}

fn bam(unit: u8, pgn: u32, payload: &[u8], at_ms: u64) -> Vec<TimedFrame> {
    let packets = payload.len().div_ceil(7) as u8;
    let size = (payload.len() as u16).to_le_bytes();
    let mut out = vec![TimedFrame {
        at_ms,
        id: j1939_id(7, TP_CM, 0xFF, unit),
        data: vec![
            32,
            size[0],
            size[1],
            packets,
            0xFF,
            pgn as u8,
            (pgn >> 8) as u8,
            (pgn >> 16) as u8,
        ],
    }];
    for (i, chunk) in payload.chunks(7).enumerate() {
        let mut frame = vec![(i + 1) as u8];
        frame.extend_from_slice(chunk);
        frame.resize(8, 0xFF);
        out.push(TimedFrame {
            at_ms: at_ms + 50 * (i as u64 + 1),
            id: j1939_id(7, TP_DT, 0xFF, unit),
            data: frame,
        });
    }
    out
}
