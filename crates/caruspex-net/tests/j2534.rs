//! J2534 end to end through a real driver DLL (fake-j2534/, built here):
//! loading, connecting CAN, the pass filter, own echoes skipped, ISO-TP with
//! flow control and the battery voltage. Windows only, like J2534 itself.
#![cfg(windows)]

mod common;
mod fake_driver;

use caruspex_net::can_bus::{CanElm, CanFrame, open_j2534};
use common::MiniElm;
use fake_driver::fake_driver;

#[test]
fn j2534_a_passthru_driver_dll_carries_obd_on_can() {
    let driver = fake_driver();
    let driver = driver.to_str().unwrap();
    let mut link = open_j2534(driver, 500000).unwrap();
    assert!(link.battery_voltage().unwrap() > 12.4);
    assert_eq!(link.name(), format!("J2534 {driver}"));
    let mut elm = MiniElm::new(CanElm::new(link, "J2534 test", 500000));
    elm.connect("6").unwrap();
    assert_eq!(elm.read_vin(), "WAUZZZ8V5LA012345");
    assert_eq!(
        elm.send("ATRV", 1000).first().map(String::as_str),
        Some("12.5V")
    );

    // The driver reports an overflow, then an empty buffer, before the time
    // is over. The answer behind them counts.
    assert_eq!(
        elm.send("010D", 1000).first().map(String::as_str),
        Some("410D32")
    );

    // Extended addressing as BMW uses it: the address byte in front of every
    // frame passes the driver, the flow control comes from Caruspex.
    assert!(elm.address_extended(0x6F1, 0x607));
    assert_eq!(
        elm.extended_request(0x07, 0xF1, &[0x22, 0xDD, 0xC0], 1500),
        Some(vec![
            0x62, 0xDD, 0xC0, 0x08, 0xFA, 0x09, 0x5E, 0x09, 0x53, 0x01
        ])
    );
    elm.restore_default();

    // A wrong bit rate is refused by the driver with a clear message.
    let error = open_j2534(driver, 250000).err().unwrap();
    assert!(error.ends_with("J2534 0x07, fake driver"), "{error}");
    assert!(open_j2534("C:/no/such/driver.dll", 500000).is_err());
    assert!(open_j2534("", 500000).is_err());

    // A device that cannot have both kinds of identifiers on one channel.
    let mut link = open_j2534(driver, 125000).unwrap();
    let ask = |extended, id| CanFrame {
        extended,
        id,
        data: vec![2, 1, 0, 0, 0, 0, 0, 0],
    };
    for _ in 0..2 {
        assert!(link.send(&ask(false, 0x7DF)));
        assert_eq!(link.receive(500).map(|f| f.id), Some(0x7E8));
        assert!(link.send(&ask(true, 0x18DB_33F1)));
    }
    let mut elm = MiniElm::new(CanElm::new(link, "J2534 test", 125000));
    elm.connect("6").unwrap();
    assert_eq!(elm.read_vin(), "WAUZZZ8V5LA012345");
}
