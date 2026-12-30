//! Bluetooth LE through a GATT connection that the system holds open for
//! us: on Android the Kotlin plugin with BluetoothGatt, where btleplug would
//! need its own Java classes. The native side connects and lists the
//! services; this side picks the channel and decides whether the device is
//! an OBD adapter at all ([`plan_channel`]). Only then does the native side
//! switch notifications on and ask for a larger MTU. From there on it
//! writes single values and hands the notifications over.
//!
//! Everything here is free of any Bluetooth library, so it is tested with
//! fakes: the property bits, the plan, cutting writes to the MTU and the
//! [`Transport`] the ELM327 driver reads.

use caruspex_i18n::l;

use crate::ble_profile::{
    BleCharacteristicDesc, BleServiceDesc, choose_ble_channel, is_obd_adapter, is_standard_service,
    normalize_ble_uuid,
};
use crate::bluetooth::{BleDevice, parse_address};
use crate::transport::Transport;

/// The property bits of a characteristic as Android reports them
/// (BluetoothGattCharacteristic.PROPERTY_*), the same as in the
/// Bluetooth core specification.
pub(crate) const PROPERTY_WRITE_NO_RESPONSE: u32 = 0x04;
pub(crate) const PROPERTY_WRITE: u32 = 0x08;
pub(crate) const PROPERTY_NOTIFY: u32 = 0x10;
pub(crate) const PROPERTY_INDICATE: u32 = 0x20;

/// A characteristic described by its property bits.
pub fn characteristic(uuid: &str, properties: u32) -> BleCharacteristicDesc {
    BleCharacteristicDesc {
        uuid: uuid.to_string(),
        notify: properties & PROPERTY_NOTIFY != 0,
        indicate: properties & PROPERTY_INDICATE != 0,
        write: properties & PROPERTY_WRITE != 0,
        write_no_response: properties & PROPERTY_WRITE_NO_RESPONSE != 0,
    }
}

/// The smallest MTU every device supports.
#[cfg(test)]
pub(crate) const DEFAULT_MTU: u32 = 23;
/// What we ask for: the most Android allows.
pub const WANTED_MTU: u32 = 517;

/// How many bytes fit into one write at this MTU: the ATT header takes 3,
/// and no attribute value is longer than 512. Below the minimum MTU (a
/// stack that reported nothing) the 20 bytes of the minimum are used.
pub fn payload_size(mtu: u32) -> usize {
    (mtu.saturating_sub(3) as usize).clamp(20, 512)
}

/// What to switch on, on a connected device: indices into the service list
/// that was passed to [`plan_channel`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GattPlan {
    pub service: usize,
    pub notify: usize,
    pub write: usize,
    pub write_without_response: bool,
    /// The answer characteristic only indicates (each value confirmed)
    /// instead of notifying; the descriptor gets the other value then.
    pub indicate: bool,
    /// "FFF0", "18F0", ... for the log.
    pub profile: String,
}

/// The channel to use on a device with this name and these services, or why
/// nothing may be sent to it. Devices that are not recognised as OBD
/// adapters are refused here, before anything is written to them, not even
/// the descriptor that switches notifications on. `confirmed`: the user said
/// that this device is the adapter, whatever its name.
pub fn plan_channel(
    name: &str,
    confirmed: bool,
    services: &[BleServiceDesc],
) -> Result<GattPlan, String> {
    let channel = choose_ble_channel(services);
    let (Some(service), Some(notify), Some(write)) = (
        channel.service,
        channel.notify_characteristic,
        channel.write_characteristic,
    ) else {
        return Err(l(
            "Dieses Gerät nimmt über Bluetooth LE keine Befehle an, wie ein OBD-Adapter sie braucht. Caruspex hat ihm nichts geschickt. Ist es wirklich der OBD-Adapter?",
            "This device takes no commands over Bluetooth LE the way an OBD adapter needs them. Caruspex sent nothing to it. Is it really the OBD adapter?",
        )
        .to_string());
    };
    if !confirmed && !is_obd_adapter(name, &channel) {
        return Err(unknown_device_text());
    }
    let answers = &services[service].characteristics[notify];
    Ok(GattPlan {
        service,
        notify,
        write,
        write_without_response: channel.write_without_response,
        indicate: !answers.notify && answers.indicate,
        profile: channel.profile,
    })
}

/// Why nothing is sent to a device nobody confirmed.
pub fn unknown_device_text() -> String {
    l(
        "Das Gerät sieht nicht wie ein OBD-Adapter aus. An unbekannte Geräte sendet Caruspex nichts.",
        "The device does not look like an OBD adapter. Caruspex sends nothing to unknown devices.",
    )
    .to_string()
}

/// Why a Bluetooth LE device was not opened, and what it offers if it came
/// that far.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotOpened {
    pub text: String,
    /// [`describe_services`]
    pub services: String,
}

impl From<String> for NotOpened {
    fn from(text: String) -> Self {
        Self {
            text,
            services: String::new(),
        }
    }
}

/// So many services and characteristics of each are described.
const DESCRIBED: usize = 6;

/// The services of a device in one line, for a problem report: "fff0 (fff1
/// notify, fff2 write)". The ones every device has are left out, and so is
/// one that carries the address of the device in its number.
pub fn describe_services(device: &BleDevice, services: &[BleServiceDesc]) -> String {
    let address = parse_address(&device.id).map(|a| {
        let backwards = u64::from_be_bytes(a.to_le_bytes()) >> 16;
        [format!("{a:012x}"), format!("{backwards:012x}")]
    });
    let short = |uuid: &str| {
        let uuid = normalize_ble_uuid(uuid);
        let digits = uuid.replace('-', "");
        if uuid.is_empty() {
            return String::from("?");
        }
        if address
            .iter()
            .flatten()
            .any(|a| digits.contains(a.as_str()))
        {
            return String::from("(address)");
        }
        match uuid.strip_suffix("-0000-1000-8000-00805f9b34fb") {
            Some(short) => short.strip_prefix("0000").unwrap_or(short).to_string(),
            None => uuid,
        }
    };
    services
        .iter()
        .filter(|s| !is_standard_service(&normalize_ble_uuid(&s.uuid)))
        .take(DESCRIBED)
        .map(|s| {
            let characteristics: Vec<String> = s
                .characteristics
                .iter()
                .take(DESCRIBED)
                .map(|c| {
                    let mut text = short(&c.uuid);
                    for (has, word) in [
                        (c.notify, " notify"),
                        (c.indicate, " indicate"),
                        (c.write, " write"),
                        (c.write_no_response, " write-no-response"),
                    ] {
                        if has {
                            text.push_str(word);
                        }
                    }
                    text
                })
                .collect();
            format!("{} ({})", short(&s.uuid), characteristics.join(", "))
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// How long switching the answers on may take without a confirmation. Most
/// adapters are usable even when it never comes.
pub(crate) const CONFIRM_MS: u64 = 3000;
/// The same for an adapter that has to be paired: the system shows its
/// question in this time and somebody has to answer it.
pub const PAIRING_MS: u64 = 30_000;

/// Adapters that answer nobody who is not paired with them: OBDLink's only
/// Bluetooth LE adapter, the CX, encrypts the connection always. The system
/// asks for the pairing as soon as the answers are switched on (OBDLink's
/// support page "OBDLink CX Adapter Notes"). The WiCAN ("WiC_" and its
/// number) wants a passkey of six digits, which takes a while to type
/// (docs.meatpi.com, "Bluetooth").
pub(crate) fn pairs_first(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    name.contains("obdlink") || name.starts_with("wic_")
}

/// What became of switching the answers on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Confirmation {
    /// Confirmed by the device.
    Done,
    /// The system does not let us: not paired, or another program has it.
    Denied,
    /// Another error. Some clones report one and answer all the same.
    Failed,
    /// Nothing came in time.
    Late,
}

/// Whether to go on after switching the answers on. An adapter that has to
/// be paired and is not would stay silent for minutes; it is better to say so.
pub(crate) fn after_switching_on(name: &str, outcome: Confirmation) -> Result<(), String> {
    match outcome {
        Confirmation::Done => Ok(()),
        Confirmation::Denied => Err(pairing_text()),
        Confirmation::Failed | Confirmation::Late if pairs_first(name) => Err(pairing_text()),
        Confirmation::Failed | Confirmation::Late => Ok(()),
    }
}

/// What to do about an adapter that wants to be paired.
pub fn pairing_text() -> String {
    l(
        "Der Adapter antwortet erst, wenn er gekoppelt ist. Bitte in den Bluetooth-Einstellungen des Systems koppeln und dann neu verbinden. Ein OBDLink CX lässt sich nur in den ersten fünf Minuten nach dem Einstecken koppeln. Ist er schon gekoppelt, hält ihn vielleicht ein anderes Programm fest.",
        "The adapter only answers once it is paired. Please pair it in the Bluetooth settings of the system, then connect again. An OBDLink CX can only be paired during the first five minutes after plugging it in. If it is paired already, another program may be holding on to it.",
    )
    .to_string()
}

/// The native half of an open, set up GATT connection.
pub trait GattLink: Send {
    /// One write to the write characteristic, at most the payload size long.
    fn write_value(&mut self, value: &[u8]) -> bool;
    /// The notifications received since the last call, joined in order;
    /// waits up to `timeout_ms` when there are none yet.
    fn notifications(&mut self, timeout_ms: u64) -> Vec<u8>;
    /// Drops notifications that were received and not read yet.
    fn clear(&mut self);
    /// The device has gone away. May look at the device without sending
    /// anything; what comes in then is kept for the next read.
    fn closed(&mut self) -> bool;
}

/// An ELM327 behind a Bluetooth LE serial channel, on a [`GattLink`].
pub struct GattTransport<L: GattLink> {
    link: L,
    chunk: usize,
    name: String,
}

impl<L: GattLink> GattTransport<L> {
    /// `mtu` is what the device agreed to.
    pub fn new(link: L, mtu: u32, name: String) -> Self {
        Self {
            link,
            chunk: payload_size(mtu),
            name,
        }
    }

    /// Bytes per write.
    pub fn chunk(&self) -> usize {
        self.chunk
    }

    pub fn link(&self) -> &L {
        &self.link
    }
}

impl<L: GattLink> Transport for GattTransport<L> {
    fn write(&mut self, data: &[u8]) -> bool {
        if self.link.closed() {
            return false;
        }
        // An ELM327 collects the characters up to the CR itself, so a
        // command may arrive in several pieces.
        data.chunks(self.chunk)
            .all(|piece| self.link.write_value(piece))
    }

    fn read(&mut self, timeout_ms: u64) -> Vec<u8> {
        self.link.notifications(timeout_ms)
    }

    fn flush_input(&mut self) {
        self.link.clear();
    }

    fn name(&self) -> String {
        self.name.clone()
    }

    fn lost(&mut self) -> bool {
        self.link.closed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    #[derive(Default)]
    struct FakeLink {
        written: Vec<Vec<u8>>,
        incoming: VecDeque<Vec<u8>>,
        fail_after: Option<usize>,
        gone: bool,
    }

    impl GattLink for FakeLink {
        fn write_value(&mut self, value: &[u8]) -> bool {
            if self.fail_after.is_some_and(|n| self.written.len() >= n) {
                return false;
            }
            self.written.push(value.to_vec());
            true
        }
        fn notifications(&mut self, _timeout_ms: u64) -> Vec<u8> {
            self.incoming.drain(..).flatten().collect()
        }
        fn clear(&mut self) {
            self.incoming.clear();
        }
        fn closed(&mut self) -> bool {
            self.gone
        }
    }

    fn svc(uuid: &str, chars: &[(&str, u32)]) -> BleServiceDesc {
        BleServiceDesc {
            uuid: uuid.into(),
            characteristics: chars.iter().map(|(u, p)| characteristic(u, *p)).collect(),
        }
    }

    #[test]
    fn property_bits() {
        let c = characteristic("fff1", PROPERTY_NOTIFY | 0x02);
        assert!(c.notify && !c.indicate && !c.write && !c.write_no_response);
        let c = characteristic("fff2", PROPERTY_WRITE | PROPERTY_WRITE_NO_RESPONSE);
        assert!(c.write && c.write_no_response && !c.notify);
        assert!(characteristic("x", PROPERTY_INDICATE).indicate);
    }

    #[test]
    fn the_payload_follows_the_mtu() {
        assert_eq!(payload_size(DEFAULT_MTU), 20);
        assert_eq!(payload_size(185), 182);
        assert_eq!(payload_size(WANTED_MTU), 512);
        assert_eq!(payload_size(0), 20);
        assert_eq!(payload_size(5000), 512);
    }

    #[test]
    fn writes_are_cut_to_the_mtu() {
        let mut t = GattTransport::new(FakeLink::default(), 23, "x".into());
        let line = b"STCAFCP 7E0,7E8,7DF,7E9,7E1\r";
        assert!(t.write(line));
        let pieces = &t.link().written;
        assert_eq!(pieces.len(), 2);
        assert_eq!(pieces[0].len(), 20);
        assert_eq!(pieces.concat(), line);

        let mut big = GattTransport::new(FakeLink::default(), 247, "x".into());
        assert!(big.write(line));
        assert_eq!(big.link().written.len(), 1);
    }

    #[test]
    fn a_failed_piece_fails_the_write_and_stops() {
        let link = FakeLink {
            fail_after: Some(1),
            ..FakeLink::default()
        };
        let mut t = GattTransport::new(link, 23, "x".into());
        assert!(!t.write(&[b'A'; 50]));
        assert_eq!(t.link().written.len(), 1);
    }

    #[test]
    fn nothing_goes_out_after_the_device_left() {
        let link = FakeLink {
            gone: true,
            ..FakeLink::default()
        };
        let mut t = GattTransport::new(link, 23, "x".into());
        assert!(!t.write(b"ATZ\r"));
        assert!(t.link().written.is_empty());
    }

    #[test]
    fn notifications_become_one_stream_and_flush_drops_them() {
        let mut link = FakeLink::default();
        link.incoming.push_back(b"ELM327 v1".to_vec());
        link.incoming.push_back(b".5\r\r>".to_vec());
        let mut t = GattTransport::new(link, 23, "x".into());
        assert_eq!(t.read(100), b"ELM327 v1.5\r\r>");
        t.link.incoming.push_back(b"stale".to_vec());
        t.flush_input();
        assert!(t.read(10).is_empty());
    }

    #[test]
    fn the_plan_of_a_vgate_with_fff0() {
        let services = vec![
            svc("1800", &[("2a00", 0x02)]),
            svc(
                "0000fff0-0000-1000-8000-00805f9b34fb",
                &[
                    ("0000fff1-0000-1000-8000-00805f9b34fb", PROPERTY_NOTIFY),
                    (
                        "0000fff2-0000-1000-8000-00805f9b34fb",
                        PROPERTY_WRITE | PROPERTY_WRITE_NO_RESPONSE,
                    ),
                ],
            ),
        ];
        let plan = plan_channel("IOS-Vlink", false, &services).expect("an adapter");
        assert_eq!(
            plan,
            GattPlan {
                service: 1,
                notify: 0,
                write: 1,
                write_without_response: true,
                indicate: false,
                profile: "FFF0".into(),
            }
        );
    }

    #[test]
    fn an_indicating_adapter_gets_indications() {
        let services = vec![svc(
            "e7810a71-73ae-499d-8c15-faa9aef0c3f2",
            &[(
                "bef8d6c9-9c21-4c9e-b632-bd58c1009f9f",
                PROPERTY_INDICATE | PROPERTY_WRITE,
            )],
        )];
        let plan = plan_channel("vLinker MC-IOS", false, &services).expect("an adapter");
        assert!(plan.indicate);
        assert!(!plan.write_without_response);
        assert_eq!((plan.notify, plan.write), (0, 0));
        assert_eq!(plan.profile, "E781");
    }

    #[test]
    fn an_adapter_that_is_not_paired_says_so() {
        use Confirmation::*;
        // The CX is always encrypted: without a confirmation it is silent.
        for outcome in [Denied, Failed, Late] {
            assert!(after_switching_on("OBDLink CX", outcome).is_err());
        }
        assert!(after_switching_on("OBDLink CX", Done).is_ok());
        // The WiCAN needs its passkey, and the time to type it.
        assert!(pairs_first("WiC_14c19f44e349"));
        for outcome in [Denied, Failed, Late] {
            assert!(after_switching_on("WiC_14c19f44e349", outcome).is_err());
        }
        assert!(after_switching_on("WiC_14c19f44e349", Done).is_ok());
        // Other adapters answer without a confirmation too.
        for outcome in [Done, Failed, Late] {
            assert!(after_switching_on("IOS-Vlink", outcome).is_ok());
        }
        // Denied by the system is final for all of them.
        assert!(after_switching_on("OBDII", Denied).is_err());
    }

    #[test]
    fn the_plan_of_an_obdlink_cx() {
        let services = vec![svc(
            "fff0",
            &[
                ("fff1", PROPERTY_NOTIFY),
                ("fff2", PROPERTY_WRITE | PROPERTY_WRITE_NO_RESPONSE),
            ],
        )];
        let plan = plan_channel("OBDLink CX", false, &services).expect("an adapter");
        assert_eq!((plan.notify, plan.write), (0, 1));
        assert!(plan.write_without_response && !plan.indicate);
        assert_eq!(plan.profile, "FFF0");
    }

    #[test]
    fn the_plan_of_an_opendiag_adapter_is_its_nordic_uart_pair() {
        let services = vec![svc(
            "6e400001-b5a3-f393-e0a9-e50e24dcca9e",
            &[
                ("6e400003-b5a3-f393-e0a9-e50e24dcca9e", PROPERTY_NOTIFY),
                (
                    "6e400002-b5a3-f393-e0a9-e50e24dcca9e",
                    PROPERTY_WRITE | PROPERTY_WRITE_NO_RESPONSE,
                ),
                (
                    "6e400004-b5a3-f393-e0a9-e50e24dcca9e",
                    PROPERTY_WRITE | PROPERTY_NOTIFY,
                ),
            ],
        )];
        let plan = plan_channel("OpenDIAG", false, &services).expect("an adapter");
        assert_eq!((plan.notify, plan.write), (0, 1));
        assert_eq!(plan.profile, "NUS");
        // The same service on a device that only shares the name's word is refused.
        assert!(plan_channel("OpenDIAG Lamp", false, &services).is_err());
    }

    #[test]
    fn a_label_printer_with_the_vlinker_service_is_refused() {
        let printer = vec![svc(
            "e7810a71-73ae-499d-8c15-faa9aef0c3f2",
            &[(
                "bef8d6c9-9c21-4c9e-b632-bd58c1009f9f",
                PROPERTY_NOTIFY | PROPERTY_WRITE_NO_RESPONSE,
            )],
        )];
        assert!(plan_channel("D110-E814021234", false, &printer).is_err());
        assert!(plan_channel("", false, &printer).is_err());
    }

    #[test]
    fn a_device_the_user_confirmed_is_opened_whatever_its_name() {
        let services = vec![svc(
            "fff0",
            &[("fff1", PROPERTY_NOTIFY), ("fff2", PROPERTY_WRITE)],
        )];
        assert!(plan_channel("BT-7", false, &services).is_err());
        assert!(plan_channel("BT-7", true, &services).is_ok());
        // Without a channel there is nothing to open.
        let sensor = [svc("180f", &[("2a19", PROPERTY_NOTIFY)])];
        assert!(plan_channel("BT-7", true, &sensor).is_err());
    }

    #[test]
    fn the_services_are_described_without_the_address() {
        let device = BleDevice {
            id: "AA:BB:CC:DD:EE:0F".into(),
            ..BleDevice::default()
        };
        let services = vec![
            svc("1800", &[("2a00", 0x02)]),
            svc(
                "0000fff0-0000-1000-8000-00805f9b34fb",
                &[
                    ("fff1", PROPERTY_NOTIFY),
                    ("fff2", PROPERTY_WRITE | PROPERTY_WRITE_NO_RESPONSE),
                ],
            ),
            svc("6e400001-b5a3-f393-e0a9-aabbccddee0f", &[]),
            svc("6e400001-b5a3-f393-e0a9-0feeddccbbaa", &[]),
        ];
        assert_eq!(
            describe_services(&device, &services),
            "fff0 (fff1 notify, fff2 write write-no-response); (address) (); (address) ()"
        );
    }

    #[test]
    fn a_lamp_with_the_same_module_is_refused() {
        let lamp = vec![svc(
            "fff0",
            &[
                ("fff1", PROPERTY_NOTIFY),
                ("fff2", PROPERTY_WRITE_NO_RESPONSE),
            ],
        )];
        caruspex_i18n::with_language(caruspex_i18n::Language::English, || {
            let refused = plan_channel("Govee_H6008_1A2B", false, &lamp).unwrap_err();
            assert!(refused.contains("does not look like an OBD adapter"));
            let nothing =
                plan_channel("OBDII", false, &[svc("180f", &[("2a19", PROPERTY_NOTIFY)])]);
            assert!(nothing.unwrap_err().contains("takes no commands"));
        });
    }
}
