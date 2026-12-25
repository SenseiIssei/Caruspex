//! Writing on the demo car through the worker: the switches in front of it.
use std::path::PathBuf;

use caruspex_demo::service::WriteTrouble;

use super::tests::Collect;
use super::*;

const KEY: &str = "demo-service-reminder";
const OLD: [u8; 4] = [0x04, 0xB0, 0x00, 0x15];
const NEW: [u8; 4] = [0x3A, 0x98, 0x01, 0x6D];

struct Rig {
    worker: Worker,
    sink: Arc<Collect>,
    dir: PathBuf,
}

impl Drop for Rig {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn unlocked() -> AppSettings {
    AppSettings {
        pro_mode: true,
        unlocked_writes: vec![KEY.into()],
        ..AppSettings::default()
    }
}

fn rig(name: &str, settings: AppSettings) -> Rig {
    let dir = std::env::temp_dir().join(format!("caruspex-writes-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let sink = Arc::new(Collect::default());
    let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
    worker.writes.keep_in(Some(dir.clone()));
    worker.apply_settings(settings);
    let mut rig = Rig { worker, sink, dir };
    rig.connect();
    rig.worker.handle(Job::WriteDemoEngine(true));
    rig.sink.take();
    rig
}

impl Rig {
    fn connect(&mut self) {
        self.worker.demo_service.plug_in();
        let options = caruspex_demo::DemoOptions {
            latency_scale: 0.0,
            engine_start_seconds: 0.0,
            service: self.worker.demo_service.clone(),
            ..caruspex_demo::DemoOptions::default()
        };
        self.worker.handle(Job::OpenTransport {
            transport: Box::new(caruspex_demo::DemoTransport::new(options)),
            protocol_order: "6".into(),
        });
    }
    /// The last thing the interface was told about writing.
    fn told(&mut self, job: Job) -> serde_json::Value {
        self.sink.take();
        self.worker.handle(job);
        let events = self.sink.take();
        Collect::named(&events, "car_writes")
            .last()
            .map(|v| (*v).clone())
            .unwrap_or_default()
    }
    fn prepare(&mut self) -> serde_json::Value {
        self.told(Job::WritePrepare(KEY.into()))
    }
    fn number(told: &serde_json::Value) -> u32 {
        told["preview"]["number"].as_u64().expect("a preview") as u32
    }
}

#[test]
fn off_until_it_is_unlocked_in_profi_mode() {
    assert!(AppSettings::default().unlocked_writes.is_empty());
    let mut only_pro = unlocked();
    only_pro.unlocked_writes.clear();
    let mut only_unlocked = unlocked();
    only_unlocked.pro_mode = false;
    for (i, settings) in [AppSettings::default(), only_pro, only_unlocked]
        .into_iter()
        .enumerate()
    {
        let mut rig = rig(&format!("off-{i}"), settings);
        let told = rig.prepare();
        assert!(told["preview"].is_null(), "{told}");
        assert_ne!(told["message"], "");
        assert_eq!(rig.worker.demo_service.writes(), 0);
    }
}

#[test]
fn preview_click_result_and_the_way_back() {
    let mut rig = rig("good", unlocked());
    let told = rig.prepare();
    assert_eq!(told["preview"]["before"]["km"], 1200);
    assert_eq!(told["preview"]["target"]["days"], 365);
    let number = Rig::number(&told);
    // Another number does nothing and takes the preview away.
    rig.told(Job::WriteConfirm(number + 1));
    rig.told(Job::WriteConfirm(number));
    assert_eq!(rig.worker.demo_service.writes(), 0);

    let number = Rig::number(&rig.prepare());
    let told = rig.told(Job::WriteConfirm(number));
    assert_eq!(told["records"][0]["state"], "done", "{told}");
    assert_eq!(rig.worker.demo_service.value(), NEW);
    // A second click on the same button.
    rig.told(Job::WriteConfirm(number));
    assert_eq!(rig.worker.demo_service.writes(), 1);

    let record = told["records"][0]["id"].as_u64().unwrap();
    let number = Rig::number(&rig.told(Job::WriteUndo(record)));
    let told = rig.told(Job::WriteConfirm(number));
    assert_eq!(told["records"][0]["undoes"], record);
    assert_eq!(told["records"][1]["state"], "put-back");
    assert_eq!(rig.worker.demo_service.value(), OLD);
}

#[test]
fn locked_again_between_preview_and_click() {
    let mut rig = rig("locked", unlocked());
    let number = Rig::number(&rig.prepare());
    rig.worker.apply_settings(AppSettings::default());
    rig.told(Job::WriteConfirm(number));
    assert_eq!(rig.worker.demo_service.writes(), 0);
}

#[test]
fn the_cable_came_off_and_the_next_connection_finds_out() {
    let mut rig = rig("cable", unlocked());
    rig.worker
        .demo_service
        .set_trouble(WriteTrouble::CableOffAfter);
    let number = Rig::number(&rig.prepare());
    rig.worker.handle(Job::WriteConfirm(number));
    assert_eq!(rig.worker.demo_service.writes(), 1);
    rig.worker.handle(Job::Close);

    rig.sink.take();
    rig.connect();
    let events = rig.sink.take();
    let told = Collect::named(&events, "car_writes");
    assert_eq!(told.len(), 1, "{events:?}");
    assert_eq!(told[0]["records"][0]["state"], "done");
    assert_eq!(rig.worker.demo_service.writes(), 1, "only read");
}
