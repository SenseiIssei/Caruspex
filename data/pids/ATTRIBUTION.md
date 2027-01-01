# Sources and licences of the hand-written PID packs

Every value in the packs of this folder names its source in the `# Source:`
line above it. Only sources whose licence allows shipping the data in an MIT
program are used (see CONTRIBUTING.md); `tools/gen_pids.py` refuses source
lines that name projects under the GPL, under a non-commercial licence or
without a licence.

## Packs under CC BY-SA 4.0

These packs adapt signal definitions of [OBDb](https://github.com/OBDb), the
open vehicle signal database, by the OBDb contributors, and are therefore
licensed under the
[Creative Commons Attribution-ShareAlike 4.0 International](https://creativecommons.org/licenses/by-sa/4.0/)
licence (`LICENSE-CC-BY-SA-4.0` next to this file), not under the MIT licence
of the Caruspex code. Each carries the line `#@ licence: CC BY-SA 4.0`.

| Pack | OBDb repository and commit |
|---|---|
| `hyundai-ioniq-28.csv` | github.com/OBDb/Hyundai-IONIQ-Electric at e4a37169e7d049dcf95516b76465c94c1cf01743 |
| `hyundai-kona-niro-ev.csv` | github.com/OBDb/Hyundai-Kona-Electric at c548226682d9e7f56f6bc81b37ba5971385b4f8d, github.com/OBDb/Kia-Niro-EV at 0991366cb6a434b030ddfc14b69d165ece9942f4 |
| `nissan-leaf-ze0-aze0.csv` | github.com/OBDb/Nissan-Leaf at 860cb5ab22d4587c28a1679c966351c15a8c7586 |
| `renault-zoe-ph1.csv` | github.com/OBDb/Renault-ZOE at 790c689ac3d36f69485bee9821bc5cdd7456f955 |
| `subaru-solterra.csv` | github.com/OBDb/Subaru-Solterra at c56284f |

Changes made: the signal definitions (bit position, length, scale, offset,
sign) were rewritten as Torque equations over the answer bytes, with our own
names in German and English and our own value ranges; values from the other
sources below were added.

## MIT sources

- Open Vehicle Monitoring System 3,
  https://github.com/openvehicles/Open-Vehicle-Monitoring-System-3 at commit
  7470869a2db574ad1fab962a3cae4f22e6cf1385: the decoding code of
  vehicle_renaultzoe, vehicle_hyundai_ioniqvfl, vehicle_kianiroev and
  vehicle_nissanleaf; vehicle_byd_atto3 only to confirm the BYD Atto 3 values
  in data/obdb and the sign of its battery current (see FALLBACK and
  METRIC_BY_ID in tools/gen_obdb.py); mi_can_poll.cpp of vehicle_mitsubishi
  (`mitsubishi-i-miev.csv`). At commit
  0d4f8b941f2ac6346b23a9c704b12faff82053dd: vehicle_jaguaripace
  (`jaguar-i-pace.csv`, and the battery current of the I-PACE in data/obdb,
  see CORRECTIONS in tools/gen_obdb.py), vehicle_mgev (`mg-mg4.csv`,
  `mg-mg5.csv`) and vehicle_maxus_edeliver3 (`maxus-edeliver-3-ncm.csv`,
  `maxus-edeliver-3-lfp.csv`). At commit
  230e2de9956b74dfb92371a4ce6de0aeeabc70b2: vehicle_kiasoulev
  (`kia-soul-ev.csv`), vehicle_fiatedoblo (`fiat-e-doblo.csv`) and the Kangoo
  of vehicle_renaultzoe (`renault-kangoo-ze.csv`), and vehicle_toyota_etnga
  (`subaru-solterra-cells.csv`, four values of `subaru-solterra-more.csv`). At
  commit 0d4f8b941f2ac6346b23a9c704b12faff82053dd also vehicle_renaultzoe_ph2
  (`renault-clio-5.csv`), and at commit
  7470869a2db574ad1fab962a3cae4f22e6cf1385 also kn_can_poll.cpp of
  vehicle_kianiroev (`hyundai-kona-niro-ev-body.csv`) and hif_can_poll.cpp of
  vehicle_hyundai_ioniq5 (`hyundai-ioniq-5-kia-ev6.csv`). Licence and copyright
  lines: `LICENSE-OVMS`.
- GiuliaAndStelvioDPFMonitor by dixtone,
  https://github.com/dixtone/GiuliaAndStelvioDPFMonitor at commit
  2214237a03719d8721851451f9f43841db5aebea: src/myApplication.cpp
  (`alfa-giulia-stelvio-diesel.csv`, `alfa-giulia-stelvio-petrol.csv`,
  `fiat-doblo-diesel.csv`).
  Licence: `LICENSE-GiuliaAndStelvioDPFMonitor`.
- evDash, https://github.com/nickn17/evDash at commit
  0f4ca249ff10b539558fa158b4b52b1f8e5f3e1f: src/CarRenaultZoe.cpp,
  src/CarPeugeotE208.cpp (two values of `stellantis-ecmp.csv`),
  src/CarHyundaiEgmp.cpp (`hyundai-kia-egmp.csv`), src/CarKiaEV9.cpp
  (`kia-ev9.csv`), src/CarHyundaiIoniqPHEV.cpp (`hyundai-ioniq-phev.csv`) and
  src/CarKiaEniro.cpp (`kia-e-soul.csv`, two values of
  `hyundai-kona-niro-ev-body.csv`). Licence: `LICENSE-evDash`.
- sprinter-obd-gauge by Taras Tarlov,
  https://github.com/ttarlov/sprinter-obd-gauge at commit
  1d98ae9b6f7a434814b055830e9583a81559cb66: TcuRecordRegistry.kt
  (`mercedes-sprinter-w906.csv`). Licence: `LICENSE-sprinter-obd-gauge`.
- subaru-obd2-gauge by Netanel Liani,
  https://github.com/netanelork1-cmd/subaru-obd2-gauge at commit cd1b83f:
  index.html (`subaru-xv-2016.csv`). Licence: `LICENSE-subaru-obd2-gauge`.
- ssm-logger by Kieran Wood, https://github.com/kieranwood/ssm-logger at commit
  7413739a: can/forester-2012.dbc (`subaru-forester-2012.csv`), nothing else of
  the program. Licence: `LICENSE-ssm-logger`.
- obd-things by JakeIwen, https://github.com/JakeIwen/obd-things at commit
  0b20684c42a76555de78f675570b2a81f20482ce: projects/tpms/README.md
  (`ram-promaster-2022.csv`). Licence: `LICENSE-obd-things`.
- Rogue-t33-obd-decode by the rogue-obd-decode contributors,
  https://github.com/Bronzorg/Rogue-t33-obd-decode at commit c1b4042d67:
  data/signals.csv (`nissan-rogue-t33.csv`, and the unit of the oil
  temperature in data/obdb, see COMMAND_FIXES in tools/gen_obdb.py). Licence:
  `LICENSE-Rogue-t33-obd-decode`.
- Santa-Fe-OBD-Monitor by NorthDevStudio,
  https://github.com/dmt-north-dev/Santa-Fe-OBD-Monitor at commit 46f8a00:
  .memory/CONTEXT.md (`hyundai-santa-fe-dm.csv`). Licence:
  `LICENSE-Santa-Fe-OBD-Monitor`.
- ESP32 Jimny by mcdzim, https://github.com/mcdzim/esp32-jimny at commit
  ec006b4: README.md, docs/jimny-kwp-scan.md and src/main.cpp
  (`suzuki-jimny-automatic.csv`). Licence: `LICENSE-esp32-jimny`.
- LeafDash by Sungeun "Sonny" Jeon, https://github.com/chamnit/LeafDash at
  commit 000225720a: src/main.cpp (the odometer of
  `nissan-leaf-ze0-aze0.csv`). Licence: `LICENSE-LeafDash`.
- TeslaCanBusInspector by Hans Wolff,
  https://github.com/hanswolff/TeslaCanBusInspector at commit fa5f0d02af04:
  the messages of the Model S and X (`tesla-model-s-x.csv`). Licence:
  `LICENSE-TeslaCanBusInspector`.
- PiCanScanMyTesla by jetpax, https://github.com/jetpax/PiCanScanMyTesla at
  commit 4e7f0e79fcdf: teslamon.py and NOTES.md (`tesla-model-s-x.csv`).
  Licence: `LICENSE-PiCanScanMyTesla`. Voltage and state of charge of that
  pack are in OVMS as well (vehicle_teslamodels.cpp, `LICENSE-OVMS`).
- model3dbc, https://github.com/joshwardell/model3dbc (Tesla pack). Licence:
  `data/tesla/LICENSE-model3dbc`.

## Apache 2.0 sources

- ev-obd-pids by Iternio Planning AB,
  https://github.com/Iternio-Planning-AB/ev-obd-pids at commit 1cb4f34b:
  mazda/mazda6e.json and mazda/README.md (`mazda-6e.csv`), and at commit
  684ff5e: honda/eny1.json (`honda-eny1.csv`). Licence:
  `LICENSE-Apache-2.0`. Changes made: rewritten as Torque equations with our
  own names in German and English.
- Nomad Dash, Copyright 2026 Fosinator,
  https://github.com/Fosinator/nomad-dash at commit
  baff971030fa6dbd0c2d3129384d46c7d7024b16: docs/sprinter-w906.md and Parse.kt,
  as the second source of the value in `mercedes-sprinter-w906.csv`. Licence:
  `LICENSE-Apache-2.0`. No code was taken over.

## CC BY 4.0 sources

- PID definitions for the Hyundai Elantra CN7 by gdincu,
  https://github.com/gdincu/HyundaiElantraCN7-OBD2-PIDs at commit
  44af1a510b864cc8b4aef4c4d97a579cfc6a4198: CN7.csv
  (`hyundai-elantra-cn7.csv`). Changes made: a selection of the values,
  equations rewritten, our own names in German and English. Text:
  `LICENSE-CC-BY-4.0`.
- Decoded knowledge from etnga-obd by Jerry Kezar,
  https://github.com/kezarjg/etnga-obd at commit 817da3e (seven values of
  `subaru-solterra-more.csv`, and the check of `subaru-solterra-cells.csv`).
  Changes made: as above. Text: `LICENSE-CC-BY-4.0`.
- Esco EV OBD Scanner car files by Esa Pelttari,
  https://github.com/EsaHub/EscoEvObdScanner at commit 722f12c203:
  EscoEvObdScanner/cars/stellantis-ecmp.json (`stellantis-ecmp.csv`), and
  Audi e-tron GT OBD reference by Andreas Öhman,
  https://github.com/anohman77-hub/etron-gt-obd-reference at commit 42d95bb:
  FINDINGS.md (`audi-e-tron-gt.csv`). Both CC BY 4.0,
  https://creativecommons.org/licenses/by/4.0/, text: `LICENSE-CC-BY-4.0`.
  Changes made: a selection of the values, rewritten as Torque equations with
  our own names in German and English.

## Removed in 2026-11

Two values of the Renault Zoe pack had no source other than CanZE (GPL-3.0)
and were removed: the state of health of the vehicle controller (EVC, 22 3206)
and the average battery temperature of the battery controller (21 04, byte
BV). The Hyundai packs no longer rest on EVNotify (CC BY-NC 4.0) or the
JejuSoul PID lists (no licence); every value there is now backed by OBDb and
most by OVMS as well.

## Measurements on one car

- David Lang, measured on his own 1999 Ford E-350 V10 (J1850 PWM): the van does
  not answer the standard fuel level 01 2F; 22 16 C1 at C410F1 answers with two
  bytes (ford-e-series-1999-pwm.csv).
