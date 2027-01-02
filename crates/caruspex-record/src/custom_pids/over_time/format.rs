//! Plain-file little-endian binary format, header with field table,
//! double-buffered ring metadata, and per-slot torn-write detection.

use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use super::{HistogramConfig, HistogramMode, StoreConfig, StoreKind, TierConfig};

/// 8-byte file magic identifying a Caruspex over-time store file.
pub(crate) const STORE_MAGIC: [u8; 8] = *b"CRXPOTS\0";

/// Current binary format version.
pub(crate) const STORE_FORMAT_VERSION: u32 = 1;

/// Field table type tag for `u32` (including millisecond offsets).
pub(crate) const FIELD_TYPE_U32: u8 = 1;

/// Field table type tag for `f64`.
pub(crate) const FIELD_TYPE_F64: u8 = 2;

/// Per-slot torn-write framing overhead: 8-byte leading sequence number +
/// 4-byte CRC32 + 4-byte trailing sequence low word.
pub(crate) const SLOT_FRAMING_BYTES: usize = 16;

/// One entry in the header's field table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FieldDescriptor {
    pub(crate) id: u16,
    pub(crate) field_type: u8,
    pub(crate) offset: u32,
}

/// On-disk metadata for one circular ring (raw ring or bucket tier ring).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RingMeta {
    pub(crate) ring_size: u32,
    pub(crate) newest_index: u32,
    pub(crate) fill_count: u32,
}

impl RingMeta {
    pub(crate) fn empty(ring_size: u32) -> Self {
        Self {
            ring_size,
            newest_index: 0,
            fill_count: 0,
        }
    }

    /// Derived oldest index when `fill_count > 0`:
    /// `(newest_index - fill_count + 1) mod ring_size`.
    pub(crate) fn oldest_index(&self) -> Option<u32> {
        if self.fill_count == 0 || self.ring_size == 0 {
            return None;
        }
        let n = self.newest_index as u64;
        let f = self.fill_count as u64;
        let s = self.ring_size as u64;
        Some(((n + s + 1 - (f % s)) % s) as u32)
    }

    /// Maps logical position `pos` in `0..fill_count` (0 = oldest,
    /// `fill_count - 1` = newest) to its physical slot index in `0..ring_size`.
    pub(crate) fn physical_index(&self, logical_pos: u32) -> Option<u32> {
        if logical_pos >= self.fill_count {
            return None;
        }
        let oldest = self.oldest_index()?;
        Some(((oldest as u64 + logical_pos as u64) % self.ring_size as u64) as u32)
    }

    /// Advances the ring by one new slot and returns the physical slot index to
    /// write into.
    pub(crate) fn push_slot(&mut self) -> u32 {
        if self.fill_count == 0 {
            self.newest_index = 0;
            self.fill_count = 1;
            0
        } else {
            self.newest_index = ((self.newest_index as u64 + 1) % self.ring_size as u64) as u32;
            if self.fill_count < self.ring_size {
                self.fill_count += 1;
            }
            self.newest_index
        }
    }
}

/// Parsed file header of an over-time store.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct StoreHeader {
    pub(crate) version: u32,
    pub(crate) kind: StoreKind,
    pub(crate) include_higher_moments: bool,
    pub(crate) base_step_secs: u32,
    pub(crate) raw_ring_size: u32,
    pub(crate) tiers: Vec<TierConfig>,
    pub(crate) fields: Vec<FieldDescriptor>,
    pub(crate) histogram: HistogramConfig,
    pub(crate) bucket_payload_bytes: u32,
    pub(crate) raw_payload_bytes: u32,
    pub(crate) car_id: String,
    pub(crate) target_name: String,
    pub(crate) fingerprint: String,
    pub(crate) header_size: u32,
    pub(crate) meta_offset: u64,
    pub(crate) meta_block_bytes: u32,
    pub(crate) data_offset: u64,
}

impl StoreHeader {
    pub(crate) fn from_config(cfg: &StoreConfig) -> Result<Self, String> {
        cfg.validate()?;
        let hist_bins = cfg.histogram.bin_count();
        let fields = build_field_table(cfg.kind, cfg.include_higher_moments, hist_bins);
        let bucket_payload_bytes = cfg.bucket_payload_bytes() as u32;
        let raw_payload_bytes = cfg.raw_record_payload_bytes() as u32;

        let mut header = Self {
            version: STORE_FORMAT_VERSION,
            kind: cfg.kind,
            include_higher_moments: cfg.include_higher_moments,
            base_step_secs: cfg.base_step_secs,
            raw_ring_size: cfg.raw_ring_size,
            tiers: cfg.tiers.clone(),
            fields,
            histogram: cfg.histogram.clone(),
            bucket_payload_bytes,
            raw_payload_bytes,
            car_id: cfg.car_id.clone(),
            target_name: cfg.target_name.clone(),
            fingerprint: cfg.fingerprint.clone(),
            header_size: 0,
            meta_offset: 0,
            meta_block_bytes: 0,
            data_offset: 0,
        };
        header.compute_layout();
        Ok(header)
    }

    fn compute_layout(&mut self) {
        let fixed_prefix = 8 + 4 + 4 + 4 + 4 * 7 + 8 + 4 + 4 + 8; // 72 bytes
        let tiers_bytes = self.tiers.len() * 8;
        let fields_bytes = self.fields.len() * 8;
        let edges_bytes = self.histogram.bin_edges.len() * 8;
        let strings_bytes =
            (4 + self.car_id.len()) + (4 + self.target_name.len()) + (4 + self.fingerprint.len());
        let raw_len = fixed_prefix + tiers_bytes + fields_bytes + edges_bytes + strings_bytes;
        let aligned_body = align8(raw_len);
        // 8-byte trailer: crc32 + pad
        let header_size = (aligned_body + 8) as u32;
        let meta_offset = header_size as u64;
        // Meta block: generation(8) + next_seq(8) + (1 + tier_count) * 16 + crc32(4) + gen_tail_lo(4)
        let meta_block_bytes = (16 + (1 + self.tiers.len()) * 16 + 8) as u32;
        let data_offset = meta_offset + 2 * meta_block_bytes as u64;

        self.header_size = header_size;
        self.meta_offset = meta_offset;
        self.meta_block_bytes = meta_block_bytes;
        self.data_offset = data_offset;
    }

    pub(crate) fn raw_slot_stride(&self) -> u64 {
        self.raw_payload_bytes as u64 + SLOT_FRAMING_BYTES as u64
    }

    pub(crate) fn bucket_slot_stride(&self) -> u64 {
        self.bucket_payload_bytes as u64 + SLOT_FRAMING_BYTES as u64
    }

    pub(crate) fn raw_ring_offset(&self) -> u64 {
        self.data_offset
    }

    pub(crate) fn tier_ring_offset(&self, tier_idx: usize) -> u64 {
        let mut off = self.data_offset + self.raw_ring_size as u64 * self.raw_slot_stride();
        let stride = self.bucket_slot_stride();
        for t in &self.tiers[..tier_idx] {
            off += t.ring_size as u64 * stride;
        }
        off
    }

    pub(crate) fn total_file_bytes(&self) -> u64 {
        self.tier_ring_offset(self.tiers.len())
    }

    /// Looks up a field offset by ID in the header's field table.
    pub(crate) fn field_offset(&self, id: u16) -> Option<u32> {
        self.fields.iter().find(|f| f.id == id).map(|f| f.offset)
    }

    pub(crate) fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.header_size as usize);
        out.extend_from_slice(&STORE_MAGIC);
        out.extend_from_slice(&self.version.to_le_bytes());
        out.extend_from_slice(&self.header_size.to_le_bytes());
        out.push(self.kind as u8);
        out.push(u8::from(self.include_higher_moments));
        out.push(self.histogram.mode as u8);
        out.push(0u8); // reserved
        out.extend_from_slice(&self.base_step_secs.to_le_bytes());
        out.extend_from_slice(&self.raw_ring_size.to_le_bytes());
        out.extend_from_slice(&(self.tiers.len() as u32).to_le_bytes());
        out.extend_from_slice(&(self.fields.len() as u32).to_le_bytes());
        out.extend_from_slice(&(self.histogram.bin_edges.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.bucket_payload_bytes.to_le_bytes());
        out.extend_from_slice(&self.raw_payload_bytes.to_le_bytes());
        out.extend_from_slice(&self.meta_offset.to_le_bytes());
        out.extend_from_slice(&self.meta_block_bytes.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&self.data_offset.to_le_bytes());

        for t in &self.tiers {
            out.extend_from_slice(&t.bucket_secs.to_le_bytes());
            out.extend_from_slice(&t.ring_size.to_le_bytes());
        }
        for f in &self.fields {
            out.extend_from_slice(&f.id.to_le_bytes());
            out.push(f.field_type);
            out.push(0u8);
            out.extend_from_slice(&f.offset.to_le_bytes());
        }
        for &e in &self.histogram.bin_edges {
            out.extend_from_slice(&e.to_le_bytes());
        }
        write_str(&mut out, &self.car_id);
        write_str(&mut out, &self.target_name);
        write_str(&mut out, &self.fingerprint);

        while out.len() < self.header_size as usize - 8 {
            out.push(0);
        }
        let crc = crc32(&out);
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        debug_assert_eq!(out.len(), self.header_size as usize);
        out
    }

    pub(crate) fn from_bytes(buf: &[u8]) -> Result<Self, String> {
        if buf.len() < 72 {
            return Err("over-time store header too short".to_string());
        }
        if buf[0..8] != STORE_MAGIC {
            return Err("invalid over-time store magic".to_string());
        }
        let version = u32_le(buf, 8);
        if version != STORE_FORMAT_VERSION {
            return Err(format!("unsupported over-time store version: {version}"));
        }
        let header_size = u32_le(buf, 12) as usize;
        if header_size < 80 || buf.len() < header_size {
            return Err(format!(
                "invalid or truncated header_size: {header_size} (buf {})",
                buf.len()
            ));
        }
        let stored_crc = u32_le(buf, header_size - 8);
        let actual_crc = crc32(&buf[..header_size - 8]);
        if stored_crc != actual_crc {
            return Err("over-time store header checksum mismatch".to_string());
        }

        let kind = StoreKind::from_u8(buf[16])?;
        let include_higher_moments = buf[17] != 0;
        let hist_mode = HistogramMode::from_u8(buf[18])?;
        let base_step_secs = u32_le(buf, 20);
        let raw_ring_size = u32_le(buf, 24);
        let tier_count = u32_le(buf, 28) as usize;
        let field_count = u32_le(buf, 32) as usize;
        let hist_edge_count = u32_le(buf, 36) as usize;
        let bucket_payload_bytes = u32_le(buf, 40);
        let raw_payload_bytes = u32_le(buf, 44);
        let meta_offset = u64_le(buf, 48);
        let meta_block_bytes = u32_le(buf, 56);
        let data_offset = u64_le(buf, 64);

        let mut pos = 72usize;
        let body_end = header_size - 8;

        let mut tiers = Vec::with_capacity(tier_count);
        for _ in 0..tier_count {
            if pos + 8 > body_end {
                return Err("truncated tier table in header".to_string());
            }
            let tc = TierConfig {
                bucket_secs: u32_le(buf, pos),
                ring_size: u32_le(buf, pos + 4),
            };
            tc.validate()?;
            tiers.push(tc);
            pos += 8;
        }

        let mut fields = Vec::with_capacity(field_count);
        for _ in 0..field_count {
            if pos + 8 > body_end {
                return Err("truncated field table in header".to_string());
            }
            fields.push(FieldDescriptor {
                id: u16::from_le_bytes([buf[pos], buf[pos + 1]]),
                field_type: buf[pos + 2],
                offset: u32_le(buf, pos + 4),
            });
            pos += 8;
        }

        let mut bin_edges = Vec::with_capacity(hist_edge_count);
        for _ in 0..hist_edge_count {
            if pos + 8 > body_end {
                return Err("truncated histogram edges in header".to_string());
            }
            bin_edges.push(f64_le(buf, pos));
            pos += 8;
        }
        let histogram = HistogramConfig {
            mode: hist_mode,
            bin_edges,
        };
        histogram.validate()?;

        let car_id = read_str(buf, &mut pos, body_end)?;
        let target_name = read_str(buf, &mut pos, body_end)?;
        let fingerprint = read_str(buf, &mut pos, body_end)?;

        Ok(Self {
            version,
            kind,
            include_higher_moments,
            base_step_secs,
            raw_ring_size,
            tiers,
            fields,
            histogram,
            bucket_payload_bytes,
            raw_payload_bytes,
            car_id,
            target_name,
            fingerprint,
            header_size: header_size as u32,
            meta_offset,
            meta_block_bytes,
            data_offset,
        })
    }
}

/// Snapshot of all ring metadata stored in one A/B metadata block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MetaSnapshot {
    pub(crate) generation: u64,
    pub(crate) next_seq: u64,
    pub(crate) raw_meta: RingMeta,
    pub(crate) tier_metas: Vec<RingMeta>,
}

impl MetaSnapshot {
    pub(crate) fn empty(header: &StoreHeader) -> Self {
        Self {
            generation: 1,
            next_seq: 1,
            raw_meta: RingMeta::empty(header.raw_ring_size),
            tier_metas: header
                .tiers
                .iter()
                .map(|t| RingMeta::empty(t.ring_size))
                .collect(),
        }
    }

    pub(crate) fn to_bytes(&self, expected_len: usize) -> Vec<u8> {
        let mut out = Vec::with_capacity(expected_len);
        out.extend_from_slice(&self.generation.to_le_bytes());
        out.extend_from_slice(&self.next_seq.to_le_bytes());
        write_ring_meta(&mut out, &self.raw_meta);
        for tm in &self.tier_metas {
            write_ring_meta(&mut out, tm);
        }
        let crc = crc32(&out);
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&(self.generation as u32).to_le_bytes());
        debug_assert_eq!(out.len(), expected_len);
        out
    }

    pub(crate) fn from_bytes(buf: &[u8], tier_count: usize) -> Option<Self> {
        let expected = 16 + (1 + tier_count) * 16 + 8;
        if buf.len() < expected {
            return None;
        }
        let generation = u64_le(buf, 0);
        if generation == 0 {
            return None;
        }
        let stored_crc = u32_le(buf, expected - 8);
        let gen_tail = u32_le(buf, expected - 4);
        if gen_tail != generation as u32 {
            return None;
        }
        if crc32(&buf[..expected - 8]) != stored_crc {
            return None;
        }
        let next_seq = u64_le(buf, 8);
        let raw_meta = read_ring_meta(buf, 16);
        let mut tier_metas = Vec::with_capacity(tier_count);
        for i in 0..tier_count {
            tier_metas.push(read_ring_meta(buf, 32 + i * 16));
        }
        Some(Self {
            generation,
            next_seq,
            raw_meta,
            tier_metas,
        })
    }
}

/// Low-level seek-based plain file handle for an over-time store.
#[derive(Debug)]
pub(crate) struct StoreFile {
    file: File,
    header: StoreHeader,
    active_meta_slot: usize, // 0 = A, 1 = B
}

impl StoreFile {
    pub(crate) fn create(path: &Path, header: StoreHeader) -> Result<(Self, MetaSnapshot), String> {
        let mut file = OpenOptions::new()
            .create(true)
            .truncate(true)
            .read(true)
            .write(true)
            .open(path)
            .map_err(|e| format!("failed to create store file {}: {e}", path.display()))?;

        let total = header.total_file_bytes();
        file.set_len(total)
            .map_err(|e| format!("failed to size store file {}: {e}", path.display()))?;

        let header_bytes = header.to_bytes();
        file.seek(SeekFrom::Start(0))
            .map_err(|e| format!("seek header failed: {e}"))?;
        file.write_all(&header_bytes)
            .map_err(|e| format!("write header failed: {e}"))?;

        let meta = MetaSnapshot::empty(&header);
        let meta_bytes = meta.to_bytes(header.meta_block_bytes as usize);
        file.seek(SeekFrom::Start(header.meta_offset))
            .map_err(|e| format!("seek meta A failed: {e}"))?;
        file.write_all(&meta_bytes)
            .map_err(|e| format!("write meta A failed: {e}"))?;

        file.flush()
            .map_err(|e| format!("flush new store file failed: {e}"))?;

        Ok((
            Self {
                file,
                header,
                active_meta_slot: 0,
            },
            meta,
        ))
    }

    pub(crate) fn open(path: &Path) -> Result<(Self, MetaSnapshot), String> {
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .map_err(|e| format!("failed to open store file {}: {e}", path.display()))?;

        let mut prefix = [0u8; 16];
        file.seek(SeekFrom::Start(0))
            .map_err(|e| format!("seek header prefix failed: {e}"))?;
        file.read_exact(&mut prefix)
            .map_err(|e| format!("read header prefix failed: {e}"))?;
        if prefix[0..8] != STORE_MAGIC {
            return Err("invalid over-time store magic".to_string());
        }
        let header_size = u32_le(&prefix, 12) as usize;
        if !(80..=16 * 1024 * 1024).contains(&header_size) {
            return Err(format!("invalid header_size: {header_size}"));
        }
        let mut header_buf = vec![0u8; header_size];
        file.seek(SeekFrom::Start(0))
            .map_err(|e| format!("seek header failed: {e}"))?;
        file.read_exact(&mut header_buf)
            .map_err(|e| format!("read header failed: {e}"))?;
        let header = StoreHeader::from_bytes(&header_buf)?;

        let block_len = header.meta_block_bytes as usize;
        let mut buf_a = vec![0u8; block_len];
        let mut buf_b = vec![0u8; block_len];
        file.seek(SeekFrom::Start(header.meta_offset))
            .map_err(|e| format!("seek meta A failed: {e}"))?;
        file.read_exact(&mut buf_a)
            .map_err(|e| format!("read meta A failed: {e}"))?;
        file.read_exact(&mut buf_b)
            .map_err(|e| format!("read meta B failed: {e}"))?;

        let meta_a = MetaSnapshot::from_bytes(&buf_a, header.tiers.len());
        let meta_b = MetaSnapshot::from_bytes(&buf_b, header.tiers.len());

        let (active_meta_slot, meta) = match (meta_a, meta_b) {
            (Some(a), Some(b)) => {
                if b.generation > a.generation {
                    (1, b)
                } else {
                    (0, a)
                }
            }
            (Some(a), None) => (0, a),
            (None, Some(b)) => (1, b),
            (None, None) => {
                return Err("both ring metadata blocks are corrupt or missing".to_string());
            }
        };

        Ok((
            Self {
                file,
                header,
                active_meta_slot,
            },
            meta,
        ))
    }

    pub(crate) fn header(&self) -> &StoreHeader {
        &self.header
    }

    /// Writes a framed slot (leading `seq: u64`, payload, trailing `crc32` + `seq_lo`)
    /// at `byte_offset`.
    pub(crate) fn write_framed_slot(
        &mut self,
        byte_offset: u64,
        seq: u64,
        payload: &[u8],
    ) -> Result<(), String> {
        let mut buf = Vec::with_capacity(payload.len() + SLOT_FRAMING_BYTES);
        buf.extend_from_slice(&seq.to_le_bytes());
        buf.extend_from_slice(payload);
        let crc = crc32(&buf);
        buf.extend_from_slice(&crc.to_le_bytes());
        buf.extend_from_slice(&(seq as u32).to_le_bytes());

        self.file
            .seek(SeekFrom::Start(byte_offset))
            .map_err(|e| format!("seek slot at {byte_offset} failed: {e}"))?;
        self.file
            .write_all(&buf)
            .map_err(|e| format!("write slot at {byte_offset} failed: {e}"))?;
        Ok(())
    }

    /// Reads and verifies a framed slot at `byte_offset`. Returns an error if
    /// the torn-write sequence or checksum check fails.
    pub(crate) fn read_framed_slot(
        &mut self,
        byte_offset: u64,
        payload_len: usize,
    ) -> Result<Vec<u8>, String> {
        let total = payload_len + SLOT_FRAMING_BYTES;
        let mut buf = vec![0u8; total];
        self.file
            .seek(SeekFrom::Start(byte_offset))
            .map_err(|e| format!("seek slot at {byte_offset} failed: {e}"))?;
        self.file
            .read_exact(&mut buf)
            .map_err(|e| format!("read slot at {byte_offset} failed: {e}"))?;

        let seq_head = u64_le(&buf, 0);
        let stored_crc = u32_le(&buf, 8 + payload_len);
        let seq_tail_lo = u32_le(&buf, 12 + payload_len);
        if seq_head == 0 {
            return Err(format!("unwritten slot at offset {byte_offset}"));
        }
        if seq_tail_lo != seq_head as u32 {
            return Err(format!(
                "torn write detected at offset {byte_offset}: head seq {seq_head}, tail {seq_tail_lo}"
            ));
        }
        let actual_crc = crc32(&buf[..8 + payload_len]);
        if actual_crc != stored_crc {
            return Err(format!(
                "torn write or checksum mismatch at offset {byte_offset}"
            ));
        }
        Ok(buf[8..8 + payload_len].to_vec())
    }

    pub(crate) fn write_raw_slot(
        &mut self,
        slot_idx: u32,
        seq: u64,
        payload: &[u8],
    ) -> Result<(), String> {
        let off = self.header.raw_ring_offset() + slot_idx as u64 * self.header.raw_slot_stride();
        self.write_framed_slot(off, seq, payload)
    }

    pub(crate) fn read_raw_slot(&mut self, slot_idx: u32) -> Result<Vec<u8>, String> {
        let off = self.header.raw_ring_offset() + slot_idx as u64 * self.header.raw_slot_stride();
        self.read_framed_slot(off, self.header.raw_payload_bytes as usize)
    }

    pub(crate) fn write_bucket_slot(
        &mut self,
        tier_idx: usize,
        slot_idx: u32,
        seq: u64,
        payload: &[u8],
    ) -> Result<(), String> {
        let off = self.header.tier_ring_offset(tier_idx)
            + slot_idx as u64 * self.header.bucket_slot_stride();
        self.write_framed_slot(off, seq, payload)
    }

    pub(crate) fn read_bucket_slot(
        &mut self,
        tier_idx: usize,
        slot_idx: u32,
    ) -> Result<Vec<u8>, String> {
        let off = self.header.tier_ring_offset(tier_idx)
            + slot_idx as u64 * self.header.bucket_slot_stride();
        self.read_framed_slot(off, self.header.bucket_payload_bytes as usize)
    }

    /// Writes the next metadata generation to the inactive A/B metadata block
    /// and flushes the file.
    pub(crate) fn commit_meta(&mut self, meta: &mut MetaSnapshot) -> Result<(), String> {
        meta.generation = meta.generation.saturating_add(1);
        let next_slot = 1 - self.active_meta_slot;
        let offset =
            self.header.meta_offset + next_slot as u64 * self.header.meta_block_bytes as u64;
        let bytes = meta.to_bytes(self.header.meta_block_bytes as usize);
        self.file
            .seek(SeekFrom::Start(offset))
            .map_err(|e| format!("seek meta slot {next_slot} failed: {e}"))?;
        self.file
            .write_all(&bytes)
            .map_err(|e| format!("write meta slot {next_slot} failed: {e}"))?;
        self.file
            .flush()
            .map_err(|e| format!("flush store file failed: {e}"))?;
        self.active_meta_slot = next_slot;
        Ok(())
    }
}

/// Builds the header's field table describing every field ID, type, and byte
/// offset of the bucket payload.
pub(crate) fn build_field_table(
    kind: StoreKind,
    include_higher_moments: bool,
    hist_bins: usize,
) -> Vec<FieldDescriptor> {
    let mut fields = Vec::new();
    let f = |id: u16, field_type: u8, offset: u32| FieldDescriptor {
        id,
        field_type,
        offset,
    };
    match kind {
        StoreKind::Increment => {
            fields.extend_from_slice(&[
                f(1, FIELD_TYPE_U32, 0),   // start_time
                f(2, FIELD_TYPE_U32, 4),   // count
                f(3, FIELD_TYPE_F64, 8),   // covered_secs
                f(4, FIELD_TYPE_U32, 16),  // first_time_ms
                f(5, FIELD_TYPE_U32, 20),  // last_time_ms
                f(6, FIELD_TYPE_F64, 24),  // sum
                f(7, FIELD_TYPE_F64, 32),  // integral_rate_sq
                f(8, FIELD_TYPE_F64, 40),  // integral_rate_cube
                f(9, FIELD_TYPE_F64, 48),  // integral_rate_fourth
                f(10, FIELD_TYPE_F64, 56), // min_rate
                f(11, FIELD_TYPE_F64, 64), // max_rate
                f(12, FIELD_TYPE_U32, 72), // min_rate_time_ms
                f(13, FIELD_TYPE_U32, 76), // max_rate_time_ms
                f(14, FIELD_TYPE_F64, 80), // resolution_error
                f(15, FIELD_TYPE_F64, 88), // interpolation_error
                f(16, FIELD_TYPE_F64, 96), // longest_gap
            ]);
            if hist_bins > 0 {
                fields.push(f(100, FIELD_TYPE_F64, 104)); // histogram start
            }
        }
        StoreKind::Level => {
            fields.extend_from_slice(&[
                f(1, FIELD_TYPE_U32, 0),    // start_time
                f(2, FIELD_TYPE_U32, 4),    // count
                f(3, FIELD_TYPE_F64, 8),    // covered_secs
                f(6, FIELD_TYPE_F64, 16),   // sum
                f(20, FIELD_TYPE_F64, 24),  // sum_sq
                f(21, FIELD_TYPE_F64, 32),  // integral
                f(22, FIELD_TYPE_F64, 40),  // integral_sq
                f(23, FIELD_TYPE_F64, 48),  // min
                f(24, FIELD_TYPE_F64, 56),  // max
                f(25, FIELD_TYPE_U32, 64),  // min_time_ms
                f(26, FIELD_TYPE_U32, 68),  // max_time_ms
                f(27, FIELD_TYPE_F64, 72),  // first
                f(28, FIELD_TYPE_F64, 80),  // last
                f(4, FIELD_TYPE_U32, 88),   // first_time_ms
                f(5, FIELD_TYPE_U32, 92),   // last_time_ms
                f(14, FIELD_TYPE_F64, 96),  // resolution_error
                f(15, FIELD_TYPE_F64, 104), // interpolation_error
                f(16, FIELD_TYPE_F64, 112), // longest_gap
            ]);
            let mut next_off = 120u32;
            if include_higher_moments {
                fields.push(f(29, FIELD_TYPE_F64, 120)); // sum_cube
                fields.push(f(30, FIELD_TYPE_F64, 128)); // sum_fourth
                next_off = 136;
            }
            if hist_bins > 0 {
                fields.push(f(100, FIELD_TYPE_F64, next_off)); // histogram start
            }
        }
        StoreKind::Economy => {
            fields.extend_from_slice(&[
                f(1, FIELD_TYPE_U32, 0),    // start_time
                f(2, FIELD_TYPE_U32, 4),    // count
                f(3, FIELD_TYPE_F64, 8),    // covered_secs
                f(4, FIELD_TYPE_U32, 16),   // first_time_ms
                f(5, FIELD_TYPE_U32, 20),   // last_time_ms
                f(16, FIELD_TYPE_F64, 24),  // longest_gap
                f(40, FIELD_TYPE_F64, 32),  // dist_sum
                f(41, FIELD_TYPE_F64, 40),  // dist_integral_rate_sq
                f(42, FIELD_TYPE_F64, 48),  // dist_integral_rate_cube
                f(43, FIELD_TYPE_F64, 56),  // dist_integral_rate_fourth
                f(44, FIELD_TYPE_F64, 64),  // dist_min_rate
                f(45, FIELD_TYPE_F64, 72),  // dist_max_rate
                f(46, FIELD_TYPE_U32, 80),  // dist_min_rate_time_ms
                f(47, FIELD_TYPE_U32, 84),  // dist_max_rate_time_ms
                f(48, FIELD_TYPE_F64, 88),  // dist_resolution_error
                f(49, FIELD_TYPE_F64, 96),  // dist_interpolation_error
                f(50, FIELD_TYPE_F64, 104), // fuel_sum
                f(51, FIELD_TYPE_F64, 112), // fuel_integral_rate_sq
                f(52, FIELD_TYPE_F64, 120), // fuel_integral_rate_cube
                f(53, FIELD_TYPE_F64, 128), // fuel_integral_rate_fourth
                f(54, FIELD_TYPE_F64, 136), // fuel_min_rate
                f(55, FIELD_TYPE_F64, 144), // fuel_max_rate
                f(56, FIELD_TYPE_U32, 152), // fuel_min_rate_time_ms
                f(57, FIELD_TYPE_U32, 156), // fuel_max_rate_time_ms
                f(58, FIELD_TYPE_F64, 160), // fuel_resolution_error
                f(59, FIELD_TYPE_F64, 168), // fuel_interpolation_error
                f(60, FIELD_TYPE_F64, 176), // cross_term
                f(61, FIELD_TYPE_F64, 184), // min_economy
                f(62, FIELD_TYPE_F64, 192), // max_economy
                f(63, FIELD_TYPE_U32, 200), // min_economy_time_ms
                f(64, FIELD_TYPE_U32, 204), // max_economy_time_ms
            ]);
            if hist_bins > 0 {
                fields.push(f(100, FIELD_TYPE_F64, 208)); // histogram start
            }
        }
    }
    fields
}

#[inline]
fn align8(n: usize) -> usize {
    (n + 7) & !7
}

#[inline]
fn u32_le(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

#[inline]
fn u64_le(buf: &[u8], off: usize) -> u64 {
    u64::from_le_bytes([
        buf[off],
        buf[off + 1],
        buf[off + 2],
        buf[off + 3],
        buf[off + 4],
        buf[off + 5],
        buf[off + 6],
        buf[off + 7],
    ])
}

#[inline]
fn f64_le(buf: &[u8], off: usize) -> f64 {
    f64::from_le_bytes([
        buf[off],
        buf[off + 1],
        buf[off + 2],
        buf[off + 3],
        buf[off + 4],
        buf[off + 5],
        buf[off + 6],
        buf[off + 7],
    ])
}

fn write_str(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(&(s.len() as u32).to_le_bytes());
    out.extend_from_slice(s.as_bytes());
}

fn read_str(buf: &[u8], pos: &mut usize, limit: usize) -> Result<String, String> {
    if *pos + 4 > limit {
        return Err("truncated string length in header".to_string());
    }
    let len = u32_le(buf, *pos) as usize;
    *pos += 4;
    if *pos + len > limit {
        return Err("truncated string body in header".to_string());
    }
    let s = std::str::from_utf8(&buf[*pos..*pos + len])
        .map_err(|e| format!("invalid UTF-8 in header string: {e}"))?
        .to_string();
    *pos += len;
    Ok(s)
}

fn write_ring_meta(out: &mut Vec<u8>, m: &RingMeta) {
    out.extend_from_slice(&m.ring_size.to_le_bytes());
    out.extend_from_slice(&m.newest_index.to_le_bytes());
    out.extend_from_slice(&m.fill_count.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
}

fn read_ring_meta(buf: &[u8], off: usize) -> RingMeta {
    RingMeta {
        ring_size: u32_le(buf, off),
        newest_index: u32_le(buf, off + 4),
        fill_count: u32_le(buf, off + 8),
    }
}

/// Standard IEEE 802.3 CRC-32 (polynomial 0xEDB88320).
pub(crate) fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}
