//! Cars another maker builds for the brand on the badge.
//!
//! The codes and control unit lists of the badge do not fit them, and no
//! source says that those of the builder do. So such a car only gets the
//! standard meanings, see [`crate::catalog::code_brand`].
//!
//! Per brand the models as the catalog names them and their generations,
//! separated by `|`, empty for all of them. The origin of each car is in the
//! catalog (note, other name or source) or in the Wikipedia article on the
//! twin, read on 2026-12-24; only the fact is taken.
//!
//! Left out on purpose, because a bulletin or a recording behind the family's
//! own list names the car itself: Acura SLX and ZDX, Honda Passport and
//! Prologue, Infiniti Q30, Toyota GT86, GR86 and Yaris iA, Subaru Solterra,
//! Mazda Tribute and B-Series, Fiat 124 Spider and Doblò, Ram ProMaster City,
//! Dodge Hornet, Chevrolet Tracker, Saab 9-7X, Suzuki Forenza, Reno and
//! Verona. Also left out: cars two makers developed together, and the first
//! VW Crafter and second LT, Mercedes vans with VW engines.

type Models = &'static [(&'static str, &'static str)];

pub(crate) const BUILT_BY_OTHERS: &[(&str, Models)] = &[
    ("Autozam", &[("AZ-Wagon", ""), ("Carol", ""), ("Scrum", "")]),
    // Isuzu, Suzuki
    ("Bedford", &[("Midi", ""), ("Rascal", "")]),
    (
        "Chevrolet",
        &[
            // Suzuki
            ("Alto", ""),
            ("Cruze", "HR"),
            ("Damas", ""),
            ("Esteem", ""),
            ("Grand Vitara", ""),
            ("Grand Vitara SZ", ""),
            ("MW", ""),
            ("SX4 S-Cross", ""),
            ("Samurai", ""),
            ("Sprint (Colombia)", ""),
            ("Tracker (South America)", "I"),
            ("Vitara", ""),
            ("Wagon R", ""),
            // Isuzu
            ("D-Max", ""),
            ("Frontera", ""),
            ("LUV", ""),
            ("Rodeo", ""),
            ("Tavera", ""),
            // Wuling, Baojun, Maxus
            ("Captiva", "CN202S"),
            ("Captiva EV", ""),
            ("Enjoy", ""),
            ("Groove", ""),
            ("N200", ""),
            ("N300", ""),
            ("N400", ""),
            ("Optra (Egypt)", ""),
            ("S10 Max", ""),
            ("Spark EUV", ""),
            // Nissan, Subaru, Lada, Renault
            ("City Express", ""),
            ("Forester", ""),
            ("Niva", ""),
            ("Trafic (Brazil)", ""),
        ],
    ),
    // Mercedes-Benz, Lancia
    (
        "Chrysler",
        &[("Crossfire", ""), ("Delta", ""), ("Ypsilon", "")],
    ),
    (
        "Dodge",
        &[
            // Hyundai, Mitsubishi, GAC
            ("Attitude (Mexico)", ""),
            ("Brisa (Venezuela)", ""),
            ("i10 (Mexico)", ""),
            ("Journey (Mexico)", ""),
            ("Stealth", ""),
            // Fiat, Mercedes-Benz
            ("Neon (Mexico)", ""),
            ("Sprinter (USA)", ""),
            ("Vision (Mexico)", ""),
        ],
    ),
    // Suzuki, Dodge, Mitsubishi, Renault, Peugeot
    (
        "Fiat",
        &[
            ("Freemont", ""),
            ("Fullback", ""),
            ("Sedici", ""),
            ("Talento", ""),
            ("Titano", ""),
        ],
    ),
    (
        "Ford",
        &[
            // Volkswagen, Fiat, Nissan, Suzuki
            ("Explorer", "EV"),
            ("Galaxy", "I"),
            ("Ka", "II"),
            ("Maverick", "R20"),
            ("Pronto", ""),
            ("Transit Connect", "III"),
            // Mazda
            ("Freda", ""),
            ("Raider", ""),
            ("Trader", "III"),
        ],
    ),
    (
        "Holden",
        &[
            // Opel
            ("Astra", "TR|TS|AH|PJ"),
            ("Barina", "MB/ML|MF/MH|SB|XC"),
            ("Calibra", ""),
            ("Cascada", ""),
            ("Combo", ""),
            ("Insignia", ""),
            ("Tigra", ""),
            ("Vectra", ""),
            ("Zafira", ""),
            // Isuzu
            ("Colorado", "RC"),
            ("Frontera", ""),
            ("Jackaroo", ""),
            ("Rodeo", ""),
            // Toyota, Suzuki (the first two Barina as well)
            ("Apollo", ""),
            ("Cruze", "YG"),
            ("Nova", ""),
        ],
    ),
    // Land Rover, Isuzu
    (
        "Honda",
        &[
            ("Crossroad", "LJ"),
            ("Horizon", ""),
            ("Jazz (Japan)", ""),
            ("Tourmaster", ""),
        ],
    ),
    // Mitsubishi
    ("Hyundai", &[("Galloper", ""), ("Mighty", "F24")]),
    (
        "Isuzu",
        &[
            // Subaru, Honda
            ("Aska", "II|III|IV"),
            ("Gemini", "IV|V"),
            ("Oasis", ""),
            ("Vertex", ""),
            // Nissan
            ("Como", ""),
            ("Fargo", "II"),
            ("Filly", ""),
            // General Motors
            ("Ascender", ""),
            ("H-Series", ""),
            ("Hombre", ""),
            ("i-Series", ""),
        ],
    ),
    // Chrysler
    (
        "Lancia",
        &[("Flavia", "II"), ("Thema", "II"), ("Voyager", "")],
    ),
    (
        "Mazda",
        &[
            // Suzuki
            ("AZ-Offroad", ""),
            ("AZ-Wagon", ""),
            ("Carol", "HB12/22/23|HB24|HB25/35|HB36|HB37/97"),
            ("Flair", ""),
            ("Flair Crossover", ""),
            ("Flair Wagon", ""),
            ("Laputa", ""),
            ("Proceed Levante", ""),
            ("Scrum", ""),
            ("Spiano", ""),
            ("VX-1", ""),
            // Ford, Isuzu
            ("121", "Fiesta"),
            ("BT-50", "UP|TF"),
            ("Rustler", ""),
            ("Titan", "V|LHR/LJR/LPR|VII"),
            // Nissan, Toyota, Daihatsu
            ("2 Hybrid", ""),
            ("Bongo", "S403"),
            ("Bongo Brawny", "H200"),
            ("Familia Van", ""),
        ],
    ),
    // Renault, Nissan
    ("Mercedes-Benz", &[("Citan", ""), ("X-Klasse", "")]),
    (
        "MG",
        &[
            // Wuling and Baojun
            ("Binguo EV", ""),
            ("Comet EV", ""),
            ("Hector", ""),
            ("Hector Tomahawk", ""),
            ("Windsor EV", ""),
            // Maxus
            ("Extender", ""),
            ("G50", ""),
            ("Gloster", ""),
            ("M9", ""),
            ("Majestor", ""),
            ("Maxus 7", ""),
            ("U9", ""),
            ("V80", ""),
        ],
    ),
    (
        "Mitsubishi",
        &[
            // Renault, Dodge
            ("ASX", "II"),
            ("Colt", "VII"),
            ("Express", ""),
            ("Raider", ""),
            // Suzuki
            ("Delica D:2", ""),
            ("Minicab", "DS16T"),
            ("Town Box", "DS64W|DS17W"),
            // Mazda, Nissan
            ("Delica Cargo", ""),
            ("Delica D:3", ""),
            ("Proudia", "BY51"),
        ],
    ),
    (
        "Nissan",
        &[
            // Renault and Dacia
            ("Aprio", ""),
            ("Gravite", ""),
            ("Interstar", ""),
            ("Kubistar", ""),
            ("Micra", "K15"),
            ("NP200", ""),
            ("NV250", ""),
            ("NV300", ""),
            ("NV400", ""),
            ("Platina", ""),
            ("Primastar", ""),
            ("Tekton", ""),
            ("Terrano", "I"),
            ("Townstar", ""),
            // Mitsubishi
            ("Clipper", ""),
            ("Clipper EV", ""),
            ("Clipper Rio", ""),
            ("Dayz", "B21W"),
            ("Dayz Roox", ""),
            ("Kix", ""),
            ("Livina", "ND1W"),
            ("Navara", "D27"),
            ("Otti", ""),
            // Suzuki
            ("Moco", ""),
            ("NT100 Clipper", ""),
            ("NV100 Clipper", ""),
            ("Pino", ""),
            ("Pixo", ""),
            ("Roox", "ML21S"),
            // Isuzu, Fuso, Dongfeng, Mazda
            ("Atlas", "H42|H43|H44|F25|F26"),
            ("Frontier Pro", ""),
            ("Vanette", "S21"),
        ],
    ),
    // Isuzu, Fiat
    ("Opel", &[("Combo", "D"), ("Monterey", "")]),
    (
        "Ram",
        &[
            // Fiat, Peugeot, Mitsubishi
            ("700", ""),
            ("1000", ""),
            ("1200 (Emirates)", ""),
            ("1200 (Mexico)", ""),
            ("Dakota (South America)", ""),
            ("ProMaster Rapid", ""),
            ("V700 City", ""),
        ],
    ),
    // Subaru
    ("Saab", &[("9-2X", "")]),
    // Mitsubishi, Geely
    (
        "Smart",
        &[("#1", ""), ("#3", ""), ("#5", ""), ("Forfour", "454")],
    ),
    (
        "Subaru",
        &[
            // Daihatsu, the older Justy Suzuki
            ("Chiffon", ""),
            ("Dex", ""),
            ("Justy", "II|III|IV"),
            ("Justy (Japan)", ""),
            ("Lucra", ""),
            ("Pleo", "II"),
            ("Pleo Plus", ""),
            ("Rex", "IV"),
            ("Sambar", "VII|VIII"),
            ("Sambar Van", ""),
            ("Stella", "II|III|IV"),
            // Isuzu, Nissan, Opel, Toyota
            ("Bighorn", ""),
            ("Leone Van", ""),
            ("Traviq", ""),
            ("Trezia", ""),
        ],
    ),
    // Toyota, Nissan
    (
        "Suzuki",
        &[
            ("Across", ""),
            ("Equator", ""),
            ("Landy", ""),
            ("Swace", ""),
        ],
    ),
    (
        "Toyota",
        &[
            // Daihatsu
            ("Agya", ""),
            ("Avanza", ""),
            ("Calya", ""),
            ("Cami", ""),
            ("Duet", ""),
            ("Passo", ""),
            ("Raize", ""),
            ("Roomy", ""),
            ("Rush", ""),
            // Suzuki
            ("Belta", ""),
            ("Glanza", ""),
            ("Rumion", ""),
            ("Urban Cruiser", "YF"),
            ("Urban Cruiser Hyryder", ""),
            ("Urban Cruiser Taisor", ""),
            // Chevrolet, Peugeot and Citroën, BMW
            ("Cavalier", ""),
            ("Proace", ""),
            ("Supra", "A90"),
        ],
    ),
    // Holden
    ("Vauxhall", &[("Monaro", ""), ("VXR8", "")]),
    // Ford, Chrysler, Toyota
    (
        "Volkswagen",
        &[("Amarok", "II"), ("Routan", ""), ("Taro", "")],
    ),
];
