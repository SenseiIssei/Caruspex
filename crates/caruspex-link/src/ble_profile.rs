//! Bluetooth LE adapters carry the ELM327 text protocol over two GATT
//! characteristics: one the computer writes to, one that notifies the answers.
//! Makers use different services for it. This picks the pair from what a
//! device offers, without any Bluetooth library, so it can be tested.

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BleCharacteristicDesc {
    /// Any form: "fff1", "0xFFF1", "{0000fff1-...}"
    pub uuid: String,
    pub notify: bool,
    pub indicate: bool,
    pub write: bool,
    pub write_no_response: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BleServiceDesc {
    pub uuid: String,
    pub characteristics: Vec<BleCharacteristicDesc>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BleChannel {
    /// Index into the list that was passed in.
    pub service: Option<usize>,
    pub notify_characteristic: Option<usize>,
    pub write_characteristic: Option<usize>,
    pub write_without_response: bool,
    /// "FFF0", "FFE0", "18F0", ... or "generic"
    pub profile: String,
}

impl BleChannel {
    pub fn valid(&self) -> bool {
        self.service.is_some()
            && self.notify_characteristic.is_some()
            && self.write_characteristic.is_some()
    }
}

const BASE_SUFFIX: &str = "-0000-1000-8000-00805f9b34fb";

fn is_hex(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_hexdigit())
}

fn short_uuid(hex16: &str) -> String {
    format!("0000{hex16}{BASE_SUFFIX}")
}

struct KnownProfile {
    name: &'static str,
    service: String,
    /// Empty: any notifying characteristic of the service.
    notify: String,
    /// Empty: any writable characteristic of the service.
    write: String,
}

// Collected from adapters on the market and the apps that talk to them; the
// source stands with each entry. None of these services belongs to OBD
// adapters alone, see is_obd_adapter.
fn known_profiles() -> Vec<KnownProfile> {
    let p = |name, service: String, notify: String, write: String| KnownProfile {
        name,
        service,
        notify,
        write,
    };
    vec![
        // OBDLink CX: FFF1 notifies, FFF2 takes the commands (OBDLink's
        // support page "OBDLink CX Adapter Notes"). Also Veepeak and Carista
        // (OpenCarMind, docs/ADAPTERS.md, MIT) and many ELM327 BLE clones
        // (LTSupportAutomotive, MIT). Lamps use the same module.
        p(
            "FFF0",
            short_uuid("fff0"),
            short_uuid("fff1"),
            short_uuid("fff2"),
        ),
        // Vgate iCar Pro BLE, "IOS-Vlink" (OpenCarMind, docs/ADAPTERS.md,
        // MIT). Bluetooth receipt printers use the same service
        // (WebBluetoothCG/demos, bluetooth-printer).
        p(
            "18F0",
            short_uuid("18f0"),
            short_uuid("2af0"),
            short_uuid("2af1"),
        ),
        // HM-10 style modules, one characteristic for both directions, and
        // LELink (OpenCarMind, docs/ADAPTERS.md, MIT)
        p(
            "FFE0",
            short_uuid("ffe0"),
            short_uuid("ffe1"),
            short_uuid("ffe1"),
        ),
        // WiCAN, the small one (docs.meatpi.com, "Bluetooth"); its larger
        // sibling uses FFF0. Both want to be paired with a PIN first.
        p(
            "FEE0",
            short_uuid("fee0"),
            short_uuid("fee1"),
            short_uuid("fee3"),
        ),
        // vLinker MC+, FS and MS in BLE mode (OpenCarMind, docs/ADAPTERS.md,
        // MIT) and others (LTSupportAutomotive, MIT). NIIMBOT label printers
        // use the same service (MultiMote/niimbluelib, MIT).
        p(
            "E781",
            "e7810a71-73ae-499d-8c15-faa9aef0c3f2".into(),
            "bef8d6c9-9c21-4c9e-b632-bd58c1009f9f".into(),
            "bef8d6c9-9c21-4c9e-b632-bd58c1009f9f".into(),
        ),
        // Nordic UART service
        p(
            "NUS",
            "6e400001-b5a3-f393-e0a9-e50e24dcca9e".into(),
            "6e400003-b5a3-f393-e0a9-e50e24dcca9e".into(),
            "6e400002-b5a3-f393-e0a9-e50e24dcca9e".into(),
        ),
    ]
}

pub(crate) fn is_standard_service(uuid: &str) -> bool {
    ["1800", "1801", "180a", "180f", "1805", "180d", "fe59"]
        .iter()
        .any(|s| uuid == short_uuid(s))
}

fn can_notify(c: &BleCharacteristicDesc) -> bool {
    c.notify || c.indicate
}

fn can_write(c: &BleCharacteristicDesc) -> bool {
    c.write || c.write_no_response
}

// Picks the characteristics inside one service; the wanted UUIDs win, any
// suitable one is the fallback.
fn pick_in_service(
    service: &BleServiceDesc,
    index: usize,
    notify_uuid: &str,
    write_uuid: &str,
) -> BleChannel {
    let mut ch = BleChannel {
        service: Some(index),
        ..BleChannel::default()
    };
    let chars = &service.characteristics;
    for (i, c) in chars.iter().enumerate() {
        let u = normalize_ble_uuid(&c.uuid);
        if ch.notify_characteristic.is_none()
            && can_notify(c)
            && !notify_uuid.is_empty()
            && u == notify_uuid
        {
            ch.notify_characteristic = Some(i);
        }
        if ch.write_characteristic.is_none()
            && can_write(c)
            && !write_uuid.is_empty()
            && u == write_uuid
        {
            ch.write_characteristic = Some(i);
        }
    }
    if ch.notify_characteristic.is_none() {
        ch.notify_characteristic = chars.iter().position(can_notify);
    }
    // A separate write characteristic is preferred over writing to the
    // notifying one, unless that is the only choice.
    if ch.write_characteristic.is_none() {
        ch.write_characteristic = chars
            .iter()
            .enumerate()
            .position(|(i, c)| can_write(c) && Some(i) != ch.notify_characteristic);
    }
    if ch.write_characteristic.is_none()
        && let Some(n) = ch.notify_characteristic
        && can_write(&chars[n])
    {
        ch.write_characteristic = Some(n);
    }
    if let Some(w) = ch.write_characteristic {
        ch.write_without_response = chars[w].write_no_response;
    }
    ch
}

/// Full lower-case 128-bit form without braces; 16- and 32-bit short forms
/// are expanded with the Bluetooth base UUID. Empty for garbage.
pub(crate) fn normalize_ble_uuid(uuid: &str) -> String {
    let mut s: String = uuid
        .chars()
        .filter(|&c| c != '{' && c != '}' && !c.is_ascii_whitespace() && c != '\x0B')
        .map(|c| c.to_ascii_lowercase())
        .collect();
    if let Some(rest) = s.strip_prefix("0x") {
        s = rest.to_string();
    }
    if s.len() == 4 && is_hex(&s) {
        return format!("0000{s}{BASE_SUFFIX}");
    }
    if s.len() == 8 && is_hex(&s) {
        return format!("{s}{BASE_SUFFIX}");
    }
    let b = s.as_bytes();
    if b.len() == 36 && b[8] == b'-' && b[13] == b'-' && b[18] == b'-' && b[23] == b'-' {
        let digits: String = s.chars().filter(|&c| c != '-').collect();
        if digits.len() == 32 && is_hex(&digits) {
            return s;
        }
    }
    String::new()
}

/// The best serial channel on the device: known adapter profiles first, then
/// any vendor service with a notify and a write characteristic. Standard
/// services (generic access, device information, battery) are never used.
pub(crate) fn choose_ble_channel(services: &[BleServiceDesc]) -> BleChannel {
    for profile in known_profiles() {
        for (i, service) in services.iter().enumerate() {
            if normalize_ble_uuid(&service.uuid) != profile.service {
                continue;
            }
            let mut ch = pick_in_service(service, i, &profile.notify, &profile.write);
            if ch.valid() {
                ch.profile = profile.name.to_string();
                return ch;
            }
        }
    }
    for (i, service) in services.iter().enumerate() {
        let u = normalize_ble_uuid(&service.uuid);
        if u.is_empty() || is_standard_service(&u) {
            continue;
        }
        let mut ch = pick_in_service(service, i, "", "");
        if ch.valid() {
            ch.profile = "generic".to_string();
            return ch;
        }
    }
    BleChannel::default()
}

/// `word` at the start of the name or after anything but a letter or digit:
/// "iCar Pro" and "V-iCar", not "MiniCar".
fn starts_a_word(name: &str, word: &str) -> bool {
    name.match_indices(word).any(|(at, _)| {
        !name[..at]
            .chars()
            .next_back()
            .is_some_and(char::is_alphanumeric)
    })
}

/// How much a device name looks like an OBD adapter, 0 = not at all. Used to
/// sort the scan list and to pick the device when searching automatically.
pub fn obd_adapter_name_score(name: &str) -> i32 {
    let n = name.to_ascii_lowercase();
    if n.is_empty() {
        return 0;
    }
    // Strong hints first: names that only OBD adapters use.
    const STRONG: [&str; 19] = [
        "obd",
        "elm327",
        "elm 327",
        "vlink",
        "v-link",
        "vgate",
        "obdlink",
        "veepeak",
        "konnwei",
        "kiwi",
        "lelink",
        "carista",
        "vlinker",
        "scan tool",
        "obdii",
        "wic_", // WiCAN: "WiC_" and its serial number
        "unicarscan",
        "viecar",
        "mapcar", // Tuba Weishi (图吧卫士), as its owner reported it (issue 463)
    ];
    // The OpenDIAG adapter advertises exactly this name (opendiag-firmware,
    // DEVICE_NAME). A substring would also match any other device with the word
    // in its name.
    if n.trim() == "opendiag" {
        return 3;
    }
    if STRONG.iter().any(|s| n.contains(s)) || starts_a_word(&n, "icar") {
        return 3;
    }
    const WEAK: [&str; 6] = ["elm", "car", "diag", "can", "ble", "spp"];
    if WEAK.iter().any(|w| n.contains(w)) {
        return 1;
    }
    0
}

/// The known adapter profile ("FFF0", "18F0", ...) whose service a device
/// names in its advertisement, if any. Only a hint for the scan list: many
/// adapters advertise no service at all, and whether a device may be
/// written to is decided after connecting, by [`is_obd_adapter`].
pub fn advertised_profile<S: AsRef<str>>(service_uuids: &[S]) -> Option<&'static str> {
    let advertised: Vec<String> = service_uuids
        .iter()
        .map(|u| normalize_ble_uuid(u.as_ref()))
        .collect();
    known_profiles()
        .into_iter()
        .find(|p| advertised.contains(&p.service))
        .map(|p| p.name)
}

/// The score of a device in the scan list: its name. A known serial service
/// in the advertisement only lifts it above a stranger, because lamps, toys
/// and printers use every one of these services too.
pub fn scan_score(name: &str, profile: Option<&str>) -> i32 {
    let by_name = obd_adapter_name_score(name);
    match profile {
        Some(_) => by_name.max(1),
        None => by_name,
    }
}

/// Whether a device may be written to at all. A serial channel proves
/// nothing: lamps, sensors and toys use the same FFF0, FFE0 or Nordic UART
/// modules as cheap adapters, receipt printers the 18F0 service of the Vgate
/// adapters and label printers the E781 service, and an ATZ sent to them may
/// switch, reconfigure or print something. So the device has to look like an
/// OBD adapter by its name. Nothing, not even switching on notifications,
/// goes to any other device, unless the user said that it is the adapter;
/// then [`crate::introduction::ask_who`] comes first.
pub(crate) fn is_obd_adapter(name: &str, channel: &BleChannel) -> bool {
    channel.valid() && obd_adapter_name_score(name) >= 3
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chr(uuid: &str, notify: bool, write: bool, write_no_resp: bool) -> BleCharacteristicDesc {
        BleCharacteristicDesc {
            uuid: uuid.to_string(),
            notify,
            write,
            write_no_response: write_no_resp,
            ..Default::default()
        }
    }

    fn svc(uuid: &str, characteristics: Vec<BleCharacteristicDesc>) -> BleServiceDesc {
        BleServiceDesc {
            uuid: uuid.to_string(),
            characteristics,
        }
    }

    fn device_info() -> BleServiceDesc {
        svc(
            "0x180A",
            vec![
                chr("2a29", false, false, false),
                chr("2a24", false, false, false),
            ],
        )
    }

    #[test]
    fn ble_uuids_are_normalised() {
        assert_eq!(
            normalize_ble_uuid("fff0"),
            "0000fff0-0000-1000-8000-00805f9b34fb"
        );
        assert_eq!(
            normalize_ble_uuid("0xFFF0"),
            "0000fff0-0000-1000-8000-00805f9b34fb"
        );
        assert_eq!(
            normalize_ble_uuid("{0000FFF0-0000-1000-8000-00805F9B34FB}"),
            "0000fff0-0000-1000-8000-00805f9b34fb"
        );
        assert_eq!(
            normalize_ble_uuid("E7810A71-73AE-499D-8C15-FAA9AEF0C3F2"),
            "e7810a71-73ae-499d-8c15-faa9aef0c3f2"
        );
        assert!(normalize_ble_uuid("nonsense").is_empty());
        assert!(normalize_ble_uuid("").is_empty());
    }

    #[test]
    fn the_common_fff0_adapter_uses_fff1_for_answers_and_fff2_for_commands() {
        let services = vec![
            device_info(),
            svc(
                "fff0",
                vec![
                    chr("fff1", true, false, false),
                    chr("fff2", false, true, true),
                ],
            ),
        ];
        let ch = choose_ble_channel(&services);
        assert!(ch.valid());
        assert_eq!(ch.profile, "FFF0");
        assert_eq!(ch.service, Some(1));
        assert_eq!(ch.notify_characteristic, Some(0));
        assert_eq!(ch.write_characteristic, Some(1));
        assert!(ch.write_without_response);
    }

    #[test]
    fn vgate_and_hm10_style_adapters_are_recognised() {
        let vgate = vec![svc(
            "18f0",
            vec![
                chr("2af1", false, true, false),
                chr("2af0", true, false, false),
            ],
        )];
        let ch = choose_ble_channel(&vgate);
        assert!(ch.valid());
        assert_eq!(ch.profile, "18F0");
        assert_eq!(ch.notify_characteristic, Some(1));
        assert_eq!(ch.write_characteristic, Some(0));
        assert!(!ch.write_without_response);

        // One characteristic for both directions.
        let hm10 = vec![svc("ffe0", vec![chr("ffe1", true, true, true)])];
        let ch = choose_ble_channel(&hm10);
        assert!(ch.valid());
        assert_eq!(ch.profile, "FFE0");
        assert_eq!(ch.notify_characteristic, Some(0));
        assert_eq!(ch.write_characteristic, Some(0));
    }

    #[test]
    fn the_small_wican_has_a_service_of_its_own() {
        let wican = vec![svc(
            "fee0",
            vec![
                chr("fee1", true, false, false),
                chr("fee2", false, true, false),
                chr("fee3", false, true, false),
            ],
        )];
        let ch = choose_ble_channel(&wican);
        assert_eq!(ch.profile, "FEE0");
        assert_eq!(ch.notify_characteristic, Some(0));
        assert_eq!(ch.write_characteristic, Some(2));
        assert!(is_obd_adapter("WiC_a1b2c3d4e5f6", &ch));
        // Fitness bands use this service too: they stay untouched.
        assert!(!is_obd_adapter("Band 5", &ch));
    }

    #[test]
    fn a_known_profile_wins_over_an_unknown_vendor_service() {
        let services = vec![
            svc(
                "12345678-1234-1234-1234-123456789abc",
                vec![chr("aaaa", true, true, false)],
            ),
            svc(
                "6e400001-b5a3-f393-e0a9-e50e24dcca9e",
                vec![
                    chr("6e400002-b5a3-f393-e0a9-e50e24dcca9e", false, true, false),
                    chr("6e400003-b5a3-f393-e0a9-e50e24dcca9e", true, false, false),
                ],
            ),
        ];
        let ch = choose_ble_channel(&services);
        assert!(ch.valid());
        assert_eq!(ch.profile, "NUS");
        assert_eq!(ch.service, Some(1));
        assert_eq!(ch.notify_characteristic, Some(1));
        assert_eq!(ch.write_characteristic, Some(0));
    }

    #[test]
    fn unknown_vendor_services_work_as_long_as_they_can_notify_and_be_written() {
        let services = vec![
            device_info(),
            svc("0x1801", vec![chr("2a05", true, false, false)]),
            svc(
                "abcdef01-0000-4000-8000-000000000001",
                vec![
                    chr("abcdef02-0000-4000-8000-000000000001", true, false, false),
                    chr("abcdef03-0000-4000-8000-000000000001", false, false, true),
                ],
            ),
        ];
        let ch = choose_ble_channel(&services);
        assert!(ch.valid());
        assert_eq!(ch.profile, "generic");
        assert_eq!(ch.service, Some(2));
        assert!(ch.write_without_response);
    }

    #[test]
    fn devices_with_only_standard_services_give_no_channel() {
        assert!(
            !choose_ble_channel(&[
                device_info(),
                svc("1800", vec![chr("2a00", false, true, false)])
            ])
            .valid()
        );
        assert!(!choose_ble_channel(&[]).valid());
        // A known service without a notifying characteristic is not usable.
        assert!(!choose_ble_channel(&[svc("fff0", vec![chr("fff2", false, true, false)])]).valid());
    }

    #[test]
    fn adapter_names_are_ranked() {
        assert_eq!(obd_adapter_name_score("OBDII"), 3);
        assert_eq!(obd_adapter_name_score("IOS-Vlink"), 3);
        assert_eq!(obd_adapter_name_score("vLinker MC-IOS"), 3);
        assert_eq!(obd_adapter_name_score("OBDLink CX"), 3);
        assert_eq!(obd_adapter_name_score("Android-Vlink"), 3);
        assert_eq!(obd_adapter_name_score("V-LINK"), 3);
        assert_eq!(obd_adapter_name_score("Veepeak"), 3);
        assert_eq!(obd_adapter_name_score("iCar Pro BLE 4.0"), 3);
        assert_eq!(obd_adapter_name_score("V-iCar"), 3);
        assert_eq!(obd_adapter_name_score("WiC_a1b2c3d4e5f6"), 3);
        assert_eq!(obd_adapter_name_score("UniCarScan"), 3);
        assert_eq!(obd_adapter_name_score("Viecar"), 3);
        assert_eq!(obd_adapter_name_score("mapcar"), 3);
        assert_eq!(obd_adapter_name_score("OpenDIAG"), 3);
        assert_eq!(obd_adapter_name_score("OpenDIAG Lamp"), 1);
        assert_eq!(obd_adapter_name_score("MiniCar 42"), 1);
        assert_eq!(obd_adapter_name_score("BLE Device"), 1);
        assert_eq!(obd_adapter_name_score("Meine Kopfhörer"), 0);
        assert_eq!(obd_adapter_name_score(""), 0);
    }

    #[test]
    fn only_adapters_may_be_written_to() {
        let fff0 = choose_ble_channel(&[svc(
            "fff0",
            vec![
                chr("fff1", true, false, false),
                chr("fff2", false, true, true),
            ],
        )]);
        assert!(is_obd_adapter("OBDII", &fff0));
        // A lamp with the same serial module stays untouched.
        assert!(!is_obd_adapter("Govee_H6008_1A2B", &fff0));
        assert!(!is_obd_adapter("ihoment_H6159", &fff0));
        assert!(!is_obd_adapter("BLE Device", &fff0));
        assert!(!is_obd_adapter("", &fff0));
        // A vendor service of its own (Govee) gives "generic": not an adapter.
        let govee = choose_ble_channel(&[svc(
            "00010203-0405-0607-0809-0a0b0c0d1910",
            vec![
                chr("00010203-0405-0607-0809-0a0b0c0d2b10", true, false, false),
                chr("00010203-0405-0607-0809-0a0b0c0d2b11", false, true, true),
            ],
        )]);
        assert_eq!(govee.profile, "generic");
        assert!(!is_obd_adapter("Govee_H6008_1A2B", &govee));
        // The services of Vgate and vLinker adapters are in printers too:
        // without an adapter's name nothing is printed.
        let vgate = choose_ble_channel(&[svc(
            "18f0",
            vec![
                chr("2af1", false, true, false),
                chr("2af0", true, false, false),
            ],
        )]);
        let e781 = choose_ble_channel(&[svc(
            "e7810a71-73ae-499d-8c15-faa9aef0c3f2",
            vec![chr(
                "bef8d6c9-9c21-4c9e-b632-bd58c1009f9f",
                true,
                false,
                true,
            )],
        )]);
        assert_eq!(e781.profile, "E781");
        assert!(is_obd_adapter("IOS-Vlink", &vgate));
        assert!(!is_obd_adapter("MPT-II", &vgate));
        assert!(!is_obd_adapter("", &vgate));
        assert!(is_obd_adapter("vLinker MC-IOS", &e781));
        assert!(!is_obd_adapter("D110-E814021234", &e781));
        assert!(!is_obd_adapter("", &e781));
        // Without a channel nothing is an adapter.
        assert!(!is_obd_adapter("OBDII", &BleChannel::default()));
    }

    #[test]
    fn advertised_services_name_the_profile() {
        assert_eq!(
            advertised_profile(&["0000FFF0-0000-1000-8000-00805F9B34FB"]),
            Some("FFF0")
        );
        assert_eq!(advertised_profile(&["180a", "18f0"]), Some("18F0"));
        assert_eq!(
            advertised_profile(&["E7810A71-73AE-499D-8C15-FAA9AEF0C3F2"]),
            Some("E781")
        );
        assert_eq!(advertised_profile(&["180f"]), None);
        assert_eq!(advertised_profile::<&str>(&[]), None);
    }

    #[test]
    fn the_scan_score_trusts_the_name_not_the_service() {
        assert_eq!(scan_score("", Some("18F0")), 1);
        assert_eq!(scan_score("D110-E814021234", Some("E781")), 1);
        assert_eq!(scan_score("vLinker MC-IOS", Some("E781")), 3);
        // A lamp with an FFF0 module is lifted above strangers, not more.
        assert_eq!(scan_score("Govee_H6008_1A2B", Some("FFF0")), 1);
        assert_eq!(scan_score("OBDII", Some("FFF0")), 3);
        assert_eq!(scan_score("Meine Kopfhörer", None), 0);
    }
}
