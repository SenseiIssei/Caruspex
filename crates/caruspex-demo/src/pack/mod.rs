//! Vehicle packs: JSON descriptions of a vehicle behind the simulated ELM327.

mod distill;
mod j1939;
mod load;
mod model;
pub mod random;
pub mod schedule;
mod signal;
mod vehicle;

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

pub use distill::{DistillDir, DistillEvent, DistillOptions, distill};
pub use load::{LoadedPack, PackErrors, PackProblem};
pub use model::{Collision, DemoSeed, Protocol, SeedChoice, VehiclePack};
pub use vehicle::{BusReply, PackRuntime, Source, folding_enabled_from_env};

/// A built-in pack shipped with the program.
pub struct BuiltinPack {
    pub id: &'static str,
    pub json: &'static str,
    /// The variant of the pack that is meant, for packs that share a file.
    pub variant: Option<&'static str>,
}

impl BuiltinPack {
    /// The name in a language and the protocol number, for a list of packs.
    /// Reads past the rest, loading every pack for that would be a waste.
    pub fn title(&self, lang: &str) -> Result<(String, i32), String> {
        #[derive(serde::Deserialize)]
        struct Head {
            #[serde(default)]
            name: BTreeMap<String, String>,
            protocol: String,
            #[serde(default)]
            variants: BTreeMap<String, VariantHead>,
        }
        #[derive(serde::Deserialize)]
        struct VariantHead {
            #[serde(default)]
            name: BTreeMap<String, String>,
        }

        let wrong = |e: String| format!("built-in pack {}: {e}", self.id);
        let mut head: Head = serde_json::from_str(self.json).map_err(|e| wrong(e.to_string()))?;
        let protocol = i32::from_str_radix(&head.protocol, 16).map_err(|e| wrong(e.to_string()))?;
        if let Some(variant) = self.variant.and_then(|v| head.variants.remove(v)) {
            head.name = variant.name;
        }
        let name = head.name.remove(lang).or_else(|| head.name.remove("en"));
        Ok((name.unwrap_or_else(|| self.id.to_string()), protocol))
    }
}

const DEMO_CAR: &str = include_str!("../../packs/demo-car.json");

const BUILTIN: &[BuiltinPack] = &[
    BuiltinPack {
        id: "demo-car",
        json: DEMO_CAR,
        variant: None,
    },
    BuiltinPack {
        id: "demo-car-healthy",
        json: DEMO_CAR,
        variant: Some("healthy"),
    },
    BuiltinPack {
        id: "demo-car-vacuum-leak",
        json: DEMO_CAR,
        variant: Some("vacuum_leak"),
    },
    BuiltinPack {
        id: "demo-car-misfire",
        json: DEMO_CAR,
        variant: Some("misfire"),
    },
    BuiltinPack {
        id: "demo-car-worn-catalyst",
        json: DEMO_CAR,
        variant: Some("worn_catalyst"),
    },
    BuiltinPack {
        id: "demo-car-weak-battery",
        json: DEMO_CAR,
        variant: Some("weak_battery"),
    },
    BuiltinPack {
        id: "demo-car-stuck-thermostat",
        json: DEMO_CAR,
        variant: Some("stuck_thermostat"),
    },
    BuiltinPack {
        id: "demo-truck",
        json: include_str!("../../packs/demo-truck.json"),
        variant: None,
    },
    BuiltinPack {
        id: "j1850-pwm-no-vin",
        json: include_str!("../../packs/j1850-pwm-no-vin.json"),
        variant: None,
    },
    BuiltinPack {
        id: "j1850-vpw",
        json: include_str!("../../packs/j1850-vpw.json"),
        variant: None,
    },
    BuiltinPack {
        id: "iso9141-no-vin",
        json: include_str!("../../packs/iso9141-no-vin.json"),
        variant: None,
    },
    BuiltinPack {
        id: "kwp-fast",
        json: include_str!("../../packs/kwp-fast.json"),
        variant: None,
    },
    BuiltinPack {
        id: "can29-two-units",
        json: include_str!("../../packs/can29-two-units.json"),
        variant: None,
    },
    BuiltinPack {
        id: "multi-ecu-legacy",
        json: include_str!("../../packs/multi-ecu-legacy.json"),
        variant: None,
    },
    BuiltinPack {
        id: "refuel-and-disconnect",
        json: include_str!("../../packs/refuel-and-disconnect.json"),
        variant: None,
    },
    BuiltinPack {
        id: "intermittent-faults",
        json: include_str!("../../packs/intermittent-faults.json"),
        variant: None,
    },
    BuiltinPack {
        id: "wrong-fuel-sender",
        json: include_str!("../../packs/wrong-fuel-sender.json"),
        variant: None,
    },
    BuiltinPack {
        id: "random-drive-car",
        json: include_str!("../../packs/random-drive-car.json"),
        variant: None,
    },
    BuiltinPack {
        id: "tank-sim-random-van",
        json: include_str!("../../packs/tank-sim-random-van.json"),
        variant: None,
    },
    BuiltinPack {
        id: "tank-sim-random-van-low-noise",
        json: include_str!("../../packs/tank-sim-random-van.json"),
        variant: Some("low_noise"),
    },
];

impl VehiclePack {
    /// Reads a pack from JSON text.
    pub fn from_json(text: &str) -> Result<VehiclePack, String> {
        load::parse_pack(text)
    }

    /// Reads a pack from a file.
    pub fn from_path(path: impl AsRef<Path>) -> Result<VehiclePack, String> {
        let path = path.as_ref();
        // The size is checked before the file is read, so a huge file is
        // never loaded into memory.
        let size = std::fs::metadata(path)
            .map_err(|e| format!("{}: {e}", path.display()))?
            .len();
        if size > load::MAX_PACK_BYTES as u64 {
            return Err(format!("{}: pack file is larger than 1 MB", path.display()));
        }
        let text = {
            use std::io::Read;
            let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
            let mut bytes = Vec::new();
            file.take(load::MAX_PACK_BYTES as u64 + 1)
                .read_to_end(&mut bytes)
                .map_err(|e| format!("{}: {e}", path.display()))?;
            if bytes.len() > load::MAX_PACK_BYTES {
                return Err(format!("{}: pack file is larger than 1 MB", path.display()));
            }
            String::from_utf8(bytes).map_err(|e| format!("{}: {e}", path.display()))?
        };
        load::parse_pack(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// Reads a pack from JSON text. With accept_problems, a pack whose
    /// problems all have a repair is returned with the list of repairs;
    /// otherwise, and whenever a problem cannot be repaired, the error lists
    /// every problem.
    pub fn from_json_with(text: &str, accept_problems: bool) -> Result<LoadedPack, PackErrors> {
        load::parse_pack_with(text, accept_problems)
    }

    /// Reads a pack from a file, as from_json_with does for text.
    pub fn from_path_with(
        path: impl AsRef<Path>,
        accept_problems: bool,
    ) -> Result<LoadedPack, PackErrors> {
        let path = path.as_ref();
        let text = match Self::read_pack_file(path) {
            Ok(text) => text,
            Err(message) => {
                return Err(PackErrors {
                    problems: vec![PackProblem {
                        path: path.display().to_string(),
                        message,
                        repair: None,
                    }],
                    insisted: accept_problems,
                });
            }
        };
        load::parse_pack_with(&text, accept_problems).map_err(|mut e| {
            for problem in &mut e.problems {
                problem.path = format!("{}: {}", path.display(), problem.path);
            }
            e
        })
    }

    fn read_pack_file(path: &Path) -> Result<String, String> {
        use std::io::Read;
        // The size is checked before the file is read, so a huge file is
        // never loaded into memory.
        let size = std::fs::metadata(path).map_err(|e| e.to_string())?.len();
        if size > load::MAX_PACK_BYTES as u64 {
            return Err("pack file is larger than 1 MB".to_string());
        }
        let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
        let mut bytes = Vec::new();
        file.take(load::MAX_PACK_BYTES as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() > load::MAX_PACK_BYTES {
            return Err("pack file is larger than 1 MB".to_string());
        }
        String::from_utf8(bytes).map_err(|e| e.to_string())
    }

    /// Loads a built-in pack by id, or a pack file when `id_or_path` is a path.
    pub fn load(id_or_path: &str) -> Result<Arc<VehiclePack>, String> {
        Self::load_with(id_or_path, false).map(|loaded| Arc::new(loaded.pack))
    }

    /// Loads a built-in pack by id, or a pack file when id_or_path is a path.
    /// accept_problems lets a pack with repairable problems run, repaired;
    /// the repaired problems are returned with it. A built-in pack is part of
    /// the program and is never repaired.
    pub fn load_with(id_or_path: &str, accept_problems: bool) -> Result<LoadedPack, String> {
        if BUILTIN.iter().any(|p| p.id == id_or_path) {
            let pack = builtin_checked(id_or_path).expect("built-in pack")?;
            return Ok(LoadedPack {
                pack: (*pack).clone(),
                problems: Vec::new(),
                warnings: Vec::new(),
            });
        }
        Self::from_path_with(id_or_path, accept_problems).map_err(|e| e.to_string())
    }
}

/// The built-in packs.
pub fn builtin_packs() -> &'static [BuiltinPack] {
    BUILTIN
}

/// A built-in pack by id. None when no built-in pack has this id; a
/// built-in pack that does not load is an error, not a missing pack.
pub fn builtin(id: &str) -> Option<Arc<VehiclePack>> {
    match builtin_checked(id) {
        Some(Ok(pack)) => Some(pack),
        Some(Err(_)) | None => None,
    }
}

/// A built-in pack by id, with the loader error when it does not load.
pub fn builtin_checked(id: &str) -> Option<Result<Arc<VehiclePack>, String>> {
    let found = BUILTIN.iter().find(|p| p.id == id)?;
    Some(
        VehiclePack::from_json(found.json)
            .and_then(|mut pack| {
                if let Some(variant) = found.variant {
                    pack = pack.with_variant(variant)?;
                    pack.id = id.to_string();
                }
                // The variants with a name are entries of their own in the
                // list, so nobody has to keep them all in memory.
                pack.variants.retain(|_, v| v.name.is_empty());
                Ok(pack)
            })
            .map(Arc::new)
            .map_err(|e| format!("built-in pack {id}: {e}")),
    )
}

/// Resolves the seed of a run.
///
/// Precedence: `cli`, then `ui`, then `CARUSPEX_DEMO_SEED`, then the pack,
/// then the seed derived from the pack id.
pub fn resolve_seed(
    pack: &VehiclePack,
    cli: Option<DemoSeed>,
    ui: Option<DemoSeed>,
) -> Result<u64, String> {
    resolve_seed_with_env(pack, cli, ui, std::env::var("CARUSPEX_DEMO_SEED"))
}

/// [`resolve_seed`] with the value of `CARUSPEX_DEMO_SEED` given by the
/// caller, so tests do not have to change the process environment.
pub fn resolve_seed_with_env(
    pack: &VehiclePack,
    cli: Option<DemoSeed>,
    ui: Option<DemoSeed>,
    env_var: Result<String, std::env::VarError>,
) -> Result<u64, String> {
    // The environment is only consulted when neither the command line nor
    // the app chose a seed, so an invalid value there does not matter then.
    let env_var = if cli.is_some() || ui.is_some() {
        Err(std::env::VarError::NotPresent)
    } else {
        env_var
    };
    let env = match env_var {
        Ok(text) if !text.is_empty() => Some(DemoSeed::parse(&text)?),
        Ok(_) | Err(std::env::VarError::NotPresent) => None,
        Err(std::env::VarError::NotUnicode(_)) => {
            return Err("CARUSPEX_DEMO_SEED is not valid text".to_string());
        }
    };
    let choice = if let Some(seed) = cli {
        seed
    } else if let Some(seed) = ui {
        seed
    } else if let Some(seed) = env {
        seed
    } else {
        match pack.default_seed() {
            SeedChoice::Fixed(n) => DemoSeed::Fixed(n),
            SeedChoice::Random => DemoSeed::Random,
        }
    };
    match choice {
        DemoSeed::Fixed(n) => Ok(n),
        DemoSeed::Random => Ok(random::os_seed()),
    }
}

/// SAE J1850 CRC-8 (polynomial 0x1D, init 0xFF, xorout 0xFF).
pub fn j1850_crc(data: &[u8]) -> u8 {
    let mut crc = 0xFFu8;
    for &b in data {
        crc ^= b;
        for _ in 0..8 {
            if crc & 0x80 != 0 {
                crc = (crc << 1) ^ 0x1D;
            } else {
                crc <<= 1;
            }
        }
    }
    crc ^ 0xFF
}

/// K-line checksum: the sum of the bytes modulo 256.
pub fn kline_checksum(data: &[u8]) -> u8 {
    data.iter().fold(0u8, |a, b| a.wrapping_add(*b))
}
