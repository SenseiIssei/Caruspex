# Coverage: what Caruspex knows about which car

Written by `tools/coverage.py` from the files in the repo, do not edit by hand. After new data: `py -I tools/coverage.py`.

| Metric | Count |
|---|---:|
| Makes in the catalog (cars and vans) | 576 |
| Models | 5,899 |
| Generations | 8,692 |
| Generations built in 2024 or later | 2,158 |
| Model years (generation times build year, up to 2027) | 67,825 |
| OBDb: cars with values | 650 |
| OBDb: values | 199,227 |

## Overview

Share of generations for which something is there. "Weighted" counts each generation as often as it is on the road: Europe stands for the Netherlands and the United Kingdom, USA for NHTSA's crash sample. Generations where the question does not apply (an electric car has no engine code) do not count.

| What | all generations | built from 2024 | weighted Europe | weighted USA | counts for |
|---|---:|---:|---:|---:|---:|
| Generation from the VIN | 44% | 42% | 99% | 100% | 6920 |
| Dimensions | 32% | 38% | 90% | 44% | 8692 |
| Engine codes | 1% | 0% | 17% | 3% | 8084 |
| OBDb values | 23% | 22% | 76% | 93% | 5384 |
| Control units | 53% | 46% | 97% | 100% | 4515 |
| Maker codes | 53% | 42% | 76% | 100% | 5384 |
| OBD socket | 14% | 13% | 65% | 57% | 5384 |

The catalog itself knows 99.2% of the counted cars in Europe and 99.2% in the USA (model years from 1990).

## Gap list

### Missing generations and model years

Cars from the count data for which the catalog has nothing. "Name" means: no model fits. "Year" means: the model is there, but no generation for this build year. Shares per 1,000 cars.

Newly registered or offered from 2024 (23, the 60 most common):

| Make | Name | Missing | Europe | USA | last NL | last EPA |
|---|---|---|---:|---:|---:|---:|
| Volkswagen | BUSINESS VAN | Name | 0.04 | 0.00 | 2026 |  |
| Ford | BUSINESS VAN | Name | 0.02 | 0.00 | 2025 |  |
| Fiat | 500 | Year | 0.02 | 0.00 | 2026 |  |
| Volkswagen | VENTJE | Name | 0.01 | 0.00 | 2024 |  |
| Maxus | EDELIVER 7 | Name | 0.01 | 0.00 | 2026 |  |
| Porsche | 718 | Name | 0.01 | 0.00 |  | 2025 |
| Seres | 3 | Name | 0.01 | 0.00 | 2025 |  |
| FAW | E-HS9 | Name | 0.01 | 0.00 | 2025 |  |
| DFSK | E5 | Name | 0.01 | 0.00 | 2026 |  |
| Maxus | EDELIVER 5 | Name | 0.00 | 0.00 | 2025 |  |
| Farizon | V7E | Name | 0.00 | 0.00 | 2026 |  |
| Porsche | 718 SPYDER RS | Name | 0.00 | 0.00 | 2024 |  |
| Volkswagen | E-VENTJE | Name | 0.00 | 0.00 | 2026 |  |
| Iveco | IGLOOCAR | Name | 0.00 | 0.00 | 2024 |  |
| Volkswagen | up! | Year | 0.00 | 0.00 | 2025 |  |
| BMW | 4er Gran Coupé | Year | 0.00 | 0.00 |  | 2027 |
| Bentley | SUPERSPORTS | Name | 0.00 | 0.00 |  | 2027 |
| BMW | 8 SERIES | Name | 0.00 | 0.00 |  | 2025 |
| BMW | X7 | Name | 0.00 | 0.00 |  | 2026 |
| Bugatti | NEVERA | Name | 0.00 | 0.00 |  | 2026 |
| Maserati | GT2 STRADALE | Name | 0.00 | 0.00 |  | 2027 |
| Mercedes-Benz | S-CLASS | Name | 0.00 | 0.00 |  | 2027 |
| Volkswagen | GOLF/GTI | Name | 0.00 | 0.00 |  | 2026 |

Older (23, the 25 most common):

| Make | Name | Missing | Europe | USA | last NL | last EPA |
|---|---|---|---:|---:|---:|---:|
| BMW | ALPINA | Name | 0.01 | 0.00 |  |  |
| Peugeot | E-TRAVELLER ACTIVE | Name | 0.01 | 0.00 |  |  |
| Shineray | EX5 | Name | 0.01 | 0.00 |  |  |
| Volkswagen | GRAND CALIFORNIA | Name | 0.00 | 0.00 |  |  |
| MG | IM6 LAUNCH EDITION AWD | Name | 0.00 | 0.00 |  |  |
| Changan | DEEPAL S07 EV | Name | 0.00 | 0.00 |  |  |
| Mercedes-Benz | HYMER | Name | 0.00 | 0.00 |  |  |
| Land Rover | DISCOVRY 35TH ANNIV ED DMHEV A | Name | 0.00 | 0.00 |  |  |
| Citroën | ALLIED HORIZON | Name | 0.00 | 0.00 |  |  |
| Morgan | Plus 4 | Year | 0.00 | 0.00 |  |  |
| Volkswagen | T-SPORTR T32 COMM PRO TDI 4M A | Name | 0.00 | 0.00 |  |  |
| DFSK | EC35 | Name | 0.00 | 0.00 |  |  |
| Mercedes-Benz | COLEMAN MILNE | Name | 0.00 | 0.00 |  |  |
| Jaguar | FPC RDC S 90ANY ED D MHEV AWDA | Name | 0.00 | 0.00 |  |  |
| Maxus | E TERRON 9 LUX AWD | Name | 0.00 | 0.00 |  |  |
| Citroën | ALLIED LUNAR | Name | 0.00 | 0.00 |  |  |
| Ford | WESTFALIA | Name | 0.00 | 0.00 |  |  |
| NIO | EL8 | Name | 0.00 | 0.00 |  |  |
| Paxster | EDV 2001 | Name | 0.00 | 0.00 |  |  |
| Citroën | PILOTE | Name | 0.00 | 0.00 |  |  |
| Peugeot | 406 | Year | 0.00 | 0.00 |  |  |
| Renault | ADRIA | Name | 0.00 | 0.00 |  |  |
| Volkswagen | CADY MXI C20 CM PRO TSI PHV SA | Name | 0.00 | 0.00 |  |  |

Makes without a catalog entry (many are motorhome conversions): Kawasaki, Toth Es Fiai, Automobili Lamborghini S., Hvm, Can-Am, Stx, Gwm, Tourne Mobil, Cargolev, Kubota, Jcb, Westfalen Mobil, Lvtong, General Motors-Gmc.

Names that are not a single model, with reason (`data/popularity_names.csv`):

| Reason | Cars | Names in the register |
|---|---:|---|
| Motorhome converter, the register does not name the base car | 98,012 | Adria, Burstner Gmbh, Capron, Carthago, Chausson, Dethleffs, Fiat ADRIA, Fiat AUTO SLEEPERS, Fiat AUTO TRAIL, Fiat AUTO-TRAIL, Fiat BENIMAR, Fiat BURSTNER, Fiat CARADO, Fiat CHAUSSON, Fiat DETHLEFFS, Fiat ELDDIS, Fiat ELISEO, Fiat ETRUSCO, Fiat HYMER, Fiat PILOTE, Fiat RAPIDO, Fiat RIMOR, Fiat ROLLER TEAM, Fiat SUNLIGHT, Fiat SWIFT, Ford AUTO TRAIL, Ford AUTO-TRAIL, Ford BAILEY, Ford BENIMAR, Ford CHAUSSON, Ford RIMOR, Ford ROLLER TEAM, Ford SWIFT, Frankia, Hymer, Knaus, Peugeot CHAUSSON, Peugeot ELDDIS, Poessl, Possl, Sun Living, Weinsberg, Westfalia, Wildax |
| Collective name in the Dutch register for X1 to X6 | 12,082 | BMW X REIHE |
| Conversion by a converter, the register does not name the base car | 8,974 | Ford ALLIED, Peugeot ALLIED, Peugeot HORIZON |
| Collective name in the Dutch register for Z3 and Z4 | 7,104 | BMW Z REIHE |
| Electric small vehicle by a converter, no free source for diagnostics | 1,794 | Van Blitterswijk |

### Gaps in known generations

Benefit = share on the road (Europe plus USA, per 1,000) times weight of the missing data (OBDb values and control units 3, VIN and maker codes 2, dimensions, engine codes and socket 1), for generations from 2024 times 1.5.

| No. | Generation | Years | Europe | USA | Missing (partly = only for part) | Benefit |
|---:|---|---|---:|---:|---|---:|
| 1 | Opel Corsa D | 2006 to 2014 | 7.7 | 0.0 | OBDb values, Maker codes | 38.5 |
| 2 | Toyota Corolla E210 | from 2018 | 3.2 | 8.2 | Dimensions, Engine codes | 34.1 |
| 3 | Opel Corsa E | 2014 to 2019 | 5.6 | 0.0 | Engine codes, OBDb values, Maker codes | 33.5 |
| 4 | Citroën C1 I | 2005 to 2014 | 4.6 | 0.0 | Engine codes, OBDb values, Maker codes, OBD socket | 32.1 |
| 5 | Opel Corsa F | from 2019 | 5.4 | 0.0 | Engine codes, OBDb values partly, Maker codes, OBD socket partly | 30.8 |
| 6 | Mercedes-Benz Sprinter W907 | from 2018 | 4.4 | 0.6 | Engine codes, OBDb values | 30.1 |
| 7 | Nissan Altima L33 | 2013 to 2018 | 0.0 | 10.8 | Dimensions, Engine codes, OBD socket partly | 27.1 |
| 8 | Chevrolet Equinox III | 2018 to 2024 | 0.0 | 7.2 | Dimensions, Engine codes, OBD socket partly | 27.0 |
| 9 | Chevrolet Malibu IX | 2016 to 2025 | 0.0 | 6.4 | Dimensions, Engine codes, OBDb values partly, OBD socket partly | 26.8 |
| 10 | Renault Master III | 2010 to 2024 | 2.4 | 0.0 | Engine codes, OBDb values, Maker codes, OBD socket | 25.4 |
| 11 | Toyota Camry XV50 | 2011 to 2017 | 0.0 | 10.1 | Dimensions, Engine codes, OBD socket partly | 25.2 |
| 12 | Opel Mokka A | 2012 to 2019 | 3.8 | 0.0 | Engine codes, OBDb values, Maker codes, OBD socket partly | 25.0 |
| 13 | Peugeot 108 I | 2014 to 2021 | 3.5 | 0.0 | Engine codes, OBDb values, Maker codes, OBD socket | 24.2 |
| 14 | Dodge Ram III | 2002 to 2008 | 0.1 | 4.2 | Dimensions, Engine codes, OBDb values, OBD socket partly | 23.7 |
| 15 | Opel Vivaro C | from 2019 | 2.4 | 0.0 | Engine codes, OBDb values, Maker codes, OBD socket partly | 23.4 |
| 16 | Peugeot 208 II | from 2019 | 3.9 | 0.0 | Engine codes, Maker codes, OBD socket | 23.4 |
| 17 | Opel Crossland I | 2017 to 2024 | 2.4 | 0.0 | Engine codes, OBDb values, Maker codes, OBD socket partly | 23.3 |
| 18 | Renault Trafic III | from 2014 | 3.8 | 0.0 | Engine codes, Maker codes, OBD socket | 23.1 |
| 19 | Lynk & Co 01 I | from 2017 | 1.6 | 0.0 | Engine codes, OBDb values, Control units, Maker codes, OBD socket partly | 22.9 |
| 20 | Toyota Camry XV70 | 2017 to 2024 | 0.0 | 10.1 | Engine codes, OBD socket partly | 22.8 |
| 21 | Peugeot 107 I | 2005 to 2014 | 5.7 | 0.0 | Engine codes, Maker codes, OBD socket | 22.8 |
| 22 | Citroën C3 III | 2016 to 2024 | 2.5 | 0.0 | Engine codes, OBDb values, Maker codes | 22.5 |
| 23 | Chevrolet Silverado K2XX | 2014 to 2018 | 0.0 | 8.7 | Dimensions, Engine codes, OBD socket partly | 21.9 |
| 24 | Peugeot Boxer II | from 2006 | 1.8 | 0.0 | Dimensions, Engine codes, OBDb values, Maker codes, OBD socket | 21.7 |
| 25 | Nissan Rogue T32 | 2014 to 2020 | 0.0 | 8.5 | Dimensions, Engine codes, OBD socket partly | 21.4 |
| 26 | Peugeot 2008 II | from 2019 | 3.5 | 0.0 | Engine codes, Maker codes, OBD socket | 20.8 |
| 27 | Opel Grandland I | 2017 to 2024 | 2.1 | 0.0 | Engine codes, OBDb values, Maker codes, OBD socket partly | 20.5 |
| 28 | Peugeot Expert III | from 2016 | 1.9 | 0.0 | Engine codes, OBDb values, Maker codes, OBD socket | 20.4 |
| 29 | Mini Mini F56 | 2014 to 2024 | 7.1 | 0.5 | Dimensions partly, Engine codes | 19.8 |
| 30 | Renault Captur II | from 2019 | 3.2 | 0.0 | Engine codes, Maker codes, OBD socket | 19.1 |
| 31 | Ford F-150 XIII | 2015 to 2020 | 0.0 | 9.3 | Dimensions, Engine codes | 18.7 |
| 32 | Mercedes-Benz V-Klasse W447 | from 2014 | 3.9 | 0.4 | Engine codes, OBDb values partly, OBD socket partly | 18.2 |
| 33 | Volvo XC40 I | from 2017 | 5.8 | 0.3 | Engine codes, OBD socket | 18.2 |
| 34 | Ram 1500 IV | 2009 to 2024 | 0.2 | 7.8 | Engine codes, OBD socket partly | 18.1 |
| 35 | Chevrolet Silverado T1XX | from 2019 | 0.0 | 8.0 | Engine codes, OBD socket partly | 18.1 |
| 36 | Nissan Altima L34 | from 2019 | 0.0 | 4.8 | Dimensions, Engine codes, OBD socket partly | 18.0 |
| 37 | Opel Astra J | 2009 to 2018 | 4.3 | 0.0 | OBDb values partly, Maker codes | 17.8 |
| 38 | Renault Captur I | 2013 to 2019 | 4.4 | 0.0 | Engine codes, Maker codes, OBD socket | 17.7 |
| 39 | Ford F-150 XII | 2009 to 2014 | 0.0 | 7.0 | Dimensions, Engine codes, OBD socket partly | 17.6 |
| 40 | Ford Explorer V | 2011 to 2019 | 0.0 | 6.9 | Dimensions, Engine codes, OBD socket partly | 17.3 |
| 41 | Toyota Camry XV40 | 2006 to 2011 | 0.0 | 6.9 | Dimensions, Engine codes, OBD socket partly | 17.2 |
| 42 | Toyota 4Runner N280 | 2009 to 2024 | 0.0 | 4.4 | Dimensions, Engine codes, OBD socket partly | 16.6 |
| 43 | Ford Escape III | 2013 to 2019 | 0.0 | 6.6 | Dimensions, Engine codes, OBD socket partly | 16.6 |
| 44 | Kia Forte BD | 2018 to 2024 | 0.0 | 4.4 | Dimensions, Engine codes, OBD socket partly | 16.5 |
| 45 | Citroën C1 II | 2014 to 2022 | 2.3 | 0.0 | Engine codes, OBDb values, Maker codes, OBD socket | 16.4 |
| 46 | Toyota Aygo X AB70 | from 2022 | 2.4 | 0.0 | Engine codes, OBDb values, OBD socket partly | 16.4 |
| 47 | Chevrolet Silverado GMT900 | 2007 to 2013 | 0.0 | 6.5 | Dimensions, Engine codes, OBD socket partly | 16.4 |
| 48 | Suzuki Alto GF | 2009 to 2014 | 2.2 | 0.0 | Engine codes, OBDb values, Control units, OBD socket partly | 16.3 |
| 49 | Suzuki Swift AZ | 2017 to 2026 | 1.6 | 0.0 | Engine codes, OBDb values partly, Control units, OBD socket partly | 16.1 |
| 50 | Citroën Jumper II | from 2006 | 1.3 | 0.0 | Dimensions, Engine codes, OBDb values, Maker codes, OBD socket | 16.0 |
| 51 | Opel Combo E | from 2018 | 1.6 | 0.0 | Engine codes, OBDb values, Maker codes, OBD socket partly | 16.0 |
| 52 | Dodge Charger VII | 2011 to 2023 | 0.0 | 6.4 | Dimensions, Engine codes, OBD socket partly | 15.9 |
| 53 | Suzuki Vitara LY | from 2015 | 2.4 | 0.0 | Engine codes, Control units, OBD socket partly | 15.9 |
| 54 | Fiat 500 I | 2007 to 2024 | 10.2 | 0.3 | Engine codes | 15.7 |
| 55 | Chevrolet Equinox II | 2010 to 2017 | 0.0 | 6.2 | Dimensions, Engine codes, OBD socket partly | 15.6 |
| 56 | Chevrolet Silverado GMT800 | 1999 to 2006 | 0.0 | 6.2 | Dimensions, Engine codes, OBD socket partly | 15.5 |
| 57 | Suzuki Swift FZ | 2010 to 2017 | 2.1 | 0.0 | Engine codes, OBDb values, Control units, OBD socket partly | 15.5 |
| 58 | Suzuki Ignis MF | from 2016 | 1.4 | 0.0 | Engine codes, OBDb values, Control units, OBD socket partly | 15.4 |
| 59 | Renault Clio V | 2019 to 2026 | 2.6 | 0.0 | Engine codes, Maker codes, OBD socket | 15.4 |
| 60 | Citroën C3 II | 2009 to 2016 | 2.5 | 0.0 | Engine codes, OBDb values, Maker codes | 15.3 |
| 61 | Ford Fusion II | 2013 to 2020 | 0.0 | 7.6 | Dimensions, Engine codes | 15.2 |
| 62 | Chevrolet Express II | from 1996 | 0.0 | 4.0 | Dimensions, Engine codes, OBD socket partly | 15.2 |
| 63 | Toyota RAV4 XA50 | 2018 to 2025 | 1.7 | 8.3 | Engine codes | 15.1 |
| 64 | Citroën Berlingo III | from 2018 | 1.7 | 0.0 | Engine codes, OBDb values, Maker codes | 14.9 |
| 65 | Nissan Sentra B17 | 2013 to 2019 | 0.0 | 5.9 | Dimensions, Engine codes, OBD socket partly | 14.7 |
| 66 | Ford Edge II (USA) | 2015 to 2024 | 0.0 | 3.2 | Dimensions, Engine codes, OBD socket | 14.6 |
| 67 | Ram 1500 V | from 2019 | 0.3 | 6.2 | Engine codes, OBD socket partly | 14.6 |
| 68 | Opel Insignia A | 2008 to 2017 | 2.4 | 0.0 | Engine codes, OBDb values, Maker codes | 14.2 |
| 69 | Mitsubishi Space Star A00 | from 2012 | 1.4 | 0.7 | Engine codes, OBDb values, OBD socket partly | 14.2 |
| 70 | Peugeot 206 I | 1998 to 2012 | 2.2 | 0.0 | Dimensions partly, Engine codes, OBDb values, Maker codes | 14.2 |
| 71 | Mercedes-Benz Sprinter W906 | 2006 to 2018 | 3.2 | 0.3 | Engine codes, OBDb values | 14.0 |
| 72 | Opel Karl I | 2015 to 2019 | 2.1 | 0.0 | Engine codes, OBDb values, Maker codes, OBD socket partly | 14.0 |
| 73 | Iveco Daily VII | from 2019 | 0.8 | 0.0 | Dimensions, Engine codes, OBDb values, Control units, Maker codes, OBD socket | 13.9 |
| 74 | Ford Focus Mk3 | 2010 to 2018 | 8.6 | 5.2 | Engine codes | 13.8 |
| 75 | Opel Astra K | 2015 to 2021 | 4.0 | 0.0 | Engine codes, OBDb values partly, Maker codes | 13.7 |
| 76 | Renault Clio IV | 2012 to 2021 | 4.5 | 0.0 | Maker codes, OBD socket | 13.5 |
| 77 | Suzuki Swift RS | 2004 to 2010 | 1.8 | 0.0 | Engine codes, OBDb values, Control units, OBD socket partly | 13.5 |
| 78 | Honda Accord IX | 2012 to 2017 | 0.0 | 8.9 | Engine codes, OBD socket partly | 13.4 |
| 79 | Toyota Tacoma N300 | 2015 to 2023 | 0.0 | 5.3 | Dimensions, Engine codes, OBD socket partly | 13.3 |
| 80 | Peugeot 208 I | 2012 to 2019 | 4.4 | 0.0 | Engine codes, Maker codes | 13.3 |

### Gaps by maker family

Control unit addresses and maker codes apply to a whole family. Makes without a list, by share on the road:

| Make | Family | Control units | Maker codes | Share per 1,000 |
|---|---|---:|---:|---:|
| Opel | OPEL | 18 | missing | 70.3 |
| Peugeot | PSA | 41 | missing | 52.3 |
| Renault | RENAULT | 31 | missing | 49.3 |
| Citroën | PSA | 41 | missing | 30.4 |
| Suzuki | SUZUKI | missing | 8 | 19.5 |
| Tesla | TESLA | missing | missing | 17.1 |
| Dacia | RENAULT | 31 | missing | 7.9 |
| MG | MG | 24 | missing | 6.0 |
| DS | PSA | 41 | missing | 2.6 |
| Daihatsu | DAIHATSU | missing | missing | 1.8 |
| Saab | SAAB | missing | 101 | 1.8 |
| Iveco | none | missing | missing | 1.7 |
| Lynk & Co | none | missing | missing | 1.7 |
| BYD | BYD | missing | missing | 1.6 |
| Isuzu | ISUZU | missing | 10 | 1.3 |
| MAN | none | missing | missing | 0.7 |
| Jaecoo | CHERY | missing | missing | 0.5 |
| SsangYong | none | missing | missing | 0.5 |
| Maserati | MASERATI | missing | 60 | 0.5 |
| Bentley | none | missing | missing | 0.4 |
| Maxus | MAXUS | missing | missing | 0.4 |
| Omoda | CHERY | missing | missing | 0.4 |
| Aston Martin | none | missing | missing | 0.3 |
| Leapmotor | none | missing | missing | 0.3 |
| Ferrari | none | missing | missing | 0.3 |
| Rover | none | missing | missing | 0.2 |
| Xpeng | none | missing | missing | 0.2 |
| Zeekr | none | missing | missing | 0.2 |
| Lotus | none | missing | missing | 0.2 |
| Rivian | RIVIAN | missing | missing | 0.2 |

## Open: only a test on the car clears these

Values where the sources contradict each other or no answer from a real car is recorded, from `data/open_on_car.csv`. A test report with the readout values (as an issue) clears them.

| Make | What | Why open |
|---|---|---|
| BYD | Atto 3: speed 0x1F0 and wheel speeds 0x122 on the CAN bus | opendbc computes 0.1 km/h per step, other recordings 0.0713 and 0.06875; maybe a bit at the rear right is a validity bit. Test: compare with the OBD speed at steady driving. |
| GM | Volt, ELR, Bolt EV and Bolt EUV: high-voltage current 7E7 22 40D4 | OBDb gives Volt and ELR the opposite sign from the Bolt. Test: read while charging. |
| GM | Volt and Ampera: total charge energy 7E4 22 4389 | OVMS names Wh up to 2018 and kWh on the 2019 Volt, the pack has no unit. |
| GM | Chevrolet, GMC, Buick, Cadillac, Pontiac, Oldsmobile, Saturn and Hummer before 2007 on J1850 VPW (Class 2): fuel level | OBDb has fuel level only on CAN (7E0 and 14DA11F1 22 002F), nothing for J1850 VPW. Test: does the car answer 012F, and if not, which manufacturer-specific request gives the fuel level? Report the make, model, year and protocol, and the header, request and raw answer beside the fuel gauge at two or three different levels. |
| Hyundai and Kia | Kona Electric and Niro EV from the second generation: rear left and right tyre (7A0 22 C00B) | OVMS and evDash name only the first generation. Test: let air out of a tyre. |
| Hyundai and Kia | Avante, Elantra, i30, Kona, Santa Fe Hybrid, Ceed, Optima, Soul, Soul EV, XCeed: rear left and right tyre | the same arrangement as on Kona Electric and Niro EV before the correction, no second source. |
| Mazda | Fuel level 22 61B1 | OBDb names it in litres or percent depending on the car. |
| MG | ZS EV and MG5: engine torque 7E3 22 B401 | OVMS and OBDb compute raw value minus 32767 in Nm, another project divides that by 10; a recorded answer of a ZS EV would be 2050 Nm, which speaks for /10. Until a test, Caruspex does not show the value. |
| MG | MG4 and MG5: charging voltage 7E4 22 B010 | OBDb divides by 97, OVMS for these models by 93 (4 percent difference). Test: at a charging station with known voltage. |
| MG | MG-ZS and ZS EV: charging current 7E4 22 B001 | OBDb computes raw/5 minus 409.6, OVMS on the ZS EV raw/10. |
| MG | MG-ZS and MG3: 22 B048 "HV battery is charging?" | on EHS and ZS EV B048 is a state (removed there), on the MG3 a different number; what the bit means on the MG-ZS no source says. |
| Mitsubishi | Eclipse Cross, Outlander, Outlander PHEV, Outlander Sport, RVR: speed 688 21 13 | divided by 128 as on ASX, Lancer, Montero Sport and Triton, whose answers show that; of these five there is no answer. |
| Mitsubishi | Colt and Triton: individual values with raw FF (knock control, idle speed, rail pressure, slip, temperature choice) | probably not fitted, a limit for "no value" is missing in the source. |
| Opel | Corsa-e: values at 6A8 like charger and ignition | the set is mixed across several models, whether an electric car has 6A8 is open. |
| PSA | e-208: possible charge and discharge power 6B4 22 D871 and D873 | OBDb computes raw/128 minus 500 kW, evDash raw/1000; the recorded answers confirm neither. |
| PSA | e-208: battery current 6B4 22 D816 | OBDb raw/64 minus 1200 A, evDash (76800 minus raw) times 0.018, so the opposite sign. Test: while charging with known current. |
| PSA | e-208: 6A2 22 D8EF | OBDb calls it battery temperature, evDash outside temperature. |
| PSA | 207, 2008, 3008, 5008: speed 6A2 22 D402 divided by 10 | on the 208 and e-208 by 128, only these two are recorded. |
| Renault | Captur, Symbioz: rest voltage 22 9005 | divided by 10 as on the R5 and the Clio, whose answers show that; of these two there is no answer. |
| Suzuki | Vitara from 2015, request 21 00 | tried on one car of 2021 by its author, no recorded answer. |
| Suzuki | Vitara, Baleno, XL7: requests 21 21, 21 25, 21 45 | left out: no recorded answer, and the Swift and Jimny answer FF only. |
| Tesla | Model 3 and Y: energy full and remaining 0x352 | checked on recordings of 2022 and 2025; the layout of 2019 (10 bits) is known from one test frame only and is not read. |
| Tesla | Model 3 and Y: display state of charge 0x292 | two sources name the fields in reverse order. |
| Tesla | Model S and X: doors 0x318 | opendbc and OVMS name left and right swapped. |
| Volvo | S40, V50, first XC90: fuel pressure 18DA10F1 22 F40A | now 3 kPa per step like the standardised value 0A, which the F4xx identifiers otherwise repeat everywhere; not seen on the car. |
| Fiat | Alfa Romeo Giulia: oil pressure 18DA10F1 22 130A | OBDb reads two bytes, ObdMetrics (Apache-2.0) one, with the same factor; there is no recorded answer. |
| Fiat | MiTo, 500, Bravo: oil temperature 22 198E and particulate filter 22 18E4 | on the Giulia another source computes 40 degree offset and ten times the factor; whether that also applies to these engines is open. |
| Nissan | Ariya: state of charge 22 9002, health 9003 and remaining energy 91C8 | OBDb asks 18DADAF1, open-ariya 18DADBF1; OBDb names 91C8 capacity, open-ariya remaining energy. |
| Nissan | X-Trail from 2022, Kicks, Maxima, Versa: unit of the odometer 743 22 0E01 | OBDb gives miles for the first three and km for the Versa, other Nissan send km (Rogue, Qashqai) or miles (Altima); no recording compares it with 01 A6. Test: compare with the display. |
| Nissan | Rogue 2021 to 2025, X-Trail from 2022: engine oil temperature 18DA15F1 22 111F | proven on a Rogue of 2026 only. |
| Nissan | Ariya: pack current 18DADAF1 22 21CC | OBDb computes 500 minus a quarter, open-ariya signed times 0.25. |
| Chrysler | Chrysler, Dodge, Jeep and Ram before 2007, before CAN and on early CAN: fuel level | OBDb has fuel level only on CAN (7E0 21 A8, 22 0227, 22 040F and 22 A043), nothing before CAN; on early CAN cars, check whether the CAN requests listed here answer. Test: does the car answer 012F, and if not, which manufacturer-specific request gives the fuel level? Report the make, model, year and protocol, and the header, request and raw answer beside the fuel gauge at two or three different levels. |
| BMW and MINI | BMW 1 Series, 2 Series, 2 Series Plug-in Hybrid, 3 Series, 3 Series eDrive, 4 Series, 5 Series, 6 Series, 6 Series Gran Coupe, 6 Series Gran Turismo, 7 Series, ALPINA XB7, M2, M3, M4, M5, X1, X2, X3, X4, X5 M, X6, X7, Z4, i3, i8, iX and iX3, MINI Clubman, Cooper, Countryman and Hardtop: fuel tank level #2 6F1 22 583B (extended address 12, answer at 612) | OBDb reads the first data byte A (0 to 255) and gives no unit; on the BMW M3 CS, X5, XM and i5 it reads the same request as litres, limited to 100. Test: report the make, model, year and protocol, and the header, request and raw answer beside the fuel gauge at two or three different levels, with the tank capacity and the litres added at a fill-up. Is A litres or percent, and is it the whole tank or only one side of a saddle tank or a second tank? |
| Ford and Lincoln | Ford Edge, Expedition, Fusion Energi, Ranger (2005 to 2018), Territory and Tourneo, Lincoln Nautilus and Navigator: alternative fuel level 7DF 22 F42F | OBDb reads the first data byte A (0 to 255) of this broadcast request and gives no unit. The same models have fuel level in percent at 7E0 22 F42F (A*100/255), except the Ranger of 2005 to 2018, which has 720 22 6185 (A*100/255). Test: report the make, model, year and protocol, and the headers, requests and raw answers of both requests beside the fuel gauge at two or three different levels. Does A*100/255 match the gauge? |

## Limits of the measurement

- What is counted is whether data is there, not whether it is right. None of it is tested on a car.
- "OBDb values: yes" means that a pack applies to every build year. OBDb leaves many packs open at the top; a new model year is then assumed, not proven. How many values the car really answers is not shown here.
- Control units and maker codes are counted per maker family. "yes" means that the family has a list, not that it is complete for this generation. For BMW and Mini these are their own fault numbers, which only cars from about 2008 report; the two codes of the Opel Ampera do not count. A family that is searched over all addresses and has fewer than 12 known control units, such as Suzuki, Saab or BYD, counts as a gap.
- "Generation from the VIN: yes" means that at least one pattern leads to it, from the catalog (VW group, Mercedes, Porsche) or from `data/vin/models.csv`. Not every car of the generation carries a known pattern, and some patterns stand for several models; then all are offered. Otherwise the VIN gives make and model year. Generations that ended before 1981 do not count: their numbers do not yet have 17 characters.
- For Europe there is no free count per model over all countries. The Netherlands and the United Kingdom stand in; makes like Dacia, Renault or Fiat are more common in the south and east, electric cars more common in the Netherlands than average.
- The USA are the cars in police-reported crashes 2024, extrapolated. That is a stand-in for the stock, not a registration figure, and rare models are missing from it.
- Names from the count data are matched by rules. If two generations overlap in a year, it is split. Individual lines can be matched wrongly.
- Trucks and motorcycles are not included, other markets (China, India, Japan) are not weighted.
- Build year and model year are treated the same; in the USA a model year starts in the summer before.

Sources of the count: Open Data RDW (CC0), DfT and DVLA VEH0124 (Contains public sector information licensed under the Open Government Licence v3.0), NHTSA CRSS and EPA fueleconomy.gov (public domain). More in the head of `tools/coverage.py`.

## Per make

Share of generations with data; empty where the question does not apply.

| Make | Generations | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket | Share per 1,000 |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Abarth | 4 | 2008 to today | 75% | 50% | 0% | 0% | 100% | 100% | 0% | 0.4 |
| AC | 8 | 1947 to 1985 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Acadian | 1 | 1962 to 1971 |  | 0% | 0% |  |  |  |  | 0.0 |
| Acura | 39 | 1986 to today | 79% | 14% | 0% | 57% | 100% | 100% | 34% | 11.1 |
| Adam | 1 | 2005 to 2006 | 0% | 100% | 0% | 0% |  | 0% | 0% | 0.0 |
| Adamo | 1 | 1970 to 1990 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Addax | 1 | 2021 to 2025 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Agrale | 1 | 2005 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| AIL | 2 | 1991 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Aishang | 1 | 2025 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Aistaland | 2 | 2026 to today | 0% | 50% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Aito | 7 | 2022 to today | 29% | 29% | 0% | 0% | 0% | 0% | 21% | 0.0 |
| Aiways | 2 | 2019 to today | 0% | 100% |  | 28% | 0% | 0% | 50% | 0.0 |
| Aixam | 11 | 1992 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Alfa Romeo | 40 | 1950 to today | 53% | 71% | 0% | 15% | 100% | 100% | 0% | 3.0 |
| Alkè | 1 | 2014 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Alpina | 45 | 1978 to 2025 | 0% | 17% | 0% | 4% | 0% | 0% | 8% | 0.0 |
| Alpine | 4 | 1991 to today | 75% | 100% | 0% | 0% | 100% | 0% | 0% | 0.1 |
| AMC | 11 | 1965 to 1987 | 0% | 45% | 0% |  |  |  |  | 0.0 |
| Amphicar | 1 | 1961 to 1968 |  | 100% | 0% |  |  |  |  | 0.0 |
| Anadol | 6 | 1966 to 1984 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Apollo | 1 | 2019 to today | 0% | 100% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Arcimoto | 1 | 2017 to 2023 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Ariel | 2 | 2000 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| ARO | 5 | 1957 to 2006 | 0% | 0% | 0% | 0% |  | 0% | 0% | 0.0 |
| Arola | 1 | 1975 to 1983 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Artega | 1 | 2009 to 2012 | 0% | 100% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Asia Motors | 3 | 1983 to 2002 | 33% | 0% | 0% | 0% |  | 0% | 0% | 0.0 |
| Aspark | 1 | 2020 to 2024 | 0% | 50% |  | 0% | 0% | 0% | 0% | 0.0 |
| Aston Martin | 34 | 1948 to today | 56% | 78% | 0% | 0% | 0% | 0% | 0% | 0.3 |
| Asüna | 3 | 1992 to 1993 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Audi | 77 | 1933 to today | 86% | 68% | 6% | 72% | 100% | 100% | 43% | 52.2 |
| Austin | 45 | 1930 to 1997 | 22% | 44% | 0% |  |  |  |  | 0.0 |
| Austin-Healey | 4 | 1953 to 1971 |  | 75% | 0% |  |  |  |  | 0.0 |
| Auto Union | 2 | 1958 to 1965 |  | 25% | 0% |  |  |  |  | 0.0 |
| Autobianchi | 6 | 1957 to 1995 | 0% | 83% | 0% |  |  |  |  | 0.0 |
| Autozam | 9 | 1989 to 1999 | 0% | 25% | 0% |  |  |  |  | 0.0 |
| Auverland | 2 | 1984 to 2005 | 0% | 0% | 0% | 0% |  | 0% | 0% | 0.0 |
| Avanti | 3 | 1965 to 2006 | 0% | 0% | 0% | 0% |  | 0% | 0% | 0.0 |
| Avatr | 5 | 2022 to today | 60% | 55% | 0% | 0% | 0% | 0% | 30% | 0.0 |
| Avia | 1 | 1994 to 1996 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Azure Dynamics | 1 | 2010 to 2012 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| BAIC | 53 | 2011 to today | 21% | 1% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Baojun | 21 | 2011 to today | 10% | 44% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Baolong | 1 | 2001 to 2005 | 0% | 0% | 0% | 0% |  | 0% | 0% | 0.0 |
| Barkas | 2 | 1954 to 1991 | 0% | 50% | 0% |  |  |  |  | 0.0 |
| BAW | 9 | 1960 to today | 0% | 17% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Beaumont | 1 | 1966 to 1969 |  | 0% | 0% |  |  |  |  | 0.0 |
| Bedford | 9 | 1952 to 1994 | 0% | 33% | 0% |  |  |  |  | 0.0 |
| Bellier | 7 | 2003 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Bentley | 28 | 1930 to today | 72% | 52% | 0% | 6% | 0% | 0% | 0% | 0.4 |
| Bertone | 3 | 1982 to 1992 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Binz | 1 | 2010 to 2017 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Birba | 1 | 2025 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Birkin | 1 | 1983 to 2013 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Bisu | 2 | 2016 to 2020 | 0% | 75% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Bitter | 3 | 1973 to 2009 | 0% | 75% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Bizzarrini | 2 | 1964 to 1968 |  | 38% | 0% |  |  |  |  | 0.0 |
| BMW | 128 | 1930 to today | 80% | 71% | 5% | 70% | 100% | 93% | 44% | 62.5 |
| Bogdan | 2 | 2007 to 2014 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Bolloré | 1 | 2011 to 2016 | 0% | 25% |  | 0% | 0% | 0% | 0% | 0.0 |
| Bolwell | 2 | 1970 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Bond | 4 | 1949 to 1974 |  | 0% | 0% |  |  |  |  | 0.0 |
| Borgward | 7 | 1952 to 2021 | 0% | 75% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Brabham | 1 | 2018 to 2024 | 0% | 50% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Brabus | 2 | 2006 to 2018 | 0% | 50% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Brasinca | 1 | 1964 to 1966 |  | 0% | 0% |  |  |  |  | 0.0 |
| Bricklin | 1 | 1974 to 1976 |  | 100% | 0% |  |  |  |  | 0.0 |
| Brilliance | 22 | 2002 to today | 9% | 33% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Bristol | 14 | 1947 to 2011 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Buddy | 1 | 2005 to 2013 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Bufori | 6 | 1986 to today | 0% | 12% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Bugatti | 12 | 1930 to today | 0% | 38% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Buick | 53 | 1982 to today | 55% | 21% | 0% | 19% | 100% | 100% | 17% | 14.1 |
| Burton | 1 | 2000 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| BYD | 75 | 2001 to today | 33% | 41% | 0% | 3% | 0% | 0% | 7% | 1.6 |
| Cadillac | 39 | 1992 to today | 87% | 39% | 0% | 46% | 100% | 100% | 35% | 9.9 |
| Callaway | 1 | 1998 to 2001 | 0% | 25% | 0% | 0% |  | 0% | 0% | 0.0 |
| Campagna | 2 | 1994 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Canoo | 1 | 2023 to 2025 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Carice | 1 | 2022 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Carlsson | 1 | 2010 to 2015 | 0% | 100% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Carver | 3 | 2007 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Casalini | 5 | 2005 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Caterham | 2 | 1973 to today | 0% | 0% | 0% |  |  |  |  | 0.0 |
| CBT | 1 | 1988 to 1995 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Champion | 1 | 1950 to 1954 |  | 100% | 0% |  |  |  |  | 0.0 |
| Changan | 67 | 2003 to today | 22% | 13% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Changhe | 7 | 2003 to 2022 | 14% | 50% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Chatenet | 7 | 1996 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Checker | 3 | 1959 to 1982 | 0% | 42% | 0% |  |  |  |  | 0.0 |
| Chery | 65 | 1999 to today | 37% | 37% | 0% | 0% | 0% | 0% | 3% | 0.1 |
| Chevrolet | 322 | 1930 to today | 54% | 19% | 0% | 38% | 100% | 100% | 20% | 131.0 |
| Chrysler | 97 | 1931 to today | 69% | 19% | 0% | 21% | 100% | 100% | 30% | 15.2 |
| Chrysler Australia | 21 | 1957 to 1984 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Ciimo | 3 | 2012 to 2024 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Citroën | 103 | 1930 to today | 59% | 58% | 0% | 1% | 100% | 0% | 10% | 30.4 |
| CityEL | 1 | 1987 to 2018 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Cizeta | 1 | 1991 to 2003 | 0% | 100% | 0% |  |  |  |  | 0.0 |
| Clenet | 2 | 1975 to 1982 | 0% | 100% | 0% |  |  |  |  | 0.0 |
| CMC | 2 | 2000 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Coda | 1 | 2012 to 2013 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Commuter Vehicles | 1 | 1979 to 1982 | 0% | 0% |  |  |  |  |  | 0.0 |
| Consulier | 1 | 1988 to 1993 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Cony | 1 | 1961 to 1961 |  | 50% | 0% |  |  |  |  | 0.0 |
| Corbin | 1 | 1999 to 2003 | 0% | 0% |  |  |  |  |  | 0.0 |
| Covini | 1 | 2004 to 2016 | 0% | 75% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Cowin | 2 | 2014 to 2022 | 0% | 62% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Cupra | 7 | 2018 to today | 100% | 86% | 0% | 71% | 100% | 100% | 43% | 3.1 |
| Czinger | 1 | 2021 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Dacia | 26 | 1968 to today | 52% | 73% | 4% | 50% | 100% | 0% | 0% | 7.9 |
| Dacon | 1 | 1983 to 1994 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Dadi | 2 | 2005 to 2012 | 100% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Daewoo | 25 | 1972 to 2021 | 67% | 54% | 0% | 0% | 0% | 0% | 0% | 0.2 |
| DAF | 7 | 1959 to 1976 |  | 89% | 0% |  |  |  |  | 0.0 |
| Daihatsu | 104 | 1957 to today | 1% | 35% | 0% | 5% | 0% | 0% | 4% | 1.8 |
| Daimler | 24 | 1932 to 2009 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Dallara | 1 | 2017 to today | 0% | 75% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Dangel | 7 | 2012 to 2024 | 0% | 29% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Datsun | 49 | 1932 to 2022 | 0% | 21% | 0% | 0% | 100% | 100% | 0% | 0.0 |
| Dayun | 2 | 2021 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| De La Chapelle | 1 | 1985 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| De Tomaso | 7 | 1964 to today | 0% | 82% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Dearcc | 1 | 2017 to 2018 | 0% | 75% |  | 0% | 0% | 0% | 0% | 0.0 |
| Deepal | 6 | 2022 to today | 33% | 54% | 0% | 17% | 0% | 0% | 0% | 0.0 |
| DeLorean | 1 | 1981 to 1983 | 0% | 100% | 0% |  |  |  |  | 0.0 |
| Denza | 14 | 2014 to today | 21% | 18% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| DeSoto | 10 | 1934 to 1963 |  | 15% | 0% |  |  |  |  | 0.0 |
| Devaux | 1 | 2006 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Devrim | 1 | 1961 to 1961 |  | 0% | 0% |  |  |  |  | 0.0 |
| DFSK | 9 | 2005 to today | 22% | 11% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| DKW | 11 | 1939 to 1968 |  | 48% | 0% |  |  |  |  | 0.0 |
| Dodge | 145 | 1937 to today | 72% | 14% | 0% | 31% | 100% | 100% | 28% | 36.4 |
| Dongfeng | 48 | 2001 to today | 10% | 6% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Donkervoort | 9 | 1978 to today | 0% | 25% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Dorcen | 3 | 2018 to 2021 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| DR | 17 | 2007 to today | 0% | 41% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Drako | 1 | 2019 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| DS | 12 | 2009 to today | 75% | 73% | 0% | 0% | 100% | 0% | 0% | 2.6 |
| Due | 1 | 2011 to 2016 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| e.GO | 1 | 2019 to 2024 | 0% | 100% |  | 0% | 0% | 0% | 0% | 0.0 |
| Eagle | 9 | 1987 to 1998 | 78% | 28% | 0% | 0% |  | 100% | 0% | 0.0 |
| Ebro | 4 | 2024 to today | 100% | 94% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Edsel | 7 | 1957 to 1960 |  | 54% | 0% |  |  |  |  | 0.0 |
| Effa | 1 | 2007 to 2010 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Efini | 5 | 1991 to 1997 | 0% | 20% | 0% |  |  |  |  | 0.0 |
| Elcat | 1 | 1990 to 2002 | 0% | 75% |  |  |  |  |  | 0.0 |
| Electra Meccanica | 1 | 2018 to 2023 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Elfin | 1 | 2006 to today | 0% | 25% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Eli | 1 | 2022 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Enovate | 2 | 2019 to 2024 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Enranger | 2 | 2014 to today | 0% | 25% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Epicland | 1 | 2026 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Erad | 1 | 1993 to 2005 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Esagono | 1 | 2023 to 2024 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Esemka | 1 | 2019 to 2021 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Estrima | 3 | 2009 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Eunos | 8 | 1988 to 2002 | 0% | 9% | 0% |  |  |  |  | 0.0 |
| Everus | 3 | 2011 to 2024 | 33% | 8% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| EVO | 11 | 2020 to today | 0% | 73% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Evum | 1 | 2022 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Excalibur | 7 | 1965 to 1997 | 0% | 75% | 0% | 0% |  | 0% | 0% | 0.0 |
| Exeed | 6 | 2019 to today | 0% | 50% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Facel Vega | 7 | 1955 to 1964 |  | 79% | 0% |  |  |  |  | 0.0 |
| Fang Cheng Bao | 6 | 2023 to today | 50% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Faraday Future | 1 | 2023 to 2026 | 0% | 75% |  | 0% | 0% | 0% | 0% | 0.0 |
| Farizon | 3 | 2022 to today | 67% | 33% |  | 0% | 0% | 0% | 0% | 0.0 |
| Farus | 3 | 1978 to 1991 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| FAW | 35 | 1999 to today | 20% | 9% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Ferrari | 52 | 1948 to today | 72% | 74% | 0% | 0% | 0% | 0% | 0% | 0.3 |
| Fiat | 117 | 1932 to today | 57% | 51% | 0% | 19% | 100% | 100% | 5% | 24.7 |
| Fiberfab | 1 | 1966 to 1978 |  | 0% | 0% |  |  |  |  | 0.0 |
| Fisker | 2 | 2011 to 2024 | 0% | 100% | 0% | 50% | 0% | 0% | 25% | 0.0 |
| FNM | 2 | 1960 to 1974 |  | 0% | 0% |  |  |  |  | 0.0 |
| Foday | 2 | 2002 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Force | 3 | 1987 to today | 0% | 33% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Ford | 415 | 1932 to today | 72% | 20% | 0% | 60% | 100% | 100% | 32% | 222.9 |
| Foton | 14 | 2003 to today | 29% | 23% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Foxtron | 1 | 2025 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| FPV | 4 | 2003 to 2014 | 0% | 25% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Framo | 1 | 1951 to 1954 |  | 0% | 0% |  |  |  |  | 0.0 |
| Freelander | 1 | 2026 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Freight Rover | 2 | 1982 to 1989 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Freightliner | 3 | 2001 to 2021 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.1 |
| Frisian Motors | 4 | 2011 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Frontenac | 1 | 1960 to 1960 |  | 0% | 0% |  |  |  |  | 0.0 |
| FSM | 1 | 1973 to 2000 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| FSO | 4 | 1951 to 2008 | 0% | 25% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Fuldamobil | 1 | 1951 to 1969 |  | 0% | 0% |  |  |  |  | 0.0 |
| Fuso | 5 | 1960 to today | 25% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| GAC | 47 | 2010 to today | 28% | 2% | 0% | 3% | 0% | 0% | 0% | 0.0 |
| Garia | 1 | 2015 to 2018 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| GAZ | 13 | 1932 to today | 0% | 54% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Geely | 60 | 1998 to today | 35% | 30% | 0% | 0% | 0% | 0% | 2% | 0.1 |
| GEM | 1 | 1998 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Genesis | 9 | 2016 to today | 89% | 42% | 0% | 54% | 100% | 100% | 44% | 1.1 |
| Geo | 7 | 1989 to 1997 | 29% | 0% | 0% | 0% |  | 0% | 0% | 0.0 |
| Ginetta | 8 | 1959 to today | 0% | 19% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Giocattolo | 1 | 1986 to 1989 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Glas | 6 | 1955 to 1969 |  | 58% | 0% |  |  |  |  | 0.0 |
| Glickenhaus | 2 | 2014 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| GLM | 1 | 2014 to 2021 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| GMC | 39 | 1971 to today | 74% | 6% | 0% | 61% | 100% | 100% | 27% | 30.8 |
| Goggomobil | 2 | 1955 to 1969 |  | 38% | 0% |  |  |  |  | 0.0 |
| Goliath | 5 | 1949 to 1961 |  | 20% | 0% |  |  |  |  | 0.0 |
| Gonow | 5 | 2010 to 2016 | 0% | 35% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Goupil | 5 | 2007 to today | 0% | 40% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Great Wall | 67 | 1996 to today | 36% | 10% | 0% | 4% | 0% | 0% | 4% | 0.0 |
| Grecav | 3 | 2002 to 2015 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| GSM | 2 | 1958 to 1966 |  | 0% | 0% |  |  |  |  | 0.0 |
| GTA Spano | 1 | 2012 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Gumpert | 1 | 2005 to 2012 | 0% | 100% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Gurgel | 6 | 1974 to 1995 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Gutbrod | 1 | 1950 to 1954 |  | 50% | 0% |  |  |  |  | 0.0 |
| Hafei | 7 | 1997 to 2018 | 29% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Haima | 14 | 2007 to today | 0% | 41% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Hanomag | 1 | 1967 to 1974 |  | 0% | 0% |  |  |  |  | 0.0 |
| Hanteng | 4 | 2016 to 2021 | 0% | 12% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Hawtai | 4 | 2009 to 2023 | 0% | 25% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Heinkel | 1 | 1956 to 1958 |  | 100% | 0% |  |  |  |  | 0.0 |
| Hengchi | 1 | 2022 to 2023 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Hennessey | 2 | 2010 to today | 0% | 38% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Higer | 4 | 2004 to today | 0% | 19% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Hillman | 11 | 1931 to 1977 |  | 34% | 0% |  |  |  |  | 0.0 |
| Hindustan | 8 | 1954 to 2014 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Hino | 4 | 1961 to 1969 |  | 0% | 0% |  |  |  |  | 0.0 |
| HiPhi | 1 | 2020 to 2024 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Hispano Suiza | 2 | 1931 to today | 0% | 38% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Hofstetter | 1 | 1986 to 1993 | 0% | 50% | 0% |  |  |  |  | 0.0 |
| Holden | 125 | 1948 to 2021 | 47% | 5% | 0% | 21% | 100% | 100% | 5% | 0.0 |
| Hommell | 2 | 1994 to 2003 | 0% | 0% | 0% | 0% |  | 0% | 0% | 0.0 |
| Honda | 227 | 1963 to today | 45% | 30% | 0% | 38% | 100% | 100% | 17% | 114.9 |
| Hongqi | 32 | 1958 to today | 3% | 30% | 0% | 0% | 0% | 0% | 7% | 0.0 |
| Hotchkiss | 4 | 1948 to 1966 |  | 44% | 0% |  |  |  |  | 0.0 |
| HSV | 27 | 1988 to 2020 | 0% | 7% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Huajing | 1 | 2026 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Huali | 1 | 2003 to 2013 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Huanghai | 11 | 2004 to today | 9% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Hudson | 6 | 1941 to 1957 |  | 12% | 0% |  |  |  |  | 0.0 |
| Humber | 10 | 1930 to 1976 |  | 0% | 0% |  |  |  |  | 0.0 |
| Hummer | 3 | 1992 to 2010 | 67% | 75% | 0% | 0% | 100% | 100% | 33% | 0.4 |
| Hurtan | 2 | 1997 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Hyundai | 124 | 1975 to today | 74% | 49% | 0% | 56% | 100% | 100% | 27% | 77.4 |
| ICH-X | 2 | 2023 to today | 0% | 100% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| IES | 1 | 1983 to 1989 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| IFA | 3 | 1949 to 1959 |  | 58% | 0% |  |  |  |  | 0.0 |
| IKA | 3 | 1957 to 1981 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| IM | 6 | 2022 to today | 0% | 12% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Imperial | 7 | 1955 to 1983 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| IMV | 4 | 1969 to 1992 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| INEOS | 2 | 2022 to today | 100% | 50% | 0% | 0% | 0% | 0% | 50% | 0.1 |
| Infiniti | 31 | 1990 to today | 77% | 28% | 0% | 42% | 100% | 100% | 34% | 9.0 |
| Innocenti | 3 | 1960 to 1993 | 0% | 8% | 0% |  |  |  |  | 0.0 |
| Inokom | 7 | 1998 to 2018 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Intermeccanica | 2 | 1968 to 1975 |  | 100% | 0% |  |  |  |  | 0.0 |
| Iran Khodro | 8 | 1967 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Isdera | 2 | 1983 to 2001 | 0% | 50% | 0% |  |  |  |  | 0.0 |
| Iso | 5 | 1953 to 1974 |  | 80% | 0% |  |  |  |  | 0.0 |
| Isuzu | 50 | 1953 to today | 36% | 20% | 0% | 0% | 0% | 100% | 8% | 1.3 |
| Italdesign | 2 | 1988 to 2019 | 0% | 100% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Iveco | 10 | 1978 to today | 80% | 40% | 0% | 0% | 0% | 0% | 0% | 1.7 |
| Izh | 6 | 1967 to 2012 | 0% | 12% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| JAC | 38 | 2002 to today | 47% | 15% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Jaecoo | 3 | 2023 to today | 100% | 100% | 0% | 0% | 0% | 0% | 50% | 0.5 |
| Jaguar | 38 | 1936 to 2025 | 95% | 39% | 0% | 45% | 100% | 100% | 0% | 6.0 |
| JDM | 6 | 2000 to 2022 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Jeep | 42 | 1955 to today | 76% | 36% | 0% | 75% | 100% | 100% | 34% | 41.3 |
| Jensen | 8 | 1950 to 2002 | 0% | 0% | 0% | 0% |  | 0% | 0% | 0.0 |
| Jetour | 13 | 2018 to today | 31% | 8% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Jetta | 6 | 2019 to today | 0% | 33% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Ji Yue | 2 | 2023 to 2024 | 0% | 100% |  | 0% | 0% | 0% | 0% | 0.0 |
| JMC | 10 | 1993 to today | 10% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| JMEV | 3 | 2019 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Joylong | 2 | 2009 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| JPX | 1 | 1994 to 2001 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Kaipan | 2 | 1997 to today | 0% | 38% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Kaiser | 6 | 1946 to 1969 |  | 25% | 0% |  |  |  |  | 0.0 |
| Kaiyi | 4 | 2020 to today | 0% | 25% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Kama | 1 | 2019 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Kandi | 4 | 2015 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Karma | 3 | 2016 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Karsan | 3 | 2010 to today | 0% | 17% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Kawei | 1 | 2014 to 2017 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Kewet | 1 | 1991 to 1998 | 0% | 25% |  |  |  |  |  | 0.0 |
| Keyton | 2 | 2014 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Kia | 94 | 1980 to today | 86% | 59% | 0% | 62% | 100% | 100% | 32% | 79.9 |
| King Long | 2 | 2014 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Kleinschnittger | 1 | 1950 to 1957 |  | 75% | 0% |  |  |  |  | 0.0 |
| Koenigsegg | 9 | 2002 to today | 0% | 58% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| KTM | 1 | 2008 to today | 0% | 100% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Kyburz | 1 | 2018 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| L'Automobile | 1 | 1978 to 1983 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Lada | 25 | 1970 to today | 52% | 46% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Laforza | 1 | 1989 to 2003 | 0% | 0% | 0% | 0% |  | 0% | 0% | 0.0 |
| Lamborghini | 25 | 1964 to today | 18% | 90% | 0% | 0% | 0% | 0% | 0% | 0.1 |
| Lancia | 42 | 1931 to today | 74% | 54% | 0% | 0% | 100% | 100% | 0% | 0.3 |
| Land Rover | 24 | 1948 to today | 95% | 61% | 0% | 70% | 100% | 100% | 0% | 18.2 |
| Landwind | 9 | 2001 to today | 11% | 53% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| LDV | 3 | 1984 to 2009 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Leapmotor | 13 | 2019 to today | 46% | 38% | 0% | 0% | 0% | 0% | 15% | 0.3 |
| Leopaard | 6 | 2007 to 2020 | 0% | 12% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Lepas | 1 | 2026 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Letin | 1 | 2020 to 2023 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| LEVC | 2 | 2020 to today | 0% | 88% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Lexus | 48 | 1989 to today | 83% | 53% | 0% | 63% | 100% | 100% | 38% | 21.9 |
| Leyland Australia | 1 | 1973 to 1976 |  | 0% | 0% |  |  |  |  | 0.0 |
| Li Auto | 12 | 2019 to today | 67% | 25% | 0% | 0% | 0% | 0% | 21% | 0.0 |
| Lifan | 15 | 2006 to 2022 | 33% | 62% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Lightyear | 1 | 2022 to 2023 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Ligier | 21 | 1971 to today | 0% | 7% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Lincoln | 54 | 1931 to today | 88% | 24% | 0% | 56% | 100% | 100% | 30% | 5.1 |
| Lingxi | 1 | 2024 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Livan | 1 | 2023 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Lloyd | 6 | 1950 to 1963 |  | 17% | 0% |  |  |  |  | 0.0 |
| Lobini | 1 | 2005 to 2013 | 0% | 25% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Local Motors | 1 | 2010 to 2016 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Lordstown | 1 | 2022 to 2023 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Lotus | 29 | 1952 to today | 67% | 64% | 0% | 0% | 0% | 0% | 0% | 0.2 |
| LuAZ | 2 | 1966 to 2002 | 0% | 100% | 0% |  |  |  |  | 0.0 |
| Lublin | 1 | 1993 to 2007 | 0% | 0% | 0% | 0% |  | 0% | 0% | 0.0 |
| Lucid | 2 | 2021 to today | 100% | 100% |  | 0% | 0% | 0% | 0% | 0.0 |
| Luxeed | 4 | 2023 to today | 25% | 50% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Luxgen | 8 | 2009 to today | 0% | 50% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Lynk & Co | 12 | 2017 to today | 33% | 52% | 0% | 0% | 0% | 0% | 17% | 1.7 |
| M-Hero | 3 | 2023 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Maextro | 2 | 2025 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Mahindra | 37 | 1949 to today | 19% | 14% | 0% | 0% | 0% | 0% | 9% | 0.0 |
| Maico | 1 | 1955 to 1958 |  | 0% | 0% |  |  |  |  | 0.0 |
| MAN | 1 | 2017 to today | 100% | 100% | 0% | 0% | 0% | 0% | 0% | 0.7 |
| Marcos | 10 | 1964 to 2007 | 0% | 2% | 0% | 0% |  | 0% | 0% | 0.0 |
| Maserati | 31 | 1947 to today | 70% | 96% | 0% | 7% | 0% | 100% | 0% | 0.5 |
| Mastretta | 1 | 2011 to 2014 | 0% | 100% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Matra | 5 | 1962 to 1984 | 0% | 50% | 0% |  |  |  |  | 0.0 |
| Maxus | 22 | 2011 to today | 73% | 36% | 0% | 0% | 0% | 0% | 14% | 0.4 |
| Maybach | 8 | 1930 to 2012 | 100% | 12% | 0% | 0% | 100% | 100% | 0% | 0.0 |
| Mazda | 174 | 1959 to today | 55% | 26% | 0% | 34% | 100% | 100% | 20% | 32.9 |
| McLaren | 13 | 1992 to today | 62% | 69% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Mega | 9 | 1992 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Mekong | 1 | 1992 to 1997 | 0% | 0% | 0% | 0% |  | 0% | 0% | 0.0 |
| Melex | 2 | 2016 to today | 0% | 50% |  | 0% | 0% | 0% | 0% | 0.0 |
| Melkus | 2 | 1969 to 2012 | 0% | 50% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Mercedes-Benz | 159 | 1930 to today | 76% | 57% | 4% | 50% | 100% | 100% | 38% | 69.4 |
| Mercury | 82 | 1939 to 2011 | 70% | 7% | 0% | 0% | 100% | 100% | 24% | 2.5 |
| Merkur | 2 | 1984 to 1989 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Messerschmitt | 3 | 1953 to 1964 |  | 0% | 0% |  |  |  |  | 0.0 |
| MG | 89 | 1930 to today | 45% | 27% | 0% | 26% | 100% | 0% | 1% | 6.0 |
| Mia | 1 | 2011 to 2013 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Micro | 1 | 2003 to 2010 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Microcar | 11 | 1994 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Microlino | 2 | 2023 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Mikrus | 1 | 1957 to 1960 |  | 100% | 0% |  |  |  |  | 0.0 |
| Miles Electric | 1 | 2005 to 2013 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Minauto | 1 | 2013 to 2018 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Mini | 12 | 1959 to today | 92% | 46% | 0% | 82% | 100% | 91% | 50% | 20.3 |
| Mitsubishi | 169 | 1953 to today | 39% | 29% | 0% | 19% | 100% | 100% | 10% | 16.8 |
| Mitsuoka | 11 | 1993 to today | 0% | 5% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Miura | 10 | 1977 to 1992 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Mobius | 2 | 2014 to 2024 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Moke | 1 | 2013 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Monteverdi | 7 | 1967 to 1983 | 0% | 75% | 0% |  |  |  |  | 0.0 |
| Moretti | 2 | 1961 to 1971 |  | 0% | 0% |  |  |  |  | 0.0 |
| Morgan | 22 | 1936 to today | 0% | 27% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Morris | 23 | 1930 to 1984 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Moskvich | 14 | 1946 to today | 0% | 14% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Mosler | 2 | 1993 to 2011 | 0% | 50% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| MP Lafer | 1 | 1974 to 1990 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Myers | 1 | 2005 to 2012 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Namco | 1 | 1974 to 1983 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Nash | 6 | 1932 to 1961 |  | 17% | 0% |  |  |  |  | 0.0 |
| Nasr | 1 | 1991 to 2009 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Naza | 8 | 2003 to 2013 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Neckar | 4 | 1953 to 1969 |  | 0% | 0% |  |  |  |  | 0.0 |
| Neta | 6 | 2018 to 2026 | 33% | 17% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| NIO | 15 | 2016 to today | 7% | 45% |  | 0% | 0% | 0% | 20% | 0.0 |
| Nissan | 360 | 1951 to today | 41% | 18% | 0% | 34% | 100% | 100% | 18% | 116.7 |
| Niutron | 1 | 2022 to 2022 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Noble | 6 | 1999 to today | 0% | 42% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| NSU | 7 | 1958 to 1977 |  | 57% | 0% |  |  |  |  | 0.0 |
| Nysa | 1 | 1959 to 1994 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Oldsmobile | 69 | 1930 to 2004 | 48% | 11% | 0% | 0% |  | 100% | 18% | 0.4 |
| Oltcit | 1 | 1982 to 1996 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Omoda | 4 | 2022 to today | 75% | 69% | 0% | 0% | 0% | 0% | 12% | 0.4 |
| Onvo | 2 | 2024 to today | 0% | 50% |  | 0% | 0% | 0% | 0% | 0.0 |
| Opel | 120 | 1931 to today | 84% | 59% | 3% | 5% | 100% | 0% | 33% | 70.3 |
| ORA | 8 | 2018 to today | 25% | 28% | 0% | 0% | 0% | 0% | 12% | 0.0 |
| OSCA | 1 | 1960 to 1963 |  | 0% | 0% |  |  |  |  | 0.0 |
| Otosan | 1 | 1971 to 1991 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Oullim | 1 | 2008 to 2017 | 0% | 100% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Packard | 11 | 1933 to 1958 |  | 27% | 0% |  |  |  |  | 0.0 |
| Pagani | 3 | 1999 to today | 0% | 67% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Panhard | 6 | 1945 to 1967 |  | 75% | 0% |  |  |  |  | 0.0 |
| Panoz | 4 | 1992 to 2015 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Panther | 6 | 1972 to 1990 | 0% | 79% | 0% |  |  |  |  | 0.0 |
| Passport | 1 | 1988 to 1991 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Paxster | 1 | 2020 to 2025 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Pegaso | 1 | 1951 to 1958 |  | 75% | 0% |  |  |  |  | 0.0 |
| Perodua | 19 | 1994 to today | 0% | 34% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Peugeot | 107 | 1930 to today | 59% | 50% | 0% | 30% | 100% | 0% | 14% | 52.3 |
| PGO | 4 | 1998 to today | 0% | 38% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Piaggio | 9 | 1965 to today | 0% | 11% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Pilgrim | 4 | 1985 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Pininfarina | 3 | 1981 to today | 0% | 25% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Pinzgauer | 1 | 1971 to 1985 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Plymouth | 70 | 1933 to 2002 | 62% | 15% | 0% | 0% |  | 100% | 50% | 0.1 |
| Polaris | 1 | 2014 to today | 0% | 100% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Polarsun | 1 | 2005 to 2009 | 0% | 75% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Polestar | 5 | 2019 to today | 100% | 100% | 0% | 40% | 100% | 100% | 0% | 1.4 |
| Polonez | 1 | 1991 to 2002 | 0% | 0% | 0% | 0% |  | 0% | 0% | 0.0 |
| Polski Fiat | 2 | 1967 to 2000 | 0% | 62% | 0% |  |  |  |  | 0.0 |
| Pontiac | 96 | 1933 to 2010 | 53% | 12% | 0% | 0% | 100% | 100% | 27% | 3.6 |
| Porsche | 42 | 1948 to today | 97% | 67% | 0% | 74% | 100% | 100% | 35% | 6.5 |
| Portaro | 1 | 1975 to 1995 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Praga | 2 | 2012 to today | 0% | 38% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Prince | 6 | 1952 to 1968 |  | 8% | 0% |  |  |  |  | 0.0 |
| Protea | 1 | 1957 to 1958 |  | 0% | 0% |  |  |  |  | 0.0 |
| Proton | 31 | 1985 to today | 13% | 51% | 0% | 0% | 0% | 0% | 8% | 0.0 |
| Puma | 3 | 1967 to 1987 | 0% | 25% | 0% |  |  |  |  | 0.0 |
| Purvis | 1 | 1974 to 1991 | 0% | 75% | 0% |  |  |  |  | 0.0 |
| Qiantu | 1 | 2018 to 2020 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Qingling | 1 | 2017 to today | 0% | 100% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Qoros | 3 | 2013 to 2022 | 0% | 33% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Qvale | 1 | 1999 to 2002 | 0% | 100% | 0% | 0% |  | 0% | 0% | 0.0 |
| Radar | 1 | 2022 to today | 100% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Ram | 17 | 2009 to today | 65% | 12% | 0% | 29% | 100% | 100% | 15% | 19.9 |
| Rambler | 5 | 1956 to 1969 |  | 0% | 0% |  |  |  |  | 0.0 |
| Rastrojero | 2 | 1952 to 1979 |  | 0% | 0% |  |  |  |  | 0.0 |
| Ravon | 3 | 2016 to 2020 | 0% | 67% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Rayton Fissore | 1 | 1985 to 1998 | 0% | 0% | 0% | 0% |  | 0% | 0% | 0.0 |
| Reliant | 13 | 1952 to 2002 | 0% | 0% | 0% | 0% |  | 0% | 0% | 0.0 |
| Renault | 103 | 1961 to today | 64% | 65% | 2% | 32% | 100% | 0% | 2% | 49.3 |
| Renault Samsung | 13 | 1998 to today | 23% | 8% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Reva | 1 | 2001 to 2012 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Riley | 9 | 1930 to 1969 |  | 0% | 0% |  |  |  |  | 0.0 |
| Rimac | 2 | 2013 to 2026 | 0% | 100% |  | 0% | 0% | 0% | 0% | 0.0 |
| Rising | 2 | 2022 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Rivian | 5 | 2021 to today | 60% | 15% |  | 0% | 0% | 0% | 0% | 0.2 |
| Roding | 1 | 2012 to 2013 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Roewe | 23 | 2006 to today | 0% | 43% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Rolls-Royce | 26 | 1930 to today | 86% | 68% | 0% | 0% | 100% | 80% | 0% | 0.1 |
| Rossion | 1 | 2008 to 2018 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Rover | 24 | 1930 to 2005 | 62% | 54% | 0% | 0% |  | 0% | 0% | 0.2 |
| Rox | 1 | 2023 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Ruf | 17 | 1978 to today | 0% | 13% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Ruichi | 1 | 2024 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Ruixiang | 1 | 2023 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Saab | 17 | 1949 to 2014 | 92% | 66% | 0% | 0% | 0% | 100% | 0% | 1.8 |
| Sabra | 1 | 1961 to 1968 |  | 75% | 0% |  |  |  |  | 0.0 |
| Saipa | 7 | 1993 to today | 0% | 18% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Saleen | 3 | 1996 to 2010 | 0% | 33% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Santa Matilde | 2 | 1978 to 1995 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Santana | 4 | 1958 to today | 0% | 12% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Sao Penza | 1 | 1991 to 1993 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Saturn | 10 | 1991 to 2010 | 100% | 38% | 0% | 0% | 100% | 100% | 40% | 2.2 |
| Scion | 10 | 2003 to 2016 | 100% | 30% | 0% | 52% | 100% | 100% | 50% | 3.0 |
| SEAT | 44 | 1953 to today | 67% | 78% | 2% | 58% | 100% | 100% | 42% | 18.4 |
| Sebring-Vanguard | 1 | 1974 to 1977 |  | 75% |  |  |  |  |  | 0.0 |
| Secma | 4 | 1997 to today | 0% | 19% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Seres | 2 | 2019 to today | 50% | 50% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Shanghai | 1 | 1964 to 1991 | 0% | 100% | 0% |  |  |  |  | 0.0 |
| Share NGO | 1 | 2019 to 2022 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Shelby | 3 | 1962 to 2005 | 0% | 0% | 0% | 0% |  | 0% | 0% | 0.0 |
| Shineray | 3 | 2021 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Shuanghuan | 4 | 1998 to 2016 | 25% | 50% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Siam Di Tella | 4 | 1959 to 1966 |  | 0% | 0% |  |  |  |  | 0.0 |
| Siata | 3 | 1950 to 1970 |  | 0% | 0% |  |  |  |  | 0.0 |
| Silence | 1 | 2023 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Simca | 12 | 1936 to 1985 | 0% | 62% | 0% |  |  |  |  | 0.0 |
| Simca do Brasil | 2 | 1958 to 1969 |  | 0% | 0% |  |  |  |  | 0.0 |
| Singer | 5 | 1956 to 1970 |  | 20% | 0% |  |  |  |  | 0.0 |
| Sinogold | 1 | 2018 to 2023 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Sinotruk | 3 | 2019 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| SiTech | 1 | 2018 to 2026 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Škoda | 59 | 1931 to today | 62% | 62% | 5% | 17% | 100% | 100% | 45% | 26.8 |
| Skywell | 2 | 2015 to today | 50% | 12% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Smart | 11 | 1998 to today | 82% | 68% | 0% | 27% | 100% | 100% | 27% | 2.1 |
| Solectria | 1 | 1991 to 2004 | 0% | 0% |  |  |  |  |  | 0.0 |
| Soueast | 6 | 2003 to today | 17% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Sportequipe | 7 | 2023 to today | 0% | 100% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Spyker | 1 | 2000 to 2014 | 0% | 75% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| SsangYong | 22 | 1983 to today | 68% | 45% | 0% | 0% | 0% | 0% | 20% | 0.5 |
| SSC | 2 | 2004 to today | 0% | 50% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Standard | 9 | 1937 to 1968 |  | 0% | 0% |  |  |  |  | 0.0 |
| Steyr-Puch | 3 | 1957 to 2000 | 0% | 17% | 0% | 0% |  | 0% | 0% | 0.0 |
| Stint | 2 | 2020 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| StreetScooter | 2 | 2014 to 2022 | 0% | 50% |  | 0% | 0% | 0% | 0% | 0.0 |
| Studebaker | 13 | 1946 to 1966 |  | 10% | 0% |  |  |  |  | 0.0 |
| Stutz | 1 | 1971 to 1987 | 0% | 100% | 0% |  |  |  |  | 0.0 |
| Subaru | 97 | 1958 to today | 64% | 37% | 0% | 49% | 100% | 100% | 24% | 20.6 |
| Sunbeam | 8 | 1948 to 1976 |  | 12% | 0% |  |  |  |  | 0.0 |
| Superformance | 1 | 1996 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Sussita | 4 | 1960 to 1975 |  | 0% | 0% |  |  |  |  | 0.0 |
| Suzuki | 171 | 1955 to today | 36% | 21% | 0% | 8% | 0% | 100% | 8% | 19.5 |
| SWM | 5 | 2016 to today | 0% | 50% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| TAC | 1 | 2009 to today | 0% | 100% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Talbot | 10 | 1977 to 1993 | 0% | 32% | 0% |  |  |  |  | 0.0 |
| Tarpan | 2 | 1973 to 2016 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Tata | 29 | 1988 to today | 0% | 40% | 0% | 0% | 0% | 0% | 11% | 0.0 |
| Tatra | 8 | 1931 to 1999 | 0% | 81% | 0% | 0% |  | 0% | 0% | 0.0 |
| Tazzari | 2 | 2010 to today | 0% | 38% |  | 0% | 0% | 0% | 0% | 0.0 |
| TD Cars | 1 | 2000 to 2019 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Teilhol | 1 | 1987 to 1990 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Tempo | 2 | 1949 to 1967 |  | 0% | 0% |  |  |  |  | 0.0 |
| Tesla | 12 | 2008 to today | 100% | 83% |  |  |  |  |  | 17.1 |
| Thai Rung | 3 | 1997 to 2012 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Think | 2 | 2000 to 2012 | 0% | 25% |  | 0% | 0% | 0% | 0% | 0.0 |
| Tiger | 3 | 2024 to today | 0% | 100% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Timor | 1 | 1996 to 2000 | 0% | 0% | 0% | 0% |  | 0% | 0% | 0.0 |
| Tofaş | 6 | 1971 to 2010 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Togg | 2 | 2022 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Tommykaira | 1 | 1996 to 2000 | 0% | 75% | 0% |  |  |  |  | 0.0 |
| Toyota | 377 | 1955 to today | 40% | 25% | 1% | 43% | 100% | 100% | 21% | 195.1 |
| Trabant | 2 | 1964 to 1991 | 0% | 62% | 0% |  |  |  |  | 0.0 |
| Tramontana | 1 | 2007 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Trekka | 1 | 1966 to 1972 |  | 0% | 0% |  |  |  |  | 0.0 |
| Triumph | 27 | 1930 to 1984 | 0% | 67% | 0% |  |  |  |  | 0.0 |
| Troller | 4 | 1996 to 2021 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Tucker | 1 | 1947 to 1948 |  | 100% | 0% |  |  |  |  | 0.0 |
| TVR | 19 | 1958 to 2006 | 33% | 53% | 0% |  |  |  |  | 0.0 |
| Twike | 1 | 1995 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| UAZ | 9 | 1965 to today | 0% | 17% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| UMM | 3 | 1977 to 2004 | 0% | 0% | 0% | 0% |  | 0% | 0% | 0.0 |
| Unilli | 1 | 2002 to 2015 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| VAM | 3 | 1972 to 1983 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Vanden Plas | 4 | 1959 to 1982 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Vanderhall | 3 | 2016 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Vauxhall | 35 | 1930 to 2017 | 0% | 11% | 0% | 0% | 100% | 0% | 0% | 0.0 |
| Vector | 2 | 1989 to 1999 | 0% | 50% | 0% | 0% |  | 0% | 0% | 0.0 |
| Vemag | 3 | 1958 to 1967 |  | 0% | 0% |  |  |  |  | 0.0 |
| Vencer | 1 | 2015 to 2015 | 0% | 100% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Venturi | 4 | 1987 to 2015 | 0% | 75% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Venucia | 13 | 2012 to today | 0% | 42% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Vespa | 1 | 1957 to 1961 |  | 100% | 0% |  |  |  |  | 0.0 |
| VinFast | 13 | 2019 to today | 8% | 23% | 0% | 0% | 0% | 0% | 31% | 0.0 |
| Volga | 8 | 1956 to today | 0% | 12% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Volkswagen | 204 | 1938 to today | 55% | 48% | 9% | 41% | 100% | 100% | 28% | 127.5 |
| Volvo | 66 | 1930 to today | 90% | 72% | 0% | 44% | 100% | 100% | 14% | 32.5 |
| Voyah | 7 | 2021 to today | 29% | 36% | 0% | 0% | 0% | 0% | 21% | 0.0 |
| VPG | 1 | 2011 to 2016 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| VUHL | 1 | 2015 to 2020 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| W Motors | 2 | 2013 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Wallyscar | 4 | 2008 to today | 0% | 25% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Wartburg | 2 | 1966 to 1991 | 0% | 88% | 0% |  |  |  |  | 0.0 |
| Weltmeister | 5 | 2018 to 2022 | 60% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Westfield | 3 | 1989 to 2026 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Wheego | 2 | 2011 to 2013 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Wiesmann | 5 | 1993 to 2013 | 0% | 20% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Willys | 10 | 1941 to 1977 |  | 28% | 0% |  |  |  |  | 0.0 |
| Wolseley | 16 | 1930 to 1975 |  | 0% | 0% |  |  |  |  | 0.0 |
| Wuling | 40 | 2002 to today | 2% | 28% | 0% | 0% | 0% | 0% | 4% | 0.0 |
| XEV | 1 | 2022 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Xiaomi | 4 | 2024 to today | 50% | 50% | 0% | 0% | 0% | 0% | 25% | 0.0 |
| Xpeng | 14 | 2018 to today | 43% | 75% | 0% | 0% | 0% | 0% | 32% | 0.2 |
| Yangwang | 3 | 2023 to today | 67% | 33% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Yema | 3 | 2015 to 2023 | 0% | 25% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| YES! | 2 | 2001 to 2009 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Youngman | 1 | 2010 to 2015 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Yuanhang | 4 | 2023 to 2024 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Yudo | 3 | 2018 to today | 33% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Yugo | 1 | 1980 to 2008 | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Yulon | 1 | 1986 to 1995 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Yutong | 1 | 2024 to today | 0% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Zacua | 1 | 2018 to today | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Zap | 1 | 2006 to 2009 | 0% | 100% |  | 0% | 0% | 0% | 0% | 0.0 |
| Zastava | 5 | 1955 to 2008 | 0% | 80% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| ZAZ | 11 | 1960 to 2020 | 0% | 20% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Zedriv | 3 | 2020 to 2022 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Zeekr | 8 | 2021 to today | 100% | 81% | 0% | 0% | 0% | 0% | 25% | 0.2 |
| ZENN | 1 | 2006 to 2010 | 0% | 0% |  | 0% | 0% | 0% | 0% | 0.0 |
| Zenvo | 2 | 2009 to 2025 | 0% | 38% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Zhidou | 2 | 2014 to today | 0% | 75% |  | 0% | 0% | 0% | 0% | 0.0 |
| Zimmer | 2 | 1980 to 1988 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Zinoro | 1 | 2017 to 2020 | 0% | 100% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Zotye | 17 | 2005 to today | 6% | 38% | 0% | 0% | 0% | 0% | 0% | 0.0 |
| Żuk | 1 | 1959 to 1998 | 0% | 0% | 0% |  |  |  |  | 0.0 |
| Zündapp | 1 | 1957 to 1958 |  | 100% | 0% |  |  |  |  | 0.0 |
| ZX Auto | 5 | 2000 to today | 40% | 0% | 0% | 0% | 0% | 0% | 0% | 0.0 |

## Per generation

<details><summary>Abarth (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 500 I | 2008 to 2024 | yes | yes | no | no | yes | yes | no |
| 500e II | from 2023 | yes | no |  | no | yes | yes | no |
| 124 Spider II | 2016 to 2019 | yes | no | no | no | yes | yes | no |
| 600e I | from 2025 | no | yes |  | no | yes | yes | no |

</details>

<details><summary>AC (8)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 2-Litre I | 1947 to 1956 |  | no | no |  |  |  |  |
| Petite I | 1952 to 1957 |  | no | no |  |  |  |  |
| Ace I | 1953 to 1963 |  | no | no |  |  |  |  |
| Aceca I | 1954 to 1963 |  | no | no |  |  |  |  |
| Greyhound I | 1959 to 1963 |  | no | no |  |  |  |  |
| Cobra I | 1962 to 1967 |  | no | no |  |  |  |  |
| 428 I | 1965 to 1973 |  | no | no |  |  |  |  |
| 3000ME I | 1979 to 1985 | no | no | no |  |  |  |  |

</details>

<details><summary>Acadian (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Invader / Canso I | 1962 to 1971 |  | no | no |  |  |  |  |

</details>

<details><summary>Acura (39)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Legend I | 1986 to 1990 | yes | no | no |  |  |  |  |
| Legend II | 1991 to 1995 | yes | no | no |  |  |  |  |
| Integra II | 1990 to 1993 | yes | no | no |  |  |  |  |
| Integra III | 1994 to 2001 | yes | no | no | yes |  | yes | partly |
| Integra V | from 2023 | yes | no | no | yes | yes | yes | partly |
| RSX I | 2002 to 2006 | yes | partly | no | no |  | yes | partly |
| TL I | 1996 to 1998 | yes | no | no | yes |  | yes | partly |
| TL II | 1999 to 2003 | yes | no | no | yes |  | yes | partly |
| TL III | 2004 to 2008 | yes | no | no | yes | yes | yes | partly |
| TL IV | 2009 to 2014 | yes | no | no | yes | yes | yes | partly |
| TSX I | 2004 to 2008 | yes | no | no | yes | yes | yes | partly |
| TSX II | 2009 to 2014 | yes | no | no | yes | yes | yes | partly |
| RL I | 1996 to 2004 | yes | no | no | no |  | yes | partly |
| RL II | 2005 to 2012 | yes | no | no | no | yes | yes | partly |
| MDX I | 2001 to 2006 | yes | no | no | yes |  | yes | partly |
| MDX II | 2007 to 2013 | yes | no | no | yes | yes | yes | partly |
| MDX III | 2014 to 2020 | yes | no | no | yes | yes | yes | partly |
| MDX IV | from 2022 | yes | no | no | yes | yes | yes | partly |
| RDX I | 2007 to 2012 | yes | no | no | yes | yes | yes | partly |
| RDX II | 2013 to 2018 | yes | no | no | yes | yes | yes | partly |
| RDX III | 2019 to 2026 | yes | no | no | yes | yes | yes | partly |
| ILX I | 2013 to 2022 | yes | yes | no | yes | yes | yes | partly |
| TLX I | 2015 to 2020 | yes | no | no | yes | yes | yes | partly |
| TLX II | 2021 to 2025 | yes | no | no | yes | yes | yes | partly |
| ZDX I | 2010 to 2013 | yes | yes | no | no | yes | yes | partly |
| ZDX II | 2024 to 2025 | yes | no |  | partly | yes | yes | partly |
| ADX I | from 2025 | yes | no | no | no | yes | yes | no |
| CSX I | 2006 to 2011 | no | partly | no | yes | yes | yes | no |
| CDX I | 2016 to 2022 | no | partly | no | no | yes | yes | no |
| CL I | 1997 to 1999 | yes | no | no | no |  | yes | no |
| CL II | 2001 to 2003 | yes | no | no | no |  | yes | no |
| EL I | 1997 to 2000 | no | no | no | no |  | yes | no |
| EL II | 2001 to 2005 | no | no | no | no |  | yes | no |
| Integra I | 1986 to 1989 | no | no | no |  |  |  |  |
| NSX NA1 | 1991 to 2005 | no | no | no | no |  | yes | no |
| NSX NC1 | 2017 to 2022 | yes | no | no | no | yes | yes | no |
| RLX I | 2014 to 2020 | yes | yes | no | no | yes | yes | no |
| SLX I | 1996 to 1999 | no | no | no | no |  | yes | no |
| Vigor I | 1991 to 1994 | no | partly | no |  |  |  |  |

</details>

<details><summary>Adam (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Revo I | 2005 to 2006 | no | yes | no | no |  | no | no |

</details>

<details><summary>Adamo (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| GT I | 1970 to 1990 | no | no | no |  |  |  |  |

</details>

<details><summary>Addax (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| MT I | 2021 to 2025 | no | no |  | no | no | no | no |

</details>

<details><summary>Agrale (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Marruá I | from 2005 | no | no | no | no | no | no | no |

</details>

<details><summary>AIL (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Storm I | 1991 to 1996 | no | no | no |  |  |  |  |
| Storm II | from 2006 | no | no | no | no | no | no | no |

</details>

<details><summary>Aishang (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| A100C I | from 2025 | no | no |  | no | no | no | no |

</details>

<details><summary>Aistaland (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| GT7 I | from 2026 | no | yes | no | no | no | no | no |
| GX7 I | from 2026 | no | no | no | no | no | no | no |

</details>

<details><summary>Aito (7)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| M5 I | from 2022 | no | no | no | no | no | no | partly |
| M7 I | from 2022 | no | yes | no | no | no | no | partly |
| M9 I | from 2023 | yes | no | no | no | no | no | partly |
| M6 I | from 2026 | no | yes | no | no | no | no | no |
| M7 II | from 2025 | no | no | no | no | no | no | no |
| M8 I | from 2025 | no | no | no | no | no | no | no |
| M9 II | from 2026 | yes | no | no | no | no | no | no |

</details>

<details><summary>Aiways (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| U5 I | from 2019 | no | yes |  | partly | no | no | partly |
| U6 I | from 2022 | no | yes |  | no | no | no | partly |

</details>

<details><summary>Aixam (11)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 300 I | 1998 to 2006 | no | no | no |  |  |  |  |
| 400 and 500 I | 1996 to 2017 | no | no | no | no | no | no | no |
| A.721 and A.741 I | 2005 to 2016 | no | no | no | no | no | no | no |
| A540 I | 1992 to 2005 | no | no | no |  |  |  |  |
| City I | from 2010 | no | no | no | no | no | no | no |
| Pro I | from 2014 | no | no | no | no | no | no | no |
| Scouty I | 2005 to 2019 | no | no | no | no | no | no | no |
| Typ C3 I | 2000 to 2017 | no | no | no | no | no | no | no |
| Typ E2 I | 2003 to 2016 | no | no | no | no | no | no | no |
| Typ E6 I | 2002 to 2005 | no | no | no |  |  |  |  |
| Typ K I | 2007 to 2019 | no | no | no | no | no | no | no |

</details>

<details><summary>Alfa Romeo (40)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Alfasud I | 1971 to 1989 | no | yes | no |  |  |  |  |
| Giulietta 116 | 1977 to 1985 | no | yes | no |  |  |  |  |
| Alfetta I | 1972 to 1984 | no | partly | no |  |  |  |  |
| 33 I | 1983 to 1995 | no | partly | no |  |  |  |  |
| 75 I | 1985 to 1992 | no | yes | no |  |  |  |  |
| 164 I | 1987 to 1998 | yes | yes | no | no |  | yes | no |
| 155 I | 1992 to 1998 | yes | yes | no | no |  | yes | no |
| 145 I | 1994 to 2001 | yes | yes | no | no |  | yes | no |
| GTV 916 | 1995 to 2005 | yes | yes | no | no |  | yes | no |
| 156 I | 1997 to 2006 | yes | yes | no | no |  | yes | no |
| 166 I | 1998 to 2007 | yes | yes | no | no |  | yes | no |
| 147 I | 2000 to 2010 | yes | yes | no | no | yes | yes | no |
| GT I | 2003 to 2010 | yes | yes | no | no | yes | yes | no |
| 159 I | 2005 to 2011 | yes | yes | no | no | yes | yes | no |
| Brera I | 2005 to 2010 | yes | yes | no | no | yes | yes | no |
| MiTo I | 2008 to 2018 | yes | yes | no | yes | yes | yes | no |
| Giulietta 940 | 2010 to 2020 | yes | no | no | no | yes | yes | no |
| 4C I | 2013 to 2020 | yes | yes | no | no | yes | yes | no |
| Giulia 952 | from 2016 | yes | yes | no | yes | yes | yes | no |
| Stelvio 949 | from 2017 | yes | yes | no | partly | yes | yes | no |
| Tonale I | from 2022 | yes | yes | no | no | yes | yes | no |
| Junior I | from 2024 | yes | yes | no | no | yes | yes | no |
| 1900 I | 1950 to 1959 |  | partly | no |  |  |  |  |
| Giulietta 750/101 | 1954 to 1965 |  | partly | no |  |  |  |  |
| Romeo I | 1954 to 1983 | no | partly | no |  |  |  |  |
| 2000 I | 1958 to 1962 |  | partly | no |  |  |  |  |
| 2600 I | 1962 to 1968 |  | no | no |  |  |  |  |
| Giulia 105 | 1962 to 1978 |  | no | no |  |  |  |  |
| GT 105 I | 1963 to 1977 |  | no | no |  |  |  |  |
| Spider 105/115 | 1966 to 1993 | no | partly | no |  |  |  |  |
| 1750 Berlina | 1968 to 1977 |  | partly | no |  |  |  |  |
| Montreal I | 1970 to 1977 |  | yes | no |  |  |  |  |
| 2300 I | 1974 to 1986 | no | partly | no |  |  |  |  |
| Alfa 6 I | 1979 to 1986 | no | yes | no |  |  |  |  |
| Arna I | 1983 to 1987 | no | yes | no |  |  |  |  |
| 90 I | 1984 to 1987 | no | yes | no |  |  |  |  |
| SZ I | 1989 to 1994 | no | yes | no |  |  |  |  |
| 8C Competizione I | 2007 to 2010 | no | yes | no | no | yes | yes | no |
| 33 Stradale II | from 2024 | no | no | no | no | yes | yes | no |
| 2300 (Brazil) I | 1974 to 1986 | no | no | no |  |  |  |  |

</details>

<details><summary>Alkè (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| ATX I | from 2014 | no | no |  | no | no | no | no |

</details>

<details><summary>Alpina (45)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| B3 F30 | 2013 to 2019 | no | no | no | no | no | no | partly |
| B3 G20 | 2019 to 2025 | no | no | no | no | no | no | partly |
| B5 G30 | 2017 to 2024 | no | no | no | no | no | no | partly |
| XB7 G07 | 2020 to 2025 | no | yes | no | yes | no | no | partly |
| B6 E21 | 1978 to 1983 | no | no | no |  |  |  |  |
| B7 Turbo E12 | 1978 to 1982 | no | no | no |  |  |  |  |
| B7 Turbo Coupé E24 | 1978 to 1988 | no | no | no |  |  |  |  |
| C1 E21 | 1980 to 1983 | no | no | no |  |  |  |  |
| B9 E28 | 1981 to 1985 | no | yes | no |  |  |  |  |
| B9 Coupé E24 | 1982 to 1985 | no | no | no |  |  |  |  |
| C1 E30 | 1983 to 1987 | no | no | no |  |  |  |  |
| B6 E30 | 1984 to 1990 | no | no | no |  |  |  |  |
| B7 Turbo E28 | 1984 to 1987 | no | no | no |  |  |  |  |
| B10 E28 | 1985 to 1987 | no | no | no |  |  |  |  |
| C2 E30 | 1985 to 1987 | no | no | no |  |  |  |  |
| B11 E32 | 1987 to 1994 | no | no | no |  |  |  |  |
| B3 E30 | 1987 to 1992 | no | no | no |  |  |  |  |
| B10 E34 | 1988 to 1996 | no | no | no |  |  |  |  |
| B12 E32 | 1988 to 1994 | no | no | no |  |  |  |  |
| Roadster Limited Edition Z1 | 1990 to 1991 | no | no | no |  |  |  |  |
| B12 Coupé E31 | 1990 to 1996 | no | no | no |  |  |  |  |
| B6 E36 | 1992 to 1993 | no | no | no |  |  |  |  |
| B3 E36 | 1993 to 1999 | no | no | no |  |  |  |  |
| B8 E36 | 1995 to 1998 | no | yes | no |  |  |  |  |
| B12 E38 | 1995 to 2001 | no | no | no | no |  | no | no |
| B10 E39 | 1997 to 2004 | no | no | no | no |  | no | no |
| B3 E46 | 1999 to 2006 | no | no | no | no |  | no | no |
| D10 E39 | 2000 to 2003 | no | partly | no | no |  | no | no |
| Roadster V8 E52 | 2002 to 2003 | no | no | no | no |  | no | no |
| Roadster S E85 | 2003 to 2005 | no | yes | no | no |  | no | no |
| B7 E65 | 2003 to 2008 | no | no | no | no | no | no | no |
| B5 E60 | 2005 to 2010 | no | no | no | no | no | no | no |
| D3 E90 | 2005 to 2013 | no | partly | no | no | no | no | no |
| B6 E63 | 2006 to 2008 | no | partly | no | no | no | no | no |
| B3 E90 | 2007 to 2013 | no | no | no | no | no | no | no |
| B5 F10 | 2011 to 2016 | no | no | no | no | no | no | no |
| B6 F12 | 2011 to 2018 | no | partly | no | no | no | no | no |
| XD3 F25 | 2013 to 2018 | no | no | no | no | no | no | no |
| B4 F32 | 2014 to 2020 | no | partly | no | no | no | no | no |
| XD3 G01 | 2018 to 2024 | no | no | no | no | no | no | no |
| XD4 G02 | 2018 to 2025 | no | partly | no | no | no | no | no |
| B7 F01 | 2009 to 2015 | no | no | no | no | no | no | no |
| B7 G12 | 2016 to 2022 | no | no | no | no | no | no | no |
| B8 Gran Coupé G16 | 2021 to 2025 | no | no | no | no | no | no | no |
| B4 Gran Coupé G26 | 2022 to 2025 | no | no | no | no | no | no | no |

</details>

<details><summary>Alpine (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| A610 I | 1991 to 1995 | no | yes | no |  |  |  |  |
| A110 II | 2017 to 2026 | yes | yes | no | no | yes | no | no |
| A290 I | from 2024 | yes | yes |  | no | yes | no | no |
| A390 I | from 2026 | yes | yes |  | no | yes | no | no |

</details>

<details><summary>AMC (11)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| AMX I | 1968 to 1970 |  | no | no |  |  |  |  |
| Ambassador V to VIII | 1965 to 1974 |  | no | no |  |  |  |  |
| Concord I | 1977 to 1983 | no | yes | no |  |  |  |  |
| Eagle I | 1979 to 1987 | no | no | no |  |  |  |  |
| Gremlin I | 1970 to 1978 |  | yes | no |  |  |  |  |
| Hornet I | 1969 to 1977 |  | partly | no |  |  |  |  |
| Javelin I and II | 1967 to 1974 |  | partly | no |  |  |  |  |
| Matador I and II | 1970 to 1978 |  | partly | no |  |  |  |  |
| Pacer I | 1975 to 1979 |  | partly | no |  |  |  |  |
| Rebel I | 1967 to 1970 |  | partly | no |  |  |  |  |
| Spirit I | 1978 to 1983 | no | partly | no |  |  |  |  |

</details>

<details><summary>Amphicar (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 770 I | 1961 to 1968 |  | yes | no |  |  |  |  |

</details>

<details><summary>Anadol (6)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| A1 I | 1966 to 1975 |  | no | no |  |  |  |  |
| A2 I | 1970 to 1981 | no | no | no |  |  |  |  |
| A8-16 I | 1981 to 1984 | no | no | no |  |  |  |  |
| Böcek I | 1975 to 1977 |  | no | no |  |  |  |  |
| STC-16 I | 1973 to 1975 |  | no | no |  |  |  |  |
| SV-1600 I | 1973 to 1982 | no | no | no |  |  |  |  |

</details>

<details><summary>Apollo (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Intensa Emozione I | from 2019 | no | yes | no | no | no | no | no |

</details>

<details><summary>Arcimoto (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| FUV I | 2017 to 2023 | no | no |  | no | no | no | no |

</details>

<details><summary>Ariel (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Atom I | from 2000 | no | no | no | no | no | no | no |
| Nomad I | from 2015 | no | no | no | no | no | no | no |

</details>

<details><summary>ARO (5)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 10 I | 1980 to 2006 | no | no | no | no |  | no | no |
| 24 I | 1969 to 2006 | no | no | no | no |  | no | no |
| IMS 57 I | 1957 to 1959 |  | no | no |  |  |  |  |
| M461 I | 1964 to 1975 |  | no | no |  |  |  |  |
| M59 I | 1959 to 1964 |  | no | no |  |  |  |  |

</details>

<details><summary>Arola (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Arola I | 1975 to 1983 | no | no | no |  |  |  |  |

</details>

<details><summary>Artega (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| GT I | 2009 to 2012 | no | yes | no | no | no | no | no |

</details>

<details><summary>Asia Motors (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Rocsta I | 1990 to 1997 | yes | no | no |  |  |  |  |
| Towner I | 1992 to 2002 | no | no | no | no |  | no | no |
| Combi I | 1983 to 2002 | no | no | no | no |  | no | no |

</details>

<details><summary>Aspark (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Owl I | 2020 to 2024 | no | partly |  | no | no | no | no |

</details>

<details><summary>Aston Martin (34)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| V8 I | 1972 to 1990 | no | yes | no |  |  |  |  |
| Virage I | 1988 to 2000 | yes | yes | no | no |  | no | no |
| DB7 I | 1994 to 2004 | yes | yes | no | no |  | no | no |
| Vanquish I | 2001 to 2007 | yes | partly | no | no |  | no | no |
| DB9 I | 2004 to 2016 | yes | yes | no | no | no | no | no |
| V8 Vantage I | 2005 to 2017 | yes | yes | no | no | no | no | no |
| Rapide I | 2010 to 2020 | yes | yes | no | no | no | no | no |
| Vanquish II | 2012 to 2018 | yes | yes | no | no | no | no | no |
| DB11 I | 2016 to 2023 | yes | yes | no | no | no | no | no |
| Vantage II | from 2018 | yes | yes | no | no | no | no | no |
| DBX I | from 2020 | yes | yes | no | no | no | no | no |
| DB12 I | from 2023 | yes | yes | no | no | no | no | no |
| Valhalla I | from 2026 | no | no | no | no | no | no | no |
| DB1 I | 1948 to 1950 |  | yes | no |  |  |  |  |
| DB2 I | 1950 to 1953 |  | yes | no |  |  |  |  |
| DB2/4 I | 1953 to 1957 |  | yes | no |  |  |  |  |
| DB Mark III I | 1957 to 1959 |  | yes | no |  |  |  |  |
| DB4 I | 1958 to 1963 |  | yes | no |  |  |  |  |
| DB5 I | 1963 to 1965 |  | yes | no |  |  |  |  |
| DB6 I | 1965 to 1971 |  | yes | no |  |  |  |  |
| DBS I | 1967 to 1972 |  | no | no |  |  |  |  |
| Vantage I | 1972 to 1973 |  | no | no |  |  |  |  |
| Lagonda I | 1974 to 1990 | no | yes | no |  |  |  |  |
| V8 Zagato I | 1986 to 1990 | no | yes | no |  |  |  |  |
| DBS II | 2007 to 2012 | yes | partly | no | no | no | no | no |
| One-77 I | 2009 to 2012 | no | yes | no | no | no | no | no |
| Cygnet I | 2011 to 2013 | no | yes | no | no | no | no | no |
| Virage II | 2011 to 2012 | yes | no | no | no | no | no | no |
| Vulcan I | 2015 to 2016 | no | partly | no | no | no | no | no |
| Lagonda Taraf I | 2015 to 2016 | no | yes | no | no | no | no | no |
| DBS Superleggera I | 2018 to 2024 | yes | partly | no | no | no | no | no |
| Valkyrie I | from 2021 | no | no | no | no | no | no | no |
| Valour I | 2023 to 2024 | no | no | no | no | no | no | no |
| Vanquish III | from 2024 | no | yes | no | no | no | no | no |

</details>

<details><summary>Asüna (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| SE / GT I | 1993 to 1993 | no | no | no |  |  |  |  |
| Sunfire I | 1993 to 1993 | no | no | no |  |  |  |  |
| Sunrunner I | 1992 to 1993 | no | no | no |  |  |  |  |

</details>

<details><summary>Audi (77)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 80 B2 | 1978 to 1986 | yes | yes | no |  |  |  |  |
| Quattro Ur-quattro | 1980 to 1991 | yes | yes | no |  |  |  |  |
| 80 B3 | 1986 to 1991 | yes | partly | no |  |  |  |  |
| Coupé B3 | 1988 to 1996 | yes | yes | no |  |  |  |  |
| 80 B4 | 1991 to 1996 | yes | partly | no |  |  |  |  |
| Cabriolet B4 | 1991 to 2000 | yes | yes | no | no |  | yes | no |
| 100 C3 | 1982 to 1991 | yes | yes | no |  |  |  |  |
| 100 C4 | 1990 to 1994 | yes | partly | no |  |  |  |  |
| V8 D1 | 1988 to 1994 | yes | partly | no |  |  |  |  |
| A6 C4 | 1994 to 1997 | yes | no | no | yes |  | yes | no |
| A6 C5 | 1997 to 2005 | yes | yes | no | yes |  | yes | no |
| A6 allroad C5 | 2000 to 2005 | yes | no | no | no |  | yes | no |
| A6 C6 | 2004 to 2011 | yes | partly | yes | yes | yes | yes | yes |
| A6 C7 | 2011 to 2018 | yes | yes | no | yes | yes | yes | yes |
| A6 C8 | 2018 to 2025 | yes | yes | no | yes | yes | yes | yes |
| A6 C9 | from 2025 | yes | no | no | yes | yes | yes | no |
| A6 e-tron C9 | from 2024 | yes | yes |  | no | yes | yes | partly |
| A7 4G | 2010 to 2018 | yes | yes | no | yes | yes | yes | partly |
| A7 4K | from 2018 | yes | yes | no | yes | yes | yes | partly |
| A8 D2 | 1994 to 2002 | yes | partly | no | no |  | yes | no |
| A8 D3 | 2002 to 2010 | yes | partly | no | no | yes | yes | no |
| A8 D4 | 2010 to 2017 | yes | yes | no | partly | yes | yes | partly |
| A8 D5 | from 2017 | yes | yes | no | yes | yes | yes | partly |
| A4 B5 | 1994 to 2001 | yes | no | no | yes |  | yes | no |
| A4 B6 | 2000 to 2004 | yes | partly | no | yes |  | yes | no |
| A4 B7 | 2004 to 2008 | yes | partly | no | yes | yes | yes | no |
| A4 B8 | 2007 to 2015 | yes | no | yes | yes | yes | yes | yes |
| A4 B9 | 2015 to 2025 | yes | yes | no | yes | yes | yes | yes |
| A5 B8 | 2007 to 2016 | yes | partly | no | yes | yes | yes | partly |
| A5 F5 | 2016 to 2024 | yes | yes | no | yes | yes | yes | partly |
| A5 B10 | from 2024 | yes | yes | no | yes | yes | yes | partly |
| A3 8L | 1996 to 2003 | yes | partly | no | yes |  | yes | no |
| A3 8P | 2003 to 2013 | yes | partly | yes | yes | yes | yes | yes |
| A3 8V | 2012 to 2020 | yes | yes | yes | yes | yes | yes | yes |
| A3 8Y | from 2020 | yes | yes | no | yes | yes | yes | yes |
| A2 8Z | 2000 to 2005 | yes | yes | no | no |  | yes | partly |
| A1 8X | 2010 to 2018 | yes | yes | no | yes | yes | yes | yes |
| A1 GB | from 2018 | yes | yes | no | yes | yes | yes | yes |
| TT 8N | 1998 to 2006 | yes | yes | no | yes |  | yes | no |
| TT 8J | 2006 to 2014 | yes | partly | no | yes | yes | yes | partly |
| TT FV | 2014 to 2023 | yes | yes | no | yes | yes | yes | partly |
| Q2 GA | from 2016 | yes | yes | no | yes | yes | yes | yes |
| Q3 8U | 2011 to 2018 | yes | yes | no | yes | yes | yes | yes |
| Q3 F3 | 2018 to 2025 | yes | yes | no | yes | yes | yes | yes |
| Q3 III | from 2025 | yes | no | no | yes | yes | yes | no |
| Q5 8R | 2008 to 2017 | yes | yes | no | yes | yes | yes | yes |
| Q5 FY | 2017 to 2024 | yes | yes | no | yes | yes | yes | yes |
| Q5 GU | from 2024 | yes | yes | no | yes | yes | yes | partly |
| Q7 4L | 2005 to 2015 | yes | partly | no | partly | yes | yes | partly |
| Q7 4M | from 2015 | yes | yes | no | yes | yes | yes | partly |
| Q8 4M | from 2018 | yes | yes | no | yes | yes | yes | partly |
| e-tron GE | 2018 to 2025 | yes | yes |  | yes | yes | yes | partly |
| Q4 e-tron F4 | from 2021 | yes | yes |  | yes | yes | yes | partly |
| Q6 e-tron GF | from 2024 | yes | yes |  | yes | yes | yes | partly |
| e-tron GT F8 | from 2021 | yes | yes |  | yes | yes | yes | partly |
| R8 42 | 2006 to 2015 | yes | partly | no | no | yes | yes | no |
| R8 4S | 2015 to 2024 | yes | yes | no | no | yes | yes | partly |
| A2 e-tron I | from 2026 | yes | yes |  | no | yes | yes | no |
| Q9 I | from 2027 | no | no | no | no | yes | yes | no |
| Front UW 220 and UW 225 | 1933 to 1938 |  | partly | no |  |  |  |  |
| 920 I | 1938 to 1940 |  | yes | no |  |  |  |  |
| 60/72/75/80/Super 90 F103 | 1965 to 1972 |  | yes | no |  |  |  |  |
| 100 C1 | 1968 to 1976 |  | no | no |  |  |  |  |
| 100 Coupé S C1 | 1970 to 1976 |  | no | no |  |  |  |  |
| 100 C2 | 1976 to 1982 | no | partly | no |  |  |  |  |
| 50 I | 1974 to 1978 |  | yes | no |  |  |  |  |
| 80 B1 | 1972 to 1978 |  | no | no |  |  |  |  |
| Coupé B2 | 1980 to 1988 | no | yes | no |  |  |  |  |
| RS 2 Avant B4 | 1994 to 1995 | yes | yes | no |  |  |  |  |
| A4 Cabriolet B6 and B7 | 2002 to 2009 | no | no | no | no | yes | yes | no |
| Q7 G8 | from 2026 | yes | no | no | yes | yes | yes | no |
| 100 (China) C3 | 1988 to 1999 | no | no | no |  |  |  |  |
| A7L (China) 4K | from 2021 | no | no | no | no | yes | yes | no |
| Q5 e-tron I | from 2022 | no | yes |  | no | yes | yes | no |
| Q6 (China) I | from 2022 | no | no | no | no | yes | yes | no |
| E5 Sportback I | from 2025 | no | yes |  | no | yes | yes | no |
| E7X I | from 2026 | no | no |  | no | yes | yes | no |

</details>

<details><summary>Austin (45)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Metro I | 1980 to 1990 | yes | yes | no |  |  |  |  |
| Maestro I | 1983 to 1994 | no | yes | no |  |  |  |  |
| Montego I | 1984 to 1994 | yes | yes | no |  |  |  |  |
| 7 I | 1930 to 1939 |  | no | no |  |  |  |  |
| 10 I | 1932 to 1947 |  | partly | no |  |  |  |  |
| 12 I | 1930 to 1939 |  | partly | no |  |  |  |  |
| 16 I | 1930 to 1937 |  | partly | no |  |  |  |  |
| 8 I | 1939 to 1948 |  | partly | no |  |  |  |  |
| A30 I | 1951 to 1956 |  | yes | no |  |  |  |  |
| A35 I | 1956 to 1968 |  | yes | no |  |  |  |  |
| A40 Devon | 1947 to 1952 |  | no | no |  |  |  |  |
| A40 Sports | 1950 to 1953 |  | no | no |  |  |  |  |
| A40 Somerset | 1952 to 1954 |  | no | no |  |  |  |  |
| A40 Farina | 1958 to 1967 |  | no | no |  |  |  |  |
| A70 Hampshire | 1948 to 1950 |  | no | no |  |  |  |  |
| A70 Hereford | 1950 to 1954 |  | no | no |  |  |  |  |
| A90 Atlantic I | 1949 to 1952 |  | no | no |  |  |  |  |
| Cambridge A40 | 1954 to 1956 |  | no | no |  |  |  |  |
| Cambridge A50 | 1954 to 1957 |  | yes | no |  |  |  |  |
| Cambridge A55 | 1957 to 1961 |  | no | no |  |  |  |  |
| Cambridge A60 | 1961 to 1969 |  | partly | no |  |  |  |  |
| Westminster A90 | 1954 to 1956 |  | no | no |  |  |  |  |
| Westminster A95/A105 | 1956 to 1959 |  | no | no |  |  |  |  |
| Westminster A99 | 1959 to 1961 |  | yes | no |  |  |  |  |
| Westminster A110 | 1961 to 1968 |  | yes | no |  |  |  |  |
| Sheerline I | 1947 to 1954 |  | partly | no |  |  |  |  |
| Princess A135 | 1947 to 1968 |  | no | no |  |  |  |  |
| Champ I | 1951 to 1956 |  | yes | no |  |  |  |  |
| Gipsy I | 1958 to 1968 |  | no | no |  |  |  |  |
| FX3 I | 1948 to 1958 |  | partly | no |  |  |  |  |
| FX4 I | 1958 to 1997 | no | partly | no |  |  |  |  |
| 1100/1300 I | 1963 to 1974 |  | no | no |  |  |  |  |
| 1800/2200 I | 1964 to 1975 |  | no | no |  |  |  |  |
| 3-Litre I | 1967 to 1971 |  | yes | no |  |  |  |  |
| Freeway I | 1962 to 1965 |  | partly | no |  |  |  |  |
| Lancer I | 1958 to 1964 |  | no | no |  |  |  |  |
| Maxi I | 1969 to 1981 | no | yes | no |  |  |  |  |
| Kimberley I | 1970 to 1972 |  | yes | no |  |  |  |  |
| Apache I | 1971 to 1978 |  | yes | no |  |  |  |  |
| Marina I | 1971 to 1980 |  | no | no |  |  |  |  |
| Allegro I | 1973 to 1982 | no | yes | no |  |  |  |  |
| Princess 18-22 | 1975 to 1981 | no | no | no |  |  |  |  |
| Ambassador I | 1982 to 1984 | no | yes | no |  |  |  |  |
| Metropolitan I | 1953 to 1961 |  | no | no |  |  |  |  |
| Mini Moke I | 1964 to 1993 | no | no | no |  |  |  |  |

</details>

<details><summary>Austin-Healey (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 100 I | 1953 to 1956 |  | yes | no |  |  |  |  |
| 100-6 I | 1956 to 1959 |  | yes | no |  |  |  |  |
| 3000 I | 1959 to 1967 |  | yes | no |  |  |  |  |
| Sprite I | 1958 to 1971 |  | no | no |  |  |  |  |

</details>

<details><summary>Auto Union (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 1000 I | 1958 to 1963 |  | no | no |  |  |  |  |
| 1000 Sp I | 1958 to 1965 |  | partly | no |  |  |  |  |

</details>

<details><summary>Autobianchi (6)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| A111 I | 1969 to 1972 |  | yes | no |  |  |  |  |
| A112 I to VII | 1969 to 1986 | no | yes | no |  |  |  |  |
| Bianchina I | 1957 to 1969 |  | partly | no |  |  |  |  |
| Primula I | 1964 to 1970 |  | partly | no |  |  |  |  |
| Stellina I | 1964 to 1965 |  | yes | no |  |  |  |  |
| Y10 I | 1985 to 1995 | no | yes | no |  |  |  |  |

</details>

<details><summary>Autozam (9)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Carol AC6 | 1995 to 1998 | no | no | no |  |  |  |  |
| Scrum DG41 | 1989 to 1991 | no | no | no |  |  |  |  |
| Scrum DK51/DM51 | 1991 to 1999 | no | no | no |  |  |  |  |
| AZ-Wagon I | 1994 to 1998 | no | no | no |  |  |  |  |
| AZ-3 EC | 1991 to 1998 | no | no | no |  |  |  |  |
| AZ-1 PG6SA | 1992 to 1994 | no | yes | no |  |  |  |  |
| Carol AA5/AA6 | 1989 to 1995 | no | no | no |  |  |  |  |
| Clef I | 1992 to 1994 | no | yes | no |  |  |  |  |
| Revue I | 1990 to 1998 | no | partly | no |  |  |  |  |

</details>

<details><summary>Auverland (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| A2 I | 1984 to 1987 | no | no | no |  |  |  |  |
| A3 I | 1987 to 2005 | no | no | no | no |  | no | no |

</details>

<details><summary>Avanti (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Avanti II | 1987 to 1991 | no | no | no |  |  |  |  |
| Avanti III | 2000 to 2006 | no | no | no | no |  | no | no |
| Avanti II I | 1965 to 1986 | no | no | no |  |  |  |  |

</details>

<details><summary>Avatr (5)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 11 I | from 2022 | yes | yes | no | no | no | no | partly |
| 12 I | from 2023 | yes | no | no | no | no | no | partly |
| 07 I | from 2024 | yes | yes | no | no | no | no | partly |
| 06 I | from 2025 | no | partly | no | no | no | no | no |
| T09 I | from 2026 | no | no | no | no | no | no | no |

</details>

<details><summary>Avia (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| A11 Trend I | 1994 to 1996 | no | no | no |  |  |  |  |

</details>

<details><summary>Azure Dynamics (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Transit Connect Electric I | 2010 to 2012 | no | no |  | no | no | no | no |

</details>

<details><summary>BAIC (53)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Arcfox Alpha S5 I | from 2024 | no | no | no | no | no | no | no |
| Arcfox Alpha T5 I | from 2024 | no | no | no | no | no | no | no |
| Arcfox Alpha T7 I | from 2026 | no | no | no | no | no | no | no |
| Arcfox Alpha-S6 I | from 2021 | no | no |  | no | no | no | no |
| Arcfox Alpha-T6 I | from 2020 | no | no |  | no | no | no | no |
| Arcfox Beta S3 I | from 2026 | no | no |  | no | no | no | no |
| Arcfox Beta T1 I | from 2025 | no | no |  | no | no | no | no |
| Arcfox GT I | 2020 to 2020 | no | no |  | no | no | no | no |
| Arcfox Kaola I | from 2023 | no | no |  | no | no | no | no |
| Arcfox Lite I | 2017 to 2020 | no | no |  | no | no | no | no |
| Arcfox Wendao V9 I | from 2026 | no | no | no | no | no | no | no |
| BJ30 I | 2015 to 2020 | yes | no | no | no | no | no | no |
| BJ30 II | 2020 to 2023 | yes | no | no | no | no | no | no |
| BJ30 III | from 2024 | yes | no | no | no | no | no | no |
| BJ40 I | from 2013 | no | no | no | no | no | no | no |
| BJ40 II | from 2023 | no | no | no | no | no | no | no |
| BJ60 I | from 2022 | no | no | no | no | no | no | no |
| BJ80 I | 2016 to 2025 | no | partly | no | no | no | no | no |
| BJ90 I | 2016 to 2023 | no | no | no | no | no | no | no |
| BJEV EC3 I | 2016 to 2020 | yes | no |  | no | no | no | no |
| EX3 I | 2018 to 2022 | yes | no |  | no | no | no | no |
| Huansu H2 I | from 2015 | no | no | no | no | no | no | no |
| Huansu H3 I | 2015 to 2019 | no | no | no | no | no | no | no |
| Huansu H5 I | 2017 to 2019 | no | no | no | no | no | no | no |
| Huansu H6 I | from 2016 | no | no | no | no | no | no | no |
| Huansu S2 I | 2014 to 2020 | no | no | no | no | no | no | no |
| Huansu S3 I | 2014 to 2020 | no | no | no | no | no | no | no |
| Huansu S5 I | 2016 to 2019 | no | no | no | no | no | no | no |
| Huansu S6 I | 2015 to 2020 | no | no | no | no | no | no | no |
| Huansu S7 I | 2016 to 2019 | no | no | no | no | no | no | no |
| Mofang I | from 2022 | yes | no | no | no | no | no | no |
| Senova D20 I | 2012 to 2020 | no | no | no | no | no | no | no |
| Senova D60 I | 2014 to 2017 | no | no | no | no | no | no | no |
| Senova X25 I | 2015 to 2019 | no | no | no | no | no | no | no |
| Senova X65 I | 2014 to 2017 | no | no | no | no | no | no | no |
| Stelato G9 I | from 2026 | no | no | no | no | no | no | no |
| Stelato S9 I | from 2024 | no | no | no | no | no | no | no |
| Stelato V8 I | from 2026 | no | no | no | no | no | no | no |
| U5 I | 2013 to 2017 | yes | no | no | no | no | no | no |
| U5 II | from 2017 | yes | no | no | no | no | no | no |
| U7 I | 2013 to 2017 | no | no | no | no | no | no | no |
| U7 II | 2018 to 2025 | no | no | no | no | no | no | no |
| Weiwang 205 I | 2012 to 2017 | no | no | no | no | no | no | no |
| Weiwang 306 I | 2011 to 2016 | no | no | no | no | no | no | no |
| Weiwang 407 EV I | from 2018 | yes | no |  | no | no | no | no |
| Weiwang M20 I | 2013 to 2021 | no | no | no | no | no | no | no |
| Weiwang M50F I | 2016 to 2018 | no | no | no | no | no | no | no |
| X3 I | 2016 to 2018 | yes | no | no | no | no | no | no |
| X3 II | from 2019 | yes | no | no | no | no | no | no |
| X5 I | 2015 to 2018 | no | no | no | no | no | no | no |
| X5 II | 2017 to 2025 | no | no | no | no | no | no | no |
| X7 I | from 2020 | no | no | no | no | no | no | no |
| Xingtan 5X I | from 2026 | no | no | no | no | no | no | no |

</details>

<details><summary>Baojun (21)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 310 I | 2016 to 2021 | no | no | no | no | no | no | no |
| 360 I | 2018 to 2021 | no | partly | no | no | no | no | no |
| 510 I | 2017 to 2025 | no | yes | no | no | no | no | no |
| 530 I | from 2018 | no | partly | no | no | no | no | no |
| 560 I | 2015 to 2018 | no | partly | no | no | no | no | no |
| 630 I | 2011 to 2023 | no | yes | no | no | no | no | no |
| 730 I | 2014 to 2021 | no | no | no | no | no | no | no |
| 730 II | from 2017 | no | no | no | no | no | no | no |
| E100 I | 2017 to 2021 | yes | no |  | no | no | no | no |
| E200 I | 2018 to 2025 | no | partly |  | no | no | no | no |
| KiWi EV I | 2020 to 2025 | no | no |  | no | no | no | no |
| RC-5 I | 2020 to 2022 | no | no | no | no | no | no | no |
| RC-6 I | 2019 to 2021 | no | yes | no | no | no | no | no |
| RM-5 I | 2019 to 2021 | no | no | no | no | no | no | no |
| RS-3 I | 2019 to 2023 | no | no | no | no | no | no | no |
| RS-5 I | 2018 to 2021 | no | partly | no | no | no | no | no |
| RS-7 I | 2020 to 2022 | no | no | no | no | no | no | no |
| Xiangjing I | from 2024 | no | yes | no | no | no | no | no |
| Yep I | from 2023 | yes | no |  | no | no | no | no |
| Yunduo I | from 2023 | no | yes |  | no | no | no | no |
| Yunhai I | from 2024 | no | yes | no | no | no | no | no |

</details>

<details><summary>Baolong (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Pegasus I | 2001 to 2005 | no | no | no | no |  | no | no |

</details>

<details><summary>Barkas (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| B 1000 I | 1961 to 1991 | no | yes | no |  |  |  |  |
| V 901/2 I | 1954 to 1961 |  | no | no |  |  |  |  |

</details>

<details><summary>BAW (9)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 212 T01 I | from 2024 | no | no | no | no | no | no | no |
| 212 X03 I | from 2026 | no | no | no | no | no | no | no |
| BJ212 I | from 1965 | no | no | no | no | no | no | no |
| Dongfanghong BJ760 I | 1960 to 1969 |  | no | no |  |  |  |  |
| Luba I | 2001 to 2017 | no | no | no | no | no | no | no |
| Ruisheng M8 I | from 2025 | no | no | no | no | no | no | no |
| Ruisheng Wangpai M7 I | from 2022 | no | partly | no | no | no | no | no |
| Yuanbao I | from 2021 | no | yes |  | no | no | no | no |
| Yusheng I | 2010 to 2017 | no | no | no | no | no | no | no |

</details>

<details><summary>Beaumont (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Beaumont I | 1966 to 1969 |  | no | no |  |  |  |  |

</details>

<details><summary>Bedford (9)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| HA I | 1964 to 1983 | no | yes | no |  |  |  |  |
| Beagle I | 1964 to 1973 |  | yes | no |  |  |  |  |
| CA I | 1952 to 1969 |  | partly | no |  |  |  |  |
| CF I | 1969 to 1986 | no | no | no |  |  |  |  |
| Chevanne I | 1976 to 1982 | no | no | no |  |  |  |  |
| KB I | 1976 to 1980 |  | no | no |  |  |  |  |
| KB II | 1980 to 1988 | no | no | no |  |  |  |  |
| Midi I | 1985 to 1994 | no | no | no |  |  |  |  |
| Rascal I | 1986 to 1993 | no | partly | no |  |  |  |  |

</details>

<details><summary>Bellier (7)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 503 I | 2005 to 2009 | no | no | no | no | no | no | no |
| B8 I | from 2015 | no | no | no | no | no | no | no |
| BLX I | 2003 to 2016 | no | no | no | no | no | no | no |
| Docker I | 2015 to 2024 | no | no | no | no | no | no | no |
| Jade I | 2011 to 2017 | no | no | no | no | no | no | no |
| Opale I | 2005 to 2015 | no | no | no | no | no | no | no |
| Wendy I | 2009 to 2017 | no | no | no | no | no | no | no |

</details>

<details><summary>Bentley (28)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Mulsanne I | 1980 to 1992 | no | no | no |  |  |  |  |
| Arnage I | 1998 to 2009 | yes | yes | no | no | no | no | no |
| Continental GT I | 2003 to 2011 | yes | yes | no | no | no | no | no |
| Continental GT II | 2011 to 2018 | yes | yes | no | no | no | no | no |
| Continental GT III | 2018 to 2024 | yes | yes | no | no | no | no | no |
| Flying Spur III | from 2019 | yes | yes | no | no | no | no | no |
| Mulsanne II | 2010 to 2020 | no | yes | no | no | no | no | no |
| Bentayga I | from 2015 | yes | yes | no | yes | no | no | no |
| 8 Litre I | 1930 to 1932 |  | no | no |  |  |  |  |
| 4 Litre I | 1931 to 1931 |  | partly | no |  |  |  |  |
| 3½ Litre/4¼ Litre Derby | 1933 to 1939 |  | no | no |  |  |  |  |
| Mark V I | 1939 to 1941 |  | no | no |  |  |  |  |
| Mark VI I | 1946 to 1952 |  | yes | no |  |  |  |  |
| R Type I | 1952 to 1955 |  | partly | no |  |  |  |  |
| S1 I | 1955 to 1959 |  | no | no |  |  |  |  |
| S2 I | 1959 to 1962 |  | partly | no |  |  |  |  |
| S3 I | 1962 to 1965 |  | partly | no |  |  |  |  |
| T-Serie T1 and T2 | 1965 to 1980 |  | no | no |  |  |  |  |
| Eight I | 1984 to 1992 | no | no | no |  |  |  |  |
| Turbo R I | 1985 to 1999 | yes | partly | no | no |  | no | no |
| Continental R I | 1991 to 2003 | yes | partly | no | no |  | no | no |
| Brooklands I | 1992 to 1998 | no | partly | no | no |  | no | no |
| Azure I | 1995 to 2003 | yes | no | no | no |  | no | no |
| Azure II | 2006 to 2010 | yes | no | no | no | no | no | no |
| Brooklands Coupé II | 2008 to 2011 | yes | partly | no | no | no | no | no |
| Continental Flying Spur I | 2005 to 2013 | no | yes | no | no | no | no | no |
| Flying Spur II | 2013 to 2019 | yes | yes | no | no | no | no | no |
| Continental GT IV | from 2024 | yes | yes | no | no | no | no | no |

</details>

<details><summary>Bertone (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Freeclimber I | 1989 to 1992 | no | no | no |  |  |  |  |
| Ritmo Cabrio I | 1982 to 1987 | no | no | no |  |  |  |  |
| X1/9 I | 1982 to 1989 | no | no | no |  |  |  |  |

</details>

<details><summary>Binz (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| hearse based on E-Klasse 212 | 2010 to 2017 | no | no | no | no | no | no | no |

</details>

<details><summary>Birba (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Birba I | from 2025 | no | no |  | no | no | no | no |

</details>

<details><summary>Birkin (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| S3 I | 1983 to 2013 | no | no | no |  |  |  |  |

</details>

<details><summary>Bisu (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| M3 I | 2016 to 2019 | no | partly | no | no | no | no | no |
| T5 I | 2016 to 2020 | no | partly | no | no | no | no | no |

</details>

<details><summary>Bitter (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| CD I | 1973 to 1979 |  | yes | no |  |  |  |  |
| SC I | 1981 to 1989 | no | partly | no |  |  |  |  |
| Vero I | 2008 to 2009 | no | yes | no | no | no | no | no |

</details>

<details><summary>Bizzarrini (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 5300 GT I | 1964 to 1968 |  | no | no |  |  |  |  |
| P 538 I | 1965 to 1968 |  | partly | no |  |  |  |  |

</details>

<details><summary>BMW (128)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 3er E21 | 1975 to 1983 | yes | yes | no |  |  |  |  |
| 3er E30 | 1982 to 1994 | yes | no | no |  |  |  |  |
| 3er E36 | 1990 to 2000 | yes | no | no |  |  |  |  |
| 3er E46 | 1998 to 2006 | yes | yes | yes | yes |  | no | yes |
| 3er E90 | 2005 to 2013 | yes | yes | yes | yes | yes | yes | yes |
| 3er F30 | 2012 to 2019 | yes | yes | yes | yes | yes | yes | yes |
| 3er G20 | from 2019 | yes | yes | no | yes | yes | yes | yes |
| 1er E87 | 2004 to 2013 | yes | yes | yes | yes | yes | yes | yes |
| 1er F20 | 2011 to 2019 | yes | yes | yes | yes | yes | yes | yes |
| 1er F40 | 2019 to 2024 | yes | yes | no | yes | yes | yes | yes |
| 1er F70 | from 2024 | yes | yes | no | yes | yes | yes | partly |
| 2er Coupé F22 | 2014 to 2021 | yes | yes | no | yes | yes | yes | partly |
| 2er Coupé G42 | from 2021 | yes | yes | no | yes | yes | yes | partly |
| 2er Active Tourer F45 | 2014 to 2021 | yes | yes | no | yes | yes | yes | partly |
| 2er Gran Tourer F46 | 2015 to 2022 | yes | yes | no | yes | yes | yes | partly |
| 2er Active Tourer U06 | from 2021 | yes | yes | no | yes | yes | yes | partly |
| 2er Gran Coupé F44 | 2019 to 2024 | yes | no | no | yes | yes | yes | partly |
| 4er F32 | 2013 to 2020 | yes | yes | no | partly | yes | yes | partly |
| 4er Gran Coupé F36 | 2014 to 2021 | yes | yes | no | no | yes | yes | partly |
| 4er G22 | from 2020 | yes | yes | no | yes | yes | yes | partly |
| 4er Gran Coupé G26 | from 2021 | yes | no | no | no | yes | yes | partly |
| i4 G26 | from 2021 | yes | yes |  | yes | yes | yes | partly |
| 5er E28 | 1981 to 1988 | yes | yes | no |  |  |  |  |
| 5er E34 | 1988 to 1996 | yes | partly | no |  |  |  |  |
| 5er E39 | 1995 to 2004 | yes | yes | no | yes |  | no | no |
| 5er E60 | 2003 to 2010 | yes | yes | no | yes | yes | yes | yes |
| 5er F10 | 2010 to 2017 | yes | yes | yes | yes | yes | yes | yes |
| 5er G30 | 2017 to 2023 | yes | yes | no | yes | yes | yes | yes |
| 5er G60 | from 2023 | yes | yes | no | yes | yes | yes | partly |
| 6er E24 | 1976 to 1989 | yes | partly | no |  |  |  |  |
| 6er E63 | 2003 to 2010 | yes | yes | no | partly | yes | yes | partly |
| 6er F12 | 2011 to 2018 | yes | yes | no | yes | yes | yes | partly |
| 6er Gran Turismo G32 | 2017 to 2023 | yes | yes | no | yes | yes | yes | partly |
| 7er E23 | 1977 to 1986 | yes | yes | no |  |  |  |  |
| 7er E32 | 1986 to 1994 | yes | partly | no |  |  |  |  |
| 7er E38 | 1994 to 2001 | yes | partly | no | yes |  | no | no |
| 7er E65 | 2001 to 2008 | yes | yes | no | yes | yes | yes | partly |
| 7er F01 | 2008 to 2015 | yes | yes | no | yes | yes | yes | partly |
| 7er G11 | 2015 to 2022 | yes | yes | no | yes | yes | yes | partly |
| 7er G70 | from 2022 | yes | yes | no | yes | yes | yes | partly |
| 8er E31 | 1989 to 1999 | yes | yes | no |  |  |  |  |
| 8er G15 | from 2018 | yes | yes | no | no | yes | yes | partly |
| X1 E84 | 2009 to 2015 | yes | yes | no | yes | yes | yes | yes |
| X1 F48 | 2015 to 2022 | yes | yes | no | yes | yes | yes | yes |
| X1 U11 | from 2022 | yes | yes | no | yes | yes | yes | yes |
| X2 F39 | 2017 to 2023 | yes | yes | no | partly | yes | yes | partly |
| X2 U10 | from 2023 | yes | yes | no | yes | yes | yes | partly |
| X3 E83 | 2003 to 2010 | yes | yes | no | yes | yes | yes | yes |
| X3 F25 | 2010 to 2017 | yes | yes | no | yes | yes | yes | yes |
| X3 G01 | 2017 to 2024 | yes | yes | no | yes | yes | yes | yes |
| X3 G45 | from 2024 | yes | yes | no | yes | yes | yes | partly |
| X4 F26 | 2014 to 2018 | yes | yes | no | yes | yes | yes | partly |
| X4 G02 | from 2018 | yes | yes | no | partly | yes | yes | partly |
| X5 E53 | 1999 to 2006 | yes | partly | no | yes |  | no | no |
| X5 E70 | 2006 to 2013 | yes | yes | no | yes | yes | yes | partly |
| X5 F15 | 2013 to 2018 | yes | yes | no | yes | yes | yes | partly |
| X5 G05 | 2018 to 2026 | yes | yes | no | yes | yes | yes | partly |
| X5 V | from 2026 | yes | no | no | yes | yes | yes | no |
| X6 E71 | 2008 to 2014 | yes | yes | no | yes | yes | yes | partly |
| X6 F16 | 2014 to 2019 | yes | yes | no | yes | yes | yes | partly |
| X6 G06 | from 2019 | yes | yes | no | yes | yes | yes | partly |
| X7 G07 | from 2018 | yes | yes | no | yes | yes | yes | partly |
| XM G09 | from 2022 | yes | yes | no | partly | yes | yes | partly |
| iX I20 | from 2021 | yes | yes |  | yes | yes | yes | partly |
| iX3 NA5 | from 2025 | yes | yes |  | partly | yes | yes | partly |
| Z1 E30/Z | 1989 to 1991 | yes | yes | no |  |  |  |  |
| Z3 E36/7 | 1995 to 2002 | yes | partly | no | no |  | no | no |
| Z4 E85 | 2002 to 2008 | yes | yes | no | yes | yes | yes | partly |
| Z4 E89 | 2009 to 2016 | yes | yes | no | yes | yes | yes | partly |
| Z4 G29 | from 2018 | yes | yes | no | yes | yes | yes | partly |
| Z8 E52 | 2000 to 2003 | yes | yes | no | no |  | no | no |
| i3 I01 | 2013 to 2022 | yes | yes | no | yes | yes | yes | partly |
| i3 II | from 2026 | yes | yes |  | no | yes | yes | no |
| i8 I12 | 2014 to 2020 | yes | yes | no | yes | yes | yes | partly |
| iX5 I | from 2027 | no | no |  | no | yes | yes | no |
| iX4 I | from 2026 | no | no |  | no | yes | yes | no |
| iX3 G08 | 2020 to 2025 | yes | no |  | yes | yes | yes | partly |
| 2er Gran Coupé F74 | from 2024 | yes | no | no | yes | yes | yes | no |
| 5er Gran Turismo F07 | 2009 to 2017 | yes | yes | no | no | yes | yes | partly |
| 3er G50 | from 2026 | no | no | no | yes | yes | yes | no |
| 3/15 DA 2 to DA 4 | 1930 to 1932 |  | partly | no |  |  |  |  |
| 3/20 AM | 1932 to 1934 |  | yes | no |  |  |  |  |
| 303 I | 1933 to 1934 |  | yes | no |  |  |  |  |
| 309 I | 1934 to 1936 |  | yes | no |  |  |  |  |
| 315 I | 1934 to 1937 |  | yes | no |  |  |  |  |
| 319 I | 1935 to 1937 |  | yes | no |  |  |  |  |
| 329 I | 1937 to 1937 |  | yes | no |  |  |  |  |
| 320 1937 | 1937 to 1938 |  | no | no |  |  |  |  |
| 321 I | 1938 to 1950 |  | partly | no |  |  |  |  |
| 325 1937 | 1937 to 1940 |  | yes | no |  |  |  |  |
| 326 I | 1936 to 1946 |  | yes | no |  |  |  |  |
| 327 I | 1937 to 1955 |  | yes | no |  |  |  |  |
| 328 I | 1936 to 1940 |  | yes | no |  |  |  |  |
| 335 I | 1939 to 1941 |  | no | no |  |  |  |  |
| 340 I | 1949 to 1955 |  | yes | no |  |  |  |  |
| 501 I | 1952 to 1962 |  | yes | no |  |  |  |  |
| 502 I | 1954 to 1963 |  | no | no |  |  |  |  |
| 503 I | 1956 to 1959 |  | yes | no |  |  |  |  |
| 507 I | 1956 to 1959 |  | yes | no |  |  |  |  |
| 3200 CS I | 1962 to 1965 |  | yes | no |  |  |  |  |
| Isetta I | 1955 to 1962 |  | yes | no |  |  |  |  |
| 600 I | 1957 to 1959 |  | yes | no |  |  |  |  |
| 700 E107 | 1959 to 1965 |  | partly | no |  |  |  |  |
| Neue Klasse 1962 | 1962 to 1972 |  | partly | no |  |  |  |  |
| 2000 C and CS 1965 | 1965 to 1969 |  | no | no |  |  |  |  |
| 1600 GT I | 1967 to 1968 |  | no | no |  |  |  |  |
| 02 I | 1966 to 1977 |  | partly | no |  |  |  |  |
| E3 E3 | 1968 to 1977 |  | partly | no |  |  |  |  |
| E9 E9 | 1968 to 1975 |  | yes | no |  |  |  |  |
| 5er E12 | 1972 to 1981 | yes | yes | no |  |  |  |  |
| M1 E26 | 1978 to 1981 | no | yes | no |  |  |  |  |
| Skytop I | 2025 to 2025 | no | no | no | no | yes | yes | no |
| 1800 and 2000 SA (South Africa) I | 1968 to 1973 |  | no | no |  |  |  |  |
| 3er (China) F35 | 2012 to 2019 | no | no | no | no | yes | yes | no |
| 3er (China) G28 | 2019 to 2026 | no | no | no | no | yes | yes | no |
| i3 (China) G28 BEV | 2022 to 2026 | no | no |  | no | yes | yes | no |
| i3 (China) NA8 | from 2026 | no | no |  | no | yes | yes | no |
| 1er Sedan (China) F52 | 2017 to 2023 | no | yes | no | no | yes | yes | no |
| 2er Gran Coupé (China) F78 | from 2024 | no | no | no | no | yes | yes | no |
| 5er (China) F18 | 2011 to 2017 | no | partly | no | no | yes | yes | no |
| 5er (China) G38 | 2017 to 2023 | no | no | no | no | yes | yes | no |
| 5er (China) G68 | from 2023 | no | no | no | no | yes | yes | no |
| X1 (China) F49 | 2016 to 2022 | no | no | no | no | yes | yes | no |
| X1 (China) U12 | from 2023 | no | no | no | no | yes | yes | no |
| X3 (China) G48 | from 2025 | no | no | no | no | yes | yes | no |
| X5 (China) G18 | 2022 to 2026 | no | no | no | no | yes | yes | no |
| X5 (China) G78 | from 2026 | no | no | no | no | yes | yes | no |
| iX3 (China) NA6 | from 2026 | no | no |  | no | yes | yes | no |

</details>

<details><summary>Bogdan (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 2110 I | 2007 to 2014 | no | no | no | no | no | no | no |
| 2310 I | 2009 to 2014 | no | no | no | no | no | no | no |

</details>

<details><summary>Bolloré (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Bluecar I | 2011 to 2016 | no | partly |  | no | no | no | no |

</details>

<details><summary>Bolwell (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Nagari Mk VIII | 1970 to 1974 |  | no | no |  |  |  |  |
| Nagari Mk X | from 2009 | no | no | no | no | no | no | no |

</details>

<details><summary>Bond (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Minicar I | 1949 to 1966 |  | no | no |  |  |  |  |
| Equipe I | 1963 to 1970 |  | no | no |  |  |  |  |
| 875 I | 1965 to 1970 |  | no | no |  |  |  |  |
| Bug I | 1970 to 1974 |  | no | no |  |  |  |  |

</details>

<details><summary>Borgward (7)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| B 611 I | 1957 to 1961 |  | partly | no |  |  |  |  |
| BX3 I | 2019 to 2020 | no | no | no | no | no | no | no |
| BX5 I | 2017 to 2021 | no | yes | no | no | no | no | no |
| BX7 I | 2016 to 2021 | no | yes | no | no | no | no | no |
| Hansa 2400 I | 1952 to 1959 |  | partly | no |  |  |  |  |
| Isabella I | 1954 to 1962 |  | yes | no |  |  |  |  |
| P100 I | 1959 to 1961 |  | yes | no |  |  |  |  |

</details>

<details><summary>Brabham (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| BT62 I | 2018 to 2024 | no | partly | no | no | no | no | no |

</details>

<details><summary>Brabus (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Bullit I | 2007 to 2017 | no | yes | no | no | no | no | no |
| Rocket I | 2006 to 2018 | no | no | no | no | no | no | no |

</details>

<details><summary>Brasinca (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 4200 GT I | 1964 to 1966 |  | no | no |  |  |  |  |

</details>

<details><summary>Bricklin (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| SV-1 I | 1974 to 1976 |  | yes | no |  |  |  |  |

</details>

<details><summary>Brilliance (22)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| BC3 I | 2007 to 2011 | no | partly | no | no | no | no | no |
| BS2 I | 2008 to 2013 | no | yes | no | no | no | no | no |
| BS4 I | 2006 to 2014 | yes | partly | no | no | no | no | no |
| BS6 I | 2002 to 2016 | yes | yes | no | no | no | no | no |
| H230 I | 2012 to 2020 | no | partly | no | no | no | no | no |
| H3 I | 2016 to 2020 | no | no | no | no | no | no | no |
| H330 I | 2013 to 2020 | no | no | no | no | no | no | no |
| H530 I | 2011 to 2020 | no | yes | no | no | no | no | no |
| Huasong 7 I | 2014 to 2020 | no | no | no | no | no | no | no |
| Jinbei 750 I | 2015 to 2021 | no | no | no | no | no | no | no |
| Jinbei F50 I | 2017 to 2021 | no | no | no | no | no | no | no |
| Jinbei Grand Haise I | from 2010 | no | no | no | no | no | no | no |
| Jinbei Haise X30L I | from 2014 | no | no | no | no | no | no | no |
| Jinbei Haishiwang I | from 2020 | no | no | no | no | no | no | no |
| Jinbei Haixing A7 I | 2011 to 2017 | no | no | no | no | no | no | no |
| Jinbei Haixing X30 I | from 2013 | no | no | no | no | no | no | no |
| Jinbei Konect I | 2018 to 2021 | no | no | no | no | no | no | no |
| Jinbei S30 I | 2012 to 2017 | no | no | no | no | no | no | no |
| V3 I | 2014 to 2020 | no | partly | no | no | no | no | no |
| V5 I | 2011 to 2020 | no | partly | no | no | no | no | no |
| V6 I | 2017 to 2020 | no | partly | no | no | no | no | no |
| V7 I | 2017 to 2020 | no | partly | no | no | no | no | no |

</details>

<details><summary>Bristol (14)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 400 I | 1947 to 1950 |  | no | no |  |  |  |  |
| 401 I | 1948 to 1953 |  | no | no |  |  |  |  |
| 403 I | 1953 to 1955 |  | no | no |  |  |  |  |
| 404/405 I | 1953 to 1958 |  | no | no |  |  |  |  |
| 406 I | 1958 to 1961 |  | no | no |  |  |  |  |
| 407 I | 1961 to 1963 |  | no | no |  |  |  |  |
| 408 I | 1963 to 1966 |  | no | no |  |  |  |  |
| 409 I | 1965 to 1967 |  | no | no |  |  |  |  |
| 410 I | 1968 to 1969 |  | no | no |  |  |  |  |
| 411 I | 1969 to 1976 |  | no | no |  |  |  |  |
| 412 I | 1975 to 1994 | no | no | no |  |  |  |  |
| 603 I | 1976 to 1994 | no | no | no |  |  |  |  |
| Blenheim I | 1994 to 2011 | no | no | no | no | no | no | no |
| Fighter I | 2004 to 2011 | no | no | no | no | no | no | no |

</details>

<details><summary>Buddy (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Buddy I | 2005 to 2013 | no | no |  | no | no | no | no |

</details>

<details><summary>Bufori (6)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Geneva I | from 2010 | no | partly | no | no | no | no | no |
| La Joya MKIII | 2004 to 2024 | no | no | no | no | no | no | no |
| MKI I | 1988 to 1992 | no | no | no |  |  |  |  |
| MKII II | 1992 to 2003 | no | no | no | no |  | no | no |
| Madison I | 1986 to 1988 | no | no | no |  |  |  |  |
| V6i I | 1992 to 1994 | no | no | no |  |  |  |  |

</details>

<details><summary>Bugatti (12)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| EB110 I | 1991 to 1995 | no | yes | no |  |  |  |  |
| Veyron I | 2005 to 2015 | no | yes | no | no | no | no | no |
| Chiron I | 2016 to 2024 | no | yes | no | no | no | no | no |
| Type 49 I | 1930 to 1934 |  | partly | no |  |  |  |  |
| Type 51 I | 1931 to 1935 |  | no | no |  |  |  |  |
| Type 55 I | 1931 to 1935 |  | no | no |  |  |  |  |
| Type 57 I | 1934 to 1940 |  | no | no |  |  |  |  |
| Type 101 I | 1951 to 1952 |  | partly | no |  |  |  |  |
| Divo I | 2019 to 2021 | no | yes | no | no | no | no | no |
| Centodieci I | 2022 to 2022 | no | no | no | no | no | no | no |
| Mistral I | 2024 to 2025 | no | no | no | no | no | no | no |
| Tourbillon I | from 2026 | no | no | no | no | no | no | no |

</details>

<details><summary>Buick (53)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| LeSabre VII | 1992 to 1999 | yes | no | no | no |  | yes | no |
| LeSabre VIII | 2000 to 2005 | yes | no | no | no |  | yes | partly |
| Park Avenue II | 1997 to 2005 | yes | no | no | no |  | yes | partly |
| Century VI | 1997 to 2005 | yes | no | no | no |  | yes | partly |
| Regal IV | 1997 to 2004 | yes | no | no | no |  | yes | partly |
| Regal V | 2011 to 2017 | yes | no | no | no | yes | yes | partly |
| Regal VI | 2018 to 2020 | yes | no | no | no | yes | yes | partly |
| LaCrosse I | 2005 to 2009 | yes | no | no | yes | yes | yes | partly |
| LaCrosse II | 2010 to 2016 | yes | no | no | yes | yes | yes | partly |
| LaCrosse III | 2017 to 2019 | yes | no | no | yes | yes | yes | partly |
| Lucerne I | 2006 to 2011 | yes | yes | no | yes | yes | yes | partly |
| Rendezvous I | 2002 to 2007 | yes | yes | no | no |  | yes | partly |
| Rainier I | 2004 to 2007 | yes | yes | no | no |  | yes | partly |
| Enclave I | 2008 to 2017 | yes | partly | no | yes | yes | yes | partly |
| Enclave II | 2018 to 2024 | yes | yes | no | yes | yes | yes | partly |
| Enclave III | from 2025 | yes | no | no | yes | yes | yes | no |
| Encore I | 2013 to 2022 | yes | yes | no | yes | yes | yes | partly |
| Encore GX I | from 2020 | yes | partly | no | no | yes | yes | partly |
| Envision I | 2016 to 2020 | yes | partly | no | yes | yes | yes | partly |
| Envision II | from 2021 | yes | no | no | yes | yes | yes | no |
| Verano I | 2012 to 2017 | yes | partly | no | no | yes | yes | partly |
| Envista I | from 2024 | yes | no | no | no | yes | yes | no |
| Terraza I | 2005 to 2007 | yes | yes | no | no |  | yes | no |
| Riviera VIII | 1995 to 1999 | yes | no | no | no |  | yes | no |
| Cascada I | 2016 to 2019 | yes | no | no | no | yes | yes | no |
| Roadmaster VIII | 1991 to 1996 | yes | no | no | no |  | yes | no |
| Skylark VII | 1992 to 1998 | yes | partly | no | no |  | yes | no |
| Century V | 1982 to 1996 | yes | no | no | no |  | yes | no |
| Park Avenue I | 1991 to 1996 | yes | no | no | no |  | yes | no |
| Electra E4 I | 2023 to 2025 | no | no |  | no | yes | yes | no |
| Electra E5 I | from 2023 | no | no |  | no | yes | yes | no |
| Electra E7 I | from 2026 | no | no | no | no | yes | yes | no |
| Electra L7 I | from 2025 | no | yes | no | no | yes | yes | no |
| Electra Encasa I | from 2025 | no | no | no | no | yes | yes | no |
| GL8 I | 1999 to 2016 | no | partly | no | no | yes | yes | no |
| GL8 Legacy II | 2010 to 2025 | no | no | no | no | yes | yes | no |
| GL8 ES III | from 2016 | no | no | no | no | yes | yes | no |
| Century (China) I | from 2022 | no | no | no | no | yes | yes | no |
| GL6 I | 2017 to 2023 | no | yes | no | no | yes | yes | no |
| Velite 6 I | from 2019 | no | no | no | no | yes | yes | no |
| Velite 7 I | 2020 to 2022 | no | no |  | no | yes | yes | no |
| Excelle I | 2003 to 2016 | no | no | no | no | yes | yes | no |
| Excelle II | 2018 to 2023 | no | no | no | no | yes | yes | no |
| Excelle XT I | 2010 to 2015 | no | no | no | no | yes | yes | no |
| Excelle GT I | 2010 to 2015 | no | no | no | no | yes | yes | no |
| Excelle GT II | 2015 to 2023 | no | no | no | no | yes | yes | no |
| LaCrosse (China) III | 2017 to 2023 | no | no | no | no | yes | yes | no |
| LaCrosse (China) IV | from 2023 | no | no | no | no | yes | yes | no |
| Regal (China) IV | 1999 to 2008 | no | no | no | no | yes | yes | no |
| Regal (China) V | 2009 to 2017 | no | no | no | no | yes | yes | no |
| Regal (China) VI | from 2018 | no | no | no | no | yes | yes | no |
| Envision (China) I | 2014 to 2023 | no | no | no | no | yes | yes | no |
| Enclave (China) II | 2020 to 2025 | no | no | no | no | yes | yes | no |

</details>

<details><summary>Burton (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Burton I | from 2000 | no | no | no | no | no | no | no |

</details>

<details><summary>BYD (75)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Han I | from 2020 | yes | yes | no | no | no | no | partly |
| Tang II | from 2021 | yes | yes | no | no | no | no | partly |
| Atto 3 I | from 2022 | yes | yes |  | yes | no | no | partly |
| Dolphin I | from 2021 | yes | yes |  | no | no | no | partly |
| Dolphin Surf I | from 2025 | yes | yes |  | no | no | no | partly |
| Seal I | from 2022 | yes | yes |  | no | no | no | partly |
| Seal U I | from 2023 | yes | yes | no | yes | no | no | partly |
| Seal 6 I | from 2024 | yes | yes | no | no | no | no | partly |
| Sealion 7 I | from 2024 | yes | yes |  | no | no | no | partly |
| Atto 2 I | from 2024 | yes | yes | no | no | no | no | partly |
| Dolphin G I | from 2026 | yes | yes | no | no | no | no | no |
| ETP3 I | from 2022 | no | yes |  | no | no | no | no |
| Shark 6 I | from 2024 | yes | no | no | no | no | no | no |
| Sealion 5 I | from 2025 | yes | no | no | no | no | no | no |
| Sealion 8 I | from 2025 | yes | no | no | no | no | no | no |
| D1 I | 2020 to 2023 | no | no |  | no | no | no | no |
| Dahan I | from 2026 | no | no | no | no | no | no | no |
| Datang I | from 2026 | no | partly | no | no | no | no | no |
| Destroyer 05 I | from 2022 | no | yes | no | no | no | no | no |
| E-Vali I | from 2025 | no | no |  | no | no | no | no |
| e2 I | from 2019 | no | partly |  | no | no | no | no |
| e5 I | 2015 to 2020 | yes | no |  | no | no | no | no |
| e6 I | 2009 to 2021 | no | yes |  | no | no | no | no |
| e6 II | from 2021 | no | no |  | no | no | no | no |
| e7 I | from 2025 | no | no |  | no | no | no | no |
| F0 I | 2008 to 2020 | yes | yes | no | no | no | no | no |
| F3 I | 2005 to 2021 | yes | no | no | no | no | no | no |
| F3 II | 2012 to 2020 | yes | no | no | no | no | no | no |
| F3DM I | 2008 to 2013 | no | yes | no | no | no | no | no |
| F6 I | 2008 to 2012 | yes | yes | no | no | no | no | no |
| Flyer I | 2001 to 2008 | yes | yes | no | no | no | no | no |
| Frigate 07 I | 2022 to 2025 | no | no | no | no | no | no | no |
| G3 I | 2009 to 2014 | yes | yes | no | no | no | no | no |
| G5 I | 2014 to 2017 | no | no | no | no | no | no | no |
| G6 I | 2011 to 2018 | yes | no | no | no | no | no | no |
| Han II | from 2026 | no | no | no | no | no | no | no |
| Han L I | from 2025 | no | no | no | no | no | no | no |
| L3 I | 2010 to 2015 | no | yes | no | no | no | no | no |
| M6 I | 2010 to 2017 | no | yes | no | no | no | no | no |
| Mako I | from 2026 | no | no | no | no | no | no | no |
| Qin I | 2012 to 2024 | yes | no | no | no | no | no | no |
| Qin II | 2018 to 2021 | yes | no | no | no | no | no | no |
| Qin L DM-i I | from 2024 | no | yes | no | no | no | no | no |
| Qin L EV I | from 2025 | no | no |  | no | no | no | no |
| Qin Max I | from 2026 | no | no | no | no | no | no | no |
| Qin Plus I | from 2021 | no | no | no | no | no | no | no |
| Qin Plus II | from 2026 | no | no | no | no | no | no | no |
| Racco I | from 2026 | no | partly |  | no | no | no | no |
| S6 I | 2011 to 2018 | yes | yes | no | no | no | no | no |
| S8 I | 2009 to 2010 | no | yes | no | no | no | no | no |
| Seal 05 DM-i I | from 2025 | no | yes | no | no | no | no | no |
| Seal 06 I | from 2024 | no | no | no | no | no | no | no |
| Seal 06 II | from 2025 | no | no |  | no | no | no | no |
| Seal 06 GT I | from 2024 | no | no |  | no | no | no | no |
| Seal 07 I | from 2023 | no | no | no | no | no | no | no |
| Seal 07 II | from 2026 | no | no | no | no | no | no | no |
| Seal 08 I | from 2026 | no | no | no | no | no | no | no |
| Sealion 05 I | from 2025 | no | no | no | no | no | no | no |
| Sealion 05 DM-i I | 2024 to 2025 | no | no | no | no | no | no | no |
| Sealion 06 I | from 2025 | no | yes | no | no | no | no | no |
| Sealion 07 DM I | 2025 to 2026 | no | yes | no | no | no | no | no |
| Sealion 08 I | from 2026 | no | no | no | no | no | no | no |
| Song I | 2015 to 2022 | no | partly | no | no | no | no | no |
| Song L DM-i I | 2024 to 2026 | no | no | no | no | no | no | no |
| Song L EV I | 2023 to 2026 | no | no |  | no | no | no | no |
| Song Max I | from 2017 | no | partly | no | no | no | no | no |
| Song Pro I | from 2019 | no | no | no | no | no | no | no |
| Song Ultra I | from 2026 | no | no |  | no | no | no | no |
| Tang I | 2015 to 2018 | no | no | no | no | no | no | no |
| Tang III | from 2026 | no | no | no | no | no | no | no |
| Tang L I | from 2025 | no | no | no | no | no | no | no |
| Ti 7 I | from 2025 | no | no | no | no | no | no | no |
| Whale I | from 2026 | no | no | no | no | no | no | no |
| Xia I | from 2025 | no | yes | no | no | no | no | no |
| Yuan I | from 2016 | no | no |  | no | no | no | no |

</details>

<details><summary>Cadillac (39)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| DeVille VII | 1994 to 1999 | yes | no | no | no |  | yes | no |
| DeVille VIII | 2000 to 2005 | yes | no | no | no |  | yes | partly |
| DTS I | 2006 to 2011 | yes | yes | no | yes | yes | yes | partly |
| Seville V | 1998 to 2004 | yes | yes | no | no |  | yes | partly |
| STS I | 2005 to 2011 | yes | no | no | no | yes | yes | partly |
| Eldorado XII | 1992 to 2002 | yes | yes | no | no |  | yes | no |
| Catera I | 1997 to 2001 | yes | partly | no | no |  | yes | partly |
| CTS I | 2003 to 2007 | yes | partly | no | yes |  | yes | partly |
| CTS II | 2008 to 2014 | yes | partly | no | yes | yes | yes | partly |
| CTS III | 2014 to 2019 | yes | no | no | yes | yes | yes | partly |
| ATS I | 2013 to 2019 | yes | partly | no | yes | yes | yes | partly |
| BLS I | 2006 to 2010 | yes | partly | no | no | yes | yes | partly |
| XTS I | 2013 to 2019 | yes | yes | no | no | yes | yes | partly |
| CT4 I | 2020 to 2026 | yes | no | no | yes | yes | yes | partly |
| CT5 I | from 2020 | yes | yes | no | yes | yes | yes | partly |
| CT6 I | 2016 to 2020 | yes | yes | no | yes | yes | yes | partly |
| Escalade I | 1999 to 2000 | yes | no | no | yes |  | yes | partly |
| Escalade II | 2002 to 2006 | yes | no | no | yes |  | yes | partly |
| Escalade III | 2007 to 2014 | yes | no | no | yes | yes | yes | partly |
| Escalade IV | 2015 to 2020 | yes | no | no | yes | yes | yes | partly |
| Escalade V | from 2021 | yes | no | no | yes | yes | yes | partly |
| SRX I | 2004 to 2009 | yes | partly | no | yes | yes | yes | partly |
| SRX II | 2010 to 2016 | yes | no | no | yes | yes | yes | partly |
| XT5 I | from 2017 | yes | yes | no | yes | yes | yes | partly |
| XT4 I | 2019 to 2025 | yes | yes | no | no | yes | yes | partly |
| XT6 I | 2020 to 2025 | yes | partly | no | no | yes | yes | partly |
| XLR I | 2004 to 2009 | yes | yes | no | no | yes | yes | partly |
| Lyriq I | from 2023 | yes | yes |  | yes | yes | yes | partly |
| Escalade IQ I | from 2025 | yes | no |  | no | yes | yes | partly |
| Optiq I | from 2026 | yes | no |  | no | yes | yes | no |
| Vistiq I | from 2026 | yes | no |  | no | yes | yes | no |
| Celestiq I | from 2025 | no | partly |  | no | yes | yes | no |
| ELR I | 2014 to 2016 | yes | yes | no | yes | yes | yes | no |
| Seville IV | 1992 to 1997 | yes | no | no | no |  | yes | no |
| Fleetwood II | 1993 to 1996 | yes | no | no | no |  | yes | no |
| CT6 (China) I | 2016 to 2023 | no | no | no | no | yes | yes | no |
| CT6 (China) II | from 2023 | no | no | no | no | yes | yes | no |
| XT5 (China) II | from 2024 | no | no | no | no | yes | yes | no |
| GT4 I | 2023 to 2026 | no | no | no | no | yes | yes | no |

</details>

<details><summary>Callaway (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| C12 I | 1998 to 2001 | no | partly | no | no |  | no | no |

</details>

<details><summary>Campagna (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| T-Rex I | from 1994 | no | no | no | no | no | no | no |
| V13R I | from 2008 | no | no | no | no | no | no | no |

</details>

<details><summary>Canoo (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| LDV I | 2023 to 2025 | no | no |  | no | no | no | no |

</details>

<details><summary>Carice (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| MK1 I | from 2022 | no | no |  | no | no | no | no |

</details>

<details><summary>Carlsson (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| C25 I | 2010 to 2015 | no | yes | no | no | no | no | no |

</details>

<details><summary>Carver (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Base I | from 2019 | no | no |  | no | no | no | no |
| One I | 2007 to 2011 | no | no | no | no | no | no | no |
| S+ I | from 2021 | no | no |  | no | no | no | no |

</details>

<details><summary>Casalini (5)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| M14 I | 2014 to 2018 | no | no | no | no | no | no | no |
| M20 I | from 2018 | no | no | no | no | no | no | no |
| Sulky I | 2005 to 2014 | no | no | no | no | no | no | no |
| Sulkycar I | 2005 to 2018 | no | no | no | no | no | no | no |
| Typ 11 I | 2005 to 2010 | no | no | no | no | no | no | no |

</details>

<details><summary>Caterham (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Seven I | from 1973 | no | no | no |  |  |  |  |
| 21 I | 1994 to 1999 | no | no | no |  |  |  |  |

</details>

<details><summary>CBT (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Javali I | 1988 to 1995 | no | no | no |  |  |  |  |

</details>

<details><summary>Champion (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 400 I | 1950 to 1954 |  | yes | no |  |  |  |  |

</details>

<details><summary>Changan (67)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Alsvin I | 2009 to 2013 | no | no | no | no | no | no | no |
| Alsvin II | 2012 to 2017 | no | no | no | no | no | no | no |
| Alsvin III | from 2017 | yes | no | no | no | no | no | no |
| BenBen I | 2006 to 2013 | yes | no | no | no | no | no | no |
| BenBen II | 2010 to 2013 | yes | no | no | no | no | no | no |
| BenBen III | 2014 to 2023 | yes | no | no | no | no | no | no |
| CM7 I | 2003 to 2015 | no | no | no | no | no | no | no |
| CM8 I | 2004 to 2015 | no | partly | no | no | no | no | no |
| CS15 I | 2015 to 2023 | no | partly | no | no | no | no | no |
| CS35 I | 2012 to 2022 | yes | yes | no | no | no | no | no |
| CS35 Plus I | from 2018 | yes | partly | no | no | no | no | no |
| CS55 I | 2017 to 2024 | yes | no | no | no | no | no | no |
| CS55 II | from 2021 | yes | no | no | no | no | no | no |
| CS75 I | 2013 to 2024 | no | no | no | no | no | no | no |
| CS75 II | from 2019 | no | no | no | no | no | no | no |
| CS75 III | from 2024 | no | no | no | no | no | no | no |
| CS75 Pro I | from 2019 | yes | no | no | no | no | no | no |
| CS85 I | 2019 to 2025 | no | partly | no | no | no | no | no |
| CS95 I | 2017 to 2025 | no | no | no | no | no | no | no |
| CX20 I | 2010 to 2016 | no | partly | no | no | no | no | no |
| CX30 I | 2008 to 2012 | no | partly | no | no | no | no | no |
| CX70 I | 2016 to 2023 | yes | no | no | no | no | no | no |
| Eado I | 2012 to 2018 | yes | no | no | no | no | no | no |
| Eado II | from 2018 | yes | no | no | no | no | no | no |
| Eado III | from 2023 | yes | no | no | no | no | no | no |
| Eado DT I | 2014 to 2017 | no | no | no | no | no | no | no |
| Eado DT II | from 2018 | no | no | no | no | no | no | no |
| Eulove I | 2013 to 2018 | no | no | no | no | no | no | no |
| F70 I | from 2019 | yes | no | no | no | no | no | no |
| Joice I | 2007 to 2009 | no | partly | no | no | no | no | no |
| Kaicene F300 I | 2016 to 2025 | no | no | no | no | no | no | no |
| Kaicene Honor S I | from 2011 | no | no | no | no | no | no | no |
| Kaicene Raesor S50T I | 2018 to 2019 | no | no | no | no | no | no | no |
| Kaicene V919 I | from 2025 | no | no |  | no | no | no | no |
| Kuayue Chana V5 I | from 2013 | no | no | no | no | no | no | no |
| Kuayue Kuayuexing I | from 2021 | no | no | no | no | no | no | no |
| Kuayue Xingguang I | from 2025 | no | no |  | no | no | no | no |
| Kuayue Xingta I | from 2025 | no | no | no | no | no | no | no |
| Lamore I | from 2023 | no | yes | no | no | no | no | no |
| Linmax I | 2017 to 2020 | no | no | no | no | no | no | no |
| Lumin I | from 2022 | no | no |  | no | no | no | no |
| Nevo A06 I | from 2025 | no | no | no | no | no | no | no |
| Nevo A07 I | from 2023 | no | no | no | no | no | no | no |
| Nevo E07 I | from 2024 | no | no | no | no | no | no | no |
| Nevo Q05 I | 2023 to 2026 | no | no | no | no | no | no | no |
| Nevo Q05 II | from 2025 | no | no |  | no | no | no | no |
| Nevo Q06 I | from 2026 | no | no | no | no | no | no | no |
| Nevo Q07 I | from 2025 | no | no | no | no | no | no | no |
| Oshan Changxing I | 2015 to 2022 | no | no | no | no | no | no | no |
| Oshan COS1 I | 2018 to 2021 | no | no | no | no | no | no | no |
| Oshan Cosmos I | 2018 to 2022 | no | no | no | no | no | no | no |
| Oshan X70A I | 2017 to 2022 | no | no | no | no | no | no | no |
| Raeton I | 2012 to 2019 | no | yes | no | no | no | no | no |
| Raeton Plus I | 2017 to 2022 | no | no | no | no | no | no | no |
| Raeton Plus II | from 2022 | no | no | no | no | no | no | no |
| Ruixing M80 I | from 2013 | no | no | no | no | no | no | no |
| Ruixing M90 I | from 2016 | no | no | no | no | no | no | no |
| Ruixing S50 I | 2016 to 2019 | no | no | no | no | no | no | no |
| Star III | from 2015 | no | no | no | no | no | no | no |
| Star 9 I | from 2012 | no | no | no | no | no | no | no |
| Star S460 I | 2008 to 2015 | no | no | no | no | no | no | no |
| Taurustar I | 2010 to 2015 | no | no | no | no | no | no | no |
| UNI-K I | from 2020 | yes | no | no | no | no | no | no |
| UNI-T I | from 2020 | no | yes | no | no | no | no | no |
| UNI-V I | from 2021 | no | partly | no | no | no | no | no |
| UNI-Z I | from 2022 | no | no | no | no | no | no | no |
| X5 I | from 2020 | no | no | no | no | no | no | no |

</details>

<details><summary>Changhe (7)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| A6 I | 2018 to 2021 | no | partly | no | no | no | no | no |
| Beidouxing I | 2004 to 2022 | no | no | no | no | no | no | no |
| Beidouxing II | 2019 to 2022 | no | no | no | no | no | no | no |
| Freedom I | 2007 to 2022 | no | yes | no | no | no | no | no |
| Ideal I | 2003 to 2016 | yes | yes | no | no | no | no | no |
| M70 I | 2016 to 2019 | no | no | no | no | no | no | no |
| Q7 I | 2017 to 2020 | no | partly | no | no | no | no | no |

</details>

<details><summary>Chatenet (7)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| CH16 I | 1996 to 2016 | no | no | no | no | no | no | no |
| CH22 I | 2004 to 2010 | no | no | no | no | no | no | no |
| CH26 I | 2009 to 2018 | no | no | no | no | no | no | no |
| CH32 I | 2012 to 2017 | no | no | no | no | no | no | no |
| CH40 I | from 2018 | no | no | no | no | no | no | no |
| CH46 I | from 2019 | no | no | no | no | no | no | no |
| Stella I | 1996 to 2005 | no | no | no |  |  |  |  |

</details>

<details><summary>Checker (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Aerobus I | 1962 to 1977 |  | partly | no |  |  |  |  |
| Marathon I | 1960 to 1982 | no | partly | no |  |  |  |  |
| Superba I | 1959 to 1963 |  | partly | no |  |  |  |  |

</details>

<details><summary>Chery (65)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Tiggo 4 I | from 2017 | yes | yes | no | no | no | no | partly |
| Tiggo 7 I | from 2016 | yes | yes | no | no | no | no | partly |
| Tiggo 8 I | from 2018 | yes | yes | no | no | no | no | partly |
| Arrizo 5 I | from 2016 | no | yes | no | no | no | no | partly |
| A1 I | 2007 to 2015 | yes | yes | no | no | no | no | no |
| A3 I | 2008 to 2015 | yes | partly | no | no | no | no | no |
| A5 I | 2006 to 2010 | yes | yes | no | no | no | no | no |
| Arrizo 3 I | 2014 to 2020 | no | yes | no | no | no | no | no |
| Arrizo 5 Plus I | from 2018 | no | no | no | no | no | no | no |
| Arrizo 7 I | 2013 to 2018 | yes | yes | no | no | no | no | no |
| Arrizo 8 I | from 2022 | no | yes | no | no | no | no | no |
| Cowin I | 2003 to 2016 | yes | yes | no | no | no | no | no |
| E3 I | 2013 to 2015 | no | yes | no | no | no | no | no |
| E5 I | 2011 to 2016 | yes | partly | no | no | no | no | no |
| Eastar I | 2004 to 2011 | yes | partly | no | no | no | no | no |
| Eastar Cross I | 2006 to 2015 | yes | no | no | no | no | no | no |
| eQ1 I | from 2017 | yes | yes |  | no | no | no | no |
| eQ5 I | 2020 to 2023 | yes | partly |  | no | no | no | no |
| eQ7 I | from 2023 | yes | no |  | no | no | no | no |
| Fulwin I | 1999 to 2008 | no | no | no | no | no | no | no |
| Fulwin 2 I | 2009 to 2019 | no | partly | no | no | no | no | no |
| Fulwin A8 I | from 2023 | no | no | no | no | no | no | no |
| Fulwin A9 I | from 2026 | no | no | no | no | no | no | no |
| Fulwin A9L I | from 2025 | no | yes | no | no | no | no | no |
| Fulwin T11 I | from 2025 | no | no | no | no | no | no | no |
| Fulwin T7 I | from 2025 | no | no | no | no | no | no | no |
| Fulwin T9L I | from 2026 | no | no | no | no | no | no | no |
| Himla I | from 2025 | yes | no | no | no | no | no | no |
| ICar 03 I | from 2023 | yes | no | no | no | no | no | no |
| ICar V23 I | from 2024 | no | no |  | no | no | no | no |
| ICar V25 I | from 2026 | no | no | no | no | no | no | no |
| ICar V27 I | from 2026 | no | no | no | no | no | no | no |
| Karry Aika I | 2012 to 2017 | no | no | no | no | no | no | no |
| Karry Dolphin I | from 2019 | no | no |  | no | no | no | no |
| Karry K50 I | 2015 to 2017 | no | no | no | no | no | no | no |
| Karry K60 I | 2016 to 2025 | yes | no | no | no | no | no | no |
| Karry Porpoise I | from 2022 | no | no |  | no | no | no | no |
| Karry Youya I | 2007 to 2012 | no | no | no | no | no | no | no |
| Q I | from 2026 | no | no |  | no | no | no | no |
| Q21 I | 2009 to 2014 | no | no | no | no | no | no | no |
| Q22 I | 2009 to 2022 | no | no | no | no | no | no | no |
| QQ Ice Cream I | from 2021 | no | partly |  | no | no | no | no |
| QQ3 I | 2003 to 2023 | yes | no | no | no | no | no | no |
| QQ3 II | 2013 to 2022 | yes | no | no | no | no | no | no |
| QQ3 III | from 2026 | yes | no |  | no | no | no | no |
| QQ6 I | 2006 to 2010 | yes | yes | no | no | no | no | no |
| QQme I | 2009 to 2011 | no | yes | no | no | no | no | no |
| Rely H-series I | 2010 to 2021 | no | no | no | no | no | no | no |
| Rely R08 I | from 2025 | no | no | no | no | no | no | no |
| Rely X5 I | 2009 to 2012 | no | no | no | no | no | no | no |
| Riich G5 I | 2009 to 2013 | no | no | no | no | no | no | no |
| Riich G6 I | 2010 to 2013 | no | no | no | no | no | no | no |
| Riich M1 I | 2009 to 2023 | yes | yes | no | no | no | no | no |
| Tansuo 06 I | from 2023 | no | yes | no | no | no | no | no |
| Tiggo 3 I | 2005 to 2023 | yes | no | no | no | no | no | no |
| Tiggo 3x I | from 2016 | yes | yes | no | no | no | no | no |
| Tiggo 5 I | 2013 to 2021 | no | yes | no | no | no | no | no |
| Tiggo 7 II | from 2020 | no | no | no | no | no | no | no |
| Tiggo 8 II | from 2024 | no | no | no | no | no | no | no |
| Tiggo 8 III | from 2025 | no | no | no | no | no | no | no |
| Tiggo 8 Plus I | from 2020 | no | no | no | no | no | no | no |
| Tiggo 9 I | from 2023 | no | partly | no | no | no | no | no |
| Tiggo 9X I | from 2023 | no | yes | no | no | no | no | no |
| Tiggo V I | from 2026 | no | no | no | no | no | no | no |
| Wujie Pro I | from 2022 | no | no |  | no | no | no | no |

</details>

<details><summary>Chevrolet (322)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Matiz M200 | 2005 to 2010 | yes | partly | no | no | yes | yes | partly |
| Spark M300 | 2010 to 2015 | yes | yes | no | yes | yes | yes | partly |
| Kalos T200 | 2004 to 2008 | yes | yes | no | no | yes | yes | partly |
| Aveo T250 | 2006 to 2011 | yes | yes | no | yes | yes | yes | partly |
| Aveo T300 | 2011 to 2015 | yes | yes | no | yes | yes | yes | partly |
| Lacetti J200 | 2004 to 2009 | yes | yes | no | no | yes | yes | partly |
| Cruze J300 | 2009 to 2015 | yes | partly | no | yes | yes | yes | partly |
| Epica V250 | 2006 to 2011 | yes | yes | no | no | yes | yes | partly |
| Captiva C100 | 2006 to 2018 | yes | partly | no | no | yes | yes | partly |
| Orlando J309 | 2011 to 2018 | yes | yes | no | yes | yes | yes | partly |
| Trax U200 | 2013 to 2022 | yes | yes | no | yes | yes | yes | partly |
| Rezzo U100 | 2004 to 2008 | yes | yes | no | no | yes | yes | partly |
| Camaro III | 1982 to 1992 | no | partly | no |  |  |  |  |
| Camaro IV | 1993 to 2002 | yes | partly | no | yes |  | yes | no |
| Camaro V | 2010 to 2015 | yes | yes | no | yes | yes | yes | partly |
| Camaro VI | 2016 to 2024 | yes | yes | no | yes | yes | yes | partly |
| Corvette C4 | 1984 to 1996 | yes | partly | no |  |  |  |  |
| Corvette C5 | 1997 to 2004 | yes | yes | no | yes |  | yes | partly |
| Corvette C6 | 2005 to 2013 | yes | partly | no | yes | yes | yes | partly |
| Corvette C7 | 2014 to 2019 | yes | partly | no | yes | yes | yes | partly |
| Corvette C8 | from 2020 | yes | yes | no | yes | yes | yes | partly |
| Silverado GMT400 | 1988 to 2000 | yes | no | no | partly |  | yes | no |
| Silverado GMT800 | 1999 to 2006 | yes | no | no | yes |  | yes | partly |
| Silverado GMT900 | 2007 to 2013 | yes | no | no | yes | yes | yes | partly |
| Silverado K2XX | 2014 to 2018 | yes | no | no | yes | yes | yes | partly |
| Silverado T1XX | from 2019 | yes | yes | no | yes | yes | yes | partly |
| Silverado EV I | from 2024 | yes | no |  | no | yes | yes | partly |
| Tahoe GMT400 | 1995 to 1999 | yes | no | no | yes |  | yes | no |
| Tahoe GMT800 | 2000 to 2006 | yes | partly | no | yes |  | yes | partly |
| Tahoe GMT900 | 2007 to 2014 | yes | no | no | yes | yes | yes | partly |
| Tahoe K2XX | 2015 to 2020 | yes | no | no | yes | yes | yes | partly |
| Tahoe T1XX | from 2021 | yes | no | no | yes | yes | yes | partly |
| Suburban GMT400 | 1992 to 1999 | yes | no | no | no |  | yes | no |
| Suburban GMT800 | 2000 to 2006 | yes | no | no | no |  | yes | partly |
| Suburban GMT900 | 2007 to 2014 | yes | no | no | no | yes | yes | partly |
| Suburban K2XX | 2015 to 2020 | yes | no | no | no | yes | yes | partly |
| Suburban T1XX | from 2021 | yes | no | no | no | yes | yes | partly |
| Blazer S-10 | 1983 to 1994 | yes | no | no |  |  |  |  |
| Blazer II | 1995 to 2005 | yes | partly | no | yes |  | yes | partly |
| Blazer III | from 2019 | yes | partly | no | yes | yes | yes | partly |
| S-10 I | 1982 to 1993 | yes | no | no |  |  |  |  |
| S-10 II | 1994 to 2004 | yes | no | no | yes |  | yes | partly |
| Colorado I | 2004 to 2012 | yes | no | no | yes | yes | yes | partly |
| Colorado II | 2015 to 2022 | yes | no | no | yes | yes | yes | partly |
| Colorado III | from 2023 | yes | no | no | yes | yes | yes | partly |
| TrailBlazer GMT360 | 2002 to 2009 | yes | partly | no | yes | yes | yes | partly |
| Equinox I | 2005 to 2009 | yes | no | no | yes | yes | yes | partly |
| Equinox II | 2010 to 2017 | yes | no | no | yes | yes | yes | partly |
| Equinox III | 2018 to 2024 | yes | no | no | yes | yes | yes | partly |
| Equinox IV | from 2025 | yes | no | no | yes | yes | yes | partly |
| Equinox EV I | from 2024 | no | yes |  | yes | yes | yes | partly |
| Traverse I | 2009 to 2017 | yes | no | no | yes | yes | yes | partly |
| Traverse II | 2018 to 2023 | yes | no | no | yes | yes | yes | partly |
| Traverse III | from 2024 | yes | no | no | yes | yes | yes | partly |
| Avalanche I | 2002 to 2006 | yes | no | no | yes |  | yes | partly |
| Avalanche II | 2007 to 2013 | yes | no | no | yes | yes | yes | partly |
| Malibu V | 1997 to 2003 | yes | no | no | yes |  | yes | partly |
| Malibu VI | 2004 to 2007 | yes | no | no | yes |  | yes | partly |
| Malibu VII | 2008 to 2012 | yes | no | no | yes | yes | yes | partly |
| Malibu VIII | 2013 to 2015 | yes | no | no | yes | yes | yes | partly |
| Malibu IX | 2016 to 2025 | yes | no | no | partly | yes | yes | partly |
| Impala VIII | 2000 to 2005 | yes | no | no | yes |  | yes | partly |
| Impala IX | 2006 to 2013 | yes | no | no | yes | yes | yes | partly |
| Impala X | 2014 to 2020 | yes | no | no | yes | yes | yes | partly |
| Caprice IV | 1991 to 1996 | yes | no | no |  |  |  |  |
| Lumina I | 1990 to 2001 | yes | no | no | no |  | yes | no |
| Monte Carlo V | 1995 to 1999 | yes | no | no | no |  | yes | partly |
| Monte Carlo VI | 2000 to 2007 | yes | yes | no | no |  | yes | partly |
| Cavalier I | 1982 to 1994 | no | no | no |  |  |  |  |
| Cavalier II | 1995 to 2005 | yes | no | no | no |  | yes | partly |
| Cobalt I | 2005 to 2010 | yes | no | no | yes | yes | yes | partly |
| Cruze J400 | 2016 to 2019 | yes | partly | no | yes | yes | yes | partly |
| Sonic T300 | 2012 to 2020 | yes | no | no | yes | yes | yes | partly |
| Spark M400 | 2016 to 2022 | yes | partly | no | yes | yes | yes | partly |
| Volt I | 2011 to 2015 | yes | partly | no | yes | yes | yes | partly |
| Volt II | 2016 to 2019 | yes | no | no | yes | yes | yes | partly |
| Bolt EV I | 2017 to 2023 | yes | yes |  | yes | yes | yes | partly |
| HHR I | 2006 to 2011 | yes | yes | no | yes | yes | yes | partly |
| SSR I | 2003 to 2006 | yes | partly | no | no |  | yes | partly |
| Astro II | 1995 to 2005 | yes | yes | no | no |  | yes | no |
| Express II | from 1996 | yes | no | no | yes | yes | yes | partly |
| Venture I | 1997 to 2005 | yes | partly | no | no |  | yes | partly |
| Uplander I | 2005 to 2009 | yes | partly | no | no | yes | yes | partly |
| Trax II | from 2023 | yes | no | no | yes | yes | yes | partly |
| Trailblazer II | from 2021 | yes | no | no | yes | yes | yes | partly |
| Citation I | 1980 to 1985 | no | yes | no |  |  |  |  |
| Chevette I | 1976 to 1987 | no | partly | no |  |  |  |  |
| Celebrity I | 1982 to 1990 | no | yes | no |  |  |  |  |
| Beretta I | 1987 to 1996 | yes | yes | no |  |  |  |  |
| Bolt II | from 2027 | yes | no |  | no | yes | yes | no |
| Onix I | 2012 to 2024 | yes | no | no | yes | yes | yes | no |
| Onix II | from 2019 | yes | no | no | yes | yes | yes | no |
| Sail II | 2010 to 2015 | yes | no | no | yes | yes | yes | no |
| Sail III | from 2015 | yes | no | no | yes | yes | yes | no |
| Spin I | from 2012 | yes | yes | no | yes | yes | yes | no |
| Prizm I | 1998 to 2002 | yes | no | no | no |  | yes | no |
| SS VF | 2014 to 2017 | yes | yes | no | no | yes | yes | no |
| Caprice PPV VI | 2011 to 2017 | yes | no | no | no | yes | yes | no |
| City Express I | 2015 to 2018 | yes | no | no | no | yes | yes | no |
| Independence AE | 1931 to 1931 |  | partly | no |  |  |  |  |
| Universal AD | 1930 to 1930 |  | partly | no |  |  |  |  |
| Confederate BA | 1932 to 1932 |  | partly | no |  |  |  |  |
| Master I | 1933 to 1942 |  | no | no |  |  |  |  |
| Standard I | 1933 to 1936 |  | no | no |  |  |  |  |
| Deluxe I | 1941 to 1952 |  | no | no |  |  |  |  |
| Fleetline I | 1941 to 1952 |  | no | no |  |  |  |  |
| Fleetmaster I | 1946 to 1948 |  | partly | no |  |  |  |  |
| Stylemaster I | 1946 to 1948 |  | partly | no |  |  |  |  |
| 150 I | 1953 to 1957 |  | partly | no |  |  |  |  |
| 210 I | 1953 to 1957 |  | no | no |  |  |  |  |
| Delray I | 1958 to 1958 |  | yes | no |  |  |  |  |
| Bel Air I | 1950 to 1954 |  | no | no |  |  |  |  |
| Bel Air II | 1955 to 1957 |  | no | no |  |  |  |  |
| Bel Air III | 1958 to 1958 |  | no | no |  |  |  |  |
| Bel Air IV | 1959 to 1960 |  | no | no |  |  |  |  |
| Bel Air V | 1961 to 1964 |  | no | no |  |  |  |  |
| Bel Air VI | 1965 to 1970 |  | no | no |  |  |  |  |
| Bel Air VII | 1971 to 1975 |  | no | no |  |  |  |  |
| Bel Air VIII | 1977 to 1981 | no | no | no |  |  |  |  |
| Nomad I | 1955 to 1957 |  | no | no |  |  |  |  |
| Biscayne I | 1958 to 1958 |  | no | no |  |  |  |  |
| Biscayne II | 1959 to 1960 |  | no | no |  |  |  |  |
| Biscayne III | 1961 to 1964 |  | no | no |  |  |  |  |
| Biscayne IV | 1965 to 1970 |  | no | no |  |  |  |  |
| Biscayne V | 1971 to 1975 |  | no | no |  |  |  |  |
| Brookwood I | 1958 to 1961 |  | no | no |  |  |  |  |
| Brookwood II | 1969 to 1972 |  | no | no |  |  |  |  |
| Parkwood I | 1959 to 1961 |  | partly | no |  |  |  |  |
| Kingswood I | 1959 to 1960 |  | no | no |  |  |  |  |
| Kingswood II | 1969 to 1972 |  | no | no |  |  |  |  |
| Townsman I | 1953 to 1957 |  | no | no |  |  |  |  |
| Townsman II | 1969 to 1972 |  | no | no |  |  |  |  |
| Yeoman I | 1958 to 1958 |  | yes | no |  |  |  |  |
| Impala I | 1958 to 1958 |  | no | no |  |  |  |  |
| Impala II | 1959 to 1960 |  | no | no |  |  |  |  |
| Impala III | 1961 to 1964 |  | no | no |  |  |  |  |
| Impala IV | 1965 to 1970 |  | no | no |  |  |  |  |
| Impala V | 1971 to 1976 |  | no | no |  |  |  |  |
| Impala VI | 1977 to 1985 | no | no | no |  |  |  |  |
| Impala VII | 1994 to 1996 | no | no | no | yes |  | yes | no |
| Caprice I | 1966 to 1970 |  | no | no |  |  |  |  |
| Caprice II | 1971 to 1976 |  | no | no |  |  |  |  |
| Caprice III | 1977 to 1990 | no | no | no |  |  |  |  |
| Chevelle I | 1964 to 1967 |  | no | no |  |  |  |  |
| Chevelle II | 1968 to 1972 |  | no | no |  |  |  |  |
| Chevelle III | 1973 to 1977 |  | no | no |  |  |  |  |
| Malibu IV | 1978 to 1983 | no | no | no |  |  |  |  |
| Classic (USA) I | 2004 to 2005 | no | no | no | no |  | yes | no |
| Nova I | 1962 to 1965 |  | no | no |  |  |  |  |
| Nova II | 1966 to 1967 |  | no | no |  |  |  |  |
| Nova III | 1968 to 1974 |  | no | no |  |  |  |  |
| Nova IV | 1975 to 1979 |  | no | no |  |  |  |  |
| Nova V | 1985 to 1988 | no | no | no |  |  |  |  |
| Camaro I | 1967 to 1969 |  | partly | no |  |  |  |  |
| Camaro II | 1970 to 1981 | no | yes | no |  |  |  |  |
| Corvette C1 | 1953 to 1962 |  | yes | no |  |  |  |  |
| Corvette C2 | 1963 to 1967 |  | yes | no |  |  |  |  |
| Corvette C3 | 1968 to 1982 | yes | yes | no |  |  |  |  |
| Corvair I | 1960 to 1964 |  | no | no |  |  |  |  |
| Corvair II | 1965 to 1969 |  | no | no |  |  |  |  |
| Corvair 95 I | 1961 to 1965 |  | no | no |  |  |  |  |
| El Camino I | 1959 to 1960 |  | no | no |  |  |  |  |
| El Camino II | 1964 to 1967 |  | yes | no |  |  |  |  |
| El Camino III | 1968 to 1972 |  | no | no |  |  |  |  |
| El Camino IV | 1973 to 1977 |  | no | no |  |  |  |  |
| El Camino V | 1978 to 1987 | no | no | no |  |  |  |  |
| Monte Carlo I | 1970 to 1972 |  | yes | no |  |  |  |  |
| Monte Carlo II | 1973 to 1977 |  | yes | no |  |  |  |  |
| Monte Carlo III | 1978 to 1980 |  | no | no |  |  |  |  |
| Monte Carlo IV | 1981 to 1988 | no | no | no |  |  |  |  |
| Vega I | 1971 to 1977 |  | yes | no |  |  |  |  |
| Monza (USA) I | 1975 to 1980 |  | no | no |  |  |  |  |
| Metro I | 1998 to 2001 | yes | no | no | no |  | yes | no |
| Sprint I | 1985 to 1988 | no | partly | no |  |  |  |  |
| Tracker (USA) I | 1989 to 1998 | no | no | no | no |  | yes | no |
| Tracker (USA) II | 1999 to 2004 | no | no | no | no |  | yes | no |
| Lumina APV I | 1990 to 1996 | no | partly | no | no |  | yes | no |
| Captiva Sport I | 2007 to 2014 | no | no | no | no | yes | yes | no |
| Spark EV M300 | 2014 to 2016 | no | no |  | no | yes | yes | no |
| BrightDrop I | 2022 to 2025 | no | no |  | no | yes | yes | no |
| S-10 EV I | 1997 to 1998 | no | no |  | no |  | yes | no |
| AK I | 1941 to 1947 |  | no | no |  |  |  |  |
| Advance Design I | 1947 to 1955 |  | no | no |  |  |  |  |
| Task Force I | 1955 to 1959 |  | no | no |  |  |  |  |
| C/K I | 1960 to 1966 |  | no | no |  |  |  |  |
| C/K II | 1967 to 1972 |  | no | no |  |  |  |  |
| C/K III | 1973 to 1991 | no | no | no |  |  |  |  |
| K5 Blazer I | 1969 to 1972 |  | no | no |  |  |  |  |
| K5 Blazer II | 1973 to 1991 | no | no | no |  |  |  |  |
| K5 Blazer III | 1992 to 1994 | no | no | no |  |  |  |  |
| Suburban I | 1935 to 1940 |  | no | no |  |  |  |  |
| Suburban II | 1941 to 1946 |  | no | no |  |  |  |  |
| Suburban III | 1947 to 1955 |  | no | no |  |  |  |  |
| Suburban IV | 1955 to 1959 |  | no | no |  |  |  |  |
| Suburban V | 1960 to 1966 |  | no | no |  |  |  |  |
| Suburban VI | 1967 to 1972 |  | no | no |  |  |  |  |
| Suburban VII | 1973 to 1991 | yes | no | no |  |  |  |  |
| Van I | 1964 to 1966 |  | no | no |  |  |  |  |
| Van II | 1967 to 1970 |  | no | no |  |  |  |  |
| Van III | 1971 to 1996 | yes | no | no | no |  | yes | no |
| Astro I | 1985 to 1994 | no | no | no |  |  |  |  |
| LUV I | 1972 to 1980 |  | no | no |  |  |  |  |
| LUV II | 1981 to 1982 | no | no | no |  |  |  |  |
| Silverado V | from 2027 | yes | no | no | yes | yes | yes | no |
| Sonic (Brazil) I | from 2026 | no | no | no | no | yes | yes | no |
| Express Max I | from 2025 | no | no | no | no | yes | yes | no |
| Corsa B | 1994 to 2002 | yes | no | no |  |  |  |  |
| Corsa C | 2002 to 2012 | yes | no | no | no | yes | yes | no |
| Corsa Pickup I | 1995 to 2003 | yes | no | no |  |  |  |  |
| Chevy (Mexico) I | 1994 to 2011 | no | no | no | no | yes | yes | no |
| Classic (South America) I | 2002 to 2016 | yes | no | no | no | yes | yes | no |
| Celta I | 2000 to 2015 | no | yes | no | no | yes | yes | no |
| Prisma I | 2006 to 2012 | no | no | no | no | yes | yes | no |
| Prisma II | 2012 to 2024 | yes | no | no | no | yes | yes | no |
| Agile I | 2009 to 2016 | no | yes | no | no | yes | yes | no |
| Cobalt II | 2011 to 2024 | yes | no | no | partly | yes | yes | no |
| Montana I | 2003 to 2010 | yes | no | no | no | yes | yes | no |
| Montana II | 2010 to 2021 | yes | no | no | no | yes | yes | no |
| Montana III | from 2023 | yes | no | no | no | yes | yes | no |
| S10 (Brazil) I | 1995 to 2012 | yes | no | no | no | yes | yes | no |
| S10 (Brazil) II | from 2012 | yes | no | no | no | yes | yes | no |
| S10 Max I | from 2021 | no | no | no | no | yes | yes | no |
| Trailblazer RG | from 2011 | yes | no | no | yes | yes | yes | no |
| Blazer (Brazil) I | 1995 to 2011 | no | no | no | no | yes | yes | no |
| Grand Blazer I | 1997 to 2001 | no | no | no |  |  |  |  |
| Silverado (Brazil) I | 1997 to 2002 | no | no | no |  |  |  |  |
| Opala I | 1968 to 1992 | no | yes | no |  |  |  |  |
| Chevette (Brazil) I | 1973 to 1993 | no | no | no |  |  |  |  |
| Marajó I | 1980 to 1989 | no | no | no |  |  |  |  |
| Chevy 500 I | 1983 to 1995 | no | partly | no |  |  |  |  |
| Monza (Brazil) I | 1982 to 1996 | no | partly | no |  |  |  |  |
| Kadett (Brazil) I | 1989 to 1998 | no | no | no |  |  |  |  |
| Ipanema I | 1989 to 1997 | no | no | no |  |  |  |  |
| Omega A | 1992 to 1998 | no | no | no |  |  |  |  |
| Omega B | 1998 to 2006 | no | no | no |  |  |  |  |
| Omega C | 2007 to 2011 | no | no | no | no | yes | yes | no |
| Vectra A and B | 1993 to 2005 | no | no | no |  |  |  |  |
| Vectra III | 2005 to 2011 | no | no | no | no | yes | yes | no |
| Astra (Brazil) I | 1998 to 2011 | yes | no | no | no | yes | yes | no |
| Zafira A | 2001 to 2012 | no | no | no | no | yes | yes | no |
| Meriva A | 2003 to 2012 | no | no | no | no | yes | yes | no |
| Combo B | 1998 to 2012 | no | no | no | no | yes | yes | no |
| Tracker (South America) I | 1999 to 2008 | no | no | no | no | yes | yes | no |
| Tracker (South America) II | 2013 to 2020 | yes | no | no | no | yes | yes | no |
| Tracker 2019 | from 2019 | yes | yes | no | no | yes | yes | no |
| Veraneio I | 1964 to 1994 | no | no | no |  |  |  |  |
| Bonanza I | 1989 to 1994 | no | no | no |  |  |  |  |
| 3100 (Brazil) I | 1958 to 1964 |  | no | no |  |  |  |  |
| C-10 (Brazil) I | 1964 to 1984 | no | no | no |  |  |  |  |
| D-20 I | 1985 to 1996 | no | partly | no |  |  |  |  |
| Trafic (Brazil) I | 1980 to 2002 | no | no | no |  |  |  |  |
| 400 I | 1962 to 1974 |  | partly | no |  |  |  |  |
| Chevy (Argentina) I | 1968 to 1982 | no | partly | no |  |  |  |  |
| Sail I | 2000 to 2009 | no | no | no | no | yes | yes | no |
| Aveo 310C | from 2023 | no | no | no | yes | yes | yes | no |
| Cavalier IV | 2016 to 2021 | no | no | no | no | yes | yes | no |
| Monza (China) I | 2019 to 2026 | no | partly | no | no | yes | yes | no |
| Lova T250 | 2006 to 2010 | no | no | no | no | yes | yes | no |
| Lova RV I | 2016 to 2019 | no | yes | no | no | yes | yes | no |
| Menlo I | 2020 to 2026 | yes | no |  | no | yes | yes | no |
| Captiva CN202S | from 2019 | yes | no | no | no | yes | yes | no |
| Captiva EV I | from 2025 | no | no | no | no | yes | yes | no |
| Groove I | from 2020 | yes | no | no | no | yes | yes | no |
| Groove 310S | from 2025 | no | no | no | no | yes | yes | no |
| Spark EUV I | from 2025 | no | no |  | no | yes | yes | no |
| N200 I | 2007 to 2012 | no | no | no | no | yes | yes | no |
| N300 I | from 2008 | yes | no | no | no | yes | yes | no |
| N400 I | from 2019 | yes | no | no | no | yes | yes | no |
| Optra (Egypt) I | 2014 to 2023 | no | no | no | no | yes | yes | no |
| Enjoy I | 2013 to 2017 | no | no | no | no | yes | yes | no |
| Tavera I | 2001 to 2017 | no | yes | no | no | yes | yes | no |
| Optra J200 | 2003 to 2013 | yes | no | no | no | yes | yes | no |
| Lacetti (Uzbekistan) I | 2008 to 2024 | yes | no | no | no | yes | yes | no |
| Nexia I | 1996 to 2016 | no | no | no | no | yes | yes | no |
| Nexia T250 | 2015 to 2023 | yes | no | no | no | yes | yes | no |
| Damas I | 2008 to 2019 | no | no | no | no | yes | yes | no |
| Lanos T150 | 1997 to 2017 | no | no | no | no | yes | yes | no |
| Niva I | 2003 to 2020 | yes | no | no | no | yes | yes | no |
| Evanda I | 2000 to 2006 | yes | yes | no | no |  | yes | no |
| Alero I | 1999 to 2004 | no | partly | no | no |  | yes | no |
| Spark M100 | 1998 to 2005 | no | no | no | no |  | yes | no |
| Spark M200 Export | 2005 to 2017 | yes | no | no | partly | yes | yes | no |
| Beat M300 | 2009 to 2023 | yes | yes | no | no | yes | yes | no |
| Vivant U100 | 2005 to 2010 | yes | no | no | no | yes | yes | no |
| Lumina III | 1998 to 2006 | no | no | no | no |  | yes | no |
| Lumina IV | 2006 to 2013 | no | no | no | no | yes | yes | no |
| Lumina (Philippines) I | 2005 to 2006 | no | no | no | no |  | yes | no |
| Caprice V | 1999 to 2006 | no | no | no | no |  | yes | no |
| Caprice VI | 2006 to 2017 | no | no | no | partly | yes | yes | no |
| LUV (South America) II | 1980 to 1994 | no | no | no |  |  |  |  |
| LUV TF | 1988 to 2010 | yes | no | no | no | yes | yes | no |
| D-Max I | 2002 to 2012 | yes | no | no | no | yes | yes | no |
| D-Max II | from 2011 | no | no | no | no | yes | yes | no |
| Trooper I | 1981 to 1991 | no | no | no |  |  |  |  |
| Rodeo I | 1989 to 1998 | no | no | no | no |  | yes | no |
| Frontera I | 1998 to 2003 | no | no | no | no |  | yes | no |
| Vitara I | 1988 to 1998 | no | no | no | no |  | yes | no |
| Grand Vitara I | 1999 to 2017 | no | no | no | no | yes | yes | no |
| Grand Vitara SZ I | 2005 to 2017 | no | no | no | no | yes | yes | no |
| SX4 S-Cross I | 2013 to 2021 | no | no | no | no | yes | yes | no |
| Samurai I | 1981 to 1998 | no | no | no |  |  |  |  |
| Sprint (Colombia) I | 1986 to 2004 | no | no | no |  |  |  |  |
| Swift I | 1991 to 2004 | no | no | no | no |  | yes | no |
| Jimny I | 1999 to 2008 | no | no | no | no | yes | yes | no |
| Alto I | 2000 to 2003 | no | no | no | no |  | yes | no |
| Wagon R I | 1999 to 2001 | no | no | no | no |  | yes | no |
| MW I | 2000 to 2010 | no | no | no | no | yes | yes | no |
| Cruze HR | 2001 to 2008 | no | no | no | partly | yes | yes | no |
| Esteem I | 1995 to 2002 | no | no | no | no |  | yes | no |
| Forester SG | 2002 to 2008 | no | no | no | no | yes | yes | no |
| WFR I | 1980 to 1995 | no | no | no |  |  |  |  |
| Aska I | 1983 to 1989 | no | no | no |  |  |  |  |
| 1700 LJ | 1972 to 1976 |  | no | no |  |  |  |  |
| Constantia I | 1969 to 1978 |  | no | no |  |  |  |  |
| Kommando I | 1968 to 1974 |  | no | no |  |  |  |  |
| 3800 I | 1972 to 1977 |  | no | no |  |  |  |  |
| Rekord E | 1977 to 1982 | no | no | no |  |  |  |  |
| Commodore C | 1978 to 1986 | no | no | no |  |  |  |  |
| Chevair I | 1975 to 1981 | no | no | no |  |  |  |  |
| Firenza I | 1970 to 1975 |  | no | no |  |  |  |  |
| Nomad (South Africa) I | 1976 to 1980 |  | no | no |  |  |  |  |
| Iran D | 1974 to 1977 |  | no | no |  |  |  |  |

</details>

<details><summary>Chrysler (97)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| LeBaron III | 1987 to 1995 | yes | no | no |  |  |  |  |
| Voyager II | 1991 to 1995 | yes | no | no |  |  |  |  |
| Voyager III | 1996 to 2000 | yes | partly | no | no |  | yes | partly |
| Voyager IV | 2001 to 2007 | yes | partly | no | no |  | yes | partly |
| Voyager V | 2008 to 2016 | yes | yes | no | no | yes | yes | partly |
| Pacifica II | from 2017 | yes | no | no | yes | yes | yes | partly |
| Neon II | 2000 to 2005 | yes | partly | no | no |  | yes | partly |
| PT Cruiser I | 2000 to 2010 | yes | partly | no | no | yes | yes | partly |
| Sebring I | 1995 to 2000 | yes | no | no | no |  | yes | partly |
| Sebring II | 2001 to 2006 | yes | partly | no | no |  | yes | partly |
| Sebring III | 2007 to 2010 | yes | partly | no | no | yes | yes | partly |
| 200 I | 2011 to 2014 | yes | no | no | yes | yes | yes | partly |
| 200 II | 2015 to 2017 | yes | no | no | yes | yes | yes | partly |
| 300M I | 1999 to 2004 | yes | yes | no | no |  | yes | partly |
| 300C I | 2005 to 2010 | yes | partly | no | yes | yes | yes | partly |
| 300C II | 2011 to 2023 | yes | no | no | yes | yes | yes | partly |
| Concorde II | 1998 to 2004 | yes | no | no | no |  | yes | partly |
| Crossfire I | 2003 to 2008 | yes | yes | no | no | yes | yes | partly |
| Pacifica I | 2004 to 2008 | yes | no | no | yes | yes | yes | partly |
| Aspen I | 2007 to 2009 | yes | yes | no | no | yes | yes | no |
| Cirrus I | 1995 to 2000 | yes | yes | no | no |  | yes | no |
| LHS I | 1994 to 1997 | yes | no | no | no |  | yes | no |
| LHS II | 1999 to 2001 | yes | no | no | no |  | yes | no |
| Stratus I | 1995 to 2000 | yes | partly | no | no |  | yes | no |
| Neon I | 1995 to 1999 | yes | no | no | no |  | yes | no |
| Voyager I | 1988 to 1990 | yes | no | no |  |  |  |  |
| Saratoga (Europe) VI | 1989 to 1995 | yes | no | no |  |  |  |  |
| ES I | 1988 to 1991 | no | no | no |  |  |  |  |
| Vision I | 1993 to 1997 | yes | no | no | no |  | yes | no |
| Ypsilon I | 2011 to 2015 | no | no | no | no | yes | yes | no |
| Delta I | 2011 to 2014 | no | no | no | no | yes | yes | no |
| Avenger I | 1976 to 1979 |  | yes | no |  |  |  |  |
| Sunbeam I | 1977 to 1979 |  | yes | no |  |  |  |  |
| Hunter I | 1977 to 1979 |  | no | no |  |  |  |  |
| Alpine C6 | 1975 to 1979 |  | no | no |  |  |  |  |
| 180 and 2 Litre I | 1970 to 1980 |  | no | no |  |  |  |  |
| Horizon I | 1977 to 1986 | no | yes | no |  |  |  |  |
| Airflow I | 1934 to 1937 |  | partly | no |  |  |  |  |
| Airstream I | 1935 to 1936 |  | no | no |  |  |  |  |
| Royal I | 1937 to 1942 |  | no | no |  |  |  |  |
| Royal II | 1946 to 1950 |  | no | no |  |  |  |  |
| Windsor I | 1939 to 1942 |  | no | no |  |  |  |  |
| Windsor II | 1946 to 1948 |  | no | no |  |  |  |  |
| Windsor III | 1949 to 1952 |  | no | no |  |  |  |  |
| Windsor IV | 1953 to 1954 |  | no | no |  |  |  |  |
| Windsor V | 1955 to 1956 |  | no | no |  |  |  |  |
| Windsor VI | 1957 to 1958 |  | no | no |  |  |  |  |
| Windsor VII | 1959 to 1961 |  | no | no |  |  |  |  |
| Saratoga I | 1939 to 1942 |  | no | no |  |  |  |  |
| Saratoga II | 1946 to 1948 |  | no | no |  |  |  |  |
| Saratoga III | 1949 to 1952 |  | no | no |  |  |  |  |
| Saratoga IV | 1957 to 1960 |  | no | no |  |  |  |  |
| New Yorker I | 1940 to 1942 |  | no | no |  |  |  |  |
| New Yorker II | 1946 to 1948 |  | no | no |  |  |  |  |
| New Yorker III | 1949 to 1954 |  | no | no |  |  |  |  |
| New Yorker IV | 1955 to 1956 |  | no | no |  |  |  |  |
| New Yorker V | 1957 to 1959 |  | no | no |  |  |  |  |
| New Yorker VI | 1960 to 1964 |  | no | no |  |  |  |  |
| New Yorker VII | 1965 to 1968 |  | no | no |  |  |  |  |
| New Yorker VIII | 1969 to 1973 |  | no | no |  |  |  |  |
| New Yorker IX | 1974 to 1978 |  | no | no |  |  |  |  |
| New Yorker X | 1979 to 1981 | no | no | no |  |  |  |  |
| New Yorker XII | 1983 to 1988 | yes | no | no |  |  |  |  |
| New Yorker XIII | 1988 to 1993 | yes | no | no |  |  |  |  |
| New Yorker XIV | 1994 to 1996 | yes | no | no | no |  | yes | no |
| New Yorker XI | 1982 to 1982 | no | no | no |  |  |  |  |
| Newport I | 1961 to 1964 |  | no | no |  |  |  |  |
| Newport II | 1965 to 1968 |  | no | no |  |  |  |  |
| Newport III | 1969 to 1973 |  | no | no |  |  |  |  |
| Newport IV | 1974 to 1978 |  | no | no |  |  |  |  |
| Newport V | 1979 to 1981 | no | no | no |  |  |  |  |
| 300 Letter Series C-300 to L | 1955 to 1965 |  | no | no |  |  |  |  |
| 300 (1962 to 1971) Sport | 1962 to 1971 |  | no | no |  |  |  |  |
| Imperial II | 1931 to 1933 |  | no | no |  |  |  |  |
| Imperial III | 1934 to 1936 |  | no | no |  |  |  |  |
| Imperial IV | 1937 to 1939 |  | no | no |  |  |  |  |
| Imperial V | 1940 to 1948 |  | no | no |  |  |  |  |
| Imperial VI | 1949 to 1954 |  | no | no |  |  |  |  |
| Imperial VII | 1990 to 1993 | yes | no | no |  |  |  |  |
| Cordoba I | 1975 to 1979 |  | no | no |  |  |  |  |
| Cordoba II | 1980 to 1983 | no | no | no |  |  |  |  |
| LeBaron I | 1977 to 1981 | no | no | no |  |  |  |  |
| LeBaron II | 1982 to 1988 | yes | no | no |  |  |  |  |
| LeBaron GTS I | 1985 to 1989 | no | yes | no |  |  |  |  |
| LeBaron Sedan III (Sedan) | 1990 to 1994 | no | no | no |  |  |  |  |
| Fifth Avenue II | 1982 to 1989 | yes | no | no |  |  |  |  |
| Fifth Avenue III | 1990 to 1993 | no | no | no |  |  |  |  |
| E-Class I | 1983 to 1984 | no | yes | no |  |  |  |  |
| Executive I | 1983 to 1986 | no | partly | no |  |  |  |  |
| Laser I | 1984 to 1986 | no | yes | no |  |  |  |  |
| TC by Maserati I | 1989 to 1991 | yes | yes | no |  |  |  |  |
| Concorde I | 1993 to 1997 | yes | no | no | no |  | yes | no |
| Town & Country (1941 to 1988) I to XI | 1941 to 1988 | no | no | no |  |  |  |  |
| Conquest I | 1987 to 1989 | yes | no | no |  |  |  |  |
| TEVan I | 1993 to 1995 | no | no |  |  |  |  |  |
| Windsor (Canada) VIII | 1961 to 1966 |  | no | no |  |  |  |  |
| Saratoga (Canada) V | 1961 to 1965 |  | no | no |  |  |  |  |

</details>

<details><summary>Chrysler Australia (21)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Valiant R (RV1) | 1962 to 1962 |  | no | no |  |  |  |  |
| Valiant S (SV1) | 1962 to 1963 |  | no | no |  |  |  |  |
| Valiant AP5 | 1963 to 1965 |  | no | no |  |  |  |  |
| Valiant AP6 | 1965 to 1966 |  | no | no |  |  |  |  |
| Valiant VC | 1966 to 1967 |  | no | no |  |  |  |  |
| Valiant VE | 1967 to 1969 |  | no | no |  |  |  |  |
| Valiant VF | 1969 to 1970 |  | no | no |  |  |  |  |
| Valiant VG | 1970 to 1971 |  | no | no |  |  |  |  |
| Valiant VH | 1971 to 1973 |  | no | no |  |  |  |  |
| Valiant VJ | 1973 to 1975 |  | no | no |  |  |  |  |
| Valiant VK | 1975 to 1976 |  | no | no |  |  |  |  |
| Valiant CL | 1976 to 1978 |  | no | no |  |  |  |  |
| Valiant CM | 1978 to 1981 | no | no | no |  |  |  |  |
| Chrysler by Chrysler CH, CJ and CK | 1971 to 1976 |  | no | no |  |  |  |  |
| Sigma GE | 1977 to 1980 |  | no | no |  |  |  |  |
| Royal AP1 to AP3 | 1957 to 1963 |  | no | no |  |  |  |  |
| Valiant Galant GA to GD | 1971 to 1977 |  | no | no |  |  |  |  |
| Lancer LA to LC | 1977 to 1981 | no | no | no |  |  |  |  |
| Scorpion GE to GH | 1976 to 1984 | no | no | no |  |  |  |  |
| Centura I | 1975 to 1978 |  | no | no |  |  |  |  |
| Valiant Charger VH-CL | 1971 to 1978 |  | no | no |  |  |  |  |

</details>

<details><summary>Ciimo (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 1.8 I | 2012 to 2016 | no | no | no | no | no | no | no |
| M-NV I | 2021 to 2024 | no | no |  | no | no | no | no |
| X-NV I | 2019 to 2024 | no | no |  | no | no | no | no |

</details>

<details><summary>Citroën (103)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 2CV I | 1948 to 1990 | yes | yes | no |  |  |  |  |
| Visa I | 1978 to 1988 | no | yes | no |  |  |  |  |
| GSA I | 1979 to 1986 | no | no | no |  |  |  |  |
| CX I | 1974 to 1991 | yes | partly | no |  |  |  |  |
| BX I | 1982 to 1994 | yes | yes | no |  |  |  |  |
| AX I | 1986 to 1998 | yes | yes | no |  |  |  |  |
| XM I | 1989 to 2000 | yes | yes | no | no |  | no | no |
| ZX I | 1991 to 1998 | yes | partly | no | no |  | no | no |
| Xantia I | 1993 to 2001 | yes | yes | no | no |  | no | no |
| Saxo I | 1996 to 2003 | yes | partly | no | no |  | no | no |
| Xsara I | 1997 to 2006 | yes | yes | no | no |  | no | no |
| Xsara Picasso I | 1999 to 2012 | yes | yes | no | no | yes | no | no |
| Evasion I | 1994 to 2002 | yes | partly | no | no |  | no | no |
| C5 I | 2001 to 2008 | yes | partly | no | no | yes | no | no |
| C5 II | 2008 to 2017 | yes | yes | no | no | yes | no | no |
| C5 X I | from 2021 | yes | yes | no | no | yes | no | no |
| C3 I | 2002 to 2009 | yes | partly | no | no | yes | no | yes |
| C3 II | 2009 to 2016 | yes | yes | no | no | yes | no | yes |
| C3 III | 2016 to 2024 | yes | yes | no | no | yes | no | yes |
| C3 IV | from 2024 | yes | yes | no | no | yes | no | no |
| C2 I | 2003 to 2009 | yes | partly | no | no | yes | no | no |
| C1 I | 2005 to 2014 | yes | yes | no | no | yes | no | no |
| C1 II | 2014 to 2022 | yes | yes | no | no | yes | no | no |
| C4 I | 2004 to 2010 | yes | partly | no | no | yes | no | yes |
| C4 II | 2010 to 2018 | yes | yes | no | no | yes | no | yes |
| C4 III | from 2020 | yes | yes | no | no | yes | no | no |
| C4 X I | from 2022 | yes | yes | no | yes | yes | no | no |
| C4 Picasso I | 2006 to 2013 | yes | partly | no | no | yes | no | no |
| C4 Picasso II | 2013 to 2022 | yes | no | no | no | yes | no | no |
| C4 Cactus I | 2014 to 2020 | yes | yes | no | no | yes | no | no |
| C6 I | 2005 to 2012 | yes | yes | no | no | yes | no | no |
| C8 I | 2002 to 2014 | yes | partly | no | no | yes | no | no |
| C-Crosser I | 2007 to 2012 | yes | partly | no | no | yes | no | no |
| C-Zero I | 2010 to 2020 | yes | yes |  | no | yes | no | no |
| C3 Aircross I | 2017 to 2024 | yes | yes | no | no | yes | no | no |
| C3 Aircross II | from 2025 | yes | yes | no | no | yes | no | no |
| C5 Aircross I | 2018 to 2025 | yes | yes | no | no | yes | no | no |
| C5 Aircross II | from 2025 | yes | no | no | no | yes | no | no |
| Berlingo I | 1996 to 2008 | yes | yes | no | no | yes | no | no |
| Berlingo II | 2008 to 2018 | yes | yes | no | no | yes | no | yes |
| Berlingo III | from 2018 | yes | yes | no | no | yes | no | yes |
| Jumpy I | 1995 to 2007 | yes | no | no | no |  | no | no |
| Jumpy II | 2007 to 2016 | yes | yes | no | no | yes | no | no |
| Jumpy III | from 2016 | yes | yes | no | no | yes | no | no |
| Jumper I | 1994 to 2006 | yes | no | no | no |  | no | no |
| Jumper II | from 2006 | yes | no | no | no | yes | no | no |
| Ami I | from 2020 | yes | partly |  |  |  |  |  |
| Nemo I | 2008 to 2018 | yes | yes | no | no | yes | no | no |
| C3 Pluriel I | 2003 to 2010 | yes | yes | no | no | yes | no | no |
| C3 Picasso I | 2009 to 2017 | yes | partly | no | no | yes | no | no |
| C4 Aircross I | 2012 to 2017 | yes | yes | no | no | yes | no | no |
| C-Elysée I | 2012 to 2022 | yes | no | no | no | yes | no | no |
| Basalt I | from 2024 | no | no | no | no | yes | no | no |
| C4 Lounge I | 2012 to 2021 | no | no | no | no | yes | no | no |
| 3CV (Argentina) I | 1969 to 1980 |  | no | no |  |  |  |  |
| C3 (Latin America) III | from 2022 | no | no | no | no | yes | no | no |
| C3 Aircross (Latin America) I | 2010 to 2021 | no | no | no | no | yes | no | no |
| C3 Aircross (Latin America) II | from 2023 | no | no | no | no | yes | no | no |
| DS I | 1955 to 1975 |  | partly | no |  |  |  |  |
| Traction Avant I | 1934 to 1957 |  | yes | no |  |  |  |  |
| Dyane I | 1967 to 1983 | no | yes | no |  |  |  |  |
| Méhari I | 1968 to 1987 | no | yes | no |  |  |  |  |
| C25 I | 1981 to 1993 | yes | no | no |  |  |  |  |
| C15 I | 1984 to 2006 | no | partly | no | no |  | no | no |
| Acadiane I | 1977 to 1987 | no | yes | no |  |  |  |  |
| H I | 1947 to 1981 | no | no | no |  |  |  |  |
| Ami 6 I | 1961 to 1969 |  | yes | no |  |  |  |  |
| Ami 8 I | 1969 to 1978 |  | partly | no |  |  |  |  |
| GS I | 1970 to 1979 |  | partly | no |  |  |  |  |
| GS Birotor I | 1973 to 1975 |  | partly | no |  |  |  |  |
| SM I | 1970 to 1975 |  | yes | no |  |  |  |  |
| 2CV Fourgonnette I | 1951 to 1981 | no | partly | no |  |  |  |  |
| C35 I | 1974 to 1992 | no | no | no |  |  |  |  |
| LNA I | 1976 to 1986 | no | yes | no |  |  |  |  |
| Axel I | 1984 to 1990 | no | yes | no |  |  |  |  |
| Rosalie I | 1932 to 1938 |  | partly | no |  |  |  |  |
| C4 1928 | 1930 to 1932 |  | no | no |  |  |  |  |
| C6 1928 | 1930 to 1932 |  | no | no |  |  |  |  |
| M35 I | 1969 to 1971 |  | yes | no |  |  |  |  |
| Bijou I | 1959 to 1964 |  | yes | no |  |  |  |  |
| TUB I | 1939 to 1941 |  | partly | no |  |  |  |  |
| E-Méhari I | 2016 to 2019 | yes | yes |  | no | yes | no | no |
| FAF I | 1973 to 1981 | no | yes | no |  |  |  |  |
| 3CV (Chile) Citroneta | 1953 to 1979 |  | no | no |  |  |  |  |
| C3 (Brazil) I | 2003 to 2012 | no | no | no | no | yes | no | no |
| C3 (Brazil) II | 2012 to 2020 | no | no | no | no | yes | no | no |
| C4 (Argentina) I | 2007 to 2015 | no | no | no | no | yes | no | no |
| C4 Sedan (Russia) I | 2014 to 2022 | no | no | no | no | yes | no | no |
| Berlingo (Argentina) I | 1998 to 2026 | no | no | no | no | yes | no | no |
| Jumper (Brazil) I | 2000 to 2016 | no | no | no | no | yes | no | no |
| Fukang I | 1992 to 2009 | no | no | no | no | yes | no | no |
| Elysée I | 2002 to 2013 | no | yes | no | no | yes | no | no |
| C2 (China) I | 2006 to 2013 | no | no | no | no | yes | no | no |
| C-Triomphe I | 2006 to 2016 | no | no | no | no | yes | no | no |
| C-Quatre I | 2009 to 2015 | no | no | no | no | yes | no | no |
| C4 (China) Sedan | 2015 to 2019 | no | no | no | no | yes | no | no |
| C4L I | 2012 to 2020 | no | no | no | no | yes | no | no |
| C5 (China) II | 2008 to 2021 | no | yes | no | no | yes | no | no |
| C6 (China) II | 2016 to 2023 | no | no | no | no | yes | no | no |
| C3-XR I | from 2014 | no | partly | no | no | yes | no | no |
| C3L I | 2020 to 2021 | no | no | no | no | yes | no | no |
| C4 Aircross (China) I | 2018 to 2020 | no | no | no | no | yes | no | no |
| C4 Cactus (Brazil) I | 2018 to 2024 | no | no | no | no | yes | no | no |

</details>

<details><summary>CityEL (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| CityEL I | 1987 to 2018 | no | no |  | no | no | no | no |

</details>

<details><summary>Cizeta (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| V16T I | 1991 to 2003 | no | yes | no |  |  |  |  |

</details>

<details><summary>Clenet (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Series I I | 1975 to 1979 |  | yes | no |  |  |  |  |
| Series II II | 1979 to 1982 | no | yes | no |  |  |  |  |

</details>

<details><summary>CMC (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Veryca I | from 2000 | no | no | no | no | no | no | no |
| Zinger I | from 2005 | no | no | no | no | no | no | no |

</details>

<details><summary>Coda (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Coda I | 2012 to 2013 | no | no |  | no | no | no | no |

</details>

<details><summary>Commuter Vehicles (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Comuta-Car I | 1979 to 1982 | no | no |  |  |  |  |  |

</details>

<details><summary>Consulier (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| GTP I | 1988 to 1993 | no | no | no |  |  |  |  |

</details>

<details><summary>Cony (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Guppy I | 1961 to 1961 |  | partly | no |  |  |  |  |

</details>

<details><summary>Corbin (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Sparrow I | 1999 to 2003 | no | no |  |  |  |  |  |

</details>

<details><summary>Covini (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| C6W I | 2004 to 2016 | no | partly | no | no | no | no | no |

</details>

<details><summary>Cowin (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| C3 I | 2014 to 2020 | no | partly | no | no | no | no | no |
| X3 I | 2016 to 2022 | no | yes | no | no | no | no | no |

</details>

<details><summary>Cupra (7)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Ateca I | 2018 to 2024 | yes | yes | no | no | yes | yes | partly |
| Leon IV | from 2020 | yes | no | no | yes | yes | yes | partly |
| Formentor I | from 2020 | yes | yes | no | yes | yes | yes | partly |
| Born I | from 2021 | yes | yes |  | yes | yes | yes | partly |
| Tavascan I | from 2024 | yes | yes |  | yes | yes | yes | partly |
| Terramar I | from 2024 | yes | yes | no | yes | yes | yes | partly |
| Raval I | from 2026 | yes | yes |  | no | yes | yes | no |

</details>

<details><summary>Czinger (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 21C I | from 2021 | no | no | no | no | no | no | no |

</details>

<details><summary>Dacia (26)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 1300 I | 1969 to 1984 | no | yes | no |  |  |  |  |
| Logan I | 2004 to 2012 | yes | partly | no | no | yes | no | no |
| Logan II | 2012 to 2020 | yes | yes | no | no | yes | no | no |
| Logan III | from 2020 | no | yes | no | no | yes | no | no |
| Sandero I | 2008 to 2012 | yes | yes | no | yes | yes | no | no |
| Sandero II | 2012 to 2020 | yes | yes | yes | yes | yes | no | no |
| Sandero III | from 2020 | yes | yes | no | yes | yes | no | no |
| Duster I | 2010 to 2017 | yes | yes | no | yes | yes | no | no |
| Duster II | 2017 to 2024 | yes | yes | no | yes | yes | no | no |
| Duster III | from 2024 | yes | yes | no | yes | yes | no | no |
| Lodgy I | 2012 to 2022 | yes | yes | no | no | yes | no | no |
| Dokker I | 2012 to 2021 | yes | yes | no | yes | yes | no | no |
| Jogger I | from 2021 | yes | yes | no | no | yes | no | no |
| Spring I | from 2021 | yes | yes |  | yes | yes | no | no |
| Spring II | from 2026 | no | no |  | yes | yes | no | no |
| Bigster I | from 2025 | yes | yes | no | no | yes | no | no |
| Striker I | from 2026 | no | no | no | no | yes | no | no |
| 1100 I | 1968 to 1971 |  | yes | no |  |  |  |  |
| 1310 I | 1979 to 2004 | no | no | no |  |  |  |  |
| 1320 I | 1987 to 1990 | no | no | no |  |  |  |  |
| 1325 I | 1991 to 1996 | no | no | no |  |  |  |  |
| 500 Lastun I | 1988 to 1991 | no | no | no |  |  |  |  |
| Nova I | 1995 to 2000 | no | yes | no |  |  |  |  |
| SupeRNova I | 2000 to 2003 | no | yes | no | no |  | no | no |
| Solenza I | 2003 to 2005 | no | yes | no | no |  | no | no |
| Pick-Up I | 1975 to 2006 | no | partly | no |  |  |  |  |

</details>

<details><summary>Dacon (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 828 I | 1983 to 1994 | no | no | no |  |  |  |  |

</details>

<details><summary>Dadi (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Shuttle I | 2005 to 2012 | yes | no | no | no | no | no | no |
| Smoothing I | 2006 to 2012 | yes | no | no | no | no | no | no |

</details>

<details><summary>Daewoo (25)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Espero I | 1990 to 1999 | yes | yes | no | no |  | no | no |
| Tico I | 1991 to 2001 | yes | yes | no | no |  | no | no |
| Lanos T100 | 1997 to 2020 | yes | yes | no | no | no | no | no |
| Nubira J100 | 1997 to 2003 | yes | yes | no | no |  | no | no |
| Leganza V100 | 1997 to 2002 | yes | yes | no | no |  | no | no |
| Matiz M100 | 1998 to 2005 | yes | yes | no | no |  | no | no |
| Tacuma U100 | 2000 to 2004 | yes | yes | no | no |  | no | no |
| Kalos T200 | 2002 to 2004 | yes | yes | no | no |  | no | no |
| Evanda V200 | 2000 to 2004 | yes | yes | no | no |  | no | no |
| Lacetti J200 | 2003 to 2004 | yes | yes | no | no |  | no | no |
| Royale I | 1972 to 1978 |  | no | no |  |  |  |  |
| Royale II | 1978 to 1993 | no | no | no |  |  |  |  |
| Maepsy I | 1977 to 1989 | no | no | no |  |  |  |  |
| LeMans I | 1986 to 1997 | no | no | no |  |  |  |  |
| Prince I | 1991 to 1999 | yes | yes | no |  |  |  |  |
| Arcadia I | 1994 to 1999 | no | no | no |  |  |  |  |
| Damas I | 1991 to 2021 | yes | partly | no | no | no | no | no |
| Matiz M200 | 2005 to 2009 | no | no | no | no | no | no | no |
| Matiz (Uzbekistan) M150 | 2000 to 2016 | yes | no | no | no | no | no | no |
| Tosca V250 | 2006 to 2011 | no | yes | no | no | no | no | no |
| Winstorm C100 | 2006 to 2011 | yes | no | no | no | no | no | no |
| Lacetti Premiere J300 | 2008 to 2011 | no | no | no | no | no | no | no |
| Gentra T250 | 2005 to 2011 | no | no | no | no | no | no | no |
| Gentra J200 | 2013 to 2015 | yes | no | no | no | no | no | no |
| Nexia I | 1994 to 2016 | yes | partly | no | no | no | no | no |

</details>

<details><summary>DAF (7)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 600 I | 1959 to 1963 |  | yes | no |  |  |  |  |
| Daffodil I | 1961 to 1967 |  | partly | no |  |  |  |  |
| 33 I | 1967 to 1974 |  | yes | no |  |  |  |  |
| 44 I | 1966 to 1974 |  | yes | no |  |  |  |  |
| 46 I | 1974 to 1976 |  | yes | no |  |  |  |  |
| 55 I | 1967 to 1972 |  | yes | no |  |  |  |  |
| 66 I | 1972 to 1975 |  | yes | no |  |  |  |  |

</details>

<details><summary>Daihatsu (104)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Charade G11 | 1983 to 1987 | no | no | no |  |  |  |  |
| Charade G100 | 1987 to 1993 | no | no | no |  |  |  |  |
| Charade G200 | 1993 to 2000 | no | partly | no | no |  | no | no |
| Cuore L200 | 1990 to 1995 | no | no | no |  |  |  |  |
| Cuore L500 | 1995 to 1998 | no | no | no | no |  | no | no |
| Cuore L700 | 1998 to 2003 | no | partly | no | no |  | no | no |
| Cuore L250 | 2003 to 2007 | no | yes | no | no |  | no | partly |
| Cuore L276 | 2007 to 2012 | no | no | no | no | no | no | partly |
| Sirion M1 | 1998 to 2004 | no | partly | no | no |  | no | no |
| Sirion M3 | 2005 to 2013 | no | yes | no | no | no | no | partly |
| Terios J1 | 1997 to 2005 | no | partly | no | no |  | no | no |
| Terios J2 | 2006 to 2017 | yes | partly | no | partly | no | no | partly |
| YRV M2 | 2000 to 2005 | no | yes | no | no |  | no | no |
| Materia M4 | 2006 to 2011 | no | yes | no | no | no | no | partly |
| Copen L880 | 2002 to 2012 | no | yes | no | no | no | no | no |
| Feroza F300 | 1988 to 1999 | no | yes | no | no |  | no | no |
| Applause A101 | 1989 to 2000 | no | yes | no | no |  | no | no |
| Gran Move G300 | 1996 to 2002 | no | yes | no | no |  | no | no |
| Trevis L650 | 2006 to 2011 | no | yes | no | no | no | no | partly |
| Cuore L55 | 1980 to 1985 | no | no | no |  |  |  |  |
| Cuore L70 | 1985 to 1990 | no | no | no |  |  |  |  |
| Mira Gino L700 | 1999 to 2004 | no | no | no | no |  | no | no |
| Mira Gino L650 | 2004 to 2009 | no | no | no | no | no | no | no |
| Mira Cocoa L675 | 2009 to 2018 | no | yes | no | no | no | no | no |
| Mira e:S LA300 | 2011 to 2017 | no | no | no | no | no | no | no |
| Mira e:S LA350 | from 2017 | no | no | no | no | no | no | no |
| Mira Tocot LA550 | 2018 to 2023 | no | yes | no | no | no | no | no |
| Move L600 | 1995 to 1998 | no | partly | no |  |  |  |  |
| Move L900 | 1998 to 2002 | no | partly | no | no |  | no | no |
| Move L150 | 2002 to 2006 | no | no | no | no |  | no | no |
| Move L175 | 2006 to 2010 | no | no | no | no | no | no | no |
| Move LA100 | 2010 to 2014 | no | no | no | no | no | no | no |
| Move LA150 | 2014 to 2023 | no | no | no | no | no | no | no |
| Move LA850 | from 2025 | no | no | no | no | no | no | no |
| Move Canbus LA800 | 2016 to 2022 | no | no | no | no | no | no | no |
| Move Canbus LA850 | from 2022 | no | no | no | no | no | no | no |
| Move Conte L575 | 2008 to 2017 | no | yes | no | no | no | no | no |
| Move Latte L550 | 2004 to 2009 | no | yes | no | no | no | no | no |
| Tanto L350 | 2003 to 2007 | no | no | no | no |  | no | no |
| Tanto L375 | 2007 to 2013 | no | no | no | no | no | no | no |
| Tanto LA600 | 2013 to 2019 | no | no | no | no | no | no | no |
| Tanto LA650 | from 2019 | no | no | no | no | no | no | no |
| Tanto Exe L455 | 2009 to 2015 | no | yes | no | no | no | no | no |
| Hijet L35 | 1960 to 1966 |  | no | no |  |  |  |  |
| Hijet S35 | 1964 to 1968 |  | no | no |  |  |  |  |
| Hijet S37 | 1968 to 1972 |  | no | no |  |  |  |  |
| Hijet S38 | 1971 to 1981 | no | no | no |  |  |  |  |
| Hijet S60 | 1977 to 1981 | no | no | no |  |  |  |  |
| Hijet S65 | 1981 to 2002 | no | no | no |  |  |  |  |
| Hijet S80 | 1986 to 2002 | no | no | no |  |  |  |  |
| Hijet S100 | 1994 to 1999 | no | no | no |  |  |  |  |
| Hijet S200 | 1999 to 2014 | no | no | no | partly | no | no | no |
| Hijet S320 | 2004 to 2021 | no | no | no | partly | no | no | no |
| Hijet S700 | from 2021 | no | no | no | yes | no | no | no |
| Hijet S500 | from 2014 | no | no | no | yes | no | no | no |
| Zebra S88 | 1986 to 1996 | no | no | no |  |  |  |  |
| Zebra S90 | 1995 to 2007 | no | no | no |  |  |  |  |
| Gran Max S400 | from 2007 | no | no | no | no | no | no | no |
| Luxio S400 | from 2009 | no | yes | no | no | no | no | no |
| Xenia F600 | 2003 to 2011 | no | no | no | no | no | no | no |
| Xenia F650 | 2011 to 2023 | no | no | no | no | no | no | no |
| Xenia W100 | from 2021 | no | no | no | no | no | no | no |
| Sigra B400 | from 2016 | no | yes | no | no | no | no | no |
| Ayla B100 | 2013 to 2023 | no | no | no | no | no | no | no |
| Ayla A350 | from 2023 | no | no | no | no | no | no | no |
| Terios F800 | from 2017 | no | no | no | yes | no | no | no |
| Terios Kid J111 | 1998 to 2012 | no | yes | no | no | no | no | no |
| Taruna F500 | 1999 to 2006 | no | no | no | no |  | no | no |
| Rocky A200 | from 2019 | no | yes | no | no | no | no | no |
| Rugger F70 | 1984 to 2007 | no | no | no | no |  | no | no |
| Taft F10 | 1974 to 1984 | no | no | no |  |  |  |  |
| Taft LA900 | from 2020 | no | yes | no | no | no | no | no |
| Boon M600 | 2010 to 2016 | no | no | no | no | no | no | no |
| Boon M700 | 2016 to 2023 | no | no | no | no | no | no | no |
| Boon Luminas M502 | 2008 to 2012 | no | yes | no | no | no | no | no |
| Sirion M600 | 2011 to 2018 | no | no | no | no | no | no | no |
| Sirion M800 | from 2018 | no | no | no | no | no | no | no |
| Thor M900 | from 2016 | no | yes | no | no | no | no | no |
| Cast LA250 | 2015 to 2023 | no | yes | no | no | no | no | no |
| Wake LA700 | 2014 to 2022 | no | yes | no | no | no | no | no |
| Copen LA400 | 2014 to 2026 | no | no | no | no | no | no | no |
| Esse L235 | 2005 to 2011 | no | yes | no | no | no | no | no |
| Sonica L405 | 2006 to 2009 | no | yes | no | no | no | no | no |
| Naked L750 | 1999 to 2003 | no | yes | no | no |  | no | no |
| Max L950 | 2001 to 2005 | no | yes | no | no |  | no | no |
| Opti L300 | 1992 to 1998 | no | no | no |  |  |  |  |
| Opti L800 | 1998 to 2002 | no | no | no | no |  | no | no |
| Leeza L100 | 1986 to 1993 | no | yes | no |  |  |  |  |
| Midget MP | 1957 to 1972 |  | no | no |  |  |  |  |
| Midget K100 | 1996 to 2001 | no | no | no | no |  | no | no |
| Charade G10 | 1977 to 1983 | no | no | no |  |  |  |  |
| Charmant A10 | 1974 to 1981 | no | no | no |  |  |  |  |
| Charmant A35 | 1981 to 1988 | no | no | no |  |  |  |  |
| Fellow L37 | 1966 to 1970 |  | yes | no |  |  |  |  |
| Fellow Max L38 | 1970 to 1976 |  | yes | no |  |  |  |  |
| Max Cuore L40 | 1976 to 1980 |  | no | no |  |  |  |  |
| Consorte EP30 | 1969 to 1977 |  | yes | no |  |  |  |  |
| Compagno F30 | 1963 to 1970 |  | yes | no |  |  |  |  |
| Altis XV20 | 2000 to 2001 | no | no | no | no |  | no | no |
| Altis XV30 | 2001 to 2006 | no | no | no | no |  | no | no |
| Altis XV40 | 2006 to 2011 | no | no | no | no | no | no | no |
| Altis XV50 | 2012 to 2017 | no | no | no | no | no | no | no |
| Altis XV70 | 2017 to 2023 | no | no | no | no | no | no | no |
| Mebius ZVW41 | 2013 to 2021 | no | yes | no | no | no | no | no |

</details>

<details><summary>Daimler (24)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Fifteen I | 1932 to 1935 |  | no | no |  |  |  |  |
| DB18 I | 1939 to 1953 |  | no | no |  |  |  |  |
| DE I | 1946 to 1953 |  | no | no |  |  |  |  |
| Regency I | 1951 to 1958 |  | no | no |  |  |  |  |
| Conquest I | 1953 to 1958 |  | no | no |  |  |  |  |
| Majestic I | 1958 to 1962 |  | no | no |  |  |  |  |
| Majestic Major I | 1960 to 1968 |  | no | no |  |  |  |  |
| SP250 I | 1959 to 1964 |  | no | no |  |  |  |  |
| V8-250 I | 1962 to 1969 |  | no | no |  |  |  |  |
| Sovereign 420 | 1966 to 1969 |  | no | no |  |  |  |  |
| Sovereign Series I | 1969 to 1973 |  | no | no |  |  |  |  |
| Sovereign Series II | 1973 to 1979 |  | no | no |  |  |  |  |
| Sovereign Series III | 1979 to 1983 | no | no | no |  |  |  |  |
| 4.2 Series III | 1983 to 1987 | no | no | no |  |  |  |  |
| Double-Six Series I | 1972 to 1973 |  | no | no |  |  |  |  |
| Double-Six Series II | 1973 to 1979 |  | no | no |  |  |  |  |
| Double-Six Series III | 1979 to 1992 | no | no | no |  |  |  |  |
| Double-Six XJ81 | 1993 to 1994 | no | no | no |  |  |  |  |
| Double-Six X305 | 1994 to 1997 | no | no | no | no |  | no | no |
| DS420 I | 1968 to 1992 | no | no | no |  |  |  |  |
| 4.0 XJ40 | 1986 to 1994 | no | no | no |  |  |  |  |
| Six X300 | 1994 to 1997 | no | no | no | no |  | no | no |
| Eight X308 | 1997 to 2002 | no | no | no | no |  | no | no |
| Super Eight X350 | 2005 to 2009 | no | no | no | no | no | no | no |

</details>

<details><summary>Dallara (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Stradale I | from 2017 | no | partly | no | no | no | no | no |

</details>

<details><summary>Dangel (7)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Boxer 4x4 I | 2015 to 2016 | no | no | no | no | no | no | no |
| Combo 4x4 I | 2024 to 2024 | no | yes | no | no | no | no | no |
| Ducato 4x4 I | 2012 to 2016 | no | no | no | no | no | no | no |
| Expert 4x4 I | 2015 to 2020 | no | no | no | no | no | no | no |
| Jumper 4x4 I | 2016 to 2016 | no | no | no | no | no | no | no |
| Jumpy 4x4 I | 2016 to 2017 | no | yes | no | no | no | no | no |
| Partner 4x4 I | 2013 to 2024 | no | no | no | no | no | no | no |

</details>

<details><summary>Datsun (49)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 280Z S30 | 1975 to 1978 |  | no | no |  |  |  |  |
| 1000 110 | 1955 to 1957 |  | no | no |  |  |  |  |
| 1000 210 | 1957 to 1959 |  | no | no |  |  |  |  |
| 1200 Pickup B120 | 1971 to 2008 | no | no | no | no | yes | yes | no |
| 240Z S30 | 1969 to 1973 |  | no | no |  |  |  |  |
| 260Z S30 | 1974 to 1978 |  | no | no |  |  |  |  |
| 280ZX S130 | 1978 to 1983 | no | partly | no |  |  |  |  |
| Bluebird 310 | 1959 to 1963 |  | no | no |  |  |  |  |
| Bluebird 410 | 1963 to 1967 |  | no | no |  |  |  |  |
| Bluebird 510 | 1967 to 1973 |  | no | no |  |  |  |  |
| Bluebird 610 | 1971 to 1977 |  | no | no |  |  |  |  |
| Bluebird 810 | 1976 to 1980 |  | no | no |  |  |  |  |
| Cherry E10 | 1970 to 1977 |  | no | no |  |  |  |  |
| Cherry F10 | 1974 to 1978 |  | no | no |  |  |  |  |
| Cherry N10 | 1978 to 1982 | no | no | no |  |  |  |  |
| DA DA | 1947 to 1950 |  | yes | no |  |  |  |  |
| DB DB | 1948 to 1954 |  | no | no |  |  |  |  |
| DC-3 DC-3 | 1952 to 1952 |  | partly | no |  |  |  |  |
| DS DS | 1950 to 1954 |  | no | no |  |  |  |  |
| Go AD0 | 2014 to 2022 | no | yes | no | no | yes | yes | no |
| Roadster I | 1932 to 1941 |  | no | no |  |  |  |  |
| Sports S211 | 1959 to 1960 |  | no | no |  |  |  |  |
| Sports SPL212 | 1960 to 1962 |  | no | no |  |  |  |  |
| Sports SP310 | 1963 to 1965 |  | no | no |  |  |  |  |
| Sports SP311 | 1965 to 1970 |  | no | no |  |  |  |  |
| Sports SR311 | 1967 to 1970 |  | no | no |  |  |  |  |
| Stanza T11 | 1981 to 1986 | no | no | no |  |  |  |  |
| Sunny B10 | 1966 to 1969 |  | no | no |  |  |  |  |
| Sunny B110 | 1970 to 1973 |  | no | no |  |  |  |  |
| Sunny B210 | 1973 to 1977 |  | no | no |  |  |  |  |
| Sunny B310 | 1977 to 1982 | no | no | no |  |  |  |  |
| Truck 1121 | 1946 to 1955 |  | no | no |  |  |  |  |
| Truck 120 | 1955 to 1961 |  | no | no |  |  |  |  |
| Truck 320 | 1961 to 1965 |  | no | no |  |  |  |  |
| Truck 520 | 1965 to 1972 |  | no | no |  |  |  |  |
| Truck 620 | 1972 to 1979 |  | no | no |  |  |  |  |
| Truck 720 | 1979 to 1993 | no | no | no |  |  |  |  |
| Type 11 11 | 1932 to 1932 |  | partly | no |  |  |  |  |
| Type 12 12 | 1933 to 1933 |  | partly | no |  |  |  |  |
| Type 13 13 | 1934 to 1935 |  | partly | no |  |  |  |  |
| Type 14 14 | 1935 to 1936 |  | yes | no |  |  |  |  |
| Type 15 15 | 1936 to 1937 |  | partly | no |  |  |  |  |
| Type 16 16 | 1937 to 1938 |  | partly | no |  |  |  |  |
| Type 17 17 | 1938 to 1944 |  | partly | no |  |  |  |  |
| Violet 710 | 1973 to 1978 |  | no | no |  |  |  |  |
| Violet A10 | 1977 to 1984 | no | no | no |  |  |  |  |
| mi-DO BD0 | 2015 to 2020 | no | yes | no | no | yes | yes | no |
| on-DO BD0 | 2014 to 2020 | no | yes | no | no | yes | yes | no |
| redi-GO CD0 | 2016 to 2022 | no | yes | no | no | yes | yes | no |

</details>

<details><summary>Dayun (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Yuanzhi M1 I | from 2021 | no | no |  | no | no | no | no |
| Yuehu ES3 I | from 2021 | no | no |  | no | no | no | no |

</details>

<details><summary>De La Chapelle (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 55 I | from 1985 | no | no | no | no | no | no | no |

</details>

<details><summary>De Tomaso (7)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Deauville I | 1971 to 1985 | no | yes | no |  |  |  |  |
| Guarà I | 1994 to 2004 | no | partly | no |  |  |  |  |
| Longchamp I | 1972 to 1989 | no | yes | no |  |  |  |  |
| Mangusta I | 1967 to 1971 |  | yes | no |  |  |  |  |
| P72 I | from 2024 | no | no | no | no | no | no | no |
| Pantera I | 1971 to 1992 | no | yes | no |  |  |  |  |
| Vallelunga I | 1964 to 1967 |  | yes | no |  |  |  |  |

</details>

<details><summary>Dearcc (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| EV10 I | 2017 to 2018 | no | partly |  | no | no | no | no |

</details>

<details><summary>Deepal (6)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| S05 I | from 2026 | yes | yes | no | no | no | no | no |
| S07 I | from 2026 | yes | yes |  | yes | no | no | no |
| G318 I | from 2024 | no | partly | no | no | no | no | no |
| L06 I | from 2025 | no | no | no | no | no | no | no |
| S09 I | from 2025 | no | partly | no | no | no | no | no |
| SL03 I | from 2022 | no | no | no | no | no | no | no |

</details>

<details><summary>DeLorean (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| DMC-12 I | 1981 to 1983 | no | yes | no |  |  |  |  |

</details>

<details><summary>Denza (14)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 500 I | 2014 to 2019 | no | no |  | no | no | no | no |
| B5 I | from 2023 | yes | no | no | no | no | no | no |
| B8 I | from 2024 | yes | partly | no | no | no | no | no |
| D9 I | from 2022 | no | yes | no | no | no | no | no |
| N7 I | 2023 to 2026 | no | no |  | no | no | no | no |
| N8 I | 2019 to 2021 | no | no | no | no | no | no | no |
| N8 II | from 2026 | no | no | no | no | no | no | no |
| N8L I | from 2025 | no | no | no | no | no | no | no |
| N9 I | from 2025 | no | yes | no | no | no | no | no |
| Z I | from 2026 | no | no |  | no | no | no | no |
| Z9 I | from 2024 | yes | no | no | no | no | no | no |
| Z9S I | from 2026 | no | no |  | no | no | no | no |
| X I | 2019 to 2021 | no | no | no | no | no | no | no |
| B3 I | from 2026 | no | no |  | no | no | no | no |

</details>

<details><summary>DeSoto (10)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Airflow SE to S2 | 1934 to 1936 |  | no | no |  |  |  |  |
| Airstream SF and S1 | 1935 to 1936 |  | no | no |  |  |  |  |
| Adventurer I | 1956 to 1960 |  | no | no |  |  |  |  |
| Rebel (South Africa) I | 1961 to 1963 |  | no | no |  |  |  |  |
| Custom I | 1946 to 1952 |  | no | no |  |  |  |  |
| Diplomat I | 1946 to 1962 |  | yes | no |  |  |  |  |
| Firedome I | 1952 to 1959 |  | no | no |  |  |  |  |
| Fireflite I | 1955 to 1960 |  | no | no |  |  |  |  |
| Firesweep I | 1957 to 1959 |  | no | no |  |  |  |  |
| Powermaster I | 1953 to 1954 |  | partly | no |  |  |  |  |

</details>

<details><summary>Devaux (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Coupe I | from 2006 | no | no | no | no | no | no | no |

</details>

<details><summary>Devrim (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Devrim I | 1961 to 1961 |  | no | no |  |  |  |  |

</details>

<details><summary>DFSK (9)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| C-Series I | from 2009 | yes | no | no | no | no | no | no |
| K-Series I | from 2005 | no | no | no | no | no | no | no |
| Fengon 380 I | from 2022 | no | no | no | no | no | no | no |
| Fengon 500 I | from 2019 | yes | yes | no | no | no | no | no |
| Fengon 580 I | from 2016 | no | no | no | no | no | no | no |
| Fengon 580 II | from 2021 | no | no | no | no | no | no | no |
| Fengon ix5 I | from 2018 | no | no | no | no | no | no | no |
| Fengon ix7 I | from 2019 | no | no | no | no | no | no | no |
| Fengon Mini EV I | from 2022 | no | no |  | no | no | no | no |

</details>

<details><summary>DKW (11)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| F 10 I | 1949 to 1950 |  | yes | no |  |  |  |  |
| F 102 I | 1964 to 1966 |  | yes | no |  |  |  |  |
| F 11 / F 12 I | 1963 to 1965 |  | partly | no |  |  |  |  |
| F 8 I | 1939 to 1942 |  | partly | no |  |  |  |  |
| F 89 I | 1950 to 1954 |  | no | no |  |  |  |  |
| F 91 I | 1953 to 1955 |  | no | no |  |  |  |  |
| F 93 / F 94 I | 1955 to 1959 |  | no | no |  |  |  |  |
| Junior I | 1959 to 1963 |  | partly | no |  |  |  |  |
| Monza I | 1956 to 1958 |  | yes | no |  |  |  |  |
| Munga I | 1956 to 1968 |  | partly | no |  |  |  |  |
| Schnellaster I | 1949 to 1962 |  | no | no |  |  |  |  |

</details>

<details><summary>Dodge (145)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Neon I | 1994 to 1999 | yes | no | no | no |  | yes | no |
| Neon II | 2000 to 2005 | yes | no | no | no |  | yes | partly |
| Caliber I | 2006 to 2012 | yes | yes | no | partly | yes | yes | partly |
| Dart I | 2013 to 2016 | yes | yes | no | yes | yes | yes | partly |
| Avenger II | 2007 to 2014 | yes | partly | no | no | yes | yes | partly |
| Stratus I | 1995 to 2000 | yes | no | no | no |  | yes | partly |
| Intrepid II | 1998 to 2004 | yes | no | no | no |  | yes | partly |
| Charger VI | 2006 to 2010 | yes | no | no | yes | yes | yes | partly |
| Charger VII | 2011 to 2023 | yes | no | no | yes | yes | yes | partly |
| Charger VIII | from 2024 | yes | yes | no | yes | yes | yes | partly |
| Challenger III | 2008 to 2023 | yes | no | no | yes | yes | yes | partly |
| Magnum I | 2005 to 2008 | yes | partly | no | no | yes | yes | partly |
| Viper I | 1992 to 2002 | yes | no | no | no |  | yes | no |
| Viper III | 2003 to 2010 | yes | no | no | no | yes | yes | partly |
| Viper V | 2013 to 2017 | yes | no | no | no | yes | yes | partly |
| Caravan III | 1996 to 2000 | yes | no | no | no |  | yes | partly |
| Caravan IV | 2001 to 2007 | yes | no | no | no |  | yes | partly |
| Grand Caravan V | 2008 to 2020 | yes | no | no | yes | yes | yes | partly |
| Journey I | 2008 to 2020 | yes | yes | no | partly | yes | yes | partly |
| Nitro I | 2007 to 2011 | yes | yes | no | no | yes | yes | partly |
| Durango I | 1998 to 2003 | yes | no | no | yes |  | yes | partly |
| Durango II | 2004 to 2009 | yes | no | no | yes | yes | yes | partly |
| Durango III | from 2011 | yes | partly | no | yes | yes | yes | partly |
| Dakota II | 1997 to 2004 | yes | no | no | yes |  | yes | partly |
| Dakota III | 2005 to 2011 | yes | no | no | yes | yes | yes | partly |
| Ram II | 1994 to 2001 | yes | no | no | no |  | yes | partly |
| Ram III | 2002 to 2008 | yes | no | no | no | yes | yes | partly |
| Hornet I | 2023 to 2025 | yes | no | no | yes | yes | yes | partly |
| Stratus II | 2001 to 2006 | yes | no | no | no |  | yes | no |
| Avenger I | 1995 to 2000 | yes | no | no | no |  | yes | no |
| Intrepid I | 1993 to 1997 | yes | no | no | no |  | yes | no |
| Ram Van III | 1994 to 2003 | yes | no | no | no |  | yes | no |
| Sprinter (USA) T1N | 2003 to 2006 | yes | no | no | no |  | yes | no |
| Sprinter (USA) W906 | 2007 to 2009 | yes | no | no | no | yes | yes | no |
| Kingsway I | 1940 to 1959 |  | no | no |  |  |  |  |
| Husky (Europe) I | 1970 to 1979 |  | no | no |  |  |  |  |
| 50 Series I | 1979 to 1993 | no | no | no |  |  |  |  |
| SpaceVan I | 1967 to 1978 |  | no | no |  |  |  |  |
| Coronet I | 1949 to 1952 |  | no | no |  |  |  |  |
| Coronet II | 1953 to 1954 |  | no | no |  |  |  |  |
| Coronet III | 1955 to 1956 |  | no | no |  |  |  |  |
| Coronet IV | 1957 to 1959 |  | no | no |  |  |  |  |
| Coronet V | 1965 to 1970 |  | no | no |  |  |  |  |
| Coronet VI | 1971 to 1974 |  | no | no |  |  |  |  |
| Coronet VII | 1975 to 1976 |  | no | no |  |  |  |  |
| Meadowbrook I | 1949 to 1954 |  | no | no |  |  |  |  |
| Wayfarer I | 1949 to 1952 |  | partly | no |  |  |  |  |
| Royal I | 1954 to 1954 |  | no | no |  |  |  |  |
| Royal II | 1955 to 1956 |  | no | no |  |  |  |  |
| Royal III | 1957 to 1959 |  | no | no |  |  |  |  |
| Custom Royal I and II | 1955 to 1959 |  | partly | no |  |  |  |  |
| Custom D24 | 1946 to 1949 |  | no | no |  |  |  |  |
| Lancer I | 1961 to 1962 |  | no | no |  |  |  |  |
| Lancer II | 1985 to 1989 | yes | no | no |  |  |  |  |
| Matador I | 1960 to 1960 |  | partly | no |  |  |  |  |
| Polara I | 1960 to 1961 |  | no | no |  |  |  |  |
| Polara II | 1962 to 1964 |  | no | no |  |  |  |  |
| Polara III | 1965 to 1968 |  | no | no |  |  |  |  |
| Polara IV | 1969 to 1973 |  | no | no |  |  |  |  |
| Dart A | 1960 to 1961 |  | no | no |  |  |  |  |
| Dart B | 1962 to 1962 |  | no | no |  |  |  |  |
| Dart C | 1963 to 1966 |  | no | no |  |  |  |  |
| Dart D | 1967 to 1976 |  | no | no |  |  |  |  |
| Monaco I | 1965 to 1968 |  | no | no |  |  |  |  |
| Monaco II | 1969 to 1973 |  | no | no |  |  |  |  |
| Monaco III | 1974 to 1977 |  | no | no |  |  |  |  |
| Monaco IV | 1977 to 1978 |  | no | no |  |  |  |  |
| Monaco V | 1990 to 1992 | yes | no | no |  |  |  |  |
| Custom 880 I | 1962 to 1965 |  | partly | no |  |  |  |  |
| 330 I | 1963 to 1964 |  | partly | no |  |  |  |  |
| 440 I | 1963 to 1964 |  | no | no |  |  |  |  |
| Charger I | 1966 to 1967 |  | no | no |  |  |  |  |
| Charger II | 1968 to 1970 |  | no | no |  |  |  |  |
| Charger III | 1971 to 1974 |  | no | no |  |  |  |  |
| Charger IV | 1975 to 1978 |  | no | no |  |  |  |  |
| Charger V | 1982 to 1987 | yes | partly | no |  |  |  |  |
| Challenger I | 1970 to 1974 |  | no | no |  |  |  |  |
| Challenger II | 1978 to 1983 | no | no | no |  |  |  |  |
| Aspen I | 1976 to 1980 |  | partly | no |  |  |  |  |
| Diplomat I and II | 1977 to 1989 | no | partly | no |  |  |  |  |
| St. Regis I | 1979 to 1981 | no | yes | no |  |  |  |  |
| Magnum (1978 to 1979) I | 1978 to 1979 |  | no | no |  |  |  |  |
| Mirada I | 1980 to 1983 | yes | yes | no |  |  |  |  |
| Omni I | 1978 to 1990 | yes | yes | no |  |  |  |  |
| 400 I | 1982 to 1983 | no | yes | no |  |  |  |  |
| 600 I | 1983 to 1988 | yes | yes | no |  |  |  |  |
| Daytona I | 1984 to 1993 | yes | partly | no |  |  |  |  |
| Shadow I | 1987 to 1994 | yes | yes | no |  |  |  |  |
| Spirit I | 1989 to 1995 | yes | partly | no |  |  |  |  |
| Dynasty I | 1988 to 1993 | yes | yes | no |  |  |  |  |
| Aries K | 1981 to 1989 | yes | partly | no |  |  |  |  |
| Colt I | 1971 to 1973 |  | no | no |  |  |  |  |
| Colt II | 1974 to 1977 |  | no | no |  |  |  |  |
| Colt III | 1977 to 1979 |  | no | no |  |  |  |  |
| Colt IV | 1979 to 1984 | no | no | no |  |  |  |  |
| Colt V | 1985 to 1988 | yes | no | no |  |  |  |  |
| Colt VI | 1989 to 1992 | yes | no | no |  |  |  |  |
| Colt VII | 1993 to 1995 | yes | no | no |  |  |  |  |
| Stealth I | 1991 to 1996 | yes | no | no | no |  | yes | no |
| Ramcharger I | 1974 to 1980 |  | no | no |  |  |  |  |
| Ramcharger II | 1981 to 1993 | yes | no | no |  |  |  |  |
| Ram I (D and W) | 1981 to 1993 | yes | no | no |  |  |  |  |
| D-Series I | 1961 to 1965 |  | no | no |  |  |  |  |
| D-Series II | 1965 to 1971 |  | no | no |  |  |  |  |
| D-Series III | 1972 to 1980 |  | no | no |  |  |  |  |
| Power Wagon Military Type | 1946 to 1978 |  | no | no |  |  |  |  |
| C-Serie I | 1954 to 1960 |  | no | no |  |  |  |  |
| B-Serie Pickup I | 1948 to 1953 |  | no | no |  |  |  |  |
| A100 I | 1964 to 1970 |  | partly | no |  |  |  |  |
| Ram Van I | 1971 to 1978 |  | no | no |  |  |  |  |
| Ram Van II | 1979 to 1997 | yes | no | no | no |  | yes | no |
| Rampage I | 1982 to 1984 | no | no | no |  |  |  |  |
| Dakota I | 1987 to 1996 | yes | no | no | yes |  | yes | no |
| Caravan I | 1984 to 1990 | yes | no | no |  |  |  |  |
| Caravan II | 1991 to 1995 | yes | no | no |  |  |  |  |
| WC G-502 and G-505 | 1940 to 1945 |  | no | no |  |  |  |  |
| M37 I | 1951 to 1968 |  | no | no |  |  |  |  |
| Ram 50 I | 1979 to 1986 | no | no | no |  |  |  |  |
| Ram 50 II | 1987 to 1993 | yes | no | no |  |  |  |  |
| Raider I | 1987 to 1989 | yes | no | no |  |  |  |  |
| D5, D6 and D7 I | 1937 to 1937 |  | no | no |  |  |  |  |
| D8, D9 and D10 I | 1938 to 1938 |  | no | no |  |  |  |  |
| Omni 024 I | 1979 to 1982 | no | partly | no |  |  |  |  |
| Town Panel and Town Wagon I | 1954 to 1966 |  | no | no |  |  |  |  |
| T-Serie T V and W | 1939 to 1947 |  | no | no |  |  |  |  |
| Attitude (Mexico) I (MC) | 2006 to 2011 | no | no | no | no | yes | yes | no |
| Attitude (Mexico) II (RB) | 2011 to 2015 | no | no | no | no | yes | yes | no |
| Attitude (Mexico) III (A10) | 2015 to 2025 | no | no | no | no | yes | yes | no |
| Attitude (Mexico) IV | from 2025 | no | no | no | no | yes | yes | no |
| Journey (Mexico) II | 2022 to 2026 | no | no | no | no | yes | yes | no |
| Dart (Spain) Barreiros | 1965 to 1970 |  | no | no |  |  |  |  |
| 3700 (Spain) GT | 1971 to 1977 |  | no | no |  |  |  |  |
| Polara (Argentina) I | 1968 to 1980 |  | no | no |  |  |  |  |
| Vision (Mexico) I | 2015 to 2019 | no | no | no | no | yes | yes | no |
| Phoenix (Australia) I | 1960 to 1973 |  | no | no |  |  |  |  |
| Neon (Mexico) III | 2017 to 2020 | no | no | no | no | yes | yes | no |
| i10 (Mexico) I | 2007 to 2015 | no | no | no | no | yes | yes | no |
| Brisa (Venezuela) I | 2002 to 2009 | no | no | no | no | yes | yes | no |
| Ramcharger (Mexico) III | 1999 to 2001 | no | no | no | no |  | yes | no |
| Crusader (Canada) I | 1951 to 1958 |  | no | no |  |  |  |  |
| Regent (Canada) I | 1951 to 1959 |  | no | no |  |  |  |  |
| Mayfair (Canada) I | 1953 to 1959 |  | no | no |  |  |  |  |
| 1500 (Argentina) I | 1971 to 1982 | no | no | no |  |  |  |  |
| Dart (Brazil) I | 1969 to 1981 | no | no | no |  |  |  |  |
| Polara (Brazil) I | 1973 to 1981 | no | no | no |  |  |  |  |

</details>

<details><summary>Dongfeng (48)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Box I | from 2024 | yes | yes |  | no | no | no | no |
| 007 I | from 2024 | yes | yes | no | no | no | no | no |
| Vigo I | from 2024 | yes | no |  | no | no | no | no |
| A9 I | 2016 to 2019 | no | no | no | no | no | no | no |
| Aeolus A30 I | 2014 to 2019 | no | no | no | no | no | no | no |
| Aeolus A60 I | from 2011 | no | no | no | no | no | no | no |
| Aeolus AX3 I | 2015 to 2019 | no | no | no | no | no | no | no |
| Aeolus AX4 I | 2017 to 2021 | no | no | no | no | no | no | no |
| Aeolus AX5 I | 2016 to 2020 | no | no | no | no | no | no | no |
| Aeolus AX7 I | 2014 to 2019 | no | no | no | no | no | no | no |
| Aeolus AX7 II | 2016 to 2017 | no | no | no | no | no | no | no |
| Aeolus AX7 III | 2018 to 2025 | no | no | no | no | no | no | no |
| Aeolus E30 I | 2015 to 2016 | no | no |  | no | no | no | no |
| Aeolus Haohan I | from 2023 | no | no | no | no | no | no | no |
| Aeolus Haoji I | from 2022 | no | no | no | no | no | no | no |
| Aeolus L60 I | 2015 to 2019 | no | no | no | no | no | no | no |
| Aeolus S30 I | 2009 to 2017 | no | no | no | no | no | no | no |
| Aeolus Yixuan I | from 2019 | no | no | no | no | no | no | no |
| Aeolus Yixuan GS I | from 2020 | no | no | no | no | no | no | no |
| Aeolus Yixuan Max I | 2021 to 2025 | no | no | no | no | no | no | no |
| EV400 I | from 2018 | no | no |  | no | no | no | no |
| eπ 008 I | from 2024 | no | no | no | no | no | no | no |
| Fengguang 330 I | from 2013 | no | no | no | no | no | no | no |
| Fengguang 330S I | from 2017 | no | no | no | no | no | no | no |
| Fengguang 370 I | 2016 to 2020 | no | no | no | no | no | no | no |
| Fengguang S560 I | from 2017 | no | no | no | no | no | no | no |
| Forthing Jingyi S50 I | from 2014 | no | no | no | no | no | no | no |
| Forthing Jingyi X3 I | 2014 to 2022 | no | no | no | no | no | no | no |
| Forthing Jingyi X5 I | 2013 to 2016 | no | no | no | no | no | no | no |
| Forthing Jingyi X5 II | from 2016 | no | no | no | no | no | no | no |
| Forthing Jingyi X6 I | 2016 to 2017 | no | no | no | no | no | no | no |
| Forthing Lingzhi I | from 2001 | no | no | no | no | no | no | no |
| Forthing Lingzhi Plus I | from 2013 | no | no | no | no | no | no | no |
| Forthing S500 I | 2015 to 2022 | no | no | no | no | no | no | no |
| Forthing SX6 I | 2016 to 2023 | no | no | no | no | no | no | no |
| Forthing T5 I | from 2018 | no | no | no | no | no | no | no |
| Forthing T5 Evo I | from 2020 | no | no | no | no | no | no | no |
| Forthing Xinghai S7 I | from 2025 | no | no | no | no | no | no | no |
| Forthing Xinghai V9 I | from 2024 | no | no | no | no | no | no | no |
| Forthing Xinghai X5 I | from 2025 | no | no |  | no | no | no | no |
| Forthing Yacht I | from 2022 | no | no | no | no | no | no | no |
| Huashen Tianlai I | 2017 to 2020 | no | yes | no | no | no | no | no |
| Rich I | from 2014 | yes | no | no | no | no | no | no |
| Rich II | from 2017 | yes | no | no | no | no | no | no |
| Ruilida V-series I | from 2025 | no | no |  | no | no | no | no |
| Yufeng I | from 2012 | no | no | no | no | no | no | no |
| Z9 I | from 2025 | no | no | no | no | no | no | no |
| Forthing S60 EV I | 2016 to 2024 | no | no |  | no | no | no | no |

</details>

<details><summary>Donkervoort (9)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| D10 I | 1988 to 1989 | no | no | no |  |  |  |  |
| D8 I Ford | 1993 to 1998 | no | no | no |  |  |  |  |
| D8 II Audi | 1999 to 2012 | no | no | no | no | no | no | no |
| D8 GT I | 2007 to 2012 | no | partly | no | no | no | no | no |
| D8 GTO I | 2013 to 2022 | no | yes | no | no | no | no | no |
| F22 I | 2022 to 2025 | no | yes | no | no | no | no | no |
| P24 RS I | from 2026 | no | no | no | no | no | no | no |
| S7 I | 1978 to 1984 | no | no | no |  |  |  |  |
| S8 I | 1984 to 1994 | no | no | no |  |  |  |  |

</details>

<details><summary>Dorcen (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| G60 I | 2018 to 2021 | no | no | no | no | no | no | no |
| G60s I | 2019 to 2021 | no | no | no | no | no | no | no |
| G70S I | 2018 to 2021 | no | no | no | no | no | no | no |

</details>

<details><summary>DR (17)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 1 I | 2009 to 2014 | no | yes | no | no | no | no | no |
| 1.0 I | 2023 to 2026 | no | yes |  | no | no | no | no |
| 2 I | 2010 to 2014 | no | yes | no | no | no | no | no |
| 3 I | from 2016 | no | no | no | no | no | no | no |
| 4 I | 2016 to 2020 | no | no | no | no | no | no | no |
| 4.0 I | 2022 to 2024 | no | no | no | no | no | no | no |
| 5 I | 2007 to 2020 | no | no | no | no | no | no | no |
| 5 II | from 2020 | no | no | no | no | no | no | no |
| 5 Stilnovo I | from 2026 | no | no | no | no | no | no | no |
| 6 I | 2016 to 2020 | no | no | no | no | no | no | no |
| 6 II | from 2022 | no | no | no | no | no | no | no |
| 6 Stilnovo I | from 2026 | no | no | no | no | no | no | no |
| 7.0 I | from 2023 | no | yes | no | no | no | no | no |
| CityCross I | 2013 to 2016 | no | no | no | no | no | no | no |
| F35 I | 2020 to 2023 | no | yes | no | no | no | no | no |
| PK8 I | from 2023 | no | yes | no | no | no | no | no |
| Zero I | 2015 to 2019 | no | yes | no | no | no | no | no |

</details>

<details><summary>Drako (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| GTE I | from 2019 | no | no |  | no | no | no | no |

</details>

<details><summary>DS (12)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| DS 3 I | 2009 to 2019 | yes | yes | no | no | yes | no | no |
| DS 4 I | 2011 to 2018 | yes | yes | no | no | yes | no | no |
| DS 5 I | 2011 to 2018 | yes | partly | no | no | yes | no | no |
| DS 3 Crossback I | from 2019 | yes | yes | no | no | yes | no | no |
| DS 7 I | from 2017 | yes | yes | no | no | yes | no | no |
| DS 4 II | from 2021 | yes | yes | no | no | yes | no | no |
| DS 9 I | 2021 to 2023 | yes | yes | no | no | yes | no | no |
| N°8 I | from 2025 | yes | yes |  | no | yes | no | no |
| N°7 I | from 2026 | yes | yes | no | no | yes | no | no |
| DS 6 I | 2014 to 2020 | no | no | no | no | yes | no | no |
| DS 5LS I | 2014 to 2019 | no | no | no | no | yes | no | no |
| DS 4S I | 2015 to 2019 | no | no | no | no | yes | no | no |

</details>

<details><summary>Due (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| First I | 2011 to 2016 | no | no | no | no | no | no | no |

</details>

<details><summary>e.GO (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Life I | 2019 to 2024 | no | yes |  | no | no | no | no |

</details>

<details><summary>Eagle (9)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Medallion I | 1987 to 1989 | yes | no | no |  |  |  |  |
| Premier I | 1987 to 1992 | yes | yes | no |  |  |  |  |
| Summit I | 1989 to 1992 | yes | no | no |  |  |  |  |
| Summit II | 1992 to 1996 | yes | no | no | no |  | yes | no |
| Summit Wagon I | 1992 to 1996 | no | no | no | no |  | yes | no |
| Talon I | 1989 to 1994 | yes | no | no |  |  |  |  |
| Talon II | 1994 to 1998 | yes | no | no | no |  | yes | no |
| Vision I | 1992 to 1997 | yes | yes | no | no |  | yes | no |
| Vista I | 1988 to 1992 | no | partly | no |  |  |  |  |

</details>

<details><summary>Ebro (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| S400 I | from 2025 | yes | yes | no | no | no | no | no |
| S700 I | from 2024 | yes | yes | no | no | no | no | no |
| S800 I | from 2024 | yes | yes | no | no | no | no | no |
| S900 I | from 2025 | yes | partly | no | no | no | no | no |

</details>

<details><summary>Edsel (7)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Bermuda I | 1957 to 1958 |  | partly | no |  |  |  |  |
| Citation I | 1958 to 1958 |  | yes | no |  |  |  |  |
| Corsair I | 1958 to 1959 |  | partly | no |  |  |  |  |
| Pacer I | 1958 to 1958 |  | yes | no |  |  |  |  |
| Ranger I | 1957 to 1960 |  | no | no |  |  |  |  |
| Roundup I | 1958 to 1958 |  | partly | no |  |  |  |  |
| Villager I | 1958 to 1960 |  | no | no |  |  |  |  |

</details>

<details><summary>Effa (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| M100 I | 2007 to 2010 | no | no | no | no | no | no | no |

</details>

<details><summary>Efini (5)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| MS-6 GE | 1991 to 1994 | no | no | no |  |  |  |  |
| MPV LV | 1991 to 1997 | no | no | no |  |  |  |  |
| MS-8 I | 1992 to 1997 | no | yes | no |  |  |  |  |
| MS-9 HD | 1991 to 1996 | no | no | no |  |  |  |  |
| RX-7 FD | 1991 to 1997 | no | no | no |  |  |  |  |

</details>

<details><summary>Elcat (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Cityvan I | 1990 to 2002 | no | partly |  |  |  |  |  |

</details>

<details><summary>Electra Meccanica (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Solo I | 2018 to 2023 | no | no |  | no | no | no | no |

</details>

<details><summary>Elfin (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| MS8 Streamliner I | from 2006 | no | partly | no | no | no | no | no |

</details>

<details><summary>Eli (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Zero I | from 2022 | no | no |  | no | no | no | no |

</details>

<details><summary>Enovate (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| ME5 I | 2021 to 2024 | no | no | no | no | no | no | no |
| ME7 I | 2019 to 2024 | no | no |  | no | no | no | no |

</details>

<details><summary>Enranger (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 737 I | from 2015 | no | partly | no | no | no | no | no |
| G3 I | 2014 to 2020 | no | no | no | no | no | no | no |

</details>

<details><summary>Epicland (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| X9 I | from 2026 | no | no | no | no | no | no | no |

</details>

<details><summary>Erad (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Spacia I | 1993 to 2005 | no | no | no |  |  |  |  |

</details>

<details><summary>Esagono (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Grifo I | 2023 to 2024 | no | no |  | no | no | no | no |

</details>

<details><summary>Esemka (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Bima I | 2019 to 2021 | no | no | no | no | no | no | no |

</details>

<details><summary>Estrima (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Birò I | from 2009 | no | no |  | no | no | no | no |
| Birò Fast I | 2018 to 2023 | no | no |  | no | no | no | no |
| Birò Van I | 2017 to 2025 | no | no |  | no | no | no | no |

</details>

<details><summary>Eunos (8)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 100 BG | 1989 to 1994 | no | no | no |  |  |  |  |
| Cargo SS | 1990 to 1993 | no | no | no |  |  |  |  |
| Roadster NA | 1989 to 1997 | no | no | no |  |  |  |  |
| 300 I | 1988 to 1992 | no | no | no |  |  |  |  |
| 500 CA | 1992 to 1999 | no | no | no |  |  |  |  |
| 800 TA | 1993 to 2002 | no | no | no |  |  |  |  |
| Cosmo JC | 1990 to 1995 | no | partly | no |  |  |  |  |
| Presso EC | 1991 to 1998 | no | no | no |  |  |  |  |

</details>

<details><summary>Everus (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| S1 I | 2011 to 2014 | no | partly | no | no | no | no | no |
| VE-1 I | 2018 to 2022 | yes | no |  | no | no | no | no |
| EA6 I | 2019 to 2024 | no | no |  | no | no | no | no |

</details>

<details><summary>EVO (11)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 3 I | from 2020 | no | yes | no | no | no | no | no |
| 4 I | from 2020 | no | yes | no | no | no | no | no |
| 5 I | 2020 to 2023 | no | no | no | no | no | no | no |
| 5 II | from 2023 | no | yes | no | no | no | no | no |
| 6 I | 2020 to 2021 | no | no | no | no | no | no | no |
| 6 II | from 2024 | no | yes | no | no | no | no | no |
| 7 I | from 2023 | no | yes | no | no | no | no | no |
| 7 Kairos I | from 2025 | no | yes | no | no | no | no | no |
| Cross 4 I | from 2022 | no | yes | no | no | no | no | no |
| Cuatro I | from 2025 | no | no | no | no | no | no | no |
| Spazio I | from 2024 | no | yes | no | no | no | no | no |

</details>

<details><summary>Evum (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| aCar I | from 2022 | no | no |  | no | no | no | no |

</details>

<details><summary>Excalibur (7)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 35 X I | 1966 to 1969 |  | partly | no |  |  |  |  |
| Limited Edition 100 I | 1991 to 1997 | no | yes | no | no |  | no | no |
| Series I I | 1965 to 1969 |  | partly | no |  |  |  |  |
| Series II I | 1970 to 1975 |  | partly | no |  |  |  |  |
| Series III I | 1975 to 1980 |  | yes | no |  |  |  |  |
| Series IV I | 1980 to 1985 | no | yes | no |  |  |  |  |
| Series V I | 1985 to 1993 | no | partly | no |  |  |  |  |

</details>

<details><summary>Exeed (6)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| LX I | from 2019 | no | no | no | no | no | no | no |
| Sterra ES I | from 2023 | no | no | no | no | no | no | no |
| Sterra ET I | from 2024 | no | yes | no | no | no | no | no |
| TX I | from 2019 | no | yes | no | no | no | no | no |
| VX I | from 2021 | no | no | no | no | no | no | no |
| Yaoguang I | from 2022 | no | yes | no | no | no | no | no |

</details>

<details><summary>Facel Vega (7)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Excellence I | 1958 to 1964 |  | no | no |  |  |  |  |
| FV I | 1955 to 1958 |  | partly | no |  |  |  |  |
| Facel 6 I | 1964 to 1964 |  | yes | no |  |  |  |  |
| Facel II I | 1961 to 1964 |  | yes | no |  |  |  |  |
| Facel III I | 1963 to 1964 |  | yes | no |  |  |  |  |
| Facellia I | 1960 to 1963 |  | partly | no |  |  |  |  |
| HK 500 I | 1958 to 1961 |  | yes | no |  |  |  |  |

</details>

<details><summary>Fang Cheng Bao (6)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Formula S I | from 2026 | no | no |  | no | no | no | no |
| Tai 3 I | from 2025 | yes | no |  | no | no | no | no |
| Ti9 I | from 2026 | no | no | no | no | no | no | no |
| Bao 5 I | from 2023 | yes | no | no | no | no | no | no |
| Bao 8 I | from 2024 | yes | no | no | no | no | no | no |
| Shark I | from 2026 | no | no | no | no | no | no | no |

</details>

<details><summary>Faraday Future (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| FF 91 I | 2023 to 2026 | no | partly |  | no | no | no | no |

</details>

<details><summary>Farizon (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| SV I | from 2024 | yes | yes |  | no | no | no | no |
| Xingxiang V I | from 2022 | no | no |  | no | no | no | no |
| Xingxiang V7E I | from 2025 | yes | no |  | no | no | no | no |

</details>

<details><summary>Farus (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Cabriolet I | 1985 to 1991 | no | no | no |  |  |  |  |
| ML-929 I | 1978 to 1984 | no | no | no |  |  |  |  |
| Quadro I | 1989 to 1991 | no | no | no |  |  |  |  |

</details>

<details><summary>FAW (35)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Bestune B30 I | 2015 to 2020 | yes | no | no | no | no | no | no |
| Bestune B50 I | 2009 to 2016 | yes | no | no | no | no | no | no |
| Bestune B50 II | 2016 to 2019 | no | no | no | no | no | no | no |
| Bestune B70 I | 2006 to 2014 | no | no | no | no | no | no | no |
| Bestune B70 II | 2014 to 2019 | no | no | no | no | no | no | no |
| Bestune B70 III | from 2020 | no | no | no | no | no | no | no |
| Bestune B70S I | 2022 to 2025 | no | no | no | no | no | no | no |
| Bestune B90 I | 2012 to 2017 | no | no | no | no | no | no | no |
| Bestune E01 I | 2020 to 2025 | no | no |  | no | no | no | no |
| Bestune NAT I | from 2021 | yes | no |  | no | no | no | no |
| Bestune Pony I | from 2024 | no | no |  | no | no | no | no |
| Bestune T33 I | from 2019 | no | no | no | no | no | no | no |
| Bestune T55 I | from 2021 | no | no | no | no | no | no | no |
| Bestune T77 I | from 2018 | no | no | no | no | no | no | no |
| Bestune T90 I | from 2023 | no | no | no | no | no | no | no |
| Bestune T99 I | from 2019 | no | no | no | no | no | no | no |
| Bestune X40 I | 2016 to 2021 | yes | no | no | no | no | no | no |
| Bestune X80 I | 2013 to 2020 | yes | no | no | no | no | no | no |
| Bestune Yueyi 03 I | from 2024 | no | no |  | no | no | no | no |
| Bestune Yueyi 08 I | from 2026 | no | no | no | no | no | no | no |
| FAW-GM Kuncheng I | 2011 to 2015 | no | no | no | no | no | no | no |
| Jiabao V52 I | 1999 to 2009 | no | no | no | no | no | no | no |
| Jiabao V70 I | 2009 to 2015 | no | no | no | no | no | no | no |
| Jiabao V75 I | from 2015 | no | no | no | no | no | no | no |
| Jiabao V80 I | from 2013 | no | no | no | no | no | no | no |
| Junpai A50 I | 2018 to 2019 | no | partly | no | no | no | no | no |
| Junpai A70 I | 2016 to 2018 | no | partly | no | no | no | no | no |
| Junpai CX65 I | 2018 to 2019 | no | partly | no | no | no | no | no |
| Junpai D60 I | 2014 to 2019 | no | yes | no | no | no | no | no |
| Junpai D80 I | 2018 to 2019 | no | no | no | no | no | no | no |
| Oley I | 2012 to 2016 | no | no | no | no | no | no | no |
| Vita I | 2006 to 2015 | yes | no | no | no | no | no | no |
| Weizhi V2 I | 2010 to 2013 | yes | no | no | no | no | no | no |
| Xiali N5 I | 2009 to 2017 | no | no | no | no | no | no | no |
| Xiali N7 I | 2013 to 2019 | no | no | no | no | no | no | no |

</details>

<details><summary>Ferrari (52)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 308 I | 1975 to 1985 | yes | yes | no |  |  |  |  |
| Testarossa I | 1984 to 1996 | yes | partly | no |  |  |  |  |
| 328 I | 1985 to 1989 | yes | yes | no |  |  |  |  |
| F40 I | 1987 to 1992 | no | yes | no |  |  |  |  |
| 348 I | 1989 to 1995 | yes | yes | no |  |  |  |  |
| F355 I | 1994 to 1999 | yes | yes | no | no |  | no | no |
| 456 I | 1992 to 2003 | yes | yes | no | no |  | no | no |
| 550 I | 1996 to 2002 | yes | yes | no | no |  | no | no |
| 360 I | 1999 to 2005 | yes | yes | no | no |  | no | no |
| 575M I | 2002 to 2006 | yes | no | no | no |  | no | no |
| Enzo I | 2002 to 2004 | no | yes | no | no |  | no | no |
| F430 I | 2004 to 2009 | yes | yes | no | no | no | no | no |
| 612 Scaglietti I | 2004 to 2011 | yes | yes | no | no | no | no | no |
| 599 I | 2006 to 2012 | yes | yes | no | no | no | no | no |
| California I | 2008 to 2017 | yes | yes | no | no | no | no | no |
| 458 I | 2009 to 2015 | yes | yes | no | no | no | no | no |
| FF I | 2011 to 2016 | yes | yes | no | no | no | no | no |
| F12 I | 2012 to 2017 | yes | yes | no | no | no | no | no |
| 488 I | 2015 to 2019 | yes | yes | no | no | no | no | no |
| 812 I | 2017 to 2024 | yes | yes | no | no | no | no | no |
| Portofino I | 2017 to 2023 | yes | yes | no | no | no | no | no |
| F8 I | 2019 to 2023 | yes | yes | no | no | no | no | no |
| Roma I | from 2019 | yes | yes | no | no | no | no | no |
| SF90 I | from 2019 | yes | yes | no | no | no | no | no |
| 296 I | from 2021 | yes | yes | no | no | no | no | no |
| Purosangue I | from 2022 | yes | yes | no | no | no | no | no |
| 12Cilindri I | from 2025 | yes | yes | no | no | no | no | no |
| F80 I | from 2026 | no | partly | no | no | no | no | no |
| Amalfi I | from 2026 | no | no | no | no | no | no | no |
| 166 Inter I | 1948 to 1950 |  | no | no |  |  |  |  |
| 195 Inter I | 1950 to 1951 |  | partly | no |  |  |  |  |
| 212 Inter I | 1951 to 1952 |  | partly | no |  |  |  |  |
| America I | 1950 to 1967 |  | no | no |  |  |  |  |
| 250 I | 1952 to 1964 |  | no | no |  |  |  |  |
| 330 I | 1963 to 1968 |  | no | no |  |  |  |  |
| 275 I | 1964 to 1968 |  | no | no |  |  |  |  |
| 365 I | 1966 to 1971 |  | no | no |  |  |  |  |
| Dino 206/246 | 1967 to 1974 |  | partly | no |  |  |  |  |
| 365 GTB/4 I | 1968 to 1973 |  | yes | no |  |  |  |  |
| 365 GTC/4 I | 1971 to 1972 |  | yes | no |  |  |  |  |
| 400 I | 1972 to 1989 | yes | yes | no |  |  |  |  |
| 308 GT4 I | 1973 to 1980 |  | no | no |  |  |  |  |
| 512 BB I | 1973 to 1984 | no | yes | no |  |  |  |  |
| Mondial I | 1980 to 1993 | yes | no | no |  |  |  |  |
| 288 GTO I | 1984 to 1987 | no | yes | no |  |  |  |  |
| F50 I | 1995 to 1997 | no | yes | no | no |  | no | no |
| LaFerrari I | 2013 to 2018 | yes | yes | no | no | no | no | no |
| GTC4Lusso I | 2016 to 2020 | no | yes | no | no | no | no | no |
| Monza SP I | 2019 to 2022 | no | partly | no | no | no | no | no |
| Daytona SP3 I | 2022 to 2025 | yes | partly | no | no | no | no | no |
| 849 Testarossa I | from 2026 | no | no | no | no | no | no | no |
| Luce I | from 2026 | no | yes |  | no | no | no | no |

</details>

<details><summary>Fiat (117)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 126 I | 1972 to 2000 | no | partly | no |  |  |  |  |
| 127 I | 1971 to 1983 | no | yes | no |  |  |  |  |
| 128 I | 1969 to 1985 | no | yes | no |  |  |  |  |
| 131 I | 1974 to 1984 | no | partly | no |  |  |  |  |
| Panda I | 1980 to 2003 | yes | partly | no | yes |  | yes | no |
| Panda II | 2003 to 2012 | yes | partly | no | yes | yes | yes | yes |
| Panda III | from 2011 | yes | no | no | yes | yes | yes | yes |
| Grande Panda I | from 2024 | yes | no | no | no | yes | yes | no |
| Topolino I | from 2023 | yes | no |  |  |  |  |  |
| Uno I | 1983 to 1995 | yes | yes | no |  |  |  |  |
| Ritmo I | 1978 to 1988 | no | yes | no |  |  |  |  |
| Regata I | 1983 to 1990 | no | partly | no |  |  |  |  |
| Croma I | 1985 to 1996 | no | no | no |  |  |  |  |
| Croma II | 2005 to 2011 | yes | no | no | no | yes | yes | no |
| Tipo I | 1988 to 1995 | yes | no | no |  |  |  |  |
| Tipo II | 2015 to 2026 | yes | yes | no | no | yes | yes | no |
| Punto I | 1993 to 1999 | yes | no | no | no |  | yes | no |
| Punto II | 1999 to 2010 | yes | yes | no | no | yes | yes | no |
| Grande Punto III | 2005 to 2018 | yes | no | no | no | yes | yes | no |
| Cinquecento I | 1991 to 1998 | no | yes | no | no |  | yes | no |
| Seicento I | 1998 to 2010 | yes | yes | no | no | yes | yes | no |
| Bravo I | 1995 to 2001 | yes | partly | no | yes |  | yes | no |
| Bravo II | 2007 to 2014 | yes | yes | no | yes | yes | yes | no |
| Marea I | 1996 to 2002 | yes | partly | no | no |  | yes | no |
| Multipla I | 1998 to 2010 | yes | yes | no | no | yes | yes | no |
| Stilo I | 2001 to 2007 | yes | partly | no | no |  | yes | no |
| Idea I | 2003 to 2012 | yes | partly | no | no | yes | yes | no |
| Ulysse I | 1994 to 2002 | yes | no | no | no |  | yes | no |
| Ulysse II | 2002 to 2010 | no | partly | no | no | yes | yes | no |
| Ulysse III | from 2022 | yes | yes |  | no | yes | yes | no |
| Barchetta I | 1995 to 2005 | yes | yes | no | no |  | yes | no |
| Coupé I | 1993 to 2000 | yes | yes | no | no |  | yes | no |
| 500 I | 2007 to 2024 | yes | yes | no | yes | yes | yes | yes |
| 500e II | from 2020 | yes | yes | no | yes | yes | yes | no |
| 500L I | 2012 to 2022 | yes | yes | no | no | yes | yes | no |
| 500X I | 2014 to 2024 | yes | yes | no | yes | yes | yes | no |
| 600 II | from 2023 | yes | yes | no | no | yes | yes | no |
| Sedici I | 2006 to 2014 | no | yes | no | no | yes | yes | no |
| Freemont I | 2011 to 2016 | yes | yes | no | no | yes | yes | no |
| Fullback I | 2016 to 2019 | yes | yes | no | no | yes | yes | no |
| 124 Spider II | 2016 to 2020 | yes | yes | no | no | yes | yes | no |
| Doblò I | 2000 to 2010 | yes | yes | no | no | yes | yes | no |
| Doblò II | 2010 to 2022 | yes | yes | no | no | yes | yes | no |
| Doblò III | from 2022 | yes | yes | no | no | yes | yes | no |
| Fiorino III | 2007 to 2024 | yes | yes | no | partly | yes | yes | no |
| Scudo I | 1995 to 2007 | yes | partly | no | no |  | yes | no |
| Scudo II | 2007 to 2016 | yes | yes | no | no | yes | yes | no |
| Scudo III | from 2022 | yes | yes | no | no | yes | yes | no |
| Ducato I | 1982 to 1994 | no | no | no |  |  |  |  |
| Ducato II | 1994 to 2006 | yes | no | no | no |  | yes | no |
| Ducato III | from 2006 | yes | no | no | no | yes | yes | no |
| Talento I | 2016 to 2021 | yes | yes | no | no | yes | yes | no |
| Fastback I | from 2022 | no | yes | no | yes | yes | yes | no |
| Linea I | 2007 to 2015 | yes | yes | no | no | yes | yes | no |
| Albea I | 2002 to 2012 | yes | partly | no | no | yes | yes | no |
| 500e I | 2013 to 2019 | yes | no |  | yes | yes | yes | no |
| Grizzly I | from 2026 | no | no | no | no | yes | yes | no |
| 147 I | 1976 to 1996 | no | no | no |  |  |  |  |
| Oggi I | 1983 to 1985 | no | partly | no |  |  |  |  |
| Panorama I | 1980 to 1986 | no | partly | no |  |  |  |  |
| Duna I | 1985 to 2000 | no | partly | no |  |  |  |  |
| Fiorino I | 1977 to 1995 | no | no | no |  |  |  |  |
| Fiorino II | 1988 to 2014 | no | no | no | yes | yes | yes | no |
| Tempra I | 1990 to 2002 | no | partly | no |  |  |  |  |
| Palio I | 1996 to 2020 | yes | partly | no | no | yes | yes | no |
| Siena I | 1996 to 2016 | yes | no | no | no | yes | yes | no |
| Strada I | 1998 to 2021 | yes | no | no | no | yes | yes | no |
| 508 Balilla | 1932 to 1937 |  | no | no |  |  |  |  |
| 1500 1935 | 1935 to 1950 |  | partly | no |  |  |  |  |
| 500 Topolino I | 1936 to 1955 |  | yes | no |  |  |  |  |
| 1100 I | 1937 to 1953 |  | no | no |  |  |  |  |
| 1100 103 | 1953 to 1969 |  | no | no |  |  |  |  |
| 1400 I | 1950 to 1958 |  | partly | no |  |  |  |  |
| 8V I | 1952 to 1954 |  | yes | no |  |  |  |  |
| 600 I | 1955 to 1985 | no | partly | no |  |  |  |  |
| 500 Nuova | 1957 to 1975 |  | no | no |  |  |  |  |
| 1200 I | 1957 to 1961 |  | no | no |  |  |  |  |
| 1800 I | 1959 to 1968 |  | partly | no |  |  |  |  |
| 1300 I | 1961 to 1972 |  | yes | no |  |  |  |  |
| 2300 I | 1961 to 1968 |  | yes | no |  |  |  |  |
| 850 I | 1964 to 1973 |  | yes | no |  |  |  |  |
| 124 I | 1966 to 1974 |  | yes | no |  |  |  |  |
| 124 Spider I | 1966 to 1985 | no | no | no |  |  |  |  |
| 124 Sport Coupé I | 1967 to 1975 |  | no | no |  |  |  |  |
| 125 I | 1967 to 1982 | no | yes | no |  |  |  |  |
| Dino I | 1966 to 1972 |  | partly | no |  |  |  |  |
| 130 I | 1969 to 1977 |  | partly | no |  |  |  |  |
| 132 I | 1972 to 1981 | no | partly | no |  |  |  |  |
| Argenta I | 1981 to 1985 | no | yes | no |  |  |  |  |
| X1/9 I | 1972 to 1989 | no | partly | no |  |  |  |  |
| 133 I | 1974 to 1982 | no | no | no |  |  |  |  |
| 238 I | 1965 to 1983 | no | no | no |  |  |  |  |
| 241 I | 1965 to 1974 |  | partly | no |  |  |  |  |
| 242 I | 1974 to 1987 | no | yes | no |  |  |  |  |
| 900T I | 1976 to 1985 | no | no | no |  |  |  |  |
| Campagnola I | 1951 to 1987 | no | no | no |  |  |  |  |
| Uno Mille | 1984 to 2014 | yes | no | no | no | yes | yes | no |
| Uno 327 | 2010 to 2021 | yes | partly | no | no | yes | yes | no |
| Fiorino 327 | from 2013 | no | no | no | partly | yes | yes | no |
| Palio II | 2011 to 2018 | yes | partly | no | no | yes | yes | no |
| Grand Siena II | 2012 to 2021 | no | no | no | no | yes | yes | no |
| Strada II | from 2020 | yes | no | no | no | yes | yes | no |
| Mobi I | from 2016 | yes | yes | no | no | yes | yes | no |
| Argo I | from 2017 | yes | partly | no | no | yes | yes | no |
| Cronos I | from 2018 | no | partly | no | no | yes | yes | no |
| Toro I | from 2016 | yes | yes | no | no | yes | yes | no |
| Pulse I | from 2021 | no | yes | no | no | yes | yes | no |
| Titano I | from 2023 | no | no | no | no | yes | yes | no |
| 125 (Argentina) I | 1972 to 1982 | no | no | no |  |  |  |  |
| 128 (Argentina) I | 1971 to 1990 | no | no | no |  |  |  |  |
| 1500 (Argentina) I | 1963 to 1972 |  | no | no |  |  |  |  |
| 600 (Argentina) I | 1960 to 1982 | no | no | no |  |  |  |  |
| Doblò (Brazil) 223 | 2001 to 2021 | no | no | no | no | yes | yes | no |
| Fiorino (South America) 147 | 1977 to 1988 | no | no | no |  |  |  |  |
| Fiorino (South America) 146 | 1988 to 2014 | yes | no | no | no | yes | yes | no |
| Fiorino (South America) 327 | from 2013 | yes | no | no | no | yes | yes | no |
| Idea (Brazil) 350 | 2005 to 2016 | no | no | no | no | yes | yes | no |

</details>

<details><summary>Fiberfab (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Avenger GT I | 1966 to 1978 |  | no | no |  |  |  |  |

</details>

<details><summary>Fisker (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Karma I | 2011 to 2012 | no | yes | no | no | no | no | partly |
| Ocean I | 2022 to 2024 | no | yes |  | yes | no | no | no |

</details>

<details><summary>FNM (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 2000 JK | 1960 to 1968 |  | no | no |  |  |  |  |
| 2150 I | 1969 to 1974 |  | no | no |  |  |  |  |

</details>

<details><summary>Foday (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Explorer I | 2002 to 2006 | no | no | no | no |  | no | no |
| Lion F22 I | from 2015 | no | no | no | no | no | no | no |

</details>

<details><summary>Force (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Gurkha I | from 2008 | no | yes | no | no | no | no | no |
| Traveller I | from 1987 | no | no | no | no | no | no | no |
| Trax I | from 1988 | no | no | no | no | no | no | no |

</details>

<details><summary>Ford (415)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Fiesta Mk1 | 1976 to 1983 | yes | yes | no |  |  |  |  |
| Fiesta Mk2 | 1983 to 1989 | yes | partly | no |  |  |  |  |
| Fiesta Mk3 | 1989 to 1997 | yes | partly | no | yes |  | yes | no |
| Fiesta Mk4 | 1995 to 2002 | yes | partly | no | yes |  | yes | no |
| Fiesta Mk5 | 2002 to 2008 | yes | partly | no | yes | yes | yes | yes |
| Fiesta Mk6 | 2008 to 2019 | yes | yes | yes | yes | yes | yes | yes |
| Fiesta Mk7 | 2017 to 2023 | yes | yes | no | yes | yes | yes | yes |
| Ka I | 1996 to 2008 | yes | partly | no | yes | yes | yes | no |
| Ka II | 2008 to 2016 | yes | no | no | yes | yes | yes | partly |
| Ka+ III | 2016 to 2021 | yes | yes | no | no | yes | yes | partly |
| Fusion JU | 2002 to 2012 | yes | no | no | partly | yes | yes | partly |
| B-Max JK | 2012 to 2017 | yes | yes | no | yes | yes | yes | partly |
| Puma I | 1997 to 2002 | yes | partly | no | yes |  | yes | no |
| Puma II | from 2019 | yes | yes | no | yes | yes | yes | partly |
| EcoSport B515 | 2013 to 2022 | yes | yes | no | yes | yes | yes | partly |
| Escort Mk3 | 1980 to 1986 | yes | yes | no |  |  |  |  |
| Escort Mk4 | 1986 to 1990 | yes | no | no |  |  |  |  |
| Escort Mk5 | 1990 to 1995 | yes | no | no |  |  |  |  |
| Escort Mk6 | 1995 to 2000 | yes | partly | no | no |  | yes | no |
| Orion I | 1983 to 1993 | yes | partly | no |  |  |  |  |
| Focus Mk1 | 1998 to 2004 | yes | partly | no | yes |  | yes | yes |
| Focus Mk2 | 2004 to 2011 | yes | yes | yes | yes | yes | yes | yes |
| Focus Mk3 | 2010 to 2018 | yes | yes | no | yes | yes | yes | yes |
| Focus Mk4 | 2018 to 2025 | yes | yes | no | yes | yes | yes | yes |
| C-Max I | 2003 to 2010 | yes | no | no | yes | yes | yes | partly |
| C-Max II | 2010 to 2019 | yes | yes | no | yes | yes | yes | partly |
| Sierra I | 1982 to 1993 | yes | yes | no |  |  |  |  |
| Mondeo Mk1 | 1993 to 1996 | yes | no | no |  |  |  |  |
| Mondeo Mk2 | 1996 to 2000 | yes | no | no | yes |  | yes | no |
| Mondeo Mk3 | 2000 to 2007 | yes | no | no | yes |  | yes | yes |
| Mondeo Mk4 | 2007 to 2014 | yes | partly | no | yes | yes | yes | yes |
| Mondeo Mk5 | 2014 to 2022 | yes | yes | no | yes | yes | yes | yes |
| Granada Mk3 | 1977 to 1985 | yes | no | no |  |  |  |  |
| Scorpio I | 1985 to 1994 | yes | no | no |  |  |  |  |
| Scorpio II | 1994 to 1998 | yes | partly | no | no |  | yes | no |
| Taunus TC3 | 1979 to 1982 | yes | no | no |  |  |  |  |
| Capri III | 1978 to 1986 | yes | no | no |  |  |  |  |
| Capri IV | from 2024 | yes | yes |  | no | yes | yes | partly |
| Probe I | 1989 to 1992 | yes | no | no |  |  |  |  |
| Probe II | 1993 to 1997 | yes | no | no | no |  | yes | no |
| Cougar I | 1998 to 2002 | yes | yes | no | no |  | yes | no |
| Galaxy I | 1995 to 2006 | yes | no | no | no |  | yes | no |
| Galaxy II | 2006 to 2015 | yes | yes | no | no | yes | yes | partly |
| Galaxy III | 2015 to 2023 | yes | yes | no | no | yes | yes | partly |
| S-Max I | 2006 to 2015 | yes | yes | no | yes | yes | yes | partly |
| S-Max II | 2015 to 2023 | yes | yes | no | yes | yes | yes | partly |
| Kuga I | 2008 to 2012 | yes | partly | no | yes | yes | yes | yes |
| Kuga II | 2012 to 2019 | yes | yes | no | yes | yes | yes | yes |
| Kuga III | from 2019 | yes | yes | no | yes | yes | yes | yes |
| Edge II | 2016 to 2020 | no | no | no | yes | yes | yes | yes |
| Explorer EV | from 2024 | yes | no |  | yes | yes | yes | partly |
| Transit Mk2 | 1978 to 1986 | yes | no | no |  |  |  |  |
| Transit Mk3 | 1986 to 2000 | yes | no | no |  |  |  |  |
| Transit Mk6 | 2000 to 2006 | yes | no | no | yes |  | yes | no |
| Transit Mk7 | 2006 to 2014 | yes | no | no | yes | yes | yes | yes |
| Transit Mk8 | from 2013 | yes | yes | no | yes | yes | yes | yes |
| Transit Connect I | 2002 to 2013 | yes | partly | no | yes | yes | yes | partly |
| Transit Connect II | 2013 to 2022 | yes | yes | no | yes | yes | yes | partly |
| Transit Connect III | from 2022 | yes | no | no | yes | yes | yes | partly |
| Transit Custom I | 2012 to 2023 | yes | yes | no | yes | yes | yes | partly |
| Transit Custom II | from 2023 | yes | yes | no | yes | yes | yes | partly |
| Transit Courier I | 2014 to 2023 | yes | yes | no | no | yes | yes | partly |
| Transit Courier II | from 2023 | yes | yes | no | no | yes | yes | no |
| Ranger T6 | 2011 to 2022 | yes | yes | no | yes | yes | yes | partly |
| Ranger P703 | from 2022 | yes | yes | no | yes | yes | yes | partly |
| Mustang Fox | 1979 to 1993 | yes | no | no |  |  |  |  |
| Mustang SN95 | 1994 to 2004 | yes | no | no | yes |  | yes | partly |
| Mustang S197 | 2005 to 2014 | yes | yes | no | yes | yes | yes | partly |
| Mustang S550 | 2015 to 2023 | yes | yes | no | yes | yes | yes | yes |
| Mustang S650 | from 2024 | yes | no | no | yes | yes | yes | partly |
| Mustang Mach-E I | from 2020 | yes | yes |  | partly | yes | yes | partly |
| F-150 VII | 1980 to 1986 | yes | no | no |  |  |  |  |
| F-150 VIII | 1987 to 1991 | yes | no | no |  |  |  |  |
| F-150 IX | 1992 to 1996 | yes | no | no |  |  |  |  |
| F-150 X | 1997 to 2003 | yes | no | no | yes |  | yes | partly |
| F-150 XI | 2004 to 2008 | yes | no | no | yes | yes | yes | partly |
| F-150 XII | 2009 to 2014 | yes | no | no | yes | yes | yes | partly |
| F-150 XIII | 2015 to 2020 | yes | no | no | yes | yes | yes | yes |
| F-150 XIV | from 2021 | yes | yes | no | yes | yes | yes | partly |
| F-150 Lightning I | 2022 to 2025 | yes | yes |  | yes | yes | yes | partly |
| F-250 Super Duty I | 1999 to 2007 | yes | no | no | yes |  | yes | partly |
| F-250 Super Duty II | 2008 to 2016 | yes | no | no | yes | yes | yes | partly |
| F-250 Super Duty III | 2017 to 2022 | yes | no | no | yes | yes | yes | yes |
| Ranger I | 1983 to 1992 | yes | no | no |  |  |  |  |
| Ranger II | 1993 to 1997 | yes | no | no | yes |  | yes | no |
| Ranger III | 1998 to 2012 | yes | no | no | yes | yes | yes | partly |
| Maverick I | from 2022 | yes | yes | no | yes | yes | yes | partly |
| Explorer I | 1991 to 1994 | yes | no | no |  |  |  |  |
| Explorer II | 1995 to 2001 | yes | no | no | yes |  | yes | no |
| Explorer III | 2002 to 2005 | yes | partly | no | yes |  | yes | partly |
| Explorer IV | 2006 to 2010 | yes | no | no | yes | yes | yes | partly |
| Explorer V | 2011 to 2019 | yes | no | no | yes | yes | yes | partly |
| Explorer VI | from 2020 | yes | yes | no | yes | yes | yes | partly |
| Expedition U43 | 1997 to 2002 | yes | no | no | yes |  | yes | partly |
| Expedition U222 | 2003 to 2006 | yes | no | no | yes |  | yes | partly |
| Expedition U324 | 2007 to 2017 | yes | no | no | yes | yes | yes | partly |
| Expedition U553 | 2018 to 2024 | yes | no | no | yes | yes | yes | partly |
| Excursion I | 2000 to 2005 | yes | partly | no | no |  | yes | partly |
| Escape I | 2001 to 2007 | yes | no | no | yes |  | yes | partly |
| Escape II | 2008 to 2012 | yes | no | no | yes | yes | yes | partly |
| Escape III | 2013 to 2019 | yes | no | no | yes | yes | yes | partly |
| Escape IV | 2020 to 2026 | yes | no | no | yes | yes | yes | partly |
| Bronco V | 1992 to 1996 | yes | no | no |  |  |  |  |
| Bronco VI | from 2021 | yes | no | no | yes | yes | yes | partly |
| Bronco Sport I | from 2021 | yes | yes | no | yes | yes | yes | partly |
| Edge I | 2007 to 2014 | yes | no | no | yes | yes | yes | partly |
| Edge II (USA) | 2015 to 2024 | yes | no | no | yes | yes | yes | no |
| Flex I | 2009 to 2019 | yes | yes | no | yes | yes | yes | partly |
| Taurus I | 1986 to 1991 | yes | no | no |  |  |  |  |
| Taurus II | 1992 to 1995 | yes | no | no |  |  |  |  |
| Taurus III | 1996 to 1999 | yes | no | no | yes |  | yes | partly |
| Taurus IV | 2000 to 2007 | yes | no | no | yes |  | yes | partly |
| Taurus V | 2008 to 2009 | yes | no | no | yes | yes | yes | partly |
| Taurus VI | 2010 to 2019 | yes | no | no | yes | yes | yes | partly |
| Fusion I | 2006 to 2012 | yes | no | no | yes | yes | yes | partly |
| Fusion II | 2013 to 2020 | yes | no | no | yes | yes | yes | yes |
| Crown Victoria I | 1992 to 1997 | yes | no | no | yes |  | yes | no |
| Crown Victoria II | 1998 to 2012 | yes | no | no | yes | yes | yes | partly |
| Tempo I | 1984 to 1994 | no | partly | no |  |  |  |  |
| Escort (USA) I | 1981 to 1990 | no | no | no |  |  |  |  |
| Escort (USA) II | 1991 to 1996 | yes | no | no |  |  |  |  |
| Escort (USA) III | 1997 to 2003 | yes | no | no | no |  | yes | partly |
| Thunderbird X | 1989 to 1997 | yes | no | no | no |  | yes | no |
| Thunderbird XI | 2002 to 2005 | yes | no | no | no |  | yes | partly |
| Windstar I | 1995 to 1998 | yes | no | no | no |  | yes | no |
| Windstar II | 1999 to 2003 | yes | partly | no | no |  | yes | partly |
| Freestar I | 2004 to 2007 | yes | partly | no | no |  | yes | partly |
| E-Series IV | from 1992 | yes | no | no | yes | yes | yes | no |
| GT I | 2005 to 2006 | yes | yes | no | no |  | yes | partly |
| GT II | 2017 to 2022 | yes | yes | no | no | yes | yes | partly |
| Explorer Sport Trac I | 2001 to 2005 | yes | no | no | no |  | yes | no |
| Explorer Sport Trac II | 2007 to 2010 | yes | no | no | yes | yes | yes | no |
| Taurus X I | 2008 to 2009 | yes | yes | no | yes | yes | yes | no |
| Maverick II | 2001 to 2007 | yes | partly | no | no |  | yes | no |
| Five Hundred I | 2005 to 2007 | yes | yes | no | no |  | yes | no |
| Freestyle I | 2005 to 2007 | yes | partly | no | no |  | yes | no |
| Contour I | 1995 to 2000 | yes | yes | no | no |  | yes | no |
| Everest U268 | 2003 to 2015 | yes | no | no | yes | yes | yes | no |
| Everest U375 | 2015 to 2022 | yes | no | no | yes | yes | yes | no |
| Everest U704 | from 2022 | yes | no | no | yes | yes | yes | no |
| Territory (Australia) SX/SY | 2004 to 2011 | no | no | no | yes | yes | yes | no |
| Territory (Australia) SZ | 2011 to 2016 | no | no | no | yes | yes | yes | no |
| Territory CX743 | from 2018 | yes | no | no | yes | yes | yes | no |
| Model Y I | 1932 to 1937 |  | partly | no |  |  |  |  |
| Model C I | 1934 to 1937 |  | partly | no |  |  |  |  |
| 7W I | 1937 to 1938 |  | yes | no |  |  |  |  |
| 7Y I | 1938 to 1939 |  | yes | no |  |  |  |  |
| Köln I | 1933 to 1936 |  | yes | no |  |  |  |  |
| Rheinland I | 1933 to 1936 |  | yes | no |  |  |  |  |
| Eifel I | 1935 to 1940 |  | partly | no |  |  |  |  |
| Taunus G93A/G73A | 1939 to 1952 |  | yes | no |  |  |  |  |
| Taunus P1 (12M/15M) | 1952 to 1962 |  | yes | no |  |  |  |  |
| Taunus P2 (17M) | 1957 to 1960 |  | yes | no |  |  |  |  |
| Taunus P3 (17M) | 1960 to 1964 |  | partly | no |  |  |  |  |
| Taunus P4 (12M) | 1962 to 1966 |  | partly | no |  |  |  |  |
| Taunus P5 (17M/20M) | 1964 to 1967 |  | partly | no |  |  |  |  |
| Taunus P6 (12M/15M) | 1966 to 1970 |  | partly | no |  |  |  |  |
| Taunus P7 (17M/20M/26M) | 1967 to 1971 |  | partly | no |  |  |  |  |
| Taunus TC1/TC2 | 1970 to 1979 |  | no | no |  |  |  |  |
| FK I | 1951 to 1961 |  | no | no |  |  |  |  |
| Prefect E93A | 1938 to 1949 |  | no | no |  |  |  |  |
| Prefect E493A | 1949 to 1953 |  | no | no |  |  |  |  |
| Prefect 100E | 1953 to 1959 |  | no | no |  |  |  |  |
| Prefect 107E | 1959 to 1961 |  | no | no |  |  |  |  |
| Anglia E04A | 1939 to 1948 |  | no | no |  |  |  |  |
| Anglia E494A | 1949 to 1953 |  | no | no |  |  |  |  |
| Anglia 100E | 1953 to 1959 |  | no | no |  |  |  |  |
| Anglia 105E | 1959 to 1967 |  | no | no |  |  |  |  |
| Popular 103E | 1953 to 1959 |  | no | no |  |  |  |  |
| Popular 100E | 1959 to 1962 |  | no | no |  |  |  |  |
| Squire 100E | 1955 to 1959 |  | yes | no |  |  |  |  |
| Escort 100E | 1955 to 1961 |  | no | no |  |  |  |  |
| Pilot E71A | 1947 to 1951 |  | partly | no |  |  |  |  |
| Consul Mk1 | 1951 to 1956 |  | no | no |  |  |  |  |
| Consul Mk2 | 1956 to 1962 |  | no | no |  |  |  |  |
| Consul Granada | 1972 to 1975 |  | no | no |  |  |  |  |
| Zephyr Mk1 | 1951 to 1956 |  | no | no |  |  |  |  |
| Zephyr Mk2 | 1956 to 1962 |  | no | no |  |  |  |  |
| Zephyr Mk3 | 1962 to 1966 |  | no | no |  |  |  |  |
| Zephyr Mk4 | 1966 to 1972 |  | no | no |  |  |  |  |
| Corsair I | 1963 to 1970 |  | no | no |  |  |  |  |
| Cortina Mk1 | 1962 to 1966 |  | no | no |  |  |  |  |
| Cortina Mk2 | 1966 to 1970 |  | no | no |  |  |  |  |
| Cortina Mk3 | 1970 to 1976 |  | no | no |  |  |  |  |
| Cortina Mk4 | 1976 to 1979 |  | no | no |  |  |  |  |
| Cortina Mk5 | 1979 to 1982 | no | no | no |  |  |  |  |
| Capri I | 1968 to 1973 |  | no | no |  |  |  |  |
| Capri II | 1974 to 1978 |  | no | no |  |  |  |  |
| Escort Mk1 | 1967 to 1975 |  | no | no |  |  |  |  |
| Escort Mk2 | 1974 to 1980 |  | no | no |  |  |  |  |
| Granada Mk1 | 1972 to 1977 |  | no | no |  |  |  |  |
| RS200 I | 1984 to 1986 | no | yes | no |  |  |  |  |
| Transit Mk1 | 1965 to 1977 |  | no | no |  |  |  |  |
| Taunus Transit I | 1953 to 1965 |  | yes | no |  |  |  |  |
| Transit City I | from 2026 | no | no |  | no | yes | yes | no |
| P100 I | 1982 to 1987 | no | no | no |  |  |  |  |
| P100 II | 1988 to 1995 | no | no | no |  |  |  |  |
| Maverick R20 | 1993 to 1999 | yes | no | no |  |  |  |  |
| Vedette I | 1948 to 1954 |  | partly | no |  |  |  |  |
| Vendôme I | 1953 to 1954 |  | partly | no |  |  |  |  |
| Comète I | 1951 to 1954 |  | yes | no |  |  |  |  |
| E83W I | 1938 to 1957 |  | no | no |  |  |  |  |
| Thames 300E I | 1954 to 1961 |  | no | no |  |  |  |  |
| Thames 400E I | 1957 to 1965 |  | partly | no |  |  |  |  |
| A-Series I | 1973 to 1983 | no | no | no |  |  |  |  |
| Falcon XK | 1960 to 1962 |  | no | no |  |  |  |  |
| Falcon XL | 1962 to 1964 |  | no | no |  |  |  |  |
| Falcon XM | 1964 to 1965 |  | no | no |  |  |  |  |
| Falcon XP | 1965 to 1966 |  | no | no |  |  |  |  |
| Falcon XR | 1966 to 1968 |  | no | no |  |  |  |  |
| Falcon XT | 1968 to 1969 |  | no | no |  |  |  |  |
| Falcon XW | 1969 to 1970 |  | no | no |  |  |  |  |
| Falcon XY | 1970 to 1972 |  | no | no |  |  |  |  |
| Falcon XA | 1972 to 1973 |  | no | no |  |  |  |  |
| Falcon XB | 1973 to 1976 |  | no | no |  |  |  |  |
| Falcon XC | 1976 to 1979 |  | no | no |  |  |  |  |
| Falcon Ute XF | 1984 to 1993 | yes | no | no |  |  |  |  |
| Falcon Ute AU | 1999 to 2002 | yes | no | no |  |  |  |  |
| Falcon Ute BA/BF | 2002 to 2008 | yes | no | no | no | yes | yes | no |
| Falcon Ute FG/FG X | 2008 to 2016 | yes | no | no | no | yes | yes | no |
| Courier Mazda I | 1972 to 1976 |  | no | no |  |  |  |  |
| Courier Mazda II | 1977 to 1985 | yes | no | no |  |  |  |  |
| Courier Mazda III | 1985 to 1998 | yes | no | no |  |  |  |  |
| Raider I | 1991 to 1997 | no | no | no |  |  |  |  |
| Econovan II | 1977 to 1983 | yes | no | no |  |  |  |  |
| Econovan III | 1983 to 1999 | yes | no | no |  |  |  |  |
| Econovan IV | 1999 to 2020 | yes | no | no | no | yes | yes | no |
| Freda SG | 1995 to 2005 | no | no | no |  |  |  |  |
| i-Max CR | 2007 to 2011 | no | no | no | no | yes | yes | no |
| Pronto DA52 | 1999 to 2007 | no | no | no | no |  | yes | no |
| Telstar V | 1997 to 1999 | yes | no | no |  |  |  |  |
| Figo I | 2010 to 2015 | no | no | no | no | yes | yes | no |
| Figo II | 2015 to 2021 | no | no | no | no | yes | yes | no |
| GPW I | 1941 to 1945 |  | no | no |  |  |  |  |
| V8 Model B/18/40 | 1932 to 1934 |  | no | no |  |  |  |  |
| V8 Model 48/68 | 1935 to 1936 |  | no | no |  |  |  |  |
| V8 1937 | 1937 to 1940 |  | no | no |  |  |  |  |
| V8 1941 | 1941 to 1948 |  | no | no |  |  |  |  |
| GPA I | 1942 to 1943 |  | yes | no |  |  |  |  |
| Custom I | 1949 to 1951 |  | no | no |  |  |  |  |
| Custom II | 1957 to 1959 |  | no | no |  |  |  |  |
| Custom III | 1964 to 1981 | no | no | no |  |  |  |  |
| Customline I | 1952 to 1954 |  | no | no |  |  |  |  |
| Customline II | 1955 to 1956 |  | no | no |  |  |  |  |
| Mainline I | 1952 to 1956 |  | no | no |  |  |  |  |
| Crestline I | 1952 to 1954 |  | partly | no |  |  |  |  |
| Fairlane (USA) I | 1955 to 1956 |  | no | no |  |  |  |  |
| Fairlane (USA) II | 1957 to 1959 |  | no | no |  |  |  |  |
| Fairlane (USA) III | 1960 to 1961 |  | no | no |  |  |  |  |
| Fairlane (USA) IV | 1962 to 1965 |  | no | no |  |  |  |  |
| Fairlane (USA) V | 1966 to 1967 |  | no | no |  |  |  |  |
| Fairlane (USA) VI | 1968 to 1969 |  | no | no |  |  |  |  |
| Fairlane (USA) VII | 1970 to 1970 |  | no | no |  |  |  |  |
| Galaxie I | 1959 to 1959 |  | no | no |  |  |  |  |
| Galaxie II | 1960 to 1964 |  | no | no |  |  |  |  |
| Galaxie III | 1965 to 1968 |  | no | no |  |  |  |  |
| Galaxie IV | 1969 to 1974 |  | no | no |  |  |  |  |
| LTD I | 1965 to 1968 |  | no | no |  |  |  |  |
| LTD II | 1969 to 1978 |  | partly | no |  |  |  |  |
| LTD III | 1979 to 1982 | no | no | no |  |  |  |  |
| LTD IV | 1983 to 1986 | no | no | no |  |  |  |  |
| LTD II I | 1977 to 1979 |  | partly | no |  |  |  |  |
| LTD Crown Victoria I | 1980 to 1991 | no | no | no |  |  |  |  |
| Country Sedan I | 1952 to 1974 |  | no | no |  |  |  |  |
| Country Squire I | 1950 to 1951 |  | no | no |  |  |  |  |
| Country Squire II | 1952 to 1954 |  | no | no |  |  |  |  |
| Country Squire III | 1955 to 1956 |  | no | no |  |  |  |  |
| Country Squire IV | 1957 to 1959 |  | no | no |  |  |  |  |
| Country Squire V | 1960 to 1964 |  | no | no |  |  |  |  |
| Country Squire VI | 1965 to 1968 |  | no | no |  |  |  |  |
| Country Squire VII | 1969 to 1978 |  | no | no |  |  |  |  |
| Country Squire VIII | 1979 to 1991 | no | no | no |  |  |  |  |
| Del Rio I | 1957 to 1958 |  | partly | no |  |  |  |  |
| Parklane I | 1956 to 1956 |  | partly | no |  |  |  |  |
| Courier (van) I | 1952 to 1960 |  | no | no |  |  |  |  |
| Courier (USA) I | 1972 to 1982 | no | no | no |  |  |  |  |
| Falcon (USA) I | 1960 to 1963 |  | no | no |  |  |  |  |
| Falcon (USA) II | 1964 to 1965 |  | no | no |  |  |  |  |
| Falcon (USA) III | 1966 to 1970 |  | no | no |  |  |  |  |
| Ranchero I | 1957 to 1959 |  | no | no |  |  |  |  |
| Ranchero II | 1960 to 1965 |  | no | no |  |  |  |  |
| Ranchero III | 1966 to 1967 |  | no | no |  |  |  |  |
| Ranchero IV | 1968 to 1969 |  | no | no |  |  |  |  |
| Ranchero V | 1970 to 1971 |  | no | no |  |  |  |  |
| Ranchero VI | 1972 to 1976 |  | no | no |  |  |  |  |
| Ranchero VII | 1977 to 1979 |  | no | no |  |  |  |  |
| Torino I | 1968 to 1969 |  | no | no |  |  |  |  |
| Torino II | 1970 to 1971 |  | no | no |  |  |  |  |
| Torino III | 1972 to 1976 |  | no | no |  |  |  |  |
| Elite I | 1974 to 1976 |  | yes | no |  |  |  |  |
| GT40 I | 1964 to 1969 |  | no | no |  |  |  |  |
| Mustang I | 1965 to 1973 |  | no | no |  |  |  |  |
| Mustang II | 1974 to 1978 |  | no | no |  |  |  |  |
| Thunderbird I | 1955 to 1957 |  | no | no |  |  |  |  |
| Thunderbird II | 1958 to 1960 |  | no | no |  |  |  |  |
| Thunderbird III | 1961 to 1963 |  | no | no |  |  |  |  |
| Thunderbird IV | 1964 to 1966 |  | no | no |  |  |  |  |
| Thunderbird V | 1967 to 1971 |  | no | no |  |  |  |  |
| Thunderbird VI | 1972 to 1976 |  | no | no |  |  |  |  |
| Thunderbird VII | 1977 to 1979 |  | no | no |  |  |  |  |
| Thunderbird VIII | 1980 to 1982 | yes | no | no |  |  |  |  |
| Thunderbird IX | 1983 to 1988 | yes | no | no |  |  |  |  |
| Maverick (USA) 1970 | 1970 to 1977 |  | no | no |  |  |  |  |
| Pinto I | 1971 to 1980 |  | yes | no |  |  |  |  |
| Granada (USA) I | 1975 to 1980 |  | no | no |  |  |  |  |
| Granada (USA) II | 1981 to 1982 | no | no | no |  |  |  |  |
| Fairmont (USA) I | 1978 to 1983 | no | no | no |  |  |  |  |
| Durango I | 1979 to 1982 | no | no | no |  |  |  |  |
| EXP I | 1982 to 1985 | no | no | no |  |  |  |  |
| EXP II | 1985 to 1988 | no | no | no |  |  |  |  |
| Focus (USA) I | 2000 to 2007 | no | no | no | no |  | yes | no |
| Focus (USA) II | 2008 to 2011 | no | no | no | no | yes | yes | no |
| Bronco I | 1966 to 1977 |  | no | no |  |  |  |  |
| Bronco II | 1978 to 1979 |  | no | no |  |  |  |  |
| Bronco III | 1980 to 1986 | yes | no | no |  |  |  |  |
| Bronco IV | 1987 to 1991 | yes | no | no |  |  |  |  |
| Bronco II I | 1984 to 1990 | no | no | no |  |  |  |  |
| Aerostar I | 1986 to 1997 | yes | partly | no | no |  | yes | no |
| F-100 I | 1948 to 1952 |  | no | no |  |  |  |  |
| F-100 II | 1953 to 1956 |  | no | no |  |  |  |  |
| F-100 III | 1957 to 1960 |  | no | no |  |  |  |  |
| F-100 IV | 1961 to 1966 |  | no | no |  |  |  |  |
| F-100 V | 1967 to 1972 |  | no | no |  |  |  |  |
| F-100 VI | 1973 to 1979 |  | no | no |  |  |  |  |
| F-250 VII | 1980 to 1986 | yes | no | no |  |  |  |  |
| F-250 VIII | 1987 to 1991 | yes | no | no |  |  |  |  |
| F-250 IX | 1992 to 1997 | yes | no | no | no |  | yes | no |
| F-250 X | 1997 to 1999 | yes | no | no | no |  | yes | no |
| E-Series I | 1961 to 1967 |  | no | no |  |  |  |  |
| E-Series II | 1968 to 1974 |  | no | no |  |  |  |  |
| E-Series III | 1975 to 1991 | yes | no | no |  |  |  |  |
| Ranger (USA) T6 | 2019 to 2023 | no | no | no | no | yes | yes | no |
| Ranger (USA) P703 | from 2024 | no | no | no | no | yes | yes | no |
| Expedition U717 | from 2025 | yes | no | no | yes | yes | yes | no |
| F-250 Super Duty IV | from 2023 | yes | no | no | yes | yes | yes | no |
| Versailles (France) I | 1954 to 1957 |  | no | no |  |  |  |  |
| Landau (Australia) I | 1973 to 1976 |  | partly | no |  |  |  |  |
| Fairlane (Argentina) I | 1969 to 1982 | no | no | no |  |  |  |  |
| Prefect (Australia) A53A/A493A | 1946 to 1953 |  | no | no |  |  |  |  |
| Anglia (Australia) A54A/A494A | 1946 to 1953 |  | no | no |  |  |  |  |
| Maverick (Australia) Y60 | 1988 to 1994 | no | no | no |  |  |  |  |
| Escort (China) I | 2015 to 2023 | no | no | no | no | yes | yes | no |
| Taurus (China) I | 2015 to 2022 | no | partly | no | no | yes | yes | no |
| Mondeo (China) V | from 2022 | no | no | no | no | yes | yes | no |
| Mondeo Sport (China) I | from 2021 | no | no | no | no | yes | yes | no |
| Equator (China) I | from 2021 | no | no | no | no | yes | yes | no |
| Edge L (China) III | from 2023 | no | no | no | no | yes | yes | no |
| Bronco New Energy (China) I | from 2025 | no | no | no | no | yes | yes | no |
| Focus Classic (China) I | 2011 to 2014 | no | no | no | no | yes | yes | no |
| Focus (Argentina) II | 2008 to 2016 | no | no | no | no | yes | yes | no |
| Escort (Argentina) VI | 1996 to 2004 | no | no | no |  |  |  |  |
| Escort (Brazil) IV | 1987 to 1996 | no | no | no |  |  |  |  |
| Galaxy (Argentina) I | 1991 to 1996 | no | no | no |  |  |  |  |
| Fiesta (Mexico) V | 2002 to 2010 | no | no | no | no | yes | yes | no |
| Fiesta (Brazil) IV | 1996 to 2006 | no | no | no |  |  |  |  |
| Transit (China) VE83 | 1997 to 2017 | no | no | no | no | yes | yes | no |
| Transit (China) V348 | from 2008 | no | no | no | no | yes | yes | no |
| Transit Custom (China) I | from 2016 | no | no | no | no | yes | yes | no |
| Bantam I | 1983 to 2011 | no | no | no |  |  |  |  |
| Belina I | 1970 to 1991 | no | no | no |  |  |  |  |
| Capri SA | 1989 to 1994 | yes | no | no |  |  |  |  |
| Corcel I | 1968 to 1977 |  | no | no |  |  |  |  |
| Corcel II | 1977 to 1986 | no | no | no |  |  |  |  |
| Corsair UA | 1989 to 1992 | no | no | no |  |  |  |  |
| Del Rey I | 1981 to 1991 | no | yes | no |  |  |  |  |
| EcoSport I | 2003 to 2012 | yes | no | no | yes | yes | yes | no |
| F-1000 I | 1979 to 1998 | no | no | no |  |  |  |  |
| Falcon XD | 1979 to 1982 | yes | no | no |  |  |  |  |
| Falcon XE | 1982 to 1984 | yes | no | no |  |  |  |  |
| Falcon XF | 1984 to 1988 | yes | no | no |  |  |  |  |
| Falcon EA | 1988 to 1991 | yes | no | no |  |  |  |  |
| Falcon EB | 1991 to 1993 | yes | no | no |  |  |  |  |
| Falcon ED | 1993 to 1994 | yes | no | no |  |  |  |  |
| Falcon EF | 1994 to 1996 | yes | no | no |  |  |  |  |
| Falcon EL | 1996 to 1998 | yes | no | no |  |  |  |  |
| Falcon AU | 1998 to 2002 | yes | no | no |  |  |  |  |
| Falcon BA | 2002 to 2005 | yes | no | no |  |  |  |  |
| Falcon BF | 2005 to 2010 | yes | no | no | no | yes | yes | no |
| Falcon FG | 2008 to 2014 | yes | no | no | no | yes | yes | no |
| Falcon FG X | 2014 to 2016 | yes | no | no | no | yes | yes | no |
| Falcon Ute XG | 1993 to 1996 | yes | no | no |  |  |  |  |
| Falcon Ute XH | 1996 to 1999 | yes | no | no |  |  |  |  |
| Festiva I | 1986 to 1990 | yes | no | no |  |  |  |  |
| Festiva II | 1993 to 2000 | yes | no | no |  |  |  |  |
| Ikon I | 1999 to 2011 | no | yes | no | no | yes | yes | no |
| Ixion CP | 1999 to 2004 | no | no | no |  |  |  |  |
| Laser KA | 1981 to 1985 | yes | no | no |  |  |  |  |
| Laser KC | 1985 to 1990 | yes | no | no |  |  |  |  |
| Laser KF | 1989 to 1994 | yes | no | no |  |  |  |  |
| Laser KJ | 1994 to 1999 | yes | no | no |  |  |  |  |
| Laser KN | 1999 to 2005 | yes | no | no | no |  | yes | no |
| Pampa I | 1982 to 1997 | no | partly | no |  |  |  |  |
| Royale I | 1992 to 1996 | no | no | no |  |  |  |  |
| Telstar AR | 1982 to 1987 | yes | no | no |  |  |  |  |
| Telstar AT | 1987 to 1991 | yes | no | no |  |  |  |  |
| Telstar AX | 1991 to 1997 | yes | no | no |  |  |  |  |
| Territory CX743MCA | from 2022 | yes | no | no | yes | yes | yes | no |
| Verona I | 1989 to 1992 | no | no | no |  |  |  |  |
| Verona II | 1993 to 1996 | no | no | no |  |  |  |  |
| Versailles I | 1991 to 1996 | no | yes | no |  |  |  |  |
| Cortina (Australia) TC-TF | 1970 to 1983 | no | no | no |  |  |  |  |
| Courier (Brazil) I | 1996 to 2013 | no | no | no | no | yes | yes | no |
| F-100 (Argentina) I | 1964 to 2011 | no | no | no | no | yes | yes | no |
| Fairlane (Australia) I | 1959 to 2007 | yes | no | no | no |  | yes | no |
| Falcon (Argentina) I | 1962 to 1991 | no | no | no |  |  |  |  |
| Fiesta (Brazil) V | 2002 to 2014 | yes | no | no | no | yes | yes | no |
| Galaxie (Brazil) I | 1967 to 1983 | no | no | no |  |  |  |  |
| Ka (South America) II | 2008 to 2013 | no | no | no | no | yes | yes | no |
| Ka (South America) III | 2014 to 2021 | no | no | no | no | yes | yes | no |
| Landau (Brazil) I | 1971 to 1983 | no | no | no |  |  |  |  |
| Maverick (Brazil) I | 1973 to 1979 |  | no | no |  |  |  |  |
| Ranger PE/PG International | 1998 to 2006 | yes | no | no | yes |  | yes | no |
| Ranger PJ/PK International | 2006 to 2011 | yes | no | no | yes | yes | yes | no |
| Taunus (Argentina) TC | 1974 to 1984 | no | no | no |  |  |  |  |
| Taunus (Turkey) TC | 1984 to 1994 | no | no | no |  |  |  |  |

</details>

<details><summary>Foton (14)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Grand General G9 I | 2021 to 2021 | no | no | no | no | no | no | no |
| Gratour V3 I | from 2014 | no | no | no | no | no | no | no |
| Midi I | 2008 to 2014 | no | partly | no | no | no | no | no |
| MP-X I | from 2007 | no | partly | no | no | no | no | no |
| Saga I | 2003 to 2022 | no | no | no | no | no | no | no |
| Sauvana I | 2014 to 2021 | yes | yes | no | no | no | no | no |
| Smart Smurf E7 I | from 2022 | no | no |  | no | no | no | no |
| Toano I | from 2015 | no | partly | no | no | no | no | no |
| Toano Grand-V I | from 2024 | no | no |  | no | no | no | no |
| Tunland I | from 2011 | yes | partly | no | no | no | no | no |
| Tunland Yutu I | from 2019 | no | no | no | no | no | no | no |
| View I | 2007 to 2014 | yes | no | no | no | no | no | no |
| View II | from 2014 | yes | no | no | no | no | no | no |
| View i-series I | from 2024 | no | no |  | no | no | no | no |

</details>

<details><summary>Foxtron (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Bria I | from 2025 | no | no |  | no | no | no | no |

</details>

<details><summary>FPV (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| F6X I | 2008 to 2009 | no | no | no | no | no | no | no |
| F6 I | 2004 to 2014 | no | yes | no | no | no | no | no |
| GT I | 2004 to 2014 | no | no | no | no | no | no | no |
| Pursuit I | 2003 to 2014 | no | no | no | no | no | no | no |

</details>

<details><summary>Framo (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| V 901 I | 1951 to 1954 |  | no | no |  |  |  |  |

</details>

<details><summary>Freelander (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 8 I | from 2026 | no | no | no | no | no | no | no |

</details>

<details><summary>Freight Rover (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 200 / 300 I | 1984 to 1989 | no | no | no |  |  |  |  |
| Sherpa K2 | 1982 to 1984 | no | no | no |  |  |  |  |

</details>

<details><summary>Freightliner (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Sprinter (USA) T1N | 2001 to 2006 | no | no | no | no |  | no | no |
| Sprinter (USA) W906 | 2007 to 2018 | no | no | no | no | no | no | no |
| Sprinter (USA) W907 | 2019 to 2021 | no | no | no | no | no | no | no |

</details>

<details><summary>Frisian Motors (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Electric UTV I | 2011 to 2019 | no | no |  | no | no | no | no |
| FM-50 I | from 2015 | no | no |  | no | no | no | no |
| FM-90 I | from 2021 | no | no |  | no | no | no | no |
| Leffert I | from 2016 | no | no |  | no | no | no | no |

</details>

<details><summary>Frontenac (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Frontenac I | 1960 to 1960 |  | no | no |  |  |  |  |

</details>

<details><summary>FSM (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 126p I | 1973 to 2000 | no | no | no |  |  |  |  |

</details>

<details><summary>FSO (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Lanos I | 2004 to 2008 | no | no | no | no | no | no | no |
| Polonez I | 1978 to 2002 | no | yes | no | no |  | no | no |
| Syrena I | 1957 to 1983 | no | no | no |  |  |  |  |
| Warszawa I | 1951 to 1973 |  | no | no |  |  |  |  |

</details>

<details><summary>Fuldamobil (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| N to S-7 I | 1951 to 1969 |  | no | no |  |  |  |  |

</details>

<details><summary>Fuso (5)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Canter Van E26 | from 2014 | no | no | no | no | no | no | no |
| Rosa B10 | 1960 to 1973 |  | no | no |  |  |  |  |
| Rosa B200 | 1973 to 1986 | no | no | no |  |  |  |  |
| Rosa BE4 | 1986 to 1997 | no | no | no |  |  |  |  |
| Rosa BE6/BE7 | from 1997 | yes | no | no | no | no | no | no |

</details>

<details><summary>GAC (47)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Aion V II | from 2024 | yes | no |  | yes | no | no | no |
| Aion i60 I | from 2025 | no | no | no | no | no | no | no |
| Aion LX I | 2019 to 2026 | yes | no |  | no | no | no | no |
| Aion N60 I | from 2026 | no | no |  | no | no | no | no |
| Aion RT I | from 2024 | no | yes |  | no | no | no | no |
| Aion S I | from 2021 | yes | no |  | no | no | no | no |
| Aion S II | 2023 to 2026 | yes | no |  | no | no | no | no |
| Aion UT I | from 2025 | no | no |  | no | no | no | no |
| Aion V I | 2020 to 2024 | yes | no |  | partly | no | no | no |
| Aion Y I | from 2021 | yes | no |  | no | no | no | no |
| E8 I | from 2023 | no | no | no | no | no | no | no |
| Emkoo I | from 2022 | no | no | no | no | no | no | no |
| Empow I | from 2021 | no | no | no | no | no | no | no |
| GA3S I | 2013 to 2019 | no | no | no | no | no | no | no |
| GA4 I | 2018 to 2023 | no | no | no | no | no | no | no |
| GA5 I | 2010 to 2018 | no | no | no | no | no | no | no |
| GA6 I | 2014 to 2019 | no | no | no | no | no | no | no |
| GA6 II | 2019 to 2023 | no | no | no | no | no | no | no |
| GA8 I | 2016 to 2019 | no | no | no | no | no | no | no |
| GA8 II | 2020 to 2023 | no | no | no | no | no | no | no |
| GE3 I | 2017 to 2020 | yes | no |  | no | no | no | no |
| GS3 I | 2017 to 2022 | yes | no | no | no | no | no | no |
| GS3 II | from 2023 | yes | no | no | no | no | no | no |
| GS4 I | 2015 to 2019 | no | no | no | no | no | no | no |
| GS4 II | 2019 to 2025 | no | no | no | no | no | no | no |
| GS4 III | 2021 to 2025 | no | no | no | no | no | no | no |
| GS4 IV | from 2024 | no | no | no | no | no | no | no |
| GS4 V | from 2026 | no | no | no | no | no | no | no |
| GS5 I | 2011 to 2017 | no | no | no | no | no | no | no |
| GS5 II | 2018 to 2025 | no | no | no | no | no | no | no |
| GS7 I | 2017 to 2021 | no | no | no | no | no | no | no |
| GS8 I | 2016 to 2022 | yes | no | no | no | no | no | no |
| GS8 II | from 2021 | yes | no | no | no | no | no | no |
| Hycan A06 I | from 2022 | no | no |  | no | no | no | no |
| Hycan V09 I | 2023 to 2025 | no | no |  | no | no | no | no |
| Hyptec A800 I | from 2026 | no | no | no | no | no | no | no |
| Hyptec GT I | from 2023 | no | no |  | no | no | no | no |
| Hyptec GT II | from 2026 | no | no |  | no | no | no | no |
| Hyptec HL I | from 2025 | no | no | no | no | no | no | no |
| Hyptec HT I | from 2023 | no | no | no | no | no | no | no |
| Hyptec SSR I | from 2023 | no | no |  | no | no | no | no |
| M6 I | from 2018 | no | no | no | no | no | no | no |
| M8 I | 2017 to 2025 | yes | no | no | no | no | no | no |
| M8 II | from 2022 | yes | no | no | no | no | no | no |
| Xiangwang S7 I | from 2025 | no | no | no | no | no | no | no |
| Xiangwang S9 I | from 2025 | no | no | no | no | no | no | no |
| Yue 7 I | from 2026 | no | no | no | no | no | no | no |

</details>

<details><summary>Garia (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Monaco I | 2015 to 2018 | no | no |  | no | no | no | no |

</details>

<details><summary>GAZ (13)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| A I | 1932 to 1936 |  | yes | no |  |  |  |  |
| M1 I | 1936 to 1943 |  | yes | no |  |  |  |  |
| 67 I | 1943 to 1953 |  | yes | no |  |  |  |  |
| 69 I | 1953 to 1973 |  | yes | no |  |  |  |  |
| M20 Pobeda I | 1946 to 1958 |  | yes | no |  |  |  |  |
| 12 ZIM I | 1950 to 1960 |  | yes | no |  |  |  |  |
| 13 Chaika I | 1959 to 1981 | no | no | no |  |  |  |  |
| 14 Chaika I | 1977 to 1988 | no | yes | no |  |  |  |  |
| Gazelle I | 1994 to 2010 | no | no | no | no | no | no | no |
| Gazelle Business I | from 2010 | no | no | no | no | no | no | no |
| Gazelle Next I | from 2013 | no | no | no | no | no | no | no |
| Sobol I | from 1998 | no | no | no | no | no | no | no |
| Sobol NN I | from 2022 | no | no | no | no | no | no | no |

</details>

<details><summary>Geely (60)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Emgrand EC7 | 2009 to 2016 | yes | yes | no | no | no | no | partly |
| EX5 I | from 2024 | yes | yes |  | no | no | no | partly |
| Starray EM-i I | from 2026 | yes | yes | no | no | no | no | no |
| E2 I | from 2026 | yes | yes |  | no | no | no | no |
| Monjaro EM-i I | from 2026 | no | yes | no | no | no | no | no |
| Binrui I | 2018 to 2026 | no | partly | no | no | no | no | no |
| Binyue I | from 2018 | no | yes | no | no | no | no | no |
| Borui I | 2015 to 2022 | no | yes | no | no | no | no | no |
| Borui GE I | 2018 to 2022 | no | no | no | no | no | no | no |
| Boyue I | 2016 to 2024 | no | no | no | no | no | no | no |
| Boyue II | from 2019 | no | no | no | no | no | no | no |
| Boyue III | from 2022 | no | no | no | no | no | no | no |
| Boyue V | from 2023 | no | no | no | no | no | no | no |
| Boyue VI | from 2025 | no | no | no | no | no | no | no |
| CD I | 2009 to 2011 | no | yes | no | no | no | no | no |
| CK I | 2005 to 2016 | yes | yes | no | no | no | no | no |
| Emgrand II | 2014 to 2018 | yes | no | no | no | no | no | no |
| Emgrand III | 2018 to 2021 | yes | no | no | no | no | no | no |
| Emgrand IV | from 2021 | yes | no | no | no | no | no | no |
| Emgrand V | from 2025 | yes | no | no | no | no | no | no |
| Emgrand EC8 I | 2010 to 2014 | yes | no | no | no | no | no | no |
| Emgrand L I | 2016 to 2025 | no | no | no | no | no | no | no |
| Emgrand L II | from 2022 | no | no | no | no | no | no | no |
| Emgrand S I | 2016 to 2021 | no | no | no | no | no | no | no |
| Emgrand S II | 2021 to 2024 | no | no | no | no | no | no | no |
| Englon SC5-RV I | 2011 to 2015 | yes | no | no | no | no | no | no |
| Galaxy A7 I | from 2025 | no | no | no | no | no | no | no |
| Galaxy Cruiser 700 I | from 2026 | no | no | no | no | no | no | no |
| Galaxy E8 I | from 2024 | no | no |  | no | no | no | no |
| Galaxy L6 I | from 2023 | no | yes | no | no | no | no | no |
| Galaxy L7 I | 2023 to 2026 | yes | no | no | no | no | no | no |
| Galaxy M7 I | from 2026 | no | no | no | no | no | no | no |
| Galaxy M9 I | from 2025 | yes | no | no | no | no | no | no |
| Galaxy Starshine 6 I | from 2025 | no | no | no | no | no | no | no |
| Galaxy Starshine 7 I | from 2026 | no | no | no | no | no | no | no |
| Galaxy Starshine 8 I | from 2025 | no | no | no | no | no | no | no |
| Galaxy TT I | from 2026 | no | no |  | no | no | no | no |
| Geometry A I | from 2019 | no | no |  | no | no | no | no |
| Geometry C I | from 2020 | no | no |  | no | no | no | no |
| Geometry E I | from 2022 | no | no |  | no | no | no | no |
| GX9 I | 2014 to 2017 | no | yes | no | no | no | no | no |
| Haoyue I | from 2020 | no | no | no | no | no | no | no |
| Haoyue II | from 2023 | no | no | no | no | no | no | no |
| HQ I | 1998 to 2006 | no | partly | no | no |  | no | no |
| Icon I | from 2020 | no | yes | no | no | no | no | no |
| Jiaji I | from 2019 | no | yes | no | no | no | no | no |
| LC I | 2008 to 2016 | yes | yes | no | no | no | no | no |
| MK I | 2006 to 2020 | yes | yes | no | no | no | no | no |
| Panda Mini EV I | from 2022 | no | no |  | no | no | no | no |
| Xingrui I | from 2020 | no | no | no | no | no | no | no |
| Xingyue L I | from 2021 | no | yes | no | no | no | no | no |
| Xingyue S I | from 2019 | no | no | no | no | no | no | no |
| Yuanjing I | 2009 to 2015 | yes | no | no | no | no | no | no |
| Yuanjing II | 2013 to 2017 | yes | no | no | no | no | no | no |
| Yuanjing S1 I | 2017 to 2019 | no | partly | no | no | no | no | no |
| Yuanjing X1 I | 2017 to 2021 | no | no | no | no | no | no | no |
| Yuanjing X3 I | from 2017 | yes | no | no | no | no | no | no |
| Yuanjing X6 I | 2012 to 2016 | yes | no | no | no | no | no | no |
| Yuanjing X6 II | 2016 to 2024 | yes | no | no | no | no | no | no |
| Yuanjing X6 III | from 2024 | yes | no | no | no | no | no | no |

</details>

<details><summary>GEM (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| e2 I | from 1998 | no | no |  | no | no | no | no |

</details>

<details><summary>Genesis (9)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| G70 IK | from 2017 | yes | yes | no | yes | yes | yes | partly |
| G80 DH | 2016 to 2020 | yes | no | no | yes | yes | yes | partly |
| G80 RG3 | from 2020 | yes | no | no | yes | yes | yes | partly |
| G90 HI | 2016 to 2021 | yes | no | no | no | yes | yes | partly |
| G90 RS4 | from 2021 | yes | no | no | no | yes | yes | partly |
| GV60 JW1 | from 2021 | yes | yes |  | partly | yes | yes | partly |
| GV70 JK1 | from 2020 | yes | yes | no | no | yes | yes | partly |
| GV80 JX1 | from 2020 | yes | partly | no | yes | yes | yes | partly |
| GV90 JG1 | from 2026 | no | no |  | no | yes | yes | no |

</details>

<details><summary>Geo (7)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Metro I | 1989 to 1994 | no | no | no |  |  |  |  |
| Metro II | 1994 to 1997 | no | no | no | no |  | no | no |
| Prizm I | 1989 to 1992 | yes | no | no |  |  |  |  |
| Prizm II | 1992 to 1997 | yes | no | no | no |  | no | no |
| Spectrum I | 1989 to 1989 | no | no | no |  |  |  |  |
| Storm I | 1989 to 1993 | no | no | no |  |  |  |  |
| Tracker I | 1989 to 1997 | no | no | no | no |  | no | no |

</details>

<details><summary>Ginetta (8)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| G15 I | 1968 to 1974 |  | partly | no |  |  |  |  |
| G21 I | 1973 to 1978 |  | no | no |  |  |  |  |
| G26 I | 1984 to 1992 | no | no | no |  |  |  |  |
| G32 I | 1989 to 1992 | no | partly | no |  |  |  |  |
| G4 I | 1959 to 1969 |  | no | no |  |  |  |  |
| G4 II | 1981 to 1989 | no | no | no |  |  |  |  |
| G40 I | from 2008 | no | no | no | no | no | no | no |
| G60 I | 2012 to 2015 | no | no | no | no | no | no | no |

</details>

<details><summary>Giocattolo (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Group B I | 1986 to 1989 | no | no | no |  |  |  |  |

</details>

<details><summary>Glas (6)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 1004 / 1204 / 1304 I | 1962 to 1968 |  | no | no |  |  |  |  |
| 1700 I | 1964 to 1967 |  | yes | no |  |  |  |  |
| GT I | 1964 to 1968 |  | yes | no |  |  |  |  |
| Goggomobil I | 1955 to 1969 |  | no | no |  |  |  |  |
| Isar I | 1958 to 1965 |  | partly | no |  |  |  |  |
| V8 I | 1966 to 1968 |  | yes | no |  |  |  |  |

</details>

<details><summary>Glickenhaus (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| SCG 003 I | from 2014 | no | no | no | no | no | no | no |
| SCG 004 I | from 2024 | no | no | no | no | no | no | no |

</details>

<details><summary>GLM (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| ZZ EV | 2014 to 2021 | no | no |  | no | no | no | no |

</details>

<details><summary>GMC (39)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Sierra GMT400 | 1988 to 2000 | yes | no | no | yes |  | yes | no |
| Sierra GMT800 | 1999 to 2006 | yes | no | no | yes |  | yes | partly |
| Sierra GMT900 | 2007 to 2013 | yes | no | no | yes | yes | yes | partly |
| Sierra K2XX | 2014 to 2018 | yes | no | no | yes | yes | yes | partly |
| Sierra T1XX | from 2019 | yes | partly | no | yes | yes | yes | partly |
| Yukon GMT400 | 1992 to 1999 | yes | no | no | yes |  | yes | no |
| Yukon GMT800 | 2000 to 2006 | yes | no | no | yes |  | yes | partly |
| Yukon GMT900 | 2007 to 2014 | yes | no | no | yes | yes | yes | partly |
| Yukon K2XX | 2015 to 2020 | yes | no | no | yes | yes | yes | partly |
| Yukon T1XX | from 2021 | yes | no | no | yes | yes | yes | partly |
| Jimmy II | 1995 to 2005 | yes | no | no | no |  | yes | partly |
| Envoy II | 2002 to 2009 | yes | partly | no | no | yes | yes | partly |
| Acadia I | 2007 to 2016 | yes | no | no | yes | yes | yes | partly |
| Acadia II | 2017 to 2023 | yes | no | no | yes | yes | yes | partly |
| Acadia III | from 2024 | yes | no | no | yes | yes | yes | no |
| Terrain I | 2010 to 2017 | yes | no | no | yes | yes | yes | partly |
| Terrain II | 2018 to 2024 | yes | no | no | yes | yes | yes | partly |
| Terrain III | from 2025 | yes | no | no | yes | yes | yes | no |
| Canyon I | 2004 to 2012 | yes | no | no | yes | yes | yes | partly |
| Canyon II | 2015 to 2022 | yes | no | no | yes | yes | yes | partly |
| Canyon III | from 2023 | yes | no | no | yes | yes | yes | no |
| Savana I | from 1996 | yes | no | no | no | yes | yes | partly |
| Hummer EV I | from 2022 | yes | no |  | no | yes | yes | partly |
| Sonoma II | 1994 to 2004 | yes | no | no | no |  | yes | no |
| Safari II | 1995 to 2005 | yes | no | no | no |  | yes | no |
| Suburban GMT400 | 1992 to 1999 | yes | no | no | no |  | yes | no |
| C/K III | 1973 to 1991 | no | no | no |  |  |  |  |
| Vandura III | 1971 to 1996 | no | no | no | no |  | yes | no |
| Yukon XL GMT800 | 2000 to 2006 | no | no | no | no |  | yes | no |
| Yukon XL GMT900 | 2007 to 2014 | no | no | no | no | yes | yes | no |
| Yukon XL K2XX | 2015 to 2020 | no | no | no | no | yes | yes | no |
| Yukon XL T1XX | from 2021 | no | no | no | no | yes | yes | no |
| Sprint I | 1971 to 1977 |  | no | no |  |  |  |  |
| Caballero I | 1978 to 1987 | no | no | no |  |  |  |  |
| Syclone I | 1991 to 1991 | no | yes | no |  |  |  |  |
| Typhoon I | 1992 to 1993 | no | no | no |  |  |  |  |
| Sierra EV I | from 2024 | yes | no |  | no | yes | yes | no |
| Sierra VI | from 2027 | yes | no | no | yes | yes | yes | no |
| Chevette I | 1992 to 1995 | no | partly | no |  |  |  |  |

</details>

<details><summary>Goggomobil (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Dart I | 1959 to 1962 |  | partly | no |  |  |  |  |
| Goggomobil I | 1955 to 1969 |  | no | no |  |  |  |  |

</details>

<details><summary>Goliath (5)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| GD 750 I | 1949 to 1955 |  | no | no |  |  |  |  |
| GP 1100 I | 1957 to 1961 |  | no | no |  |  |  |  |
| GP 700 I | 1950 to 1957 |  | no | no |  |  |  |  |
| Goli I | 1955 to 1961 |  | no | no |  |  |  |  |
| Jagdwagen Typ 34 | 1957 to 1960 |  | yes | no |  |  |  |  |

</details>

<details><summary>Gonow (5)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Aoosed GX5 I | 2010 to 2014 | no | no | no | no | no | no | no |
| GX6 I | 2014 to 2016 | no | yes | no | no | no | no | no |
| Saboo I | 2010 to 2015 | no | partly | no | no | no | no | no |
| Way I | 2012 to 2016 | no | no | no | no | no | no | no |
| Xinglang I | 2013 to 2016 | no | no | no | no | no | no | no |

</details>

<details><summary>Goupil (5)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| G2 I | from 2020 | no | no |  | no | no | no | no |
| G3 I | 2007 to 2020 | no | no |  | no | no | no | no |
| G4 I | from 2017 | no | yes |  | no | no | no | no |
| G5 I | 2010 to 2020 | no | no | no | no | no | no | no |
| G6 I | from 2020 | no | yes |  | no | no | no | no |

</details>

<details><summary>Great Wall (67)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Haval H6 III | from 2020 | yes | no | no | partly | no | no | partly |
| Haval Jolion I | from 2020 | yes | no | no | partly | no | no | partly |
| WEY Coffee 01 I | from 2021 | no | no | no | no | no | no | partly |
| Tank 300 I | from 2020 | yes | no | no | no | no | no | partly |
| Poer I | from 2019 | yes | no | no | no | no | no | partly |
| Haval H2 I | 2014 to 2021 | yes | no | no | no | no | no | no |
| Haval H9 I | from 2014 | yes | no | no | no | no | no | no |
| Tank 500 I | from 2021 | yes | no | no | no | no | no | no |
| Cannon Alpha I | from 2024 | yes | no | no | no | no | no | no |
| Coolbear I | 2009 to 2015 | yes | yes | no | no | no | no | no |
| Cowry I | 2007 to 2015 | no | partly | no | no | no | no | no |
| Deer I | 1996 to 2013 | yes | no | no | no | no | no | no |
| Florid I | 2008 to 2013 | no | partly | no | no | no | no | no |
| Haval Big Dog I | from 2020 | no | no | no | no | no | no | no |
| Haval Big Dog II | from 2023 | no | no | no | no | no | no | no |
| Haval Chitu I | from 2021 | no | no | no | no | no | no | no |
| Haval Cool Dog I | from 2022 | no | no | no | no | no | no | no |
| Haval F5 I | 2018 to 2020 | no | no | no | no | no | no | no |
| Haval F7 I | 2018 to 2024 | no | no | no | no | no | no | no |
| Haval H1 I | 2012 to 2014 | no | no | no | no | no | no | no |
| Haval H1 II | 2014 to 2021 | no | no | no | no | no | no | no |
| Haval H10 I | from 2026 | no | no | no | no | no | no | no |
| Haval H2s I | 2016 to 2019 | no | no | no | no | no | no | no |
| Haval H3 I | 2005 to 2014 | yes | partly | no | no | no | no | no |
| Haval H4 I | 2017 to 2020 | no | no | no | no | no | no | no |
| Haval H5 I | 2010 to 2020 | yes | no | no | no | no | no | no |
| Haval H5 II | from 2023 | yes | no | no | no | no | no | no |
| Haval H6 I | 2011 to 2020 | no | no | no | no | no | no | no |
| Haval H6 II | from 2017 | no | no | no | partly | no | no | no |
| Haval H6 Coupe I | 2015 to 2018 | no | no | no | no | no | no | no |
| Haval H6 Coupe II | 2017 to 2021 | no | no | no | no | no | no | no |
| Haval H6 Coupe III | from 2021 | no | no | no | no | no | no | no |
| Haval H7 I | 2015 to 2021 | no | no | no | no | no | no | no |
| Haval H8 I | 2013 to 2018 | no | no | no | no | no | no | no |
| Haval H9 II | from 2024 | yes | no | no | no | no | no | no |
| Haval M6 I | 2017 to 2021 | no | no | no | no | no | no | no |
| Haval M6 II | from 2020 | no | no | no | no | no | no | no |
| Haval Raptor I | from 2023 | no | no | no | no | no | no | no |
| Haval Shenshou I | from 2021 | no | no | no | no | no | no | no |
| Haval Xiaolong I | from 2023 | no | no | no | no | no | no | no |
| Haval Xiaolong Max I | from 2023 | no | no | no | no | no | no | no |
| King Kong Cannon I | from 2021 | no | no | no | no | no | no | no |
| Pegasus I | 2003 to 2008 | yes | no | no | no | no | no | no |
| Peri I | 2007 to 2010 | no | partly | no | no | no | no | no |
| Safe I | 2002 to 2009 | yes | no | no | no | no | no | no |
| Sailor I | 2001 to 2010 | yes | partly | no | no | no | no | no |
| Sing I | 2005 to 2008 | no | no | no | no | no | no | no |
| SoCool I | 2003 to 2010 | yes | no | no | no | no | no | no |
| Tank 300 II | from 2026 | yes | no | no | no | no | no | no |
| Tank 400 I | from 2023 | no | no | no | no | no | no | no |
| Tank 700 I | from 2024 | no | no | no | no | no | no | no |
| Voleex C10 I | 2010 to 2014 | yes | yes | no | no | no | no | no |
| Voleex C30 I | 2010 to 2018 | yes | yes | no | no | no | no | no |
| Voleex C50 I | 2012 to 2016 | yes | no | no | no | no | no | no |
| WEY Gaoshan I | from 2023 | no | no | no | no | no | no | no |
| WEY Gaoshan II | from 2026 | no | no | no | no | no | no | no |
| WEY Lanshan I | from 2023 | no | no | no | no | no | no | no |
| WEY Lanshan II | from 2026 | no | no | no | no | no | no | no |
| WEY Latte I | from 2021 | no | no | no | no | no | no | no |
| WEY Macchiato I | 2021 to 2023 | no | no | no | no | no | no | no |
| WEY P8 I | 2017 to 2020 | no | no | no | no | no | no | no |
| WEY V9X I | from 2026 | no | no | no | no | no | no | no |
| WEY VV5 I | 2017 to 2021 | no | no | no | no | no | no | no |
| WEY VV6 I | 2018 to 2021 | no | no | no | no | no | no | no |
| WEY VV7 I | 2017 to 2021 | no | no | no | no | no | no | no |
| Wingle I | from 2006 | yes | partly | no | no | no | no | no |
| Wingle 7 I | from 2018 | yes | yes | no | no | no | no | no |

</details>

<details><summary>Grecav (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Eke I | 2002 to 2014 | no | no | no | no | no | no | no |
| Eke Pick Up I | 2005 to 2015 | no | no | no | no | no | no | no |
| Sonique I | 2010 to 2015 | no | no | no | no | no | no | no |

</details>

<details><summary>GSM (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Dart I | 1958 to 1966 |  | no | no |  |  |  |  |
| Flamingo I | 1962 to 1966 |  | no | no |  |  |  |  |

</details>

<details><summary>GTA Spano (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Spano I | from 2012 | no | no | no | no | no | no | no |

</details>

<details><summary>Gumpert (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Apollo I | 2005 to 2012 | no | yes | no | no | no | no | no |

</details>

<details><summary>Gurgel (6)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| BR-800 I | 1988 to 1992 | no | no | no |  |  |  |  |
| Carajás I | 1984 to 1995 | no | no | no |  |  |  |  |
| Itaipu I | 1975 to 1976 |  | no |  |  |  |  |  |
| Motomachine I | 1991 to 1991 | no | no | no |  |  |  |  |
| Supermini I | 1992 to 1995 | no | no | no |  |  |  |  |
| X-12 I | 1974 to 1988 | no | no | no |  |  |  |  |

</details>

<details><summary>Gutbrod (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Superior I | 1950 to 1954 |  | partly | no |  |  |  |  |

</details>

<details><summary>Hafei (7)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Baili I | 1997 to 2004 | no | no | no | no |  | no | no |
| Lobo I | 2002 to 2011 | yes | no | no | no | no | no | no |
| Minyi I | 2003 to 2012 | no | no | no | no | no | no | no |
| Minyi II | 2012 to 2018 | no | no | no | no | no | no | no |
| Saibao III I | 2005 to 2012 | yes | no | no | no | no | no | no |
| Saibao V I | 2006 to 2007 | no | no | no | no |  | no | no |
| Xiaobawang I | 2008 to 2018 | no | no | no | no | no | no | no |

</details>

<details><summary>Haima (14)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 2 I | 2009 to 2015 | no | partly | no | no | no | no | no |
| 3 I | 2007 to 2013 | no | no | no | no | no | no | no |
| 7 I | from 2010 | no | partly | no | no | no | no | no |
| 8S I | from 2019 | no | no | no | no | no | no | no |
| Aishang I | 2012 to 2020 | no | yes | no | no | no | no | no |
| F7 I | 2016 to 2021 | no | partly | no | no | no | no | no |
| Familia M5 I | 2014 to 2019 | no | yes | no | no | no | no | no |
| Freema I | 2011 to 2014 | no | no | no | no | no | no | no |
| Fstar I | 2010 to 2020 | no | partly | no | no | no | no | no |
| M3 I | 2013 to 2017 | no | no | no | no | no | no | no |
| M8 I | 2013 to 2017 | no | partly | no | no | no | no | no |
| S5 I | 2014 to 2017 | no | no | no | no | no | no | no |
| S5 II | 2018 to 2021 | no | no | no | no | no | no | no |
| S5 Young I | 2017 to 2018 | no | no | no | no | no | no | no |

</details>

<details><summary>Hanomag (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| F 20 to F 35 I | 1967 to 1974 |  | no | no |  |  |  |  |

</details>

<details><summary>Hanteng (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| V7 I | 2019 to 2021 | no | no | no | no | no | no | no |
| X5 I | 2016 to 2021 | no | no | no | no | no | no | no |
| X7 I | 2016 to 2021 | no | partly | no | no | no | no | no |
| X8 I | 2019 to 2021 | no | no | no | no | no | no | no |

</details>

<details><summary>Hawtai (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| B11 I | 2010 to 2018 | no | yes | no | no | no | no | no |
| Bolgheri I | 2011 to 2018 | no | no | no | no | no | no | no |
| Lusheng E70 I | 2013 to 2018 | no | no | no | no | no | no | no |
| Shengdafei I | 2009 to 2023 | no | no | no | no | no | no | no |

</details>

<details><summary>Heinkel (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Kabine I | 1956 to 1958 |  | yes | no |  |  |  |  |

</details>

<details><summary>Hengchi (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 5 I | 2022 to 2023 | no | no |  | no | no | no | no |

</details>

<details><summary>Hennessey (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Venom F5 I | from 2020 | no | no | no | no | no | no | no |
| Venom GT I | 2010 to 2014 | no | partly | no | no | no | no | no |

</details>

<details><summary>Higer (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| H5C I | from 2004 | no | partly | no | no | no | no | no |
| Longwei I | from 2013 | no | no | no | no | no | no | no |
| Paradise I | from 2014 | no | no | no | no | no | no | no |
| Yujun I | 2011 to 2014 | no | no | no | no | no | no | no |

</details>

<details><summary>Hillman (11)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Minx I (1931) | 1931 to 1939 |  | no | no |  |  |  |  |
| Minx Mark I to VIII | 1945 to 1956 |  | no | no |  |  |  |  |
| Minx Series I to VI | 1956 to 1967 |  | no | no |  |  |  |  |
| Minx New Minx | 1967 to 1970 |  | no | no |  |  |  |  |
| Super Minx Mark I to IV | 1961 to 1967 |  | yes | no |  |  |  |  |
| Imp Mark I to III | 1963 to 1976 |  | partly | no |  |  |  |  |
| Husky Mark 1 | 1954 to 1957 |  | no | no |  |  |  |  |
| Husky Series I to III | 1958 to 1965 |  | no | no |  |  |  |  |
| Husky Imp | 1967 to 1970 |  | no | no |  |  |  |  |
| Avenger I | 1970 to 1976 |  | yes | no |  |  |  |  |
| Hunter I | 1966 to 1977 |  | yes | no |  |  |  |  |

</details>

<details><summary>Hindustan (8)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Landmaster I | 1954 to 1957 |  | no | no |  |  |  |  |
| Ambassador Mk I | 1957 to 1963 |  | no | no |  |  |  |  |
| Ambassador Mk II | 1963 to 1975 |  | no | no |  |  |  |  |
| Ambassador Mk III | 1975 to 1979 |  | no | no |  |  |  |  |
| Ambassador Mk 4 | 1979 to 1990 | no | no | no |  |  |  |  |
| Ambassador Nova | 1990 to 1999 | no | no | no |  |  |  |  |
| Ambassador Classic | 1992 to 2014 | no | no | no | no | no | no | no |
| Contessa I | 1984 to 2002 | no | no | no |  |  |  |  |

</details>

<details><summary>Hino (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Contessa PC | 1961 to 1964 |  | no | no |  |  |  |  |
| Contessa PD | 1964 to 1969 |  | no | no |  |  |  |  |
| Briska FG | 1961 to 1965 |  | no | no |  |  |  |  |
| Briska FH | 1965 to 1968 |  | no | no |  |  |  |  |

</details>

<details><summary>HiPhi (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| X I | 2020 to 2024 | no | no |  | no | no | no | no |

</details>

<details><summary>Hispano Suiza (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Carmen I | from 2019 | no | partly |  | no | no | no | no |
| J12 I | 1931 to 1938 |  | partly | no |  |  |  |  |

</details>

<details><summary>Hofstetter (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Turbo I | 1986 to 1993 | no | partly | no |  |  |  |  |

</details>

<details><summary>Holden (125)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Commodore VE | 2006 to 2013 | yes | no | no | yes | yes | yes | partly |
| Commodore VF | 2013 to 2017 | yes | yes | no | yes | yes | yes | partly |
| Commodore ZB | 2018 to 2020 | no | no | no | yes | yes | yes | partly |
| Colorado RG | 2012 to 2020 | yes | no | no | yes | yes | yes | partly |
| Cruze YG | 2002 to 2006 | yes | no | no | yes |  | yes | no |
| Cruze JG/JH | 2009 to 2016 | yes | no | no | yes | yes | yes | no |
| Captiva CG | 2006 to 2018 | yes | no | no | no | yes | yes | no |
| Barina TK | 2005 to 2012 | yes | no | no | no | yes | yes | no |
| Barina TM | 2011 to 2019 | yes | no | no | no | yes | yes | no |
| Barina Spark MJ | 2010 to 2016 | yes | no | no | no | yes | yes | no |
| Spark MP | 2016 to 2020 | yes | no | no | no | yes | yes | no |
| Trax TJ | 2013 to 2020 | yes | no | no | no | yes | yes | no |
| Astra BK/BL | 2017 to 2019 | yes | no | no | no | yes | yes | no |
| Malibu VIII | 2012 to 2017 | yes | no | no | no | yes | yes | no |
| Epica EP | 2007 to 2012 | yes | no | no | no | yes | yes | no |
| Viva JF | 2005 to 2010 | yes | no | no | no | yes | yes | no |
| Statesman WM | 2006 to 2013 | yes | no | no | no | yes | yes | no |
| Colorado RC | 2008 to 2012 | yes | no | no | yes | yes | yes | no |
| Equinox EQ | 2017 to 2021 | yes | no | no | no | yes | yes | no |
| Acadia II | 2018 to 2021 | yes | no | no | no | yes | yes | no |
| 48-215 FX | 1948 to 1953 |  | partly | no |  |  |  |  |
| FJ FJ | 1953 to 1956 |  | partly | no |  |  |  |  |
| FE FE | 1956 to 1958 |  | partly | no |  |  |  |  |
| FC FC | 1958 to 1960 |  | partly | no |  |  |  |  |
| FB FB | 1960 to 1961 |  | partly | no |  |  |  |  |
| EK EK | 1961 to 1962 |  | no | no |  |  |  |  |
| EJ EJ | 1962 to 1963 |  | no | no |  |  |  |  |
| EH EH | 1963 to 1965 |  | partly | no |  |  |  |  |
| HD HD | 1965 to 1966 |  | no | no |  |  |  |  |
| HR HR | 1966 to 1968 |  | no | no |  |  |  |  |
| Kingswood HK | 1968 to 1969 |  | no | no |  |  |  |  |
| Kingswood HT | 1969 to 1970 |  | no | no |  |  |  |  |
| Kingswood HG | 1970 to 1971 |  | no | no |  |  |  |  |
| Kingswood HQ | 1971 to 1974 |  | no | no |  |  |  |  |
| Kingswood HJ | 1974 to 1976 |  | no | no |  |  |  |  |
| Kingswood HX | 1976 to 1977 |  | no | no |  |  |  |  |
| Kingswood HZ | 1977 to 1980 |  | no | no |  |  |  |  |
| Utility WB | 1980 to 1985 | no | no | no |  |  |  |  |
| Brougham HK to HG | 1968 to 1971 |  | yes | no |  |  |  |  |
| Sandman HQ to HZ | 1974 to 1980 |  | no | no |  |  |  |  |
| Statesman HQ to WB | 1971 to 1985 | no | no | no |  |  |  |  |
| Monaro HK to HG | 1968 to 1971 |  | no | no |  |  |  |  |
| Monaro HQ to HZ | 1971 to 1979 |  | no | no |  |  |  |  |
| Monaro V2/VZ | 2001 to 2006 | yes | no | no | no |  | yes | no |
| Torana HB | 1967 to 1969 |  | no | no |  |  |  |  |
| Torana LC | 1969 to 1972 |  | no | no |  |  |  |  |
| Torana LJ | 1972 to 1974 |  | no | no |  |  |  |  |
| Torana TA | 1974 to 1975 |  | no | no |  |  |  |  |
| Torana LH | 1974 to 1976 |  | no | no |  |  |  |  |
| Torana LX | 1976 to 1978 |  | no | no |  |  |  |  |
| Torana UC | 1978 to 1980 |  | no | no |  |  |  |  |
| Gemini TX to TG | 1975 to 1984 | no | no | no |  |  |  |  |
| Gemini RB | 1985 to 1987 | no | no | no |  |  |  |  |
| Commodore VB | 1978 to 1980 |  | no | no |  |  |  |  |
| Commodore VC | 1980 to 1981 | no | no | no |  |  |  |  |
| Commodore VH | 1981 to 1984 | no | no | no |  |  |  |  |
| Commodore VK | 1984 to 1986 | no | no | no |  |  |  |  |
| Commodore VL | 1986 to 1988 | no | no | no |  |  |  |  |
| Commodore VN | 1988 to 1991 | yes | no | no |  |  |  |  |
| Commodore VP | 1991 to 1993 | yes | no | no |  |  |  |  |
| Commodore VR | 1993 to 1995 | yes | no | no |  |  |  |  |
| Commodore VS | 1995 to 1997 | yes | no | no |  |  |  |  |
| Commodore VT | 1997 to 2000 | yes | no | no |  |  |  |  |
| Commodore VX | 2000 to 2002 | yes | no | no |  |  |  |  |
| Commodore VY | 2002 to 2004 | yes | no | no |  |  |  |  |
| Commodore VZ | 2004 to 2007 | yes | no | no | yes |  | yes | no |
| Ute VG | 1990 to 1991 | no | no | no |  |  |  |  |
| Ute VP | 1992 to 1993 | no | no | no |  |  |  |  |
| Ute VR | 1993 to 1995 | no | no | no |  |  |  |  |
| Ute VS | 1995 to 2000 | no | no | no |  |  |  |  |
| Ute VU | 2000 to 2003 | yes | no | no |  |  |  |  |
| Ute VY/VZ | 2003 to 2007 | yes | no | no | no |  | yes | no |
| Ute VE | 2007 to 2013 | yes | no | no | no | yes | yes | no |
| Ute VF | 2013 to 2017 | yes | no | no | no | yes | yes | no |
| Crewman VY/VZ | 2003 to 2007 | yes | no | no | no |  | yes | no |
| One Tonner VY/VZ | 2003 to 2005 | yes | no | no |  |  |  |  |
| Adventra VY/VZ | 2003 to 2006 | yes | no | no | no |  | yes | no |
| Caprice VQ | 1990 to 1994 | no | no | no |  |  |  |  |
| Caprice VR | 1994 to 1995 | no | no | no |  |  |  |  |
| Caprice VS | 1995 to 1999 | no | no | no |  |  |  |  |
| Caprice WH | 1999 to 2003 | yes | no | no |  |  |  |  |
| Caprice WK | 2003 to 2004 | no | no | no |  |  |  |  |
| Caprice WL | 2004 to 2006 | no | no | no | no |  | yes | no |
| Caprice WM/WN | 2006 to 2017 | no | no | no | no | yes | yes | no |
| Camira JB | 1982 to 1984 | no | no | no |  |  |  |  |
| Camira JD | 1984 to 1987 | no | no | no |  |  |  |  |
| Camira JE | 1987 to 1989 | no | no | no |  |  |  |  |
| Astra LB/LC | 1984 to 1987 | no | no | no |  |  |  |  |
| Astra LD | 1987 to 1989 | no | no | no |  |  |  |  |
| Astra TR | 1995 to 1998 | no | no | no |  |  |  |  |
| Astra TS | 1998 to 2005 | no | no | no |  |  |  |  |
| Astra AH | 2004 to 2009 | no | no | no | no | yes | yes | no |
| Astra PJ | 2015 to 2016 | no | no | no | no | yes | yes | no |
| Nova LE/LF | 1989 to 1994 | no | no | no |  |  |  |  |
| Nova LG | 1994 to 1996 | no | no | no |  |  |  |  |
| Apollo JK/JL | 1989 to 1993 | no | no | no |  |  |  |  |
| Apollo JM/JP | 1993 to 1997 | no | no | no |  |  |  |  |
| Barina MB/ML | 1985 to 1988 | yes | no | no |  |  |  |  |
| Barina MF/MH | 1989 to 1994 | yes | no | no |  |  |  |  |
| Barina SB | 1994 to 2000 | yes | no | no |  |  |  |  |
| Barina XC | 2001 to 2005 | yes | no | no |  |  |  |  |
| Combo SB | 1996 to 2002 | no | no | no |  |  |  |  |
| Combo XC | 2002 to 2013 | no | no | no | no | yes | yes | no |
| Tigra XC | 2005 to 2007 | no | no | no | no |  | yes | no |
| Calibra I | 1991 to 1997 | no | no | no |  |  |  |  |
| Vectra A | 1988 to 1995 | no | no | no |  |  |  |  |
| Vectra B | 1997 to 2002 | no | no | no |  |  |  |  |
| Vectra C | 2003 to 2008 | no | no | no | no | yes | yes | no |
| Zafira TT | 2001 to 2005 | no | no | no |  |  |  |  |
| Insignia GA | 2015 to 2017 | no | no | no | no | yes | yes | no |
| Cascada I | 2015 to 2017 | no | no | no | no | yes | yes | no |
| Volt I | 2012 to 2015 | no | no | no | no | yes | yes | no |
| Rodeo KB | 1980 to 1988 | no | no | no |  |  |  |  |
| Rodeo TF | 1988 to 2003 | yes | no | no |  |  |  |  |
| Rodeo RA | 2003 to 2008 | yes | no | no | no | yes | yes | no |
| Trailblazer RG | 2012 to 2020 | yes | no | no | no | yes | yes | no |
| Jackaroo UBS I | 1981 to 1991 | yes | no | no |  |  |  |  |
| Jackaroo UBS II | 1992 to 2003 | yes | no | no |  |  |  |  |
| Frontera UT | 1995 to 1998 | no | no | no |  |  |  |  |
| Frontera UE | 1998 to 2003 | no | no | no |  |  |  |  |
| Suburban K8 | 1998 to 2001 | no | no | no |  |  |  |  |
| Shuttle WFR | 1982 to 1990 | no | partly | no |  |  |  |  |
| Scurry NB | 1985 to 1987 | no | partly | no |  |  |  |  |
| Drover I | 1985 to 1987 | no | no | no |  |  |  |  |
| Piazza YB | 1986 to 1987 | no | no | no |  |  |  |  |

</details>

<details><summary>Hommell (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Barquette I | 1998 to 2003 | no | no | no | no |  | no | no |
| Berlinette I | 1994 to 2003 | no | no | no |  |  |  |  |

</details>

<details><summary>Honda (227)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Civic III | 1983 to 1987 | yes | yes | no |  |  |  |  |
| Civic IV | 1987 to 1991 | yes | partly | no |  |  |  |  |
| Civic V | 1991 to 1995 | yes | yes | no |  |  |  |  |
| Civic VI | 1995 to 2000 | yes | yes | no | yes |  | yes | no |
| Civic VII | 2000 to 2005 | yes | partly | no | yes |  | yes | yes |
| Civic VIII | 2005 to 2011 | yes | yes | no | yes | yes | yes | yes |
| Civic IX | 2011 to 2017 | yes | partly | no | yes | yes | yes | yes |
| Civic X | 2015 to 2021 | yes | yes | no | yes | yes | yes | yes |
| Civic XI | from 2021 | yes | yes | no | yes | yes | yes | yes |
| CRX I | 1983 to 1987 | yes | no | no |  |  |  |  |
| CRX II | 1987 to 1992 | yes | no | no |  |  |  |  |
| CRX III | 1992 to 1998 | yes | no | no | no |  | yes | no |
| Accord II | 1981 to 1985 | yes | no | no |  |  |  |  |
| Accord III | 1985 to 1989 | yes | partly | no |  |  |  |  |
| Accord IV | 1989 to 1993 | yes | yes | no |  |  |  |  |
| Accord V | 1993 to 1998 | yes | yes | no | yes |  | yes | no |
| Accord VI | 1997 to 2002 | yes | partly | no | yes |  | yes | partly |
| Accord VII | 2002 to 2008 | yes | yes | no | yes | yes | yes | partly |
| Accord VIII | 2008 to 2015 | yes | yes | no | yes | yes | yes | partly |
| Accord IX | 2012 to 2017 | yes | yes | no | yes | yes | yes | partly |
| Accord X | 2017 to 2022 | yes | partly | no | yes | yes | yes | partly |
| Accord XI | from 2022 | yes | no | no | yes | yes | yes | partly |
| Odyssey RL1 | 1999 to 2004 | yes | no | no | yes |  | yes | partly |
| Odyssey RL3 | 2005 to 2010 | yes | no | no | yes | yes | yes | partly |
| Odyssey RL5 | 2011 to 2017 | yes | no | no | yes | yes | yes | partly |
| Odyssey RL6 | from 2018 | yes | no | no | yes | yes | yes | partly |
| Pilot I | 2003 to 2008 | yes | no | no | yes | yes | yes | partly |
| Pilot II | 2009 to 2015 | yes | no | no | yes | yes | yes | partly |
| Pilot III | 2016 to 2022 | yes | yes | no | yes | yes | yes | partly |
| Pilot IV | from 2023 | yes | no | no | yes | yes | yes | partly |
| Ridgeline I | 2006 to 2014 | yes | no | no | yes | yes | yes | partly |
| Ridgeline II | from 2017 | yes | no | no | yes | yes | yes | partly |
| Element I | 2003 to 2011 | yes | partly | no | partly | yes | yes | partly |
| Passport III | 2019 to 2025 | yes | no | no | yes | yes | yes | partly |
| Passport IV | from 2026 | yes | no | no | yes | yes | yes | no |
| Prologue I | from 2024 | yes | yes |  | yes | yes | yes | no |
| Clarity I | 2017 to 2021 | yes | yes | no | yes | yes | yes | no |
| Crosstour I | 2010 to 2015 | yes | yes | no | yes | yes | yes | no |
| Prelude II | 1982 to 1987 | yes | no | no |  |  |  |  |
| Prelude III | 1987 to 1991 | yes | no | no |  |  |  |  |
| Prelude IV | 1991 to 1996 | yes | no | no |  |  |  |  |
| Prelude V | 1996 to 2001 | yes | partly | no | partly |  | yes | no |
| Prelude VI | from 2025 | yes | yes | no | yes | yes | yes | partly |
| Integra DC2 | 1993 to 2001 | yes | partly | no | no |  | yes | no |
| S2000 AP1 | 1999 to 2009 | yes | yes | no | yes | yes | yes | partly |
| NSX NA1 | 1990 to 2005 | yes | no | no | no |  | yes | no |
| NSX NC1 | 2016 to 2022 | no | no | no | no | yes | yes | partly |
| Legend KA9 | 1996 to 2004 | yes | no | no | no |  | yes | no |
| Legend KB1 | 2004 to 2012 | yes | partly | no | no | yes | yes | partly |
| Logo GA3 | 1996 to 2001 | yes | yes | no | no |  | yes | no |
| Jazz GD | 2001 to 2008 | yes | partly | no | yes | yes | yes | yes |
| Jazz GE | 2008 to 2014 | yes | yes | no | yes | yes | yes | yes |
| Jazz GK | 2013 to 2020 | yes | yes | no | yes | yes | yes | yes |
| Jazz GR | from 2020 | yes | yes | no | yes | yes | yes | yes |
| CR-V I | 1995 to 2001 | yes | partly | no | yes |  | yes | no |
| CR-V II | 2001 to 2006 | yes | partly | no | yes |  | yes | partly |
| CR-V III | 2006 to 2012 | yes | partly | no | yes | yes | yes | yes |
| CR-V IV | 2011 to 2017 | yes | partly | no | yes | yes | yes | yes |
| CR-V V | 2016 to 2022 | yes | yes | no | yes | yes | yes | yes |
| CR-V VI | from 2022 | yes | yes | no | yes | yes | yes | partly |
| HR-V I | 1998 to 2006 | yes | partly | no | yes |  | yes | no |
| HR-V II | 2015 to 2022 | yes | yes | no | yes | yes | yes | partly |
| HR-V III | from 2021 | yes | yes | no | yes | yes | yes | partly |
| ZR-V I | from 2023 | yes | yes | no | yes | yes | yes | partly |
| Insight ZE1 | 1999 to 2006 | yes | no | no | yes |  | yes | partly |
| Insight ZE2 | 2009 to 2014 | yes | partly | no | yes | yes | yes | partly |
| Stream RN | 2000 to 2006 | yes | partly | no | no |  | yes | no |
| FR-V BE | 2004 to 2009 | yes | yes | no | no | yes | yes | partly |
| e ZC7 | 2020 to 2024 | yes | yes |  | no | yes | yes | partly |
| e:Ny1 I | from 2023 | yes | yes |  | no | yes | yes | partly |
| CR-Z I | 2010 to 2016 | yes | yes | no | yes | yes | yes | no |
| City GD | 2002 to 2008 | no | no | no | yes | yes | yes | no |
| City GM2 | 2008 to 2013 | yes | no | no | yes | yes | yes | no |
| City GM6 | 2013 to 2023 | yes | no | no | yes | yes | yes | no |
| City GN | from 2019 | no | no | no | yes | yes | yes | no |
| Shuttle GK8 | 2015 to 2022 | no | yes | no | yes | yes | yes | no |
| Accord I | 1976 to 1981 | yes | partly | no |  |  |  |  |
| Civic I | 1972 to 1979 |  | partly | no |  |  |  |  |
| Civic II | 1979 to 1983 | yes | no | no |  |  |  |  |
| Civic Shuttle IV | 1987 to 1996 | yes | no | no |  |  |  |  |
| Concerto I | 1988 to 1995 | yes | yes | no |  |  |  |  |
| Legend KA1 | 1985 to 1990 | no | no | no |  |  |  |  |
| Legend KA7 | 1990 to 1995 | yes | no | no |  |  |  |  |
| N360 I | 1967 to 1972 |  | yes | no |  |  |  |  |
| Prelude I | 1978 to 1982 | yes | no | no |  |  |  |  |
| Quintet I | 1980 to 1985 | no | yes | no |  |  |  |  |
| S600 I | 1964 to 1966 |  | partly | no |  |  |  |  |
| S800 I | 1966 to 1970 |  | yes | no |  |  |  |  |
| Super-N I | from 2026 | yes | no |  | no | yes | yes | no |
| Z I | 1970 to 1974 |  | no | no |  |  |  |  |
| Clarity Fuel Cell FCX | 2008 to 2014 | no | no |  | no | yes | yes | no |
| Clarity Fuel Cell I | 2016 to 2021 | no | no |  | no | yes | yes | no |
| EV Plus I | 1997 to 1999 | no | partly |  | no |  | yes | no |
| HR-V (North America) RZ | from 2022 | yes | no | no | no | yes | yes | no |
| Insight ZE4 | 2018 to 2022 | yes | no | no | yes | yes | yes | no |
| Passport I | 1994 to 1997 | yes | no | no | yes |  | yes | no |
| Passport II | 1998 to 2002 | yes | no | no | yes |  | yes | no |
| Accord (USA) VI | 1997 to 2002 | yes | no | no | no |  | yes | no |
| Accord (USA) VII | 2002 to 2007 | yes | no | no | no |  | yes | no |
| Accord (USA) VIII | 2007 to 2012 | yes | no | no | no | yes | yes | no |
| Alpha I | from 2026 | no | no |  | no | yes | yes | no |
| 1300 I | 1969 to 1972 |  | no | no |  |  |  |  |
| 145 I | 1972 to 1974 |  | no | no |  |  |  |  |
| Acty I | 1977 to 1988 | no | no | no |  |  |  |  |
| Acty II | 1988 to 1999 | no | no | no |  |  |  |  |
| Acty III | 1999 to 2009 | no | no | no | no | yes | yes | no |
| Acty HA8 | 2009 to 2021 | no | no | no | no | yes | yes | no |
| Acty Van HH5 | 1999 to 2018 | no | no | no | no | yes | yes | no |
| Airwave GJ1 | 2005 to 2010 | no | yes | no | no | yes | yes | no |
| Amaze II | 2018 to 2024 | no | no | no | no | yes | yes | no |
| Amaze III | from 2024 | no | no | no | no | yes | yes | no |
| Ascot CB | 1989 to 1993 | no | no | no |  |  |  |  |
| Ascot CE | 1993 to 1997 | no | no | no |  |  |  |  |
| Ascot Innova CB3 | 1992 to 1996 | no | no | no |  |  |  |  |
| Avancier TA | 1999 to 2003 | no | yes | no | no |  | yes | no |
| Avancier (China) TG | from 2016 | no | no | no | no | yes | yes | no |
| Ballade I | 1980 to 1983 | no | no | no |  |  |  |  |
| Ballade (South Africa) V | 2011 to 2025 | no | no | no | no | yes | yes | no |
| Beat PP1 | 1991 to 1996 | no | yes | no |  |  |  |  |
| Breeze I | 2019 to 2022 | no | no | no | no | yes | yes | no |
| Breeze II | from 2022 | no | no | no | no | yes | yes | no |
| Capa GA4 | 1998 to 2002 | no | yes | no | no |  | yes | no |
| City GA | 1986 to 1995 | no | no | no |  |  |  |  |
| Crider I | 2013 to 2018 | no | no | no | no | yes | yes | no |
| Crider II | 2018 to 2025 | no | no | no | no | yes | yes | no |
| Crossroad LJ | 1993 to 1998 | no | no | no |  |  |  |  |
| Crossroad RT1 | 2007 to 2010 | no | no | no | no | yes | yes | no |
| Domani MA | 1992 to 1997 | no | no | no |  |  |  |  |
| Domani MB | 1997 to 2000 | no | no | no |  |  |  |  |
| e:N2 I | from 2024 | no | no |  | no | yes | yes | no |
| e:NS1 I | 2022 to 2025 | no | no |  | no | yes | yes | no |
| Elevate DG5 | from 2023 | no | yes | no | no | yes | yes | no |
| Elysion RR | 2004 to 2013 | no | no | no | no | yes | yes | no |
| Elysion (China) RC | from 2015 | no | no | no | no | yes | yes | no |
| Freed II | 2016 to 2024 | no | no | no | no | yes | yes | no |
| Freed GT | from 2024 | no | no | no | no | yes | yes | no |
| Fit Shuttle GG7 | 2011 to 2015 | no | no | no | no | yes | yes | no |
| Gienia I | 2016 to 2020 | no | yes | no | no | yes | yes | no |
| Greiz I | 2015 to 2019 | no | yes | no | no | yes | yes | no |
| Horizon I | 1994 to 1999 | no | no | no |  |  |  |  |
| Insight RM7 | from 2026 | no | no |  | no | yes | yes | no |
| Inspire CB5 | 1989 to 1995 | no | no | no |  |  |  |  |
| Inspire UA1 | 1995 to 1998 | no | no | no |  |  |  |  |
| Inspire UA4 | 1998 to 2003 | no | no | no | no |  | yes | no |
| Inspire UC1 | 2003 to 2007 | no | no | no | no |  | yes | no |
| Inspire CP3 | 2007 to 2012 | no | no | no | no | yes | yes | no |
| Inspire (China) CV | 2018 to 2023 | no | no | no | no | yes | yes | no |
| Inspire (China) CY | from 2023 | no | no | no | no | yes | yes | no |
| Integra DA1 | 1985 to 1989 | no | no | no |  |  |  |  |
| Integra DA5 | 1989 to 1993 | yes | no | no |  |  |  |  |
| Integra (China) I | from 2021 | no | no | no | no | yes | yes | no |
| Integra SJ EK3 | 1996 to 2001 | no | yes | no |  |  |  |  |
| Jade FR4 | 2013 to 2020 | no | yes | no | no | yes | yes | no |
| Jazz (Japan) UCS69 | 1993 to 1996 | no | no | no |  |  |  |  |
| L700 I | 1965 to 1967 |  | partly | no |  |  |  |  |
| LaGreat RL1 | 1999 to 2005 | no | partly | no | no |  | yes | no |
| Legend KC2 | 2014 to 2021 | no | no | no | no | yes | yes | no |
| Life SA | 1971 to 1974 |  | no | no |  |  |  |  |
| Life JA4 | 1997 to 1998 | no | no | no |  |  |  |  |
| Life JB1 | 1998 to 2003 | no | no | no | no |  | yes | no |
| Life JB5 | 2003 to 2008 | no | no | no | no | yes | yes | no |
| Life JC1 | 2008 to 2014 | no | no | no | no | yes | yes | no |
| Life (China) I | 2020 to 2025 | no | no | no | no | yes | yes | no |
| Life Step Van I | 1972 to 1974 |  | no | no |  |  |  |  |
| MDX YD1 | 2003 to 2006 | no | no | no | no |  | yes | no |
| N-Box JF1 | 2011 to 2017 | no | no | no | no | yes | yes | no |
| N-Box JF3 | 2017 to 2023 | no | no | no | no | yes | yes | no |
| N-Box JF5 | from 2023 | no | no | no | no | yes | yes | no |
| N-Box Slash JF1 | 2014 to 2020 | no | yes | no | no | yes | yes | no |
| N-One JG1 | 2012 to 2020 | no | no | no | no | yes | yes | no |
| N-One JG3 | from 2020 | no | no | no | no | yes | yes | no |
| N-Van JJ1 | from 2018 | no | partly | no | no | yes | yes | no |
| N-WGN JH1 | 2013 to 2019 | no | no | no | no | yes | yes | no |
| N-WGN JH3 | from 2019 | no | no | no | no | yes | yes | no |
| Orthia EL | 1996 to 2002 | no | partly | no |  |  |  |  |
| P7 I | from 2025 | no | no |  | no | yes | yes | no |
| Partner EY | 1996 to 2006 | no | no | no |  |  |  |  |
| Partner GJ3 | 2006 to 2010 | no | no | no | no | yes | yes | no |
| Rafaga CE4 | 1993 to 1997 | no | partly | no |  |  |  |  |
| S500 I | 1963 to 1964 |  | partly | no |  |  |  |  |
| S660 JW5 | 2015 to 2022 | no | yes | no | no | yes | yes | no |
| S7 I | from 2025 | no | no |  | no | yes | yes | no |
| S-MX RH1 | 1996 to 2002 | no | partly | no |  |  |  |  |
| Spirior I | 2009 to 2014 | no | no | no | no | yes | yes | no |
| Spirior II | 2015 to 2018 | no | no | no | no | yes | yes | no |
| Stepwgn RF1 | 1996 to 2001 | no | no | no |  |  |  |  |
| Stepwgn RF3 | 2001 to 2005 | no | no | no | no |  | yes | no |
| Stepwgn RG | 2005 to 2009 | no | no | no | no | yes | yes | no |
| Stepwgn RK | 2009 to 2015 | no | no | no | no | yes | yes | no |
| Stepwgn RP1 | 2015 to 2022 | no | no | no | no | yes | yes | no |
| Stepwgn RP6 | from 2022 | no | no | no | no | yes | yes | no |
| Street I | 1981 to 1988 | no | no | no |  |  |  |  |
| Street HH | 1988 to 2001 | no | no | no |  |  |  |  |
| T360 I | 1963 to 1967 |  | yes | no |  |  |  |  |
| That's JD1 | 2002 to 2007 | no | partly | no | no |  | yes | no |
| TN360 I | 1967 to 1977 |  | partly | no |  |  |  |  |
| Today JW1 | 1985 to 1998 | no | no | no |  |  |  |  |
| Today II | 1993 to 1998 | no | no | no |  |  |  |  |
| Torneo CF | 1997 to 2002 | no | no | no |  |  |  |  |
| Tourmaster I | 1996 to 1998 | no | no | no | no |  | yes | no |
| Vamos I | 1970 to 1973 |  | no | no |  |  |  |  |
| Vamos HM1 | 1999 to 2018 | no | no | no | no | yes | yes | no |
| Vigor SZ | 1981 to 1985 | no | no | no |  |  |  |  |
| Vigor CA | 1985 to 1989 | no | no | no |  |  |  |  |
| WR-V I | 2017 to 2023 | yes | no | no | no | yes | yes | no |
| XR-V I | 2014 to 2022 | no | no | no | no | yes | yes | no |
| XR-V II | from 2022 | no | no | no | no | yes | yes | no |
| Z PA1 | 1998 to 2002 | no | no | no | no |  | yes | no |
| Zest JE1 | 2006 to 2012 | no | yes | no | no | yes | yes | no |
| Amaze I | 2013 to 2018 | no | no | no | no | yes | yes | no |
| BR-V I | 2016 to 2021 | no | no | no | no | yes | yes | no |
| BR-V II | from 2021 | no | no | no | no | yes | yes | no |
| Brio I | 2011 to 2020 | no | no | no | no | yes | yes | no |
| Brio II | from 2018 | no | no | no | no | yes | yes | no |
| City AA | 1981 to 1986 | yes | no | no |  |  |  |  |
| City SX8 | 1996 to 2002 | no | no | no | yes |  | yes | no |
| Freed I | 2008 to 2016 | no | no | no | no | yes | yes | no |
| Integra DC5 | 2001 to 2006 | yes | partly | no | no |  | yes | no |
| Mobilio GB1 | 2001 to 2008 | no | no | no | no | yes | yes | no |
| Mobilio DD4 | 2014 to 2024 | no | no | no | no | yes | yes | no |
| Odyssey RA1 International | 1994 to 1999 | yes | no | no |  |  |  |  |
| Odyssey RA6 International | 1999 to 2003 | yes | no | no | yes |  | yes | no |
| Odyssey RB1 International | 2003 to 2008 | yes | no | no | yes | yes | yes | no |
| Odyssey RB3 International | 2008 to 2013 | yes | no | no | yes | yes | yes | no |
| Odyssey RC1 International | 2013 to 2021 | yes | no | no | yes | yes | yes | no |
| Stream RN6 | 2006 to 2014 | no | no | no | no | yes | yes | no |
| WR-V II | from 2022 | no | no | no | no | yes | yes | no |

</details>

<details><summary>Hongqi (32)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| HS5 I | from 2019 | no | no | no | no | no | no | partly |
| H9 I | from 2020 | no | no | no | no | no | no | partly |
| E-HS9 I | from 2020 | yes | partly |  | no | no | no | partly |
| EH7 I | from 2024 | no | yes |  | no | no | no | partly |
| CA72 I | 1958 to 1965 |  | partly | no |  |  |  |  |
| CA770 I | 1966 to 1981 | no | yes | no |  |  |  |  |
| Dongfeng CA71 I | 1958 to 1961 |  | no | no |  |  |  |  |
| E-HS3 I | 2018 to 2023 | no | partly |  | no | no | no | no |
| E-QM5 I | from 2021 | no | yes |  | no | no | no | no |
| G919 I | from 2026 | no | no | no | no | no | no | no |
| Guoli I | 2014 to 2022 | no | no | no | no | no | no | no |
| Guoli II | from 2023 | no | no | no | no | no | no | no |
| Guoya I | from 2024 | no | partly | no | no | no | no | no |
| Guoyue I | from 2023 | no | no | no | no | no | no | no |
| H5 I | 2017 to 2022 | no | no | no | no | no | no | no |
| H5 II | from 2022 | no | no | no | no | no | no | no |
| H6 I | from 2023 | no | no | no | no | no | no | no |
| H7 I | 2013 to 2021 | no | no | no | no | no | no | no |
| H7 II | from 2026 | no | no | no | no | no | no | no |
| H9 II | from 2026 | no | no | no | no | no | no | no |
| HQ9 I | from 2022 | no | partly | no | no | no | no | no |
| HQE I | from 2009 | no | no | no | no | no | no | no |
| HS3 I | from 2023 | no | no | no | no | no | no | no |
| HS6 I | from 2025 | no | no | no | no | no | no | no |
| HS7 I | from 2019 | no | no | no | no | no | no | no |
| HS7 II | from 2023 | no | no | no | no | no | no | no |
| HS9 I | from 2025 | no | no | no | no | no | no | no |
| LS5 I | 2015 to 2017 | no | yes | no | no | no | no | no |
| LS7 I | from 2022 | no | yes | no | no | no | no | no |
| Tiangong 05 I | from 2025 | no | no |  | no | no | no | no |
| Tiangong 06 I | from 2025 | no | no |  | no | no | no | no |
| Tiangong 08 I | from 2024 | no | yes |  | no | no | no | no |

</details>

<details><summary>Hotchkiss (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Anjou I | 1950 to 1954 |  | partly | no |  |  |  |  |
| Artois I | 1948 to 1950 |  | partly | no |  |  |  |  |
| Gregoire I | 1950 to 1953 |  | no | no |  |  |  |  |
| M201 I | 1955 to 1966 |  | partly | no |  |  |  |  |

</details>

<details><summary>HSV (27)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| SV88 VL | 1988 to 1988 | no | no | no |  |  |  |  |
| SV5000 VN | 1989 to 1991 | no | no | no |  |  |  |  |
| Astra SV1800 LD | 1988 to 1989 | no | no | no |  |  |  |  |
| ClubSport VN to VS | 1990 to 1997 | no | no | no |  |  |  |  |
| ClubSport VT to VZ | 1997 to 2006 | no | no | no | no |  | no | no |
| ClubSport E Series and Gen-F | 2006 to 2017 | no | no | no | no | no | no | no |
| GTS VP to VS | 1992 to 1997 | no | no | no |  |  |  |  |
| GTS VT to VZ | 1997 to 2006 | no | no | no | no |  | no | no |
| GTS E Series and Gen-F | 2006 to 2017 | no | no | no | no | no | no | no |
| Maloo VG to VS | 1990 to 2000 | no | no | no |  |  |  |  |
| Maloo VU to VZ | 2000 to 2007 | no | no | no | no |  | no | no |
| Maloo E Series and Gen-F | 2007 to 2017 | no | no | no | no | no | no | no |
| Senator VP to VS | 1992 to 1997 | no | no | no |  |  |  |  |
| Senator VT to VZ | 1997 to 2006 | no | no | no | no |  | no | no |
| Senator E Series and Gen-F | 2006 to 2017 | no | no | no | no | no | no | no |
| Grange VS | 1996 to 1999 | no | no | no |  |  |  |  |
| Grange WH to WL | 1999 to 2006 | no | no | no | no |  | no | no |
| Grange WM/WN | 2006 to 2016 | no | no | no | no | no | no | no |
| Statesman VQ to VS | 1990 to 1996 | no | no | no |  |  |  |  |
| Manta VS/VT | 1995 to 1998 | no | no | no |  |  |  |  |
| XU6 VT/VX | 1998 to 2002 | no | no | no |  |  |  |  |
| Coupé V2/VZ | 2001 to 2006 | no | no | no | no |  | no | no |
| Avalanche VY/VZ | 2003 to 2005 | no | no | no |  |  |  |  |
| VXR AH | 2006 to 2009 | no | yes | no | no | no | no | no |
| W427 VE | 2008 to 2008 | no | yes | no | no | no | no | no |
| Jackaroo I | 1993 to 1993 | no | no | no |  |  |  |  |
| SportsCat RG | 2018 to 2020 | no | no | no | no | no | no | no |

</details>

<details><summary>Huajing (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| S I | from 2026 | no | no | no | no | no | no | no |

</details>

<details><summary>Huali (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Happy Messenger I | 2003 to 2013 | no | no | no | no | no | no | no |

</details>

<details><summary>Huanghai (11)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Aurora I | 2006 to 2010 | yes | no | no | no | no | no | no |
| Challenger I | 2009 to 2012 | no | no | no | no | no | no | no |
| Landscape F1 I | 2008 to 2012 | no | no | no | no | no | no | no |
| Landscape V3 I | 2010 to 2015 | no | no | no | no | no | no | no |
| Major I | 2004 to 2015 | no | no | no | no | no | no | no |
| N1 I | from 2014 | no | no | no | no | no | no | no |
| N2 I | from 2015 | no | no | no | no | no | no | no |
| N3 I | 2017 to 2020 | no | no | no | no | no | no | no |
| Plutus I | 2007 to 2012 | no | no | no | no | no | no | no |
| Plutus II | 2012 to 2016 | no | no | no | no | no | no | no |
| Raytour I | from 2016 | no | no | no | no | no | no | no |

</details>

<details><summary>Hudson (6)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Commodore I and II | 1941 to 1952 |  | no | no |  |  |  |  |
| Hornet I and II | 1950 to 1957 |  | no | no |  |  |  |  |
| Italia I | 1953 to 1954 |  | no | no |  |  |  |  |
| Jet I | 1953 to 1954 |  | partly | no |  |  |  |  |
| Pacemaker I | 1949 to 1952 |  | no | no |  |  |  |  |
| Wasp I and II | 1951 to 1956 |  | no | no |  |  |  |  |

</details>

<details><summary>Humber (10)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Hawk Mark I to VI | 1945 to 1957 |  | no | no |  |  |  |  |
| Hawk Series I to IVA | 1957 to 1967 |  | no | no |  |  |  |  |
| Super Snipe I (1938) | 1938 to 1940 |  | no | no |  |  |  |  |
| Super Snipe Mark I to IV | 1945 to 1958 |  | no | no |  |  |  |  |
| Super Snipe Series I to V | 1958 to 1967 |  | no | no |  |  |  |  |
| Sceptre Mark I and II | 1963 to 1967 |  | no | no |  |  |  |  |
| Sceptre Mark III | 1967 to 1976 |  | no | no |  |  |  |  |
| Pullman and Imperial I (1930) | 1930 to 1940 |  | no | no |  |  |  |  |
| Pullman and Imperial Mark I to IV | 1945 to 1954 |  | no | no |  |  |  |  |
| Imperial I (1964) | 1964 to 1967 |  | no | no |  |  |  |  |

</details>

<details><summary>Hummer (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| H1 I | 1992 to 2006 | no | yes | no | no |  | yes | no |
| H2 I | 2003 to 2009 | yes | yes | no | no | yes | yes | partly |
| H3 I | 2006 to 2010 | yes | partly | no | no | yes | yes | partly |

</details>

<details><summary>Hurtan (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Albaycín I | from 2003 | no | no | no | no | no | no | no |
| T2 I | 1997 to 2002 | no | no | no | no |  | no | no |

</details>

<details><summary>Hyundai (124)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Pony X1 | 1975 to 1990 | no | no | no |  |  |  |  |
| Excel X2 | 1985 to 1994 | yes | no | no |  |  |  |  |
| Accent X3 | 1994 to 1999 | yes | no | no | yes |  | yes | no |
| Accent LC | 1999 to 2005 | yes | partly | no | yes |  | yes | no |
| Accent MC | 2005 to 2011 | yes | partly | no | yes | yes | yes | partly |
| Getz TB | 2002 to 2011 | yes | partly | no | no | yes | yes | partly |
| Atos MX | 1997 to 2008 | yes | partly | no | no | yes | yes | no |
| i10 PA | 2007 to 2013 | yes | no | no | yes | yes | yes | partly |
| i10 IA | 2013 to 2019 | yes | yes | no | yes | yes | yes | partly |
| i10 AC3 | from 2019 | yes | yes | no | yes | yes | yes | partly |
| i20 PB | 2008 to 2014 | yes | no | no | yes | yes | yes | yes |
| i20 GB | 2014 to 2020 | yes | yes | no | yes | yes | yes | yes |
| i20 BC3 | from 2020 | yes | yes | no | yes | yes | yes | partly |
| Bayon BC3 | from 2021 | yes | yes | no | yes | yes | yes | partly |
| ix20 JC | 2010 to 2019 | yes | yes | no | no | yes | yes | partly |
| i30 FD | 2007 to 2012 | yes | yes | no | yes | yes | yes | yes |
| i30 GD | 2012 to 2017 | yes | yes | no | yes | yes | yes | yes |
| i30 PD | from 2017 | yes | yes | no | yes | yes | yes | yes |
| Elantra J1 | 1990 to 1995 | no | no | no |  |  |  |  |
| Elantra J2 | 1995 to 2000 | yes | partly | no | yes |  | yes | no |
| Elantra XD | 2000 to 2006 | yes | partly | no | yes |  | yes | partly |
| Elantra HD | 2006 to 2010 | yes | no | no | yes | yes | yes | partly |
| Elantra MD | 2010 to 2015 | yes | no | no | yes | yes | yes | partly |
| Elantra AD | 2015 to 2020 | yes | no | no | yes | yes | yes | partly |
| Elantra CN7 | from 2020 | yes | no | no | yes | yes | yes | partly |
| Sonata Y2 | 1988 to 1993 | yes | no | no |  |  |  |  |
| Sonata Y3 | 1993 to 1998 | yes | no | no | yes |  | yes | no |
| Sonata EF | 1998 to 2004 | yes | partly | no | yes |  | yes | partly |
| Sonata NF | 2004 to 2009 | yes | partly | no | yes | yes | yes | partly |
| Sonata YF | 2009 to 2014 | yes | no | no | yes | yes | yes | partly |
| Sonata LF | 2014 to 2019 | yes | no | no | yes | yes | yes | partly |
| Sonata DN8 | from 2019 | yes | no | no | yes | yes | yes | partly |
| XG XG | 1998 to 2005 | yes | partly | no | no |  | yes | partly |
| Grandeur TG | 2005 to 2011 | yes | partly | no | partly | yes | yes | partly |
| i40 VF | 2011 to 2019 | yes | yes | no | yes | yes | yes | partly |
| Coupé RD | 1996 to 2002 | yes | partly | no | no |  | yes | no |
| Coupé GK | 2001 to 2008 | yes | yes | no | no | yes | yes | partly |
| Veloster FS | 2011 to 2018 | yes | yes | no | yes | yes | yes | partly |
| Matrix FC | 2001 to 2010 | yes | yes | no | no | yes | yes | partly |
| Trajet FO | 2000 to 2008 | yes | yes | no | no | yes | yes | no |
| H-1 A1 | 1997 to 2007 | yes | no | no | no |  | yes | no |
| H-1 TQ | 2007 to 2021 | yes | partly | no | no | yes | yes | partly |
| Staria US4 | from 2021 | yes | yes | no | yes | yes | yes | partly |
| Galloper I | 1991 to 2003 | yes | partly | no | no |  | yes | no |
| Terracan HP | 2001 to 2007 | yes | partly | no | no |  | yes | no |
| Santa Fe SM | 2000 to 2006 | yes | partly | no | yes |  | yes | partly |
| Santa Fe CM | 2006 to 2012 | yes | partly | no | yes | yes | yes | partly |
| Santa Fe DM | 2012 to 2018 | yes | yes | no | yes | yes | yes | partly |
| Santa Fe TM | 2018 to 2023 | yes | yes | no | yes | yes | yes | partly |
| Santa Fe MX5 | from 2023 | yes | yes | no | yes | yes | yes | partly |
| Tucson JM | 2004 to 2010 | yes | partly | no | yes | yes | yes | yes |
| ix35 LM | 2009 to 2015 | yes | yes | no | no | yes | yes | yes |
| Tucson TL | 2015 to 2020 | yes | yes | no | yes | yes | yes | yes |
| Tucson NX4 | from 2020 | yes | yes | no | yes | yes | yes | yes |
| Kona OS | 2017 to 2023 | yes | yes | no | yes | yes | yes | yes |
| Kona SX2 | from 2023 | yes | yes | no | yes | yes | yes | partly |
| Ioniq AE | 2016 to 2022 | yes | yes | no | yes | yes | yes | partly |
| Ioniq 5 NE | from 2021 | yes | yes |  | yes | yes | yes | partly |
| Ioniq 6 CE | from 2022 | yes | yes |  | yes | yes | yes | partly |
| Inster AX1 | from 2024 | yes | yes |  | no | yes | yes | partly |
| Palisade LX2 | 2018 to 2025 | yes | partly | no | yes | yes | yes | partly |
| Palisade II | from 2026 | yes | no | no | yes | yes | yes | no |
| Santa Cruz NX4a | from 2021 | yes | partly | no | yes | yes | yes | partly |
| Genesis Coupe BK | 2008 to 2016 | yes | no | no | no | yes | yes | partly |
| Accent IV | 2012 to 2017 | yes | no | no | yes | yes | yes | no |
| Accent V | 2018 to 2022 | yes | no | no | yes | yes | yes | no |
| Venue I | from 2020 | yes | yes | no | yes | yes | yes | no |
| Genesis I | 2009 to 2014 | yes | no | no | yes | yes | yes | no |
| Genesis II | 2015 to 2016 | yes | no | no | yes | yes | yes | no |
| Genesis Coupe I | 2010 to 2016 | no | no | no | no | yes | yes | no |
| Veracruz I | 2007 to 2012 | yes | partly | no | yes | yes | yes | no |
| Equus I | 2011 to 2016 | yes | no | no | no | yes | yes | no |
| Ioniq 9 I | from 2025 | yes | yes |  | yes | yes | yes | partly |
| Ioniq 3 I | from 2026 | yes | yes |  | no | yes | yes | no |
| Nexo I | from 2018 | yes | yes |  | no | yes | yes | no |
| HB20 I | 2012 to 2019 | no | no | no | yes | yes | yes | no |
| HB20 II | from 2019 | no | no | no | yes | yes | yes | no |
| Entourage I | 2006 to 2009 | yes | yes | no | no | yes | yes | no |
| Stellar I | 1983 to 1992 | yes | yes | no |  |  |  |  |
| Sonata Y1 | 1985 to 1988 | no | no | no |  |  |  |  |
| Grandeur L | 1986 to 1992 | yes | no | no |  |  |  |  |
| Grandeur LX | 1992 to 1998 | yes | no | no |  |  |  |  |
| Grandeur HG | 2011 to 2017 | yes | no | no | yes | yes | yes | no |
| Grandeur IG | 2016 to 2022 | yes | no | no | yes | yes | yes | no |
| Grandeur GN7 | from 2022 | yes | no | no | yes | yes | yes | no |
| Dynasty LX | 1996 to 2005 | no | yes | no | no |  | yes | no |
| Equus LZ | 1999 to 2009 | no | no | no | no | yes | yes | no |
| Scoupe I | 1990 to 1995 | yes | yes | no |  |  |  |  |
| Accent BN7 | from 2023 | no | no | no | yes | yes | yes | no |
| Santro AH2 | 2018 to 2022 | yes | partly | no | no | yes | yes | no |
| Eon HA | 2011 to 2019 | yes | yes | no | no | yes | yes | no |
| Xcent BA | 2014 to 2020 | no | yes | no | no | yes | yes | no |
| Aura AI3 | from 2020 | no | yes | no | no | yes | yes | no |
| Exter AI3 | from 2023 | no | no | no | no | yes | yes | no |
| Creta GS | 2014 to 2021 | yes | no | no | no | yes | yes | no |
| Creta SU2 | from 2019 | yes | no | no | no | yes | yes | no |
| Alcazar SU2i | from 2021 | no | yes | no | no | yes | yes | no |
| Venue QU2 | from 2025 | no | no | no | yes | yes | yes | no |
| Stargazer KS | from 2022 | no | yes | no | no | yes | yes | no |
| Custo KU | from 2021 | no | yes | no | no | yes | yes | no |
| Celesta I | 2017 to 2023 | no | no | no | no | yes | yes | no |
| Reina CB | 2017 to 2021 | no | partly | no | no | yes | yes | no |
| Mistra CF | 2013 to 2020 | no | no | no | no | yes | yes | no |
| Mistra DU2 | 2020 to 2023 | no | no | no | no | yes | yes | no |
| Lafesta SQ | 2018 to 2025 | yes | partly | no | no | yes | yes | no |
| Mufasa NU2 | from 2023 | no | no | no | no | yes | yes | no |
| Elexio OE1 | from 2025 | no | partly |  | no | yes | yes | no |
| ix35 NU | 2017 to 2023 | no | yes | no | no | yes | yes | no |
| Casper AX1 | from 2021 | no | yes | no | no | yes | yes | no |
| Aslan AG | 2014 to 2017 | no | yes | no | no | yes | yes | no |
| Nexo NH2 | from 2025 | no | no |  | no | yes | yes | no |
| Veloster JS | 2018 to 2022 | yes | no | no | yes | yes | yes | no |
| Santamo I | 1996 to 2002 | yes | no | no | no |  | yes | no |
| H350 EU | from 2014 | yes | partly | no | no | yes | yes | no |
| ST1 I | from 2024 | no | no |  | no | yes | yes | no |
| Elantra CN8 | from 2026 | no | no | no | yes | yes | yes | no |
| Tucson NX5 | from 2026 | no | no | no | yes | yes | yes | no |
| i20 BC4 | from 2026 | no | no | no | yes | yes | yes | no |
| Porter I | 1977 to 1981 | yes | no | no |  |  |  |  |
| Porter II | 1986 to 1996 | yes | no | no |  |  |  |  |
| Porter III | 1996 to 2004 | yes | no | no | no |  | yes | no |
| Porter HR | from 2004 | yes | no | no | no | yes | yes | no |
| Grace I | 1986 to 2004 | no | yes | no | no |  | yes | no |
| Ioniq V EA1c | from 2026 | no | yes |  | no | yes | yes | no |

</details>

<details><summary>ICH-X (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| K2 I | from 2023 | no | yes | no | no | no | no | no |
| K3 I | from 2024 | no | yes | no | no | no | no | no |

</details>

<details><summary>IES (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 3CV I | 1983 to 1989 | no | no | no |  |  |  |  |

</details>

<details><summary>IFA (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| F 8 I | 1949 to 1955 |  | partly | no |  |  |  |  |
| F 9 I | 1950 to 1956 |  | yes | no |  |  |  |  |
| P 70 I | 1955 to 1959 |  | no | no |  |  |  |  |

</details>

<details><summary>IKA (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Bergantín I | 1960 to 1962 |  | no | no |  |  |  |  |
| Estanciera I | 1957 to 1970 |  | no | no |  |  |  |  |
| Torino I | 1966 to 1981 | no | no | no |  |  |  |  |

</details>

<details><summary>IM (6)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| L6 I | from 2024 | no | no |  | no | no | no | no |
| L7 I | from 2022 | no | no |  | no | no | no | no |
| LS6 I | from 2023 | no | no | no | no | no | no | no |
| LS7 I | from 2022 | no | no |  | no | no | no | no |
| LS8 I | from 2026 | no | no | no | no | no | no | no |
| LS9 I | from 2025 | no | partly | no | no | no | no | no |

</details>

<details><summary>Imperial (7)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Imperial III | 1967 to 1968 |  | no | no |  |  |  |  |
| Imperial IV | 1969 to 1973 |  | no | no |  |  |  |  |
| Imperial V | 1974 to 1975 |  | no | no |  |  |  |  |
| Imperial I | 1955 to 1956 |  | no | no |  |  |  |  |
| Imperial II | 1957 to 1966 |  | no | no |  |  |  |  |
| Imperial VI | 1981 to 1983 | no | no | no |  |  |  |  |
| LeBaron I to V | 1957 to 1975 |  | no | no |  |  |  |  |

</details>

<details><summary>IMV (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 1000 Mini I | 1970 to 1972 |  | no | no |  |  |  |  |
| 1300 I | 1969 to 1972 |  | no | no |  |  |  |  |
| 1500 / 1750 Maxi I | 1970 to 1972 |  | no | no |  |  |  |  |
| Renault 4 I | 1973 to 1992 | no | no | no |  |  |  |  |

</details>

<details><summary>INEOS (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Grenadier I | from 2022 | yes | yes | no | no | no | no | partly |
| Grenadier Quartermaster I | from 2023 | yes | no | no | no | no | no | partly |

</details>

<details><summary>Infiniti (31)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Q45 G50 | 1990 to 1996 | no | no | no |  |  |  |  |
| Q45 Y33 | 1997 to 2001 | yes | no | no | no |  | yes | partly |
| Q45 F50 | 2002 to 2006 | yes | no | no | no |  | yes | partly |
| G20 P10 | 1991 to 1996 | no | no | no |  |  |  |  |
| I30 A32 | 1996 to 1999 | yes | partly | no | no |  | yes | partly |
| G35 V35 | 2003 to 2007 | yes | no | no | yes |  | yes | partly |
| G37 V36 | 2008 to 2013 | yes | partly | no | yes | yes | yes | partly |
| M Y50 | 2003 to 2010 | yes | no | no | no | yes | yes | partly |
| M Y51 | 2011 to 2019 | yes | partly | no | no | yes | yes | partly |
| Q50 V37 | 2014 to 2024 | yes | yes | no | yes | yes | yes | partly |
| Q60 CV37 | 2016 to 2022 | yes | yes | no | yes | yes | yes | partly |
| FX S50 | 2003 to 2008 | yes | no | no | yes | yes | yes | partly |
| FX S51 | 2009 to 2017 | yes | yes | no | yes | yes | yes | partly |
| EX J50 | 2008 to 2017 | yes | partly | no | no | yes | yes | partly |
| QX50 J55 | 2018 to 2025 | yes | no | no | yes | yes | yes | partly |
| QX56 JA60 | 2004 to 2010 | yes | no | no | no | yes | yes | partly |
| QX80 Z62 | 2011 to 2024 | yes | no | no | partly | yes | yes | partly |
| QX80 Z63 | from 2025 | yes | no | no | yes | yes | yes | partly |
| QX60 L50 | 2013 to 2020 | yes | no | no | yes | yes | yes | partly |
| QX60 L51 | from 2021 | yes | no | no | yes | yes | yes | partly |
| Q30 H15 | 2015 to 2019 | yes | yes | no | no | yes | yes | partly |
| QX55 I | 2022 to 2025 | yes | yes | no | yes | yes | yes | no |
| QX65 I | from 2027 | no | yes | no | no | yes | yes | no |
| I30 A33 | 2000 to 2001 | yes | no | no | no |  | yes | no |
| I35 A33 | 2002 to 2004 | yes | no | no | no |  | yes | no |
| QX4 R50 | 1997 to 2003 | yes | no | no | no |  | yes | no |
| G20 P11 | 1999 to 2002 | no | no | no | no |  | yes | no |
| J30 Y32 | 1993 to 1997 | no | yes | no | no |  | yes | no |
| M30 F31 | 1990 to 1992 | no | no | no |  |  |  |  |
| M45 Y34 | 2003 to 2004 | yes | no | no | no |  | yes | no |
| ESQ F15 | 2014 to 2019 | no | no | no | no | yes | yes | no |

</details>

<details><summary>Innocenti (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 950 Sport I | 1960 to 1969 |  | no | no |  |  |  |  |
| Mini Bertone | 1974 to 1993 | no | partly | no |  |  |  |  |
| Mini Minor I | 1965 to 1975 |  | no | no |  |  |  |  |

</details>

<details><summary>Inokom (7)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Atos MX | 2002 to 2011 | no | no | no | no | no | no | no |
| Elantra I | 2012 to 2016 | no | no | no | no | no | no | no |
| Getz TB | 2006 to 2011 | no | no | no | no | no | no | no |
| Matrix FC | 2004 to 2010 | no | no | no | no | no | no | no |
| Permas I | 1998 to 2004 | no | no | no | no |  | no | no |
| Santa Fe II | 2007 to 2018 | no | no | no | no | no | no | no |
| i10 PA | 2008 to 2018 | no | no | no | no | no | no | no |

</details>

<details><summary>Intermeccanica (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Indra I | 1971 to 1975 |  | yes | no |  |  |  |  |
| Italia I | 1968 to 1970 |  | yes | no |  |  |  |  |

</details>

<details><summary>Iran Khodro (8)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Paykan I | 1967 to 2005 | no | no | no |  |  |  |  |
| Samand I | 2001 to 2022 | no | no | no | no | no | no | no |
| Soren I | from 2007 | no | no | no | no | no | no | no |
| Runna I | from 2010 | no | no | no | no | no | no | no |
| Dena I | from 2015 | no | no | no | no | no | no | no |
| Tara I | from 2021 | no | no | no | no | no | no | no |
| Reera I | from 2024 | no | no | no | no | no | no | no |
| Arisun I | from 2015 | no | no | no | no | no | no | no |

</details>

<details><summary>Isdera (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Imperator 108i I | 1984 to 2001 | no | yes | no |  |  |  |  |
| Spyder I | 1983 to 1992 | no | no | no |  |  |  |  |

</details>

<details><summary>Iso (5)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Fidia I | 1967 to 1974 |  | yes | no |  |  |  |  |
| Grifo I | 1964 to 1974 |  | partly | no |  |  |  |  |
| Isetta I | 1953 to 1955 |  | partly | no |  |  |  |  |
| Lele I | 1969 to 1974 |  | yes | no |  |  |  |  |
| Rivolta IR 300 | 1962 to 1970 |  | yes | no |  |  |  |  |

</details>

<details><summary>Isuzu (50)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Piazza JR | 1981 to 1992 | yes | partly | no |  |  |  |  |
| Gemini JT | 1985 to 1990 | no | no | no |  |  |  |  |
| Trooper UBS1 | 1981 to 1991 | yes | no | no |  |  |  |  |
| Trooper UBS2 | 1991 to 2002 | yes | no | no | no |  | yes | no |
| Pick-up TF | 1988 to 2002 | yes | no | no | no |  | yes | no |
| D-Max I | 2002 to 2012 | yes | no | no | no | no | yes | no |
| D-Max II | 2012 to 2020 | yes | yes | no | no | no | yes | partly |
| D-Max III | from 2020 | yes | yes | no | no | no | yes | partly |
| Grafter N35 | from 2009 | no | no | no | no | no | yes | no |
| Rodeo UE | 1998 to 2004 | yes | no | no | no |  | yes | partly |
| Ascender I | 2003 to 2008 | yes | partly | no | no | no | yes | partly |
| Amigo I | 1989 to 1994 | no | no | no |  |  |  |  |
| Amigo II | 1998 to 2004 | no | no | no | no |  | yes | no |
| Rodeo I | 1990 to 1997 | yes | no | no | no |  | yes | no |
| VehiCROSS I | 1997 to 2001 | yes | yes | no | no |  | yes | no |
| Axiom I | 2001 to 2004 | yes | yes | no | no |  | yes | no |
| Hombre I | 1996 to 2000 | no | yes | no | no |  | yes | no |
| i-Series I | 2005 to 2008 | no | partly | no | no | no | yes | no |
| Oasis I | 1996 to 1999 | no | partly | no | no |  | yes | no |
| Minx Hillman | 1953 to 1964 |  | no | no |  |  |  |  |
| Bellel I | 1961 to 1967 |  | partly | no |  |  |  |  |
| Bellett I | 1963 to 1973 |  | yes | no |  |  |  |  |
| Florian I | 1967 to 1983 | no | partly | no |  |  |  |  |
| 117 Coupé PA | 1968 to 1981 | no | yes | no |  |  |  |  |
| Statesman de Ville HQ | 1973 to 1976 |  | no | no |  |  |  |  |
| Gemini PF | 1974 to 1987 | no | no | no |  |  |  |  |
| Gemini III | 1990 to 1993 | no | no | no |  |  |  |  |
| Gemini IV | 1993 to 1997 | no | no | no |  |  |  |  |
| Gemini V | 1997 to 2000 | no | no | no |  |  |  |  |
| Aska I | 1983 to 1989 | no | no | no |  |  |  |  |
| Aska II | 1990 to 1993 | no | no | no |  |  |  |  |
| Aska III | 1994 to 1997 | no | no | no |  |  |  |  |
| Aska IV | 1998 to 2002 | no | no | no |  |  |  |  |
| Vertex I | 1996 to 2001 | no | no | no |  |  |  |  |
| Piazza JT | 1991 to 1993 | no | no | no |  |  |  |  |
| Faster KB I | 1972 to 1980 |  | no | no |  |  |  |  |
| Faster KB II | 1980 to 1994 | no | no | no |  |  |  |  |
| MU I | 1989 to 1998 | no | no | no | no |  | yes | no |
| MU II | 1998 to 2005 | yes | no | no | no |  | yes | no |
| MU-7 510 | 2004 to 2013 | no | partly | no | no | no | yes | no |
| MU-X RF | 2013 to 2021 | yes | no | no | no | no | yes | no |
| MU-X RJ | from 2020 | yes | no | no | no | no | yes | no |
| Panther I | 1991 to 2000 | no | no | no | no |  | yes | no |
| Panther II | 2000 to 2020 | no | no | no | no | no | yes | no |
| Traga PHR54 | from 2018 | no | no | no | no | no | yes | no |
| Fargo I | 1980 to 1995 | yes | no | no |  |  |  |  |
| Fargo II | 1995 to 2001 | no | no | no |  |  |  |  |
| Filly E50 | 1997 to 2002 | no | no | no |  |  |  |  |
| Como E25 | 2001 to 2012 | no | no | no | no | no | yes | no |
| Como E26 | from 2012 | no | no | no | no | no | yes | no |

</details>

<details><summary>Italdesign (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Aztec I | 1988 to 1992 | no | yes | no |  |  |  |  |
| Zerouno I | 2017 to 2019 | no | yes | no | no | no | no | no |

</details>

<details><summary>Iveco (10)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Daily I | 1978 to 1990 | yes | no | no |  |  |  |  |
| Daily II | 1990 to 1999 | yes | no | no |  |  |  |  |
| Daily III | 1999 to 2006 | yes | no | no | no |  | no | no |
| Daily IV | 2006 to 2011 | yes | no | no | no | no | no | no |
| Daily V | 2011 to 2014 | yes | no | no | no | no | no | no |
| Daily VI | 2014 to 2019 | yes | yes | no | no | no | no | no |
| Daily VII | from 2019 | yes | no | no | no | no | no | no |
| eJolly I | from 2026 | no | yes |  | no | no | no | no |
| eSuperJolly I | from 2026 | no | yes |  | no | no | no | no |
| Massif I | 2007 to 2011 | yes | yes | no | no | no | no | no |

</details>

<details><summary>Izh (6)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 412 I | 1967 to 1997 | no | no | no |  |  |  |  |
| 2125 Kombi I | 1973 to 1997 | no | no | no |  |  |  |  |
| 2715 I | 1972 to 2001 | no | partly | no |  |  |  |  |
| 2126 Oda I | 1990 to 2005 | no | no | no |  |  |  |  |
| 2717 I | 1997 to 2005 | no | no | no |  |  |  |  |
| 27175 I | 2005 to 2012 | no | no | no | no | no | no | no |

</details>

<details><summary>JAC (38)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| E30X I | from 2024 | yes | no |  | no | no | no | no |
| E-JS4 I | from 2022 | yes | no |  | no | no | no | no |
| A5 Plus I | from 2021 | no | no | no | no | no | no | no |
| Binyue I | 2008 to 2012 | no | yes | no | no | no | no | no |
| Heyue I | from 2011 | yes | no | no | no | no | no | no |
| Heyue A20 I | from 2013 | yes | no | no | no | no | no | no |
| Heyue A30 I | from 2012 | yes | no | no | no | no | no | no |
| Heyue Tongyue I | 2008 to 2017 | no | no | no | no | no | no | no |
| QX I | from 2021 | yes | no | no | no | no | no | no |
| Refine A60 I | 2015 to 2020 | no | no | no | no | no | no | no |
| Refine M2 I | 2011 to 2018 | yes | no | no | no | no | no | no |
| Refine M3 I | from 2014 | no | no | no | no | no | no | no |
| Refine M4 I | from 2016 | no | no | no | no | no | no | no |
| Refine M5 I | 2002 to 2015 | no | no | no | no | no | no | no |
| Refine M5 II | 2011 to 2025 | no | no | no | no | no | no | no |
| Refine RF8 I | from 2024 | no | no | no | no | no | no | no |
| Refine S2 I | from 2015 | yes | no | no | no | no | no | no |
| Refine S3 I | from 2013 | yes | no | no | no | no | no | no |
| Refine S4 I | 2018 to 2022 | yes | no | no | no | no | no | no |
| Refine S5 I | 2013 to 2019 | yes | partly | no | no | no | no | no |
| Refine S7 I | 2017 to 2020 | no | yes | no | no | no | no | no |
| Rein I | 2007 to 2013 | no | no | no | no | no | no | no |
| Ruiling I | 2009 to 2018 | no | no | no | no | no | no | no |
| Sehol A5 I | from 2019 | no | no | no | no | no | no | no |
| Sehol E10X I | from 2021 | no | no |  | no | no | no | no |
| Sehol E20X I | 2018 to 2022 | yes | no |  | no | no | no | no |
| Sehol X4 I | from 2020 | yes | no | no | no | no | no | no |
| Sehol X6 I | from 2022 | no | no | no | no | no | no | no |
| Sehol X7 I | from 2020 | no | no | no | no | no | no | no |
| Shuailing T6 I | from 2015 | yes | no | no | no | no | no | no |
| Shuailing T8 I | from 2018 | yes | partly | no | no | no | no | no |
| Sunray I | from 2010 | yes | no | no | no | no | no | no |
| T9 Ute I | from 2020 | yes | no | no | no | no | no | no |
| V7 I | 2018 to 2018 | no | no | no | no | no | no | no |
| Van Baolu I | from 2024 | no | no |  | no | no | no | no |
| X8 I | from 2020 | no | yes | no | no | no | no | no |
| Yiwei 3 I | from 2023 | no | partly |  | no | no | no | no |
| Yueyue I | 2010 to 2019 | yes | yes | no | no | no | no | no |

</details>

<details><summary>Jaecoo (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| J7 I | from 2023 | yes | yes | no | no | no | no | partly |
| J8 I | from 2024 | yes | yes | no | no | no | no | partly |
| J5 I | from 2025 | yes | yes | no | no | no | no | partly |

</details>

<details><summary>Jaguar (38)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| XJ XJ40 | 1986 to 1994 | yes | partly | no |  |  |  |  |
| XJ X300 | 1994 to 1997 | yes | partly | no | no |  | yes | no |
| XJ X308 | 1997 to 2003 | yes | partly | no | no |  | yes | no |
| XJ X350 | 2003 to 2009 | yes | yes | no | no | yes | yes | no |
| XJ X351 | 2009 to 2019 | yes | yes | no | no | yes | yes | no |
| XJS I | 1975 to 1996 | yes | yes | no |  |  |  |  |
| XK X100 | 1996 to 2006 | yes | partly | no | no |  | yes | no |
| XK X150 | 2006 to 2014 | yes | partly | no | partly | yes | yes | no |
| S-Type I | 1999 to 2008 | yes | partly | no | no | yes | yes | no |
| X-Type I | 2001 to 2009 | yes | partly | no | no | yes | yes | no |
| XF X250 | 2007 to 2015 | yes | yes | no | partly | yes | yes | no |
| XF X260 | 2015 to 2024 | yes | yes | no | yes | yes | yes | no |
| XE X760 | 2015 to 2024 | yes | yes | no | no | yes | yes | no |
| F-Type X152 | 2013 to 2024 | yes | yes | no | yes | yes | yes | no |
| F-Pace X761 | 2016 to 2025 | yes | yes | no | yes | yes | yes | no |
| E-Pace X540 | 2017 to 2024 | yes | yes | no | yes | yes | yes | no |
| I-Pace X590 | 2018 to 2024 | yes | yes |  | yes | yes | yes | no |
| SS 100 I | 1936 to 1939 |  | no | no |  |  |  |  |
| Mark IV I | 1936 to 1949 |  | no | no |  |  |  |  |
| Mark V I | 1948 to 1951 |  | no | no |  |  |  |  |
| XK120 I | 1948 to 1954 |  | no | no |  |  |  |  |
| XK140 I | 1954 to 1957 |  | no | no |  |  |  |  |
| XK150 I | 1957 to 1961 |  | no | no |  |  |  |  |
| Mark VII I | 1950 to 1956 |  | no | no |  |  |  |  |
| Mark VIII I | 1956 to 1958 |  | no | no |  |  |  |  |
| Mark IX I | 1958 to 1961 |  | no | no |  |  |  |  |
| Mark X I | 1961 to 1970 |  | no | no |  |  |  |  |
| Mark 1 I | 1955 to 1959 |  | no | no |  |  |  |  |
| Mark 2 I | 1959 to 1969 |  | no | no |  |  |  |  |
| S-Type 1963 | 1963 to 1968 |  | no | no |  |  |  |  |
| 420 I | 1966 to 1968 |  | no | no |  |  |  |  |
| E-Type Series 1 | 1961 to 1968 |  | no | no |  |  |  |  |
| E-Type Series 2 | 1968 to 1971 |  | no | no |  |  |  |  |
| E-Type Series 3 | 1971 to 1974 |  | no | no |  |  |  |  |
| XJ Series I | 1968 to 1973 |  | no | no |  |  |  |  |
| XJ Series II | 1973 to 1979 |  | no | no |  |  |  |  |
| XJ Series III | 1979 to 1992 | yes | no | no |  |  |  |  |
| XJ220 I | 1992 to 1994 | no | no | no |  |  |  |  |

</details>

<details><summary>JDM (6)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Abaca I | 2004 to 2016 | no | no | no | no | no | no | no |
| Aloes I | 2008 to 2017 | no | no | no | no | no | no | no |
| Roxsy I | 2011 to 2016 | no | no | no | no | no | no | no |
| Typ 08 I | 2004 to 2022 | no | no | no | no | no | no | no |
| Typ 97 I | 2000 to 2008 | no | no | no | no | no | no | no |
| Xheos I | 2013 to 2017 | no | no | no | no | no | no | no |

</details>

<details><summary>Jeep (42)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Cherokee XJ | 1984 to 2001 | yes | yes | no | yes |  | yes | no |
| Wrangler YJ | 1987 to 1995 | yes | no | no |  |  |  |  |
| Wrangler TJ | 1996 to 2006 | yes | partly | no | yes |  | yes | partly |
| Wrangler JK | 2007 to 2018 | yes | yes | no | yes | yes | yes | partly |
| Wrangler JL | from 2018 | yes | yes | no | yes | yes | yes | partly |
| Grand Cherokee ZJ | 1993 to 1998 | yes | partly | no | yes |  | yes | no |
| Grand Cherokee WJ | 1999 to 2004 | yes | no | no | yes |  | yes | partly |
| Grand Cherokee WK | 2005 to 2010 | yes | partly | no | yes | yes | yes | partly |
| Grand Cherokee WK2 | 2011 to 2021 | yes | yes | no | yes | yes | yes | partly |
| Grand Cherokee WL | from 2021 | yes | yes | no | yes | yes | yes | partly |
| Cherokee KJ | 2002 to 2007 | yes | partly | no | yes |  | yes | partly |
| Cherokee KK | 2008 to 2012 | yes | partly | no | yes | yes | yes | partly |
| Cherokee KL | 2014 to 2023 | yes | yes | no | yes | yes | yes | partly |
| Cherokee VI | from 2026 | yes | no | no | no | yes | yes | no |
| Commander XK | 2006 to 2010 | yes | yes | no | no | yes | yes | partly |
| Compass MK | 2007 to 2016 | yes | partly | no | yes | yes | yes | partly |
| Compass MP | from 2017 | yes | yes | no | yes | yes | yes | partly |
| Compass III | from 2025 | yes | no | no | yes | yes | yes | no |
| Renegade BU | from 2014 | yes | yes | no | yes | yes | yes | partly |
| Avenger I | from 2023 | yes | yes | no | yes | yes | yes | partly |
| Gladiator JT | from 2019 | yes | partly | no | yes | yes | yes | partly |
| Wagoneer WS | from 2022 | yes | partly | no | partly | yes | yes | partly |
| Recon I | from 2026 | no | no |  | no | yes | yes | no |
| Wagoneer S I | from 2024 | yes | no |  | no | yes | yes | no |
| CJ-5 I | 1955 to 1983 | no | no | no |  |  |  |  |
| CJ-6 I | 1955 to 1981 | no | no | no |  |  |  |  |
| CJ-7 I | 1976 to 1986 | yes | no | no |  |  |  |  |
| CJ-8 Scrambler | 1981 to 1986 | yes | no | no |  |  |  |  |
| Jeepster Commando C101 | 1967 to 1971 |  | no | no |  |  |  |  |
| Commando C104 | 1972 to 1973 |  | no | no |  |  |  |  |
| Forward Control FC | 1956 to 1965 |  | no | no |  |  |  |  |
| Gladiator (SJ) SJ | 1962 to 1971 |  | no | no |  |  |  |  |
| Pickup J10 and J20 SJ | 1971 to 1988 | no | no | no |  |  |  |  |
| Wagoneer SJ | 1963 to 1983 | no | no | no |  |  |  |  |
| Wagoneer XJ | 1984 to 1990 | yes | no | no |  |  |  |  |
| Grand Wagoneer SJ | 1984 to 1991 | no | no | no |  |  |  |  |
| Grand Wagoneer ZJ | 1993 to 1993 | yes | no | no |  |  |  |  |
| Cherokee SJ | 1974 to 1983 | yes | no | no |  |  |  |  |
| Comanche MJ | 1986 to 1992 | yes | no | no |  |  |  |  |
| DJ DJ-3A to DJ-5M | 1955 to 1984 | no | no | no |  |  |  |  |
| Grand Commander K8 | 2018 to 2022 | no | partly | no | no | yes | yes | no |
| Commander (Brazil) II | from 2021 | no | no | no | no | yes | yes | no |

</details>

<details><summary>Jensen (8)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Interceptor 1950 | 1950 to 1957 |  | no | no |  |  |  |  |
| 541 I | 1954 to 1963 |  | no | no |  |  |  |  |
| C-V8 I | 1962 to 1966 |  | no | no |  |  |  |  |
| Interceptor 1966 | 1966 to 1976 |  | no | no |  |  |  |  |
| FF I | 1966 to 1971 |  | no | no |  |  |  |  |
| Jensen-Healey I | 1972 to 1976 |  | no | no |  |  |  |  |
| GT I | 1975 to 1976 |  | no | no |  |  |  |  |
| S-V8 I | 2001 to 2002 | no | no | no | no |  | no | no |

</details>

<details><summary>Jetour (13)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Dashing I | from 2022 | yes | no | no | no | no | no | no |
| T1 I | from 2024 | no | no | no | no | no | no | no |
| T2 I | from 2023 | yes | no | no | no | no | no | no |
| TX I | from 2026 | no | no |  | no | no | no | no |
| X70 I | from 2018 | yes | no | no | no | no | no | no |
| X70 II | from 2020 | yes | no | no | no | no | no | no |
| X70L I | from 2025 | no | no | no | no | no | no | no |
| X90 I | from 2019 | no | no | no | no | no | no | no |
| X90 II | from 2026 | no | no | no | no | no | no | no |
| X95 I | 2019 to 2024 | no | no | no | no | no | no | no |
| Zongheng F700 I | from 2026 | no | no | no | no | no | no | no |
| Zongheng G700 I | from 2025 | no | yes | no | no | no | no | no |
| X50 I | from 2024 | no | no | no | no | no | no | no |

</details>

<details><summary>Jetta (6)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| VA3 I | from 2019 | no | no | no | no | no | no | no |
| VA7 I | from 2024 | no | no | no | no | no | no | no |
| M6 I | from 2026 | no | no |  | no | no | no | no |
| VS5 I | from 2019 | no | yes | no | no | no | no | no |
| VS7 I | from 2020 | no | yes | no | no | no | no | no |
| VS8 I | from 2025 | no | no | no | no | no | no | no |

</details>

<details><summary>Ji Yue (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 01 I | 2023 to 2024 | no | yes |  | no | no | no | no |
| 07 I | 2024 to 2024 | no | yes |  | no | no | no | no |

</details>

<details><summary>JMC (10)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Baodian I | 1993 to 2020 | no | no | no | no | no | no | no |
| Baodian II | 2020 to 2025 | no | no | no | no | no | no | no |
| Baodian III | from 2025 | no | no | no | no | no | no | no |
| E-Fushun I | from 2025 | no | no |  | no | no | no | no |
| Teshun I | from 2017 | no | no | no | no | no | no | no |
| Yuhu I | from 2012 | yes | no | no | no | no | no | no |
| Yuhu II | from 2025 | no | no | no | no | no | no | no |
| Yuhu 7 I | from 2017 | no | no | no | no | no | no | no |
| Yusheng S330 I | 2016 to 2018 | no | no | no | no | no | no | no |
| Yusheng S350 I | 2010 to 2024 | no | no | no | no | no | no | no |

</details>

<details><summary>JMEV (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| EV3 I | from 2019 | no | no |  | no | no | no | no |
| Xiaoqilin I | from 2022 | no | no |  | no | no | no | no |
| Yi I | from 2021 | no | no |  | no | no | no | no |

</details>

<details><summary>Joylong (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| A-series I | from 2009 | no | no | no | no | no | no | no |
| iFly I | from 2014 | no | no | no | no | no | no | no |

</details>

<details><summary>JPX (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Montez I | 1994 to 2001 | no | no | no |  |  |  |  |

</details>

<details><summary>Kaipan (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 14 I | from 2006 | no | partly | no | no | no | no | no |
| 47 I | 1997 to 2006 | no | no | no | no |  | no | no |

</details>

<details><summary>Kaiser (6)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Darrin I | 1953 to 1954 |  | yes | no |  |  |  |  |
| Dragon I | 1953 to 1953 |  | partly | no |  |  |  |  |
| Frazer I | 1946 to 1951 |  | no | no |  |  |  |  |
| Henry J I | 1950 to 1954 |  | no | no |  |  |  |  |
| Jeep M715 I | 1967 to 1969 |  | no | no |  |  |  |  |
| Special I and II | 1946 to 1955 |  | no | no |  |  |  |  |

</details>

<details><summary>Kaiyi (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Kunlun I | from 2022 | no | no | no | no | no | no | no |
| Shiyue I | from 2023 | no | yes |  | no | no | no | no |
| Showjet I | from 2020 | no | no | no | no | no | no | no |
| Xuandu I | from 2021 | no | no | no | no | no | no | no |

</details>

<details><summary>Kama (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Ruijie I | from 2019 | no | no | no | no | no | no | no |

</details>

<details><summary>Kandi (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| K10 I | 2015 to 2017 | no | no |  | no | no | no | no |
| K12 I | 2016 to 2018 | no | no |  | no | no | no | no |
| K23 I | 2018 to 2021 | no | no |  | no | no | no | no |
| K27 I | from 2018 | no | no |  | no | no | no | no |

</details>

<details><summary>Karma (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| GS-6 I | 2021 to 2022 | no | no | no | no | no | no | no |
| Revero I | 2016 to 2019 | no | no | no | no | no | no | no |
| Revero GT II | from 2020 | no | no | no | no | no | no | no |

</details>

<details><summary>Karsan (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| J10 I | 2010 to 2015 | no | partly | no | no | no | no | no |
| Jest I | from 2013 | no | no | no | no | no | no | no |
| e-Jest I | from 2018 | no | no |  | no | no | no | no |

</details>

<details><summary>Kawei (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| W1 I | 2014 to 2017 | no | no | no | no | no | no | no |

</details>

<details><summary>Kewet (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| El-Jet I | 1991 to 1998 | no | partly |  |  |  |  |  |

</details>

<details><summary>Keyton (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| EX80 I | from 2015 | no | no | no | no | no | no | no |
| M70 I | from 2014 | no | no | no | no | no | no | no |

</details>

<details><summary>Kia (94)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Pride DA | 1987 to 2000 | yes | yes | no | no |  | yes | no |
| Sephia FA | 1992 to 1997 | yes | partly | no | no |  | yes | no |
| Shuma FB | 1997 to 2004 | yes | yes | no | no |  | yes | no |
| Rio DC | 2000 to 2005 | yes | partly | no | yes |  | yes | partly |
| Rio JB | 2005 to 2011 | yes | no | no | yes | yes | yes | partly |
| Rio UB | 2011 to 2017 | yes | no | no | yes | yes | yes | partly |
| Rio YB | 2017 to 2023 | yes | yes | no | yes | yes | yes | partly |
| Picanto SA | 2004 to 2011 | yes | yes | no | yes | yes | yes | partly |
| Picanto TA | 2011 to 2017 | yes | partly | no | yes | yes | yes | yes |
| Picanto JA | from 2017 | yes | yes | no | yes | yes | yes | yes |
| Cerato LD | 2003 to 2008 | yes | partly | no | yes | yes | yes | partly |
| Cerato TD | 2008 to 2013 | yes | yes | no | yes | yes | yes | partly |
| Cee'd ED | 2006 to 2012 | yes | partly | no | no | yes | yes | yes |
| Cee'd JD | 2012 to 2018 | yes | yes | no | no | yes | yes | yes |
| Ceed CD | from 2018 | yes | yes | no | partly | yes | yes | yes |
| XCeed CD | from 2019 | yes | yes | no | yes | yes | yes | partly |
| Carens FC | 1999 to 2006 | yes | partly | no | yes |  | yes | no |
| Carens UN | 2006 to 2013 | yes | partly | no | yes | yes | yes | partly |
| Carens RP | 2013 to 2019 | yes | yes | no | yes | yes | yes | partly |
| Venga YN | 2009 to 2019 | yes | yes | no | no | yes | yes | partly |
| Soul AM | 2008 to 2014 | yes | partly | no | yes | yes | yes | partly |
| Soul PS | 2014 to 2019 | yes | yes | no | yes | yes | yes | partly |
| Soul SK3 | from 2019 | yes | yes |  | yes | yes | yes | partly |
| Sportage NB-7 | 1993 to 2004 | yes | no | no | yes |  | yes | no |
| Sportage KM | 2004 to 2010 | yes | partly | no | yes | yes | yes | partly |
| Sportage SL | 2010 to 2016 | yes | yes | no | yes | yes | yes | yes |
| Sportage QL | 2016 to 2021 | yes | yes | no | yes | yes | yes | yes |
| Sportage NQ5 | from 2021 | yes | yes | no | yes | yes | yes | yes |
| Sorento BL | 2002 to 2009 | yes | partly | no | yes | yes | yes | partly |
| Sorento XM | 2009 to 2014 | yes | partly | no | yes | yes | yes | partly |
| Sorento UM | 2014 to 2020 | yes | yes | no | yes | yes | yes | partly |
| Sorento MQ4 | from 2020 | yes | yes | no | yes | yes | yes | partly |
| Carnival UP | 1998 to 2006 | yes | partly | no | yes |  | yes | no |
| Carnival VQ | 2006 to 2014 | yes | partly | no | yes | yes | yes | partly |
| Carnival YP | 2014 to 2020 | yes | no | no | yes | yes | yes | partly |
| Carnival KA4 | from 2020 | yes | no | no | yes | yes | yes | partly |
| Magentis MS | 2000 to 2005 | yes | partly | no | no |  | yes | partly |
| Magentis MG | 2005 to 2010 | yes | partly | no | no | yes | yes | partly |
| Optima TF | 2010 to 2015 | yes | yes | no | yes | yes | yes | partly |
| Optima JF | 2015 to 2020 | yes | yes | no | yes | yes | yes | partly |
| K5 DL3 | from 2020 | yes | no | no | yes | yes | yes | partly |
| Opirus GH | 2003 to 2010 | yes | yes | no | no | yes | yes | partly |
| Niro DE | 2016 to 2022 | yes | yes | no | yes | yes | yes | yes |
| Niro SG2 | from 2022 | yes | yes | no | yes | yes | yes | partly |
| Stonic YB | from 2017 | yes | yes | no | yes | yes | yes | partly |
| Stinger CK | 2017 to 2023 | yes | yes | no | partly | yes | yes | partly |
| EV6 CV | from 2021 | yes | yes |  | yes | yes | yes | partly |
| EV9 MV | from 2023 | yes | yes |  | yes | yes | yes | partly |
| EV3 SV1 | from 2024 | yes | yes |  | yes | yes | yes | partly |
| Telluride ON | 2019 to 2026 | yes | yes | no | partly | yes | yes | partly |
| Telluride II | from 2027 | yes | no | no | yes | yes | yes | no |
| Forte YD | 2013 to 2018 | yes | no | no | yes | yes | yes | partly |
| Forte BD | 2018 to 2024 | yes | no | no | yes | yes | yes | partly |
| Seltos I | 2021 to 2026 | yes | no | no | yes | yes | yes | no |
| Seltos II | from 2026 | yes | no | no | yes | yes | yes | no |
| Cadenza I | 2009 to 2016 | yes | no | no | partly | yes | yes | no |
| Cadenza II | 2017 to 2020 | yes | no | no | yes | yes | yes | no |
| EV4 I | from 2025 | yes | yes |  | no | yes | yes | partly |
| EV5 I | from 2025 | yes | yes |  | no | yes | yes | partly |
| EV2 I | from 2026 | yes | yes |  | no | yes | yes | no |
| K4 I | from 2025 | yes | yes | no | yes | yes | yes | no |
| PV5 I | from 2025 | yes | yes |  | no | yes | yes | no |
| Sonet QY | from 2020 | yes | yes | no | yes | yes | yes | no |
| Tasman TK | from 2025 | yes | no | no | yes | yes | yes | no |
| Concord I | 1987 to 1995 | no | no | no |  |  |  |  |
| Capital I | 1989 to 1996 | no | no | no |  |  |  |  |
| Avella I | 1994 to 1999 | yes | partly | no |  |  |  |  |
| Potentia I | 1992 to 2002 | no | no | no | no |  | yes | no |
| Enterprise I | 1998 to 2002 | no | yes | no | no |  | yes | no |
| Elan I | 1996 to 1999 | no | no | no | no |  | yes | no |
| Clarus I | 1995 to 2001 | yes | partly | no |  |  |  |  |
| Joice I | 1999 to 2002 | yes | yes | no | no |  | yes | no |
| Retona I | 1998 to 2003 | yes | yes | no | no |  | yes | no |
| Mohave HM | 2008 to 2024 | yes | yes | no | no | yes | yes | no |
| K9 KH | 2012 to 2018 | yes | no | no | no | yes | yes | no |
| K9 RJ | 2018 to 2026 | yes | no | no | no | yes | yes | no |
| K8 GL3 | from 2021 | no | partly | no | no | yes | yes | no |
| K3 BL7 | from 2023 | no | no | no | no | yes | yes | no |
| K4 PF | 2014 to 2020 | no | no | no | no | yes | yes | no |
| Pegas AB | from 2017 | yes | partly | no | no | yes | yes | no |
| Syros AY | from 2025 | no | yes | no | no | yes | yes | no |
| KX3 KC | 2015 to 2019 | no | partly | no | no | yes | yes | no |
| KX7 I | 2017 to 2021 | no | partly | no | no | yes | yes | no |
| Ray TAM | from 2011 | yes | partly | no | no | yes | yes | no |
| Pregio I | 1995 to 2006 | yes | partly | no | no |  | yes | no |
| Carens KY | from 2021 | no | yes | no | yes | yes | yes | no |
| Rio QB | 2011 to 2017 | yes | no | no | yes | yes | yes | no |
| Rio FB | 2017 to 2026 | yes | no | no | partly | yes | yes | no |
| Sportage NP | from 2018 | yes | no | no | yes | yes | yes | no |
| PV7 LW1 | from 2026 | no | no |  | no | yes | yes | no |
| Bongo I | 1980 to 1994 | yes | no | no |  |  |  |  |
| Besta I | 1990 to 1997 | yes | no | no |  |  |  |  |
| Bongo III | 1997 to 2004 | yes | no | no | no |  | yes | no |
| Bongo PU | from 2005 | yes | no | no | no | yes | yes | no |

</details>

<details><summary>King Long (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Jockey I | from 2014 | no | no | no | no | no | no | no |
| Kairui I | from 2018 | no | no | no | no | no | no | no |

</details>

<details><summary>Kleinschnittger (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| F 125 I | 1950 to 1957 |  | partly | no |  |  |  |  |

</details>

<details><summary>Koenigsegg (9)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Agera I | 2010 to 2018 | no | partly | no | no | no | no | no |
| CC850 I | from 2024 | no | yes | no | no | no | no | no |
| CC8S I | 2002 to 2003 | no | no | no | no |  | no | no |
| CCR I | 2004 to 2006 | no | partly | no | no |  | no | no |
| CCX I | 2006 to 2010 | no | no | no | no | no | no | no |
| Gemera I | from 2026 | no | yes | no | no | no | no | no |
| Jesko I | from 2020 | no | no | no | no | no | no | no |
| One:1 I | 2014 to 2015 | no | yes | no | no | no | no | no |
| Regera I | 2016 to 2022 | no | yes | no | no | no | no | no |

</details>

<details><summary>KTM (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| X-Bow I | from 2008 | no | yes | no | no | no | no | no |

</details>

<details><summary>Kyburz (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| DXP I | from 2018 | no | no |  | no | no | no | no |

</details>

<details><summary>L'Automobile (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Ventura I | 1978 to 1983 | no | no | no |  |  |  |  |

</details>

<details><summary>Lada (25)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 2105 Klassik | 1980 to 2010 | yes | partly | no | no | no | no | no |
| Niva 2121 | from 1977 | yes | yes | no | no | no | no | no |
| Samara I | 1984 to 2011 | yes | partly | no | no | no | no | no |
| 110 I | 1995 to 2014 | yes | no | no | no | no | no | no |
| Kalina I | 2004 to 2013 | yes | partly | no | no | no | no | no |
| Priora I | 2007 to 2018 | no | yes | no | no | no | no | no |
| Granta I | 2011 to 2018 | yes | partly | no | no | no | no | no |
| Vesta I | from 2015 | yes | yes | no | no | no | no | no |
| Largus I | 2012 to 2022 | no | yes | no | no | no | no | no |
| 2101 Klassik | 1970 to 1988 | yes | yes | no |  |  |  |  |
| 2102 Klassik | 1971 to 1986 | yes | yes | no |  |  |  |  |
| 2103 Klassik | 1972 to 1984 | no | yes | no |  |  |  |  |
| 2106 Klassik | 1976 to 2006 | yes | yes | no |  |  |  |  |
| 2104 Klassik | 1984 to 2012 | yes | no | no | no | no | no | no |
| 2107 Klassik | 1982 to 2014 | yes | no | no | no | no | no | no |
| Samara II | 1997 to 2013 | no | no | no | no | no | no | no |
| Niva Travel 2123 | from 2020 | no | no | no | no | no | no | no |
| Kalina II | 2013 to 2018 | no | no | no | no | no | no | no |
| Granta FL | from 2018 | yes | no | no | no | no | no | no |
| XRAY I | 2015 to 2022 | no | yes | no | no | no | no | no |
| Largus II | from 2023 | no | no | no | no | no | no | no |
| Iskra I | from 2025 | no | no | no | no | no | no | no |
| Azimut I | from 2026 | no | no | no | no | no | no | no |
| 2120 Nadezhda I | 1998 to 2006 | no | no | no |  |  |  |  |
| 1111 Oka I | 1987 to 2008 | no | no | no |  |  |  |  |

</details>

<details><summary>Laforza (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Laforza I | 1989 to 2003 | no | no | no | no |  | no | no |

</details>

<details><summary>Lamborghini (25)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Countach I | 1974 to 1990 | no | yes | no |  |  |  |  |
| Diablo I | 1990 to 2001 | no | yes | no | no |  | no | no |
| Murciélago I | 2001 to 2010 | yes | partly | no | no | no | no | no |
| Gallardo I | 2003 to 2013 | yes | yes | no | no | no | no | no |
| Aventador I | 2011 to 2022 | no | yes | no | no | no | no | no |
| Huracán I | 2014 to 2024 | no | yes | no | no | no | no | no |
| Urus I | from 2018 | yes | yes | no | no | no | no | no |
| Revuelto I | from 2023 | no | yes | no | no | no | no | no |
| Temerario I | from 2026 | no | yes | no | no | no | no | no |
| 350 GT I | 1964 to 1966 |  | yes | no |  |  |  |  |
| 400 GT I | 1966 to 1968 |  | yes | no |  |  |  |  |
| Miura I | 1966 to 1973 |  | yes | no |  |  |  |  |
| Islero I | 1968 to 1969 |  | yes | no |  |  |  |  |
| Espada I | 1968 to 1978 |  | yes | no |  |  |  |  |
| Jarama I | 1970 to 1976 |  | yes | no |  |  |  |  |
| Urraco I | 1972 to 1979 |  | yes | no |  |  |  |  |
| Silhouette I | 1976 to 1979 |  | yes | no |  |  |  |  |
| Jalpa I | 1981 to 1988 | no | yes | no |  |  |  |  |
| LM002 I | 1986 to 1993 | no | yes | no |  |  |  |  |
| Reventón I | 2007 to 2009 | no | no | no | no | no | no | no |
| Veneno I | 2013 to 2014 | no | yes | no | no | no | no | no |
| Centenario I | 2016 to 2017 | no | yes | no | no | no | no | no |
| Sián I | 2020 to 2022 | no | partly | no | no | no | no | no |
| Countach LPI 800-4 II | 2022 to 2022 | no | yes | no | no | no | no | no |
| Fenomeno I | from 2025 | no | no | no | no | no | no | no |

</details>

<details><summary>Lancia (42)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Delta I | 1979 to 1994 | yes | no | no |  |  |  |  |
| Prisma I | 1982 to 1989 | yes | yes | no |  |  |  |  |
| Y10 I | 1985 to 1995 | no | yes | no |  |  |  |  |
| Thema I | 1984 to 1994 | yes | yes | no |  |  |  |  |
| Dedra I | 1989 to 1999 | yes | partly | no | no |  | yes | no |
| Delta II | 1993 to 1999 | yes | partly | no | no |  | yes | no |
| Kappa I | 1994 to 2001 | yes | partly | no | no |  | yes | no |
| Y I | 1995 to 2003 | yes | partly | no | no |  | yes | no |
| Zeta I | 1994 to 2002 | yes | no | no | no |  | yes | no |
| Lybra I | 1999 to 2005 | yes | partly | no | no |  | yes | no |
| Thesis I | 2001 to 2009 | yes | yes | no | no | yes | yes | no |
| Phedra I | 2002 to 2010 | yes | partly | no | no | yes | yes | no |
| Ypsilon II | 2003 to 2011 | yes | yes | no | no | yes | yes | no |
| Musa I | 2004 to 2012 | yes | yes | no | no | yes | yes | no |
| Delta III | 2008 to 2014 | yes | yes | no | no | yes | yes | no |
| Ypsilon III | 2011 to 2024 | yes | yes | no | no | yes | yes | no |
| Ypsilon IV | from 2024 | yes | yes | no | no | yes | yes | no |
| Voyager I | 2011 to 2015 | yes | yes | no | no | yes | yes | no |
| Thema II | 2011 to 2014 | yes | no | no | no | yes | yes | no |
| Astura I | 1931 to 1939 |  | no | no |  |  |  |  |
| Artena I | 1931 to 1942 |  | partly | no |  |  |  |  |
| Augusta I | 1933 to 1936 |  | yes | no |  |  |  |  |
| Aprilia I | 1937 to 1949 |  | partly | no |  |  |  |  |
| Ardea I | 1939 to 1953 |  | partly | no |  |  |  |  |
| Aurelia I | 1950 to 1958 |  | yes | no |  |  |  |  |
| Appia I | 1953 to 1963 |  | partly | no |  |  |  |  |
| Flaminia I | 1957 to 1970 |  | no | no |  |  |  |  |
| Flavia I | 1961 to 1971 |  | no | no |  |  |  |  |
| Flavia II | 2012 to 2014 | no | yes | no | no | yes | yes | no |
| Fulvia I | 1963 to 1976 |  | no | no |  |  |  |  |
| 2000 I | 1971 to 1975 |  | partly | no |  |  |  |  |
| Beta I | 1972 to 1984 | yes | no | no |  |  |  |  |
| Trevi I | 1980 to 1984 | no | yes | no |  |  |  |  |
| Montecarlo I | 1975 to 1981 | yes | partly | no |  |  |  |  |
| Stratos I | 1973 to 1978 |  | no | no |  |  |  |  |
| Gamma I | 1976 to 1984 | no | no | no |  |  |  |  |
| Rally 037 I | 1982 to 1983 | no | yes | no |  |  |  |  |
| Delta S4 I | 1985 to 1986 | no | no | no |  |  |  |  |
| Jolly I | 1959 to 1963 |  | partly | no |  |  |  |  |
| Superjolly I | 1963 to 1970 |  | no | no |  |  |  |  |
| Beta Autocarro | 1950 to 1961 |  | no | no |  |  |  |  |
| Gamma L74 | from 2026 | no | no | no | no | yes | yes | no |

</details>

<details><summary>Land Rover (24)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Range Rover Classic | 1970 to 1996 | yes | no | no |  |  |  |  |
| Range Rover P38A | 1994 to 2002 | yes | partly | no | yes |  | yes | no |
| Range Rover L322 | 2002 to 2012 | yes | yes | no | yes | yes | yes | no |
| Range Rover L405 | 2012 to 2021 | yes | yes | no | yes | yes | yes | no |
| Range Rover L460 | from 2021 | yes | yes | no | yes | yes | yes | no |
| Range Rover Sport L320 | 2005 to 2013 | yes | yes | no | no | yes | yes | no |
| Range Rover Sport L494 | 2013 to 2022 | yes | yes | no | no | yes | yes | no |
| Range Rover Sport L461 | from 2022 | yes | yes | no | no | yes | yes | no |
| Range Rover Evoque L538 | 2011 to 2018 | yes | yes | no | yes | yes | yes | no |
| Range Rover Evoque L551 | from 2018 | yes | yes | no | yes | yes | yes | no |
| Range Rover Velar L560 | from 2017 | yes | yes | no | yes | yes | yes | no |
| Discovery I | 1989 to 1998 | yes | no | no | yes |  | yes | no |
| Discovery II | 1998 to 2004 | yes | partly | no | yes |  | yes | no |
| Discovery 3 | 2004 to 2009 | yes | no | no | yes | yes | yes | no |
| Discovery 4 | 2009 to 2016 | yes | yes | no | yes | yes | yes | no |
| Discovery 5 | from 2017 | yes | yes | no | yes | yes | yes | no |
| Discovery Sport L550 | 2014 to 2026 | yes | yes | no | no | yes | yes | no |
| Freelander L314 | 1997 to 2006 | yes | partly | no | no |  | yes | no |
| Freelander L359 | 2006 to 2014 | yes | no | no | no | yes | yes | no |
| Defender Classic | 1983 to 2016 | yes | no | no | yes | yes | yes | no |
| Defender L663 | from 2019 | yes | yes | no | yes | yes | yes | no |
| Series I I | 1948 to 1958 |  | no | no |  |  |  |  |
| Series II II and IIA | 1958 to 1971 |  | no | no |  |  |  |  |
| Series III III | 1971 to 1985 | no | no | no |  |  |  |  |

</details>

<details><summary>Landwind (9)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| CV7 I | 2007 to 2011 | no | no | no | no | no | no | no |
| CV9 I | 2006 to 2011 | no | yes | no | no | no | no | no |
| Rongyao I | 2019 to 2021 | no | partly | no | no | no | no | no |
| X2 I | 2017 to 2022 | no | no | no | no | no | no | no |
| X5 I | 2012 to 2020 | no | yes | no | no | no | no | no |
| X6 I | from 2001 | yes | no | no | no | no | no | no |
| X7 I | 2015 to 2019 | no | partly | no | no | no | no | no |
| X8 I | 2009 to 2020 | no | partly | no | no | no | no | no |
| Xiaoyao I | 2017 to 2021 | no | partly | no | no | no | no | no |

</details>

<details><summary>LDV (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Convoy I | 1984 to 2006 | no | no | no | no |  | no | no |
| Maxus I | 2004 to 2009 | no | no | no | no | no | no | no |
| Pilot I | 1996 to 2005 | no | no | no | no |  | no | no |

</details>

<details><summary>Leapmotor (13)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| T03 I | from 2020 | yes | yes |  | no | no | no | partly |
| C10 I | from 2023 | yes | yes | no | no | no | no | partly |
| B10 I | from 2025 | yes | yes | no | no | no | no | partly |
| C16 I | from 2024 | no | no | no | no | no | no | partly |
| B05 I | from 2026 | yes | yes |  | no | no | no | no |
| B03X I | from 2026 | yes | yes |  | no | no | no | no |
| A05 I | from 2026 | no | no |  | no | no | no | no |
| B01 I | from 2025 | no | no |  | no | no | no | no |
| C01 I | from 2022 | no | no | no | no | no | no | no |
| C11 I | from 2021 | yes | no | no | no | no | no | no |
| D19 I | from 2026 | no | no | no | no | no | no | no |
| D99 I | from 2026 | no | no | no | no | no | no | no |
| S01 I | 2019 to 2021 | no | no |  | no | no | no | no |

</details>

<details><summary>Leopaard (6)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Acuman I | 2011 to 2012 | no | no | no | no | no | no | no |
| CS3 I | 2019 to 2020 | no | no |  | no | no | no | no |
| CS6 I | 2007 to 2014 | no | no | no | no | no | no | no |
| CS7 I | 2009 to 2010 | no | no | no | no | no | no | no |
| CT7 I | 2016 to 2020 | no | partly | no | no | no | no | no |
| Mattu I | 2017 to 2020 | no | no | no | no | no | no | no |

</details>

<details><summary>Lepas (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| L4 I | from 2026 | no | no | no | no | no | no | no |

</details>

<details><summary>Letin (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Mengo I | 2020 to 2023 | no | no |  | no | no | no | no |

</details>

<details><summary>LEVC (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| L380 I | from 2024 | no | partly | no | no | no | no | no |
| VN5 I | from 2020 | no | yes | no | no | no | no | no |

</details>

<details><summary>Lexus (48)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| LS XF10 | 1989 to 1994 | no | no | no |  |  |  |  |
| LS XF20 | 1994 to 2000 | yes | no | no | yes |  | yes | no |
| LS XF30 | 2000 to 2006 | yes | no | no | yes |  | yes | partly |
| LS XF40 | 2006 to 2017 | yes | yes | no | yes | yes | yes | partly |
| LS XF50 | from 2017 | yes | yes | no | yes | yes | yes | partly |
| GS S140 | 1991 to 1997 | no | no | no | no |  | yes | no |
| GS S160 | 1997 to 2005 | yes | yes | no | no |  | yes | partly |
| GS S190 | 2005 to 2011 | yes | yes | no | partly | yes | yes | partly |
| GS L10 | 2011 to 2020 | yes | yes | no | yes | yes | yes | partly |
| IS XE10 | 1998 to 2005 | yes | partly | no | yes |  | yes | partly |
| IS XE20 | 2005 to 2013 | yes | no | no | yes | yes | yes | partly |
| IS XE30 | from 2013 | yes | yes | no | yes | yes | yes | partly |
| ES XV20 | 1996 to 2001 | yes | no | no | yes |  | yes | partly |
| ES XV30 | 2001 to 2006 | yes | no | no | yes |  | yes | partly |
| ES XV40 | 2006 to 2012 | yes | no | no | yes | yes | yes | partly |
| ES XV60 | 2012 to 2018 | yes | no | no | yes | yes | yes | partly |
| ES XZ10 | 2018 to 2026 | yes | yes | no | yes | yes | yes | partly |
| ES VIII | from 2026 | yes | no | no | yes | yes | yes | no |
| RX XU10 | 1998 to 2003 | yes | partly | no | partly |  | yes | partly |
| RX XU30 | 2003 to 2009 | yes | yes | no | yes | yes | yes | partly |
| RX AL10 | 2009 to 2015 | yes | yes | no | yes | yes | yes | partly |
| RX AL20 | 2015 to 2022 | yes | yes | no | yes | yes | yes | partly |
| RX ALA10 | from 2022 | yes | yes | no | yes | yes | yes | partly |
| NX AZ10 | 2014 to 2021 | yes | yes | no | yes | yes | yes | partly |
| NX AZ20 | from 2021 | yes | yes | no | yes | yes | yes | partly |
| UX ZA10 | from 2018 | yes | yes | no | partly | yes | yes | partly |
| CT A10 | 2011 to 2022 | yes | yes | no | yes | yes | yes | partly |
| LC Z100 | 2017 to 2026 | yes | yes | no | no | yes | yes | partly |
| SC Z30 | 1991 to 2000 | no | no | no | no |  | yes | no |
| SC Z40 | 2001 to 2010 | yes | yes | no | no | yes | yes | partly |
| GX J120 | 2002 to 2009 | yes | no | no | partly | yes | yes | partly |
| GX J150 | 2009 to 2023 | yes | no | no | yes | yes | yes | partly |
| GX J250 | from 2024 | yes | no | no | yes | yes | yes | partly |
| LX J100 | 1998 to 2007 | yes | no | no | no |  | yes | partly |
| LX J200 | 2007 to 2021 | yes | no | no | no | yes | yes | partly |
| LX J300 | from 2021 | yes | no | no | no | yes | yes | partly |
| LBX I | from 2023 | yes | yes | no | no | yes | yes | partly |
| RZ I | from 2023 | yes | yes |  | yes | yes | yes | partly |
| LFA I | 2010 to 2012 | no | yes | no | no | yes | yes | partly |
| RC I | 2014 to 2025 | yes | yes | no | partly | yes | yes | no |
| TX I | from 2024 | yes | yes | no | no | yes | yes | no |
| TZ I | from 2026 | no | yes |  | no | yes | yes | no |
| HS ANF10 | 2010 to 2012 | yes | yes | no | no | yes | yes | no |
| ES V20 | 1989 to 1991 | yes | no | no |  |  |  |  |
| ES XV10 | 1991 to 1996 | yes | no | no |  |  |  |  |
| LX J80 | 1995 to 1997 | no | no | no | no |  | yes | no |
| LM AH30 | 2020 to 2023 | no | no | no | no | yes | yes | no |
| LM AW10 | from 2023 | no | no | no | no | yes | yes | no |

</details>

<details><summary>Leyland Australia (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| P76 I | 1973 to 1976 |  | no | no |  |  |  |  |

</details>

<details><summary>Li Auto (12)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| L9 I | from 2022 | yes | no | no | no | no | no | partly |
| L8 I | from 2022 | yes | no | no | no | no | no | partly |
| L7 I | from 2023 | yes | no | no | no | no | no | partly |
| L6 I | from 2024 | yes | yes | no | no | no | no | partly |
| MEGA I | from 2024 | no | yes |  | no | no | no | partly |
| i6 I | from 2025 | no | yes |  | no | no | no | no |
| i8 I | from 2025 | yes | no |  | no | no | no | no |
| i9 I | from 2026 | no | no |  | no | no | no | no |
| L6 II | from 2026 | yes | no | no | no | no | no | no |
| L8 II | from 2026 | yes | no | no | no | no | no | no |
| L9 II | from 2026 | yes | no | no | no | no | no | no |
| One I | 2019 to 2022 | no | no | no | no | no | no | no |

</details>

<details><summary>Lifan (15)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 320 I | 2008 to 2018 | yes | yes | no | no | no | no | no |
| 520 I | 2006 to 2012 | yes | partly | no | no | no | no | no |
| 530 I | 2013 to 2018 | no | yes | no | no | no | no | no |
| 620 I | 2008 to 2018 | yes | partly | no | no | no | no | no |
| 720 I | 2012 to 2017 | no | yes | no | no | no | no | no |
| 820 I | 2015 to 2020 | no | yes | no | no | no | no | no |
| Foison I | 2011 to 2021 | no | no | no | no | no | no | no |
| Lotto I | 2014 to 2018 | no | no | no | no | no | no | no |
| Maiwei I | 2016 to 2020 | no | yes | no | no | no | no | no |
| X50 I | 2014 to 2020 | yes | yes | no | no | no | no | no |
| X60 I | 2011 to 2018 | yes | yes | no | no | no | no | no |
| X70 I | 2018 to 2020 | no | yes | no | no | no | no | no |
| X80 I | 2017 to 2020 | no | partly | no | no | no | no | no |
| Xingshun I | 2011 to 2022 | no | no | no | no | no | no | no |
| Xuanlang I | 2017 to 2020 | no | no | no | no | no | no | no |

</details>

<details><summary>Lightyear (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 0 I | 2022 to 2023 | no | no |  | no | no | no | no |

</details>

<details><summary>Ligier (21)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 162 Ambra I | 1995 to 2005 | no | no | no |  |  |  |  |
| Be Up I | 2002 to 2014 | no | no | no | no | no | no | no |
| IXO I | 2010 to 2023 | no | no | no | no | no | no | no |
| JS RC I | 2013 to 2017 | no | no | no | no | no | no | no |
| JS2 I | 1971 to 1975 |  | yes | no |  |  |  |  |
| JS20 I | 2000 to 2005 | no | no | no |  |  |  |  |
| JS28 I | 2004 to 2019 | no | no | no | no | no | no | no |
| JS30 I | 2005 to 2017 | no | no | no | no | no | no | no |
| JS4 I | 1980 to 1987 | no | partly | no |  |  |  |  |
| JS50 I | from 2013 | no | no | no | no | no | no | no |
| JS60 I | from 2020 | no | no | no | no | no | no | no |
| Myli I | from 2023 | no | no | no | no | no | no | no |
| Nova I | 2001 to 2016 | no | no | no | no | no | no | no |
| Optima I | 1987 to 1995 | no | no | no |  |  |  |  |
| Optimax II | 2009 to 2016 | no | no | no | no | no | no | no |
| Prima I | 1993 to 2005 | no | no | no |  |  |  |  |
| X-Too I | 2008 to 2016 | no | no | no | no | no | no | no |
| X-Too Max I | 2006 to 2017 | no | no | no | no | no | no | no |
| X-Too R I | 2008 to 2021 | no | no | no | no | no | no | no |
| X-Too RS I | 2009 to 2016 | no | no | no | no | no | no | no |
| X-Too S I | 2009 to 2017 | no | no | no | no | no | no | no |

</details>

<details><summary>Lincoln (54)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Town Car II | 1990 to 1997 | yes | no | no | yes |  | yes | no |
| Town Car III | 1998 to 2011 | yes | no | no | yes | yes | yes | partly |
| Continental IX | 1995 to 2002 | yes | no | no | no |  | yes | no |
| Continental X | 2017 to 2020 | yes | no | no | yes | yes | yes | yes |
| LS I | 2000 to 2006 | yes | yes | no | no |  | yes | partly |
| Navigator I | 1998 to 2002 | yes | no | no | yes |  | yes | partly |
| Navigator II | 2003 to 2006 | yes | no | no | yes |  | yes | partly |
| Navigator III | 2007 to 2017 | yes | no | no | yes | yes | yes | partly |
| Navigator IV | 2018 to 2024 | yes | no | no | yes | yes | yes | partly |
| MKZ I | 2006 to 2012 | yes | no | no | yes | yes | yes | partly |
| MKZ II | 2013 to 2020 | yes | no | no | yes | yes | yes | yes |
| MKX I | 2007 to 2015 | yes | partly | no | yes | yes | yes | partly |
| Nautilus I | 2019 to 2023 | yes | yes | no | yes | yes | yes | yes |
| Nautilus II | from 2024 | yes | no | no | yes | yes | yes | no |
| Aviator II | from 2020 | yes | no | no | no | yes | yes | partly |
| Corsair I | from 2020 | yes | no | no | no | yes | yes | partly |
| MKC I | 2015 to 2019 | yes | no | no | yes | yes | yes | no |
| MKS I | 2009 to 2016 | yes | yes | no | no | yes | yes | no |
| MKT I | 2010 to 2019 | yes | yes | no | no | yes | yes | no |
| Model K I | 1931 to 1940 |  | no | no |  |  |  |  |
| Zephyr I | 1936 to 1942 |  | yes | no |  |  |  |  |
| H-Series I | 1946 to 1948 |  | partly | no |  |  |  |  |
| EL-Series I | 1949 to 1951 |  | partly | no |  |  |  |  |
| Custom I | 1941 to 1942 |  | no | no |  |  |  |  |
| Cosmopolitan I | 1949 to 1951 |  | no | no |  |  |  |  |
| Cosmopolitan II | 1952 to 1954 |  | no | no |  |  |  |  |
| Capri I | 1952 to 1955 |  | no | no |  |  |  |  |
| Capri II | 1956 to 1957 |  | no | no |  |  |  |  |
| Capri III | 1958 to 1959 |  | no | no |  |  |  |  |
| Premiere I | 1956 to 1957 |  | no | no |  |  |  |  |
| Premiere II | 1958 to 1960 |  | no | no |  |  |  |  |
| Continental I | 1940 to 1948 |  | no | no |  |  |  |  |
| Continental II | 1956 to 1957 |  | no | no |  |  |  |  |
| Continental III | 1958 to 1960 |  | yes | no |  |  |  |  |
| Continental IV | 1961 to 1969 |  | partly | no |  |  |  |  |
| Continental V | 1970 to 1979 |  | yes | no |  |  |  |  |
| Continental VI | 1980 to 1980 |  | partly | no |  |  |  |  |
| Continental VII | 1982 to 1987 | yes | no | no |  |  |  |  |
| Continental VIII | 1988 to 1994 | yes | no | no |  |  |  |  |
| Mark III | 1969 to 1971 |  | no | no |  |  |  |  |
| Mark IV | 1972 to 1976 |  | no | no |  |  |  |  |
| Mark V | 1977 to 1979 |  | no | no |  |  |  |  |
| Mark VI | 1980 to 1983 | no | no | no |  |  |  |  |
| Mark VII | 1984 to 1992 | no | no | no |  |  |  |  |
| Mark VIII | 1993 to 1998 | yes | no | no | no |  | yes | no |
| Versailles I | 1977 to 1980 |  | yes | no |  |  |  |  |
| Town Car I | 1981 to 1989 | yes | no | no |  |  |  |  |
| Aviator I | 2003 to 2005 | yes | no | no | no |  | yes | no |
| Blackwood I | 2002 to 2003 | yes | yes | no | no |  | yes | no |
| Mark LT I | 2006 to 2008 | yes | partly | no | no | yes | yes | no |
| Mark LT (Mexico) II | 2010 to 2014 | no | no | no | no | yes | yes | no |
| MKX II | 2016 to 2018 | yes | no | no | yes | yes | yes | no |
| Navigator V | from 2025 | yes | no | no | yes | yes | yes | no |
| Z (China) I | from 2022 | no | yes | no | no | yes | yes | no |

</details>

<details><summary>Lingxi (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| L I | from 2024 | no | no |  | no | no | no | no |

</details>

<details><summary>Livan (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 7 I | from 2023 | no | no | no | no | no | no | no |

</details>

<details><summary>Lloyd (6)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Arabella I | 1959 to 1963 |  | yes | no |  |  |  |  |
| LP 250 I | 1956 to 1957 |  | no | no |  |  |  |  |
| LP 300 I | 1950 to 1952 |  | no | no |  |  |  |  |
| LP 400 I | 1953 to 1957 |  | no | no |  |  |  |  |
| LP 600 I | 1955 to 1961 |  | no | no |  |  |  |  |
| LT I | 1952 to 1961 |  | no | no |  |  |  |  |

</details>

<details><summary>Lobini (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| H1 I | 2005 to 2013 | no | partly | no | no | no | no | no |

</details>

<details><summary>Local Motors (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Rally Fighter I | 2010 to 2016 | no | no | no | no | no | no | no |

</details>

<details><summary>Lordstown (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Endurance I | 2022 to 2023 | no | no |  | no | no | no | no |

</details>

<details><summary>Lotus (29)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Esprit I | 1976 to 2004 | yes | yes | no | no |  | no | no |
| Elan M100 | 1989 to 1995 | yes | partly | no |  |  |  |  |
| Elise S1 | 1996 to 2001 | yes | yes | no | no |  | no | no |
| Elise S2 | 2001 to 2011 | yes | yes | no | no | no | no | no |
| Elise S3 | 2010 to 2021 | yes | yes | no | no | no | no | no |
| Evora I | 2009 to 2021 | yes | yes | no | no | no | no | no |
| Emira I | from 2021 | yes | yes | no | no | no | no | no |
| Eletre I | from 2022 | yes | yes |  | no | no | no | no |
| Emeya I | from 2024 | yes | yes |  | no | no | no | no |
| Mark VI I | 1952 to 1957 |  | no | no |  |  |  |  |
| Seven I | 1957 to 1973 |  | partly | no |  |  |  |  |
| Eleven I | 1956 to 1958 |  | partly | no |  |  |  |  |
| Elite I | 1957 to 1963 |  | no | no |  |  |  |  |
| Elite II | 1974 to 1982 | no | no | no |  |  |  |  |
| Elan I | 1962 to 1973 |  | no | no |  |  |  |  |
| Elan +2 I | 1967 to 1975 |  | no | no |  |  |  |  |
| Cortina I | 1963 to 1970 |  | no | no |  |  |  |  |
| Europa I | 1966 to 1975 |  | yes | no |  |  |  |  |
| Europa S I | 2006 to 2010 | yes | yes | no | no | no | no | no |
| Eclat I | 1975 to 1982 | no | yes | no |  |  |  |  |
| Excel I | 1982 to 1992 | yes | partly | no |  |  |  |  |
| Carlton I | 1990 to 1992 | no | partly | no |  |  |  |  |
| 340R I | 2000 to 2000 | no | no | no |  |  |  |  |
| Exige S1 | 2000 to 2001 | no | no | no |  |  |  |  |
| Exige S2 | 2004 to 2011 | yes | partly | no | no | no | no | no |
| Exige S3 | 2012 to 2021 | yes | yes | no | no | no | no | no |
| 2-Eleven I | 2007 to 2011 | yes | yes | no | no | no | no | no |
| 3-Eleven I | 2015 to 2019 | no | yes | no | no | no | no | no |
| Evija I | from 2023 | no | partly |  | no | no | no | no |

</details>

<details><summary>LuAZ (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 969 I | 1966 to 2002 | no | yes | no |  |  |  |  |
| 967 I | 1975 to 1989 | no | yes | no |  |  |  |  |

</details>

<details><summary>Lublin (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 3 I to III | 1993 to 2007 | no | no | no | no |  | no | no |

</details>

<details><summary>Lucid (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Air I | from 2021 | yes | yes |  | no | no | no | no |
| Gravity I | from 2024 | yes | yes |  | no | no | no | no |

</details>

<details><summary>Luxeed (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| R7 I | from 2024 | yes | yes | no | no | no | no | no |
| RX I | from 2026 | no | no |  | no | no | no | no |
| S7 I | from 2023 | no | yes |  | no | no | no | no |
| V9 I | from 2026 | no | no | no | no | no | no | no |

</details>

<details><summary>Luxgen (8)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| M7 I | 2009 to 2021 | no | yes | no | no | no | no | no |
| S3 I | 2016 to 2020 | no | yes | no | no | no | no | no |
| S5 I | 2012 to 2020 | no | yes | no | no | no | no | no |
| U5 I | 2017 to 2020 | no | no | no | no | no | no | no |
| U6 I | 2013 to 2026 | no | no | no | no | no | no | no |
| U7 I | 2010 to 2020 | no | no | no | no | no | no | no |
| URX I | from 2019 | no | no | no | no | no | no | no |
| n7 I | from 2023 | no | yes |  | no | no | no | no |

</details>

<details><summary>Lynk & Co (12)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 01 I | from 2017 | yes | yes | no | no | no | no | partly |
| 02 I | 2018 to 2023 | no | partly | no | no | no | no | partly |
| 03 I | from 2018 | no | partly | no | no | no | no | partly |
| 08 I | from 2023 | yes | yes | no | no | no | no | partly |
| 05 I | from 2019 | no | partly | no | no | no | no | no |
| 06 I | from 2020 | no | no | no | no | no | no | no |
| 07 I | from 2024 | no | no | no | no | no | no | no |
| 09 I | from 2021 | no | yes | no | no | no | no | no |
| 10 I | from 2024 | no | no | no | no | no | no | no |
| 10 II | from 2025 | no | no | no | no | no | no | no |
| 900 I | from 2025 | yes | no | no | no | no | no | no |
| Z20 I | from 2024 | yes | yes |  | no | no | no | no |

</details>

<details><summary>M-Hero (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 917 I | from 2023 | no | no | no | no | no | no | no |
| M817 I | from 2025 | no | no | no | no | no | no | no |
| X700 I | from 2026 | no | no | no | no | no | no | no |

</details>

<details><summary>Maextro (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| S800 I | from 2025 | no | no | no | no | no | no | no |
| V800 I | from 2026 | no | no | no | no | no | no | no |

</details>

<details><summary>Mahindra (37)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Thar II | from 2020 | no | no | no | no | no | no | partly |
| XUV700 I | from 2021 | yes | no | no | no | no | no | partly |
| Scorpio-N I | from 2022 | yes | no | no | no | no | no | partly |
| XUV 3XO I | from 2024 | yes | no | no | no | no | no | partly |
| BE 6 I | from 2025 | no | yes |  | no | no | no | partly |
| XEV 9e I | from 2025 | no | no |  | no | no | no | partly |
| CJ3A I | 1949 to 1953 |  | no | no |  |  |  |  |
| CL CL 500 | 1994 to 1996 | no | no | no |  |  |  |  |
| CL CL 550 | 1996 to 2005 | no | no | no |  |  |  |  |
| Major I | 2004 to 2010 | no | no | no | no | no | no | no |
| Armada I | 1993 to 2001 | no | no | no |  |  |  |  |
| Maxx I | 2001 to 2010 | no | partly | no | no | no | no | no |
| Bolero I | from 2000 | no | no | no | no | no | no | no |
| Scorpio I | from 2002 | no | partly | no | no | no | no | no |
| Pikup I | from 2006 | yes | no | no | no | no | no | no |
| Xylo I | 2009 to 2019 | no | partly | no | no | no | no | no |
| Verito I | 2007 to 2019 | no | no | no | no | no | no | no |
| Verito Vibe I | 2013 to 2019 | no | no | no | no | no | no | no |
| REVAi I | 2001 to 2012 | no | no |  | no | no | no | no |
| e2o I | 2013 to 2017 | no | no |  | no | no | no | no |
| XUV500 I | 2011 to 2021 | yes | partly | no | no | no | no | no |
| Quanto I | 2012 to 2020 | no | no | no | no | no | no | no |
| TUV300 I | 2015 to 2020 | no | partly | no | no | no | no | no |
| Bolero Neo I | from 2021 | no | no | no | no | no | no | no |
| KUV100 I | 2016 to 2023 | yes | yes | no | no | no | no | no |
| Alturas G4 I | 2018 to 2022 | no | no | no | no | no | no | no |
| Marazzo I | 2018 to 2024 | no | no | no | no | no | no | no |
| XUV300 I | 2019 to 2024 | no | partly | no | no | no | no | no |
| XUV400 I | 2022 to 2026 | no | no |  | no | no | no | no |
| Thar I | 2010 to 2020 | no | no | no | no | no | no | no |
| Thar Roxx I | from 2024 | no | no | no | no | no | no | no |
| Roxor I | from 2018 | no | no | no | no | no | no | no |
| Genio I | 2011 to 2016 | yes | no | no | no | no | no | no |
| Maxximo I | 2010 to 2015 | no | no | no | no | no | no | no |
| Jeeto I | from 2015 | no | no | no | no | no | no | no |
| XEV 9S I | from 2025 | no | no |  | no | no | no | no |
| XUV 7XO I | from 2026 | no | no | no | no | no | no | no |

</details>

<details><summary>Maico (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 500 I | 1955 to 1958 |  | no | no |  |  |  |  |

</details>

<details><summary>MAN (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| TGE I | from 2017 | yes | yes | no | no | no | no | no |

</details>

<details><summary>Marcos (10)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| GT I | 1964 to 1971 |  | partly | no |  |  |  |  |
| Mantara I | 1992 to 1997 | no | no | no |  |  |  |  |
| Mantaray I | 1997 to 2000 | no | no | no | no |  | no | no |
| Mantis I | 1970 to 1971 |  | no | no |  |  |  |  |
| Mantis II | 1997 to 2000 | no | no | no | no |  | no | no |
| Mantula I | 1983 to 1993 | no | no | no |  |  |  |  |
| Marcasite I | 2002 to 2003 | no | no | no | no |  | no | no |
| Martina I | 1991 to 1993 | no | no | no |  |  |  |  |
| Mini Marcos I | 1965 to 1975 |  | no | no |  |  |  |  |
| TSO I | 2004 to 2007 | no | no | no | no |  | no | no |

</details>

<details><summary>Maserati (31)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Biturbo I | 1981 to 1994 | yes | partly | no |  |  |  |  |
| Ghibli II | 1992 to 1997 | yes | yes | no | no |  | yes | no |
| Quattroporte IV | 1994 to 2001 | yes | yes | no | no |  | yes | no |
| 3200 GT I | 1998 to 2002 | yes | yes | no | no |  | yes | no |
| Coupé I | 2001 to 2007 | yes | yes | no | no |  | yes | no |
| Quattroporte V | 2003 to 2012 | yes | yes | no | no | no | yes | no |
| GranTurismo I | 2007 to 2019 | yes | yes | no | no | no | yes | no |
| Quattroporte VI | 2013 to 2023 | yes | yes | no | no | no | yes | no |
| Ghibli III | 2013 to 2024 | yes | yes | no | partly | no | yes | no |
| Levante I | 2016 to 2024 | yes | yes | no | no | no | yes | no |
| MC20 I | from 2020 | yes | yes | no | no | no | yes | no |
| Grecale I | from 2022 | yes | yes | no | no | no | yes | no |
| GranTurismo II | from 2023 | yes | yes | no | no | no | yes | no |
| A6 I | 1947 to 1956 |  | yes | no |  |  |  |  |
| 3500 GT I | 1957 to 1964 |  | partly | no |  |  |  |  |
| 5000 GT I | 1959 to 1966 |  | partly | no |  |  |  |  |
| Sebring I | 1962 to 1969 |  | yes | no |  |  |  |  |
| Mistral I | 1963 to 1970 |  | yes | no |  |  |  |  |
| Quattroporte I | 1963 to 1969 |  | yes | no |  |  |  |  |
| Mexico I | 1966 to 1972 |  | yes | no |  |  |  |  |
| Ghibli I | 1967 to 1973 |  | yes | no |  |  |  |  |
| Indy I | 1969 to 1975 |  | yes | no |  |  |  |  |
| Bora I | 1971 to 1978 |  | yes | no |  |  |  |  |
| Merak I | 1972 to 1983 | no | yes | no |  |  |  |  |
| Khamsin I | 1974 to 1982 | no | yes | no |  |  |  |  |
| Quattroporte II | 1976 to 1978 |  | yes | no |  |  |  |  |
| Kyalami I | 1976 to 1983 | no | yes | no |  |  |  |  |
| Quattroporte III | 1979 to 1990 | no | yes | no |  |  |  |  |
| Karif I | 1988 to 1991 | no | yes | no |  |  |  |  |
| Shamal I | 1990 to 1996 | yes | yes | no |  |  |  |  |
| MC12 I | 2004 to 2005 | no | yes | no | no |  | yes | no |

</details>

<details><summary>Mastretta (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| MXT I | 2011 to 2014 | no | yes | no | no | no | no | no |

</details>

<details><summary>Matra (5)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Murena I | 1980 to 1984 | no | partly | no |  |  |  |  |
| 530 I | 1967 to 1973 |  | partly | no |  |  |  |  |
| Bagheera I and II | 1973 to 1980 |  | partly | no |  |  |  |  |
| Djet I | 1962 to 1968 |  | partly | no |  |  |  |  |
| Rancho I | 1977 to 1984 | no | yes | no |  |  |  |  |

</details>

<details><summary>Maxus (22)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Deliver 9 I | from 2017 | yes | yes | no | no | no | no | partly |
| eDeliver 3 I | from 2020 | yes | yes |  | no | no | no | partly |
| eDeliver 9 I | from 2021 | yes | yes |  | no | no | no | partly |
| Mifa 9 I | from 2021 | yes | no | no | no | no | no | partly |
| T60 I | from 2017 | yes | no | no | no | no | no | partly |
| T90 EV I | from 2022 | yes | yes |  | no | no | no | partly |
| Deliver 7 I | from 2024 | yes | no | no | no | no | no | no |
| EV80 I | 2017 to 2020 | yes | no |  | no | no | no | no |
| V80 I | 2011 to 2022 | yes | no | no | no | no | no | no |
| D90 I | from 2017 | yes | partly | no | no | no | no | no |
| Terron 9 I | from 2024 | yes | no | no | no | no | no | no |
| Euniq 5 I | 2020 to 2023 | yes | no |  | no | no | no | no |
| eUniq 6 I | 2020 to 2023 | yes | no | no | no | no | no | no |
| D60 I | 2019 to 2024 | no | no | no | no | no | no | no |
| Dana V1 I | from 2024 | yes | no | no | no | no | no | no |
| G10 I | from 2014 | yes | partly | no | no | no | no | no |
| G20 I | 2019 to 2025 | no | partly | no | no | no | no | no |
| G50 I | from 2019 | no | partly | no | no | no | no | no |
| G70 I | from 2023 | no | yes | no | no | no | no | no |
| G90 I | from 2022 | yes | no | no | no | no | no | no |
| T90 I | from 2021 | no | no | no | no | no | no | no |
| V70 I | from 2023 | no | no | no | no | no | no | no |

</details>

<details><summary>Maybach (8)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 57/62 W240 | 2002 to 2012 | yes | no | no | no | yes | yes | no |
| W 6 W 6 | 1931 to 1935 |  | no | no |  |  |  |  |
| Zeppelin DS 7 DS 7 | 1930 to 1934 |  | partly | no |  |  |  |  |
| Zeppelin DS 8 DS 8 | 1930 to 1939 |  | partly | no |  |  |  |  |
| DSH DSH | 1934 to 1937 |  | no | no |  |  |  |  |
| SW 35 SW | 1935 to 1936 |  | no | no |  |  |  |  |
| SW 38 SW | 1936 to 1939 |  | no | no |  |  |  |  |
| SW 42 SW | 1939 to 1941 |  | no | no |  |  |  |  |

</details>

<details><summary>Mazda (174)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 323 BD | 1980 to 1985 | yes | no | no |  |  |  |  |
| 323 BF | 1985 to 1989 | yes | no | no |  |  |  |  |
| 323 BG | 1989 to 1994 | yes | no | no |  |  |  |  |
| 323 BA | 1994 to 1998 | yes | no | no | no |  | yes | no |
| 323 BJ | 1998 to 2003 | yes | partly | no | no |  | yes | no |
| 3 BK | 2003 to 2009 | yes | no | no | partly | yes | yes | yes |
| 3 BL | 2009 to 2013 | yes | yes | no | yes | yes | yes | yes |
| 3 BM | 2013 to 2018 | yes | yes | no | yes | yes | yes | yes |
| 3 BP | from 2019 | yes | yes | no | yes | yes | yes | yes |
| 626 GC | 1982 to 1987 | yes | no | no |  |  |  |  |
| 626 GD | 1987 to 1992 | yes | no | no |  |  |  |  |
| 626 GE | 1991 to 1997 | yes | no | no | no |  | yes | no |
| 626 GF | 1997 to 2002 | yes | partly | no | no |  | yes | no |
| 6 GG | 2002 to 2008 | yes | partly | no | partly | yes | yes | partly |
| 6 GH | 2007 to 2013 | yes | partly | no | yes | yes | yes | partly |
| 6 GJ | 2012 to 2024 | yes | yes | no | yes | yes | yes | partly |
| 6e I | from 2025 | yes | yes |  | no | yes | yes | partly |
| 121 DB | 1991 to 1996 | yes | no | no |  |  |  |  |
| 121 Fiesta | 1996 to 2003 | yes | partly | no | no |  | yes | no |
| Demio DW | 1998 to 2003 | yes | yes | no | no |  | yes | no |
| 2 DY | 2003 to 2007 | yes | no | no | yes |  | yes | partly |
| 2 DE | 2007 to 2014 | yes | yes | no | yes | yes | yes | partly |
| 2 DJ | from 2014 | yes | yes | no | yes | yes | yes | partly |
| 2 Hybrid XP210 | from 2022 | yes | yes | no | no | yes | yes | partly |
| MX-5 NA | 1989 to 1998 | yes | no | no | yes |  | yes | no |
| MX-5 NB | 1998 to 2005 | yes | yes | no | yes |  | yes | no |
| MX-5 NC | 2005 to 2015 | yes | yes | no | yes | yes | yes | partly |
| MX-5 ND | from 2015 | yes | yes | no | yes | yes | yes | partly |
| RX-7 SA22C | 1978 to 1985 | yes | no | no |  |  |  |  |
| RX-7 FC | 1985 to 1992 | yes | no | no |  |  |  |  |
| RX-7 FD | 1992 to 2002 | yes | no | no | no |  | yes | no |
| RX-8 SE3P | 2003 to 2012 | yes | yes | no | no | yes | yes | partly |
| MX-3 EC | 1991 to 1998 | yes | yes | no | no |  | yes | no |
| MX-6 GE | 1991 to 1997 | yes | partly | no | no |  | yes | no |
| Xedos 6 CA | 1992 to 1999 | yes | partly | no | no |  | yes | no |
| Xedos 9 TA | 1993 to 2002 | yes | yes | no | no |  | yes | no |
| Premacy CP | 1999 to 2005 | yes | partly | no | no |  | yes | no |
| 5 CR | 2005 to 2010 | yes | no | no | yes | yes | yes | partly |
| 5 CW | 2010 to 2015 | yes | yes | no | yes | yes | yes | partly |
| CX-7 ER | 2006 to 2012 | yes | yes | no | partly | yes | yes | partly |
| CX-5 KE | 2012 to 2017 | yes | yes | no | partly | yes | yes | yes |
| CX-5 KF | 2017 to 2026 | yes | yes | no | yes | yes | yes | yes |
| CX-5 III | from 2026 | yes | no | no | yes | yes | yes | no |
| CX-3 DK | 2015 to 2022 | yes | yes | no | yes | yes | yes | partly |
| CX-30 DM | from 2019 | yes | yes | no | partly | yes | yes | partly |
| CX-60 KH | from 2022 | yes | yes | no | yes | yes | yes | partly |
| CX-80 KL | from 2024 | yes | yes | no | no | yes | yes | partly |
| MX-30 DR | from 2020 | yes | yes | no | yes | yes | yes | partly |
| BT-50 UN | 2006 to 2011 | yes | no | no | yes | yes | yes | no |
| BT-50 UP | 2011 to 2020 | yes | no | no | yes | yes | yes | no |
| BT-50 TF | from 2020 | yes | no | no | yes | yes | yes | no |
| B-Serie UF | 1985 to 1998 | yes | no | no |  |  |  |  |
| CX-6e I | from 2026 | yes | yes | no | no | yes | yes | no |
| Tribute I | 2000 to 2006 | yes | partly | no | yes |  | yes | partly |
| Tribute II | 2007 to 2011 | yes | no | no | yes | yes | yes | partly |
| CX-9 TB | 2006 to 2015 | yes | no | no | yes | yes | yes | partly |
| CX-9 TC | 2016 to 2023 | yes | no | no | yes | yes | yes | partly |
| CX-50 I | from 2022 | yes | yes | no | partly | yes | yes | partly |
| CX-90 I | from 2023 | yes | no | no | yes | yes | yes | partly |
| Protegé BJ | 1999 to 2003 | yes | no | no | no |  | yes | partly |
| Millenia TA | 1995 to 2002 | yes | yes | no | no |  | yes | partly |
| CX-70 I | from 2025 | yes | no | no | yes | yes | yes | no |
| B-Serie UN | 1998 to 2006 | yes | no | no | yes |  | yes | no |
| Rotary Pickup PA136 | 1974 to 1977 |  | no | no |  |  |  |  |
| GLC FA | 1977 to 1980 |  | no | no |  |  |  |  |
| GLC BD | 1981 to 1985 | no | no | no |  |  |  |  |
| B-Serie (USA) II | 1994 to 1997 | yes | no | no | no |  | yes | no |
| B-Serie (USA) III | 1998 to 2010 | yes | no | no | no | yes | yes | no |
| Navajo UN46 | 1991 to 1994 | no | no | no |  |  |  |  |
| K360 I | 1959 to 1969 |  | partly | no |  |  |  |  |
| R360 I | 1960 to 1969 |  | yes | no |  |  |  |  |
| B360 I | 1961 to 1968 |  | yes | no |  |  |  |  |
| Porter I | 1968 to 1976 |  | no | no |  |  |  |  |
| Porter Cab KECA53 | 1969 to 1976 |  | no | no |  |  |  |  |
| Porter Cab PC4D | 1977 to 1989 | no | no | no |  |  |  |  |
| Carol KPDA | 1962 to 1970 |  | no | no |  |  |  |  |
| Chantez I | 1972 to 1976 |  | yes | no |  |  |  |  |
| Carol HB12/22/23 | 1998 to 2004 | no | no | no | no |  | yes | no |
| Carol HB24 | 2004 to 2009 | no | no | no | no | yes | yes | no |
| Carol HB25/35 | 2009 to 2014 | no | no | no | no | yes | yes | no |
| Carol HB36 | 2014 to 2021 | no | no | no | no | yes | yes | no |
| Carol HB37/97 | from 2021 | no | no | no | no | yes | yes | no |
| Scrum DG63 | 1999 to 2013 | no | no | no | no | yes | yes | no |
| Scrum DG16/DG17 | from 2013 | no | no | no | no | yes | yes | no |
| AZ-Wagon II | 1998 to 2003 | no | no | no | no |  | yes | no |
| AZ-Wagon III | 2003 to 2008 | no | no | no | no | yes | yes | no |
| AZ-Wagon IV | 2008 to 2012 | no | no | no | no | yes | yes | no |
| Flair I | 2012 to 2017 | no | no | no | no | yes | yes | no |
| Flair II | from 2017 | no | no | no | no | yes | yes | no |
| Flair Wagon I | 2012 to 2013 | no | no | no | no | yes | yes | no |
| Flair Wagon II | 2013 to 2018 | no | no | no | no | yes | yes | no |
| Flair Wagon III | 2017 to 2023 | no | no | no | no | yes | yes | no |
| Flair Wagon IV | from 2023 | no | no | no | no | yes | yes | no |
| Flair Crossover MS31/41 | 2014 to 2019 | no | no | no | no | yes | yes | no |
| Flair Crossover MS52/92 | from 2020 | no | no | no | no | yes | yes | no |
| AZ-Offroad I | 1998 to 2014 | no | yes | no | no | yes | yes | no |
| Laputa I | 1999 to 2006 | no | no | no | no |  | yes | no |
| Spiano I | 2002 to 2008 | no | partly | no | no | yes | yes | no |
| Familia I | 1963 to 1968 |  | no | no |  |  |  |  |
| Familia FA2 | 1967 to 1973 |  | no | no |  |  |  |  |
| Familia FA3 | 1973 to 1977 |  | no | no |  |  |  |  |
| Familia Pickup (Thailand) FA2 | 1967 to 1999 | no | no | no |  |  |  |  |
| 323 FA | 1977 to 1980 |  | no | no |  |  |  |  |
| 323 Estate FA | 1978 to 1986 | no | no | no |  |  |  |  |
| 323 (Indonesia) FA | 1990 to 1997 | no | no | no |  |  |  |  |
| 323 (Colombia) BF | 1986 to 2004 | no | no | no |  |  |  |  |
| 323 (South Africa) BF | 1986 to 2003 | no | no | no |  |  |  |  |
| Allegro (Colombia) BA | 1995 to 1999 | no | no | no |  |  |  |  |
| Allegro (Colombia) BJ | 1998 to 2008 | no | no | no | no | yes | yes | no |
| Étude BF | 1987 to 1989 | no | no | no |  |  |  |  |
| Lantis CB | 1993 to 1998 | no | no | no |  |  |  |  |
| Familia Van Y10 | 1994 to 1999 | no | no | no |  |  |  |  |
| Familia Van Y11 | 1999 to 2008 | no | no | no | no | yes | yes | no |
| Familia Van Y12 | 2007 to 2018 | no | no | no | no | yes | yes | no |
| Familia Van XP160 | from 2018 | no | no | no | no | yes | yes | no |
| Grand Familia I | 1971 to 1978 |  | yes | no |  |  |  |  |
| RX-3 S102A/S124A | 1971 to 1978 |  | partly | no |  |  |  |  |
| 616 I | 1970 to 1978 |  | yes | no |  |  |  |  |
| RX-2 S122A | 1970 to 1978 |  | no | no |  |  |  |  |
| 626 CB | 1978 to 1982 | no | no | no |  |  |  |  |
| 626 (South Africa) GC | 1983 to 1993 | no | no | no |  |  |  |  |
| 626 (Colombia) GF | 1997 to 2006 | no | no | no | no |  | yes | no |
| Capella CG | 1994 to 1997 | no | no | no |  |  |  |  |
| Capella Wagon GV | 1988 to 1999 | no | no | no |  |  |  |  |
| Persona MA | 1988 to 1992 | no | yes | no |  |  |  |  |
| MX-6 GD | 1987 to 1992 | yes | no | no |  |  |  |  |
| Luce SU/SV | 1966 to 1973 |  | no | no |  |  |  |  |
| 929 LA2/LA3 | 1972 to 1979 |  | no | no |  |  |  |  |
| RX-4 LA2 | 1972 to 1979 |  | no | no |  |  |  |  |
| 929 LA4 | 1977 to 1981 | no | no | no |  |  |  |  |
| 929 Estate LA4 | 1979 to 1988 | no | no | no |  |  |  |  |
| Cosmo L10 | 1967 to 1972 |  | no | no |  |  |  |  |
| Cosmo CD | 1975 to 1981 | no | no | no |  |  |  |  |
| Cosmo HB | 1981 to 1989 | no | no | no |  |  |  |  |
| Roadpacer I | 1975 to 1977 |  | no | no |  |  |  |  |
| 121 DA | 1987 to 1991 | yes | no | no |  |  |  |  |
| Verisa DC | 2004 to 2015 | no | yes | no | no | yes | yes | no |
| Proceed Levante I | 1995 to 1997 | no | no | no |  |  |  |  |
| Proceed Levante II | 1997 to 2000 | no | no | no | no |  | yes | no |
| Proceed Marvie UV | 1991 to 1999 | no | partly | no |  |  |  |  |
| B-Serie BUA61 | 1961 to 1965 |  | no | no |  |  |  |  |
| B-Serie BUD61 | 1965 to 1977 |  | no | no |  |  |  |  |
| B-Serie PE/UC/UD | 1977 to 1985 | no | no | no |  |  |  |  |
| Bongo I | 1966 to 1975 |  | no | no |  |  |  |  |
| Bongo BA2 | 1977 to 1983 | no | no | no |  |  |  |  |
| Bongo SS/SE | 1983 to 1999 | yes | no | no |  |  |  |  |
| Bongo SK/SL | 1999 to 2020 | yes | no | no | no | yes | yes | no |
| Bongo S403 | from 2020 | no | no | no | no | yes | yes | no |
| Bongo Brawny SR/SD | 1983 to 1999 | yes | no | no |  |  |  |  |
| Bongo Brawny SK | 1999 to 2010 | yes | no | no | no | yes | yes | no |
| Bongo Brawny H200 | from 2019 | no | no | no | no | yes | yes | no |
| Light Bus A/C | 1965 to 1972 |  | no | no |  |  |  |  |
| Parkway AE/VE | 1972 to 1982 | no | no | no |  |  |  |  |
| Parkway WVL | 1982 to 1997 | yes | no | no |  |  |  |  |
| Pathfinder XV-1 I | 1970 to 1972 |  | no | no |  |  |  |  |
| Rustler I | 1983 to 1990 | no | no | no |  |  |  |  |
| Rustler II | 1990 to 2001 | no | no | no |  |  |  |  |
| CX-4 I | 2016 to 2025 | no | yes | no | no | yes | yes | no |
| CX-30 EV (China) DM | 2021 to 2023 | yes | no |  | no | yes | yes | no |
| 3 (China) BK | 2006 to 2013 | no | no | no | no | yes | yes | no |
| 3 (Colombia) BK | 2004 to 2014 | no | no | no | no | yes | yes | no |
| 6 (China) GG | 2003 to 2016 | no | no | no | no | yes | yes | no |
| 6 (China) GH | 2009 to 2016 | no | no | no | no | yes | yes | no |
| 8 LY | 2006 to 2016 | yes | no | no | no | yes | yes | no |
| 929 HB | 1981 to 1986 | yes | no | no |  |  |  |  |
| 929 HC | 1986 to 1991 | yes | no | no |  |  |  |  |
| 929 HD | 1991 to 1996 | yes | no | no |  |  |  |  |
| 929 HE | 1995 to 1999 | no | no | no |  |  |  |  |
| Biante CC | 2008 to 2018 | yes | yes | no | no | yes | yes | no |
| Bongo Friendee SG | 1995 to 2005 | no | partly | no |  |  |  |  |
| CX-8 KG | from 2017 | yes | partly | no | no | yes | yes | no |
| MPV LV | 1988 to 1999 | yes | no | no | no |  | yes | no |
| MPV LW | 1999 to 2006 | yes | partly | no | no |  | yes | no |
| VX-1 ZE | 2013 to 2017 | no | yes | no | no | yes | yes | no |

</details>

<details><summary>McLaren (13)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| F1 I | 1992 to 1998 | no | yes | no | no |  | no | no |
| MP4-12C I | 2011 to 2014 | yes | yes | no | no | no | no | no |
| P1 I | 2013 to 2015 | no | yes | no | no | no | no | no |
| 650S I | 2014 to 2017 | yes | yes | no | no | no | no | no |
| 570S I | 2015 to 2021 | yes | partly | no | no | no | no | no |
| 720S I | 2017 to 2023 | yes | partly | no | no | no | no | no |
| GT I | from 2019 | yes | partly | no | no | no | no | no |
| Artura I | from 2021 | yes | partly | no | no | no | no | no |
| 750S I | from 2023 | yes | no | no | no | no | no | no |
| Senna I | 2018 to 2019 | yes | yes | no | no | no | no | no |
| Speedtail I | 2020 to 2020 | no | partly | no | no | no | no | no |
| Elva I | 2020 to 2020 | no | partly | no | no | no | no | no |
| W1 I | from 2026 | no | no | no | no | no | no | no |

</details>

<details><summary>Mega (9)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Monte Carlo I | 1996 to 1999 | no | no | no | no |  | no | no |
| Multitruck I | 2005 to 2016 | no | no | no | no | no | no | no |
| Tjaffer I | 1994 to 1997 | no | no | no |  |  |  |  |
| Track I | 1992 to 2000 | no | no | no |  |  |  |  |
| Typ H I | 2003 to 2005 | no | no | no |  |  |  |  |
| Typ N I | 2006 to 2015 | no | no | no | no | no | no | no |
| e-City I | from 2007 | no | no |  | no | no | no | no |
| e-Scouty I | from 2023 | no | no |  | no | no | no | no |
| e-Worker I | 2012 to 2019 | no | no |  | no | no | no | no |

</details>

<details><summary>Mekong (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Star I | 1992 to 1997 | no | no | no | no |  | no | no |

</details>

<details><summary>Melex (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| N.Car I | from 2016 | no | yes |  | no | no | no | no |
| N.Classic I | from 2021 | no | no |  | no | no | no | no |

</details>

<details><summary>Melkus (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| RS 1000 I | 1969 to 1979 |  | yes | no |  |  |  |  |
| RS 2000 I | 2009 to 2012 | no | no | no | no | no | no | no |

</details>

<details><summary>Mercedes-Benz (159)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| W123 W123 | 1976 to 1986 | yes | partly | no |  |  |  |  |
| S-Klasse W126 | 1979 to 1991 | yes | no | no |  |  |  |  |
| 190 W201 | 1982 to 1993 | yes | partly | no |  |  |  |  |
| E-Klasse W124 | 1984 to 1997 | yes | partly | no |  |  |  |  |
| SL R107 | 1971 to 1989 | yes | partly | no |  |  |  |  |
| SL R129 | 1989 to 2001 | yes | yes | no |  |  |  |  |
| G-Klasse W460 | 1979 to 1991 | yes | no | no |  |  |  |  |
| G-Klasse W463 | 1990 to 2018 | yes | yes | no | yes | yes | yes | no |
| G-Klasse W463 (2018) | from 2018 | yes | yes | no | yes | yes | yes | partly |
| C-Klasse W202 | 1993 to 2000 | yes | partly | no |  |  |  |  |
| C-Klasse W203 | 2000 to 2007 | yes | yes | yes | yes |  | yes | yes |
| C-Klasse W204 | 2007 to 2014 | yes | yes | yes | yes | yes | yes | yes |
| C-Klasse W205 | 2014 to 2021 | yes | yes | yes | yes | yes | yes | yes |
| C-Klasse W206 | from 2021 | yes | yes | no | yes | yes | yes | yes |
| E-Klasse W210 | 1995 to 2003 | yes | partly | no | yes |  | yes | no |
| E-Klasse W211 | 2002 to 2009 | yes | partly | no | yes | yes | yes | yes |
| E-Klasse W212 | 2009 to 2016 | yes | yes | yes | yes | yes | yes | yes |
| E-Klasse W213 | 2016 to 2023 | yes | yes | no | yes | yes | yes | yes |
| E-Klasse W214 | from 2023 | yes | yes | no | partly | yes | yes | partly |
| S-Klasse W140 | 1991 to 1998 | yes | partly | no |  |  |  |  |
| S-Klasse W220 | 1998 to 2005 | yes | partly | no | yes |  | yes | no |
| S-Klasse W221 | 2005 to 2013 | yes | partly | no | yes | yes | yes | partly |
| S-Klasse W222 | 2013 to 2020 | yes | yes | no | yes | yes | yes | partly |
| S-Klasse W223 | from 2020 | yes | yes | no | yes | yes | yes | partly |
| CL C215 | 1999 to 2006 | yes | yes | no | no |  | yes | no |
| CL C216 | 2006 to 2014 | yes | yes | no | partly | yes | yes | partly |
| CLK C208 | 1997 to 2003 | yes | partly | no | yes |  | yes | no |
| CLK C209 | 2002 to 2010 | yes | partly | no | yes | yes | yes | partly |
| CLC CL203 | 2008 to 2011 | yes | partly | yes | yes | yes | yes | yes |
| CLS C219 | 2004 to 2010 | yes | yes | no | no | yes | yes | partly |
| CLS C218 | 2011 to 2018 | yes | yes | no | no | yes | yes | partly |
| CLS C257 | 2018 to 2023 | yes | yes | no | no | yes | yes | partly |
| A-Klasse W168 | 1997 to 2004 | yes | partly | no | yes |  | yes | no |
| A-Klasse W169 | 2004 to 2012 | yes | yes | no | yes | yes | yes | yes |
| A-Klasse W176 | 2012 to 2018 | yes | partly | yes | yes | yes | yes | yes |
| A-Klasse W177 | from 2018 | yes | yes | no | yes | yes | yes | yes |
| B-Klasse W245 | 2005 to 2011 | yes | yes | no | yes | yes | yes | yes |
| B-Klasse W246 | 2011 to 2018 | yes | yes | no | yes | yes | yes | yes |
| B-Klasse W247 | from 2018 | yes | yes | no | yes | yes | yes | yes |
| CLA C117 | 2013 to 2019 | yes | yes | no | yes | yes | yes | partly |
| CLA C118 | from 2019 | yes | yes | no | yes | yes | yes | partly |
| CLA C178 | from 2025 | yes | no | no | yes | yes | yes | partly |
| GLA X156 | 2013 to 2020 | yes | yes | no | partly | yes | yes | partly |
| GLA H247 | from 2020 | yes | yes | no | yes | yes | yes | partly |
| GLB X247 | 2019 to 2026 | yes | yes | no | yes | yes | yes | partly |
| GLB II | from 2026 | yes | no | no | yes | yes | yes | no |
| M-Klasse W163 | 1997 to 2005 | yes | partly | no | yes |  | yes | no |
| M-Klasse W164 | 2005 to 2011 | yes | yes | no | yes | yes | yes | partly |
| M-Klasse W166 | 2011 to 2019 | yes | yes | no | partly | yes | yes | partly |
| GLE V167 | from 2019 | yes | yes | no | yes | yes | yes | partly |
| GL X164 | 2006 to 2012 | yes | partly | no | no | yes | yes | partly |
| GL X166 | 2012 to 2019 | yes | partly | no | no | yes | yes | partly |
| GLS X167 | from 2019 | yes | yes | no | no | yes | yes | partly |
| GLK X204 | 2008 to 2015 | yes | yes | no | yes | yes | yes | partly |
| GLC X253 | 2015 to 2022 | yes | yes | no | yes | yes | yes | partly |
| GLC X254 | from 2022 | yes | yes | no | yes | yes | yes | partly |
| SLK R170 | 1996 to 2004 | yes | yes | no | yes |  | yes | no |
| SLK R171 | 2004 to 2011 | yes | partly | no | yes | yes | yes | partly |
| SLK R172 | 2011 to 2020 | yes | yes | no | partly | yes | yes | partly |
| SL R230 | 2001 to 2012 | yes | yes | no | partly | yes | yes | no |
| SL R231 | 2012 to 2020 | yes | partly | no | yes | yes | yes | partly |
| SL R232 | from 2021 | yes | yes | no | yes | yes | yes | partly |
| SLR C199 | 2003 to 2009 | yes | yes | no | no | yes | yes | no |
| SLS AMG C197 | 2010 to 2014 | yes | yes | no | no | yes | yes | partly |
| AMG GT C190 | 2014 to 2021 | yes | yes | no | no | yes | yes | partly |
| AMG GT C192 | from 2023 | yes | yes | no | no | yes | yes | partly |
| R-Klasse W251 | 2005 to 2013 | yes | partly | no | no | yes | yes | partly |
| Vaneo W414 | 2002 to 2005 | yes | yes | no | no |  | yes | no |
| Vito W638 | 1996 to 2003 | yes | yes | no | partly |  | yes | no |
| Vito W639 | 2003 to 2014 | yes | yes | no | yes | yes | yes | yes |
| V-Klasse W447 | from 2014 | yes | yes | no | partly | yes | yes | partly |
| Sprinter W901 | 1995 to 2006 | yes | no | no | no |  | yes | no |
| Sprinter W906 | 2006 to 2018 | yes | yes | no | no | yes | yes | yes |
| Sprinter W907 | from 2018 | yes | yes | no | no | yes | yes | yes |
| Citan W415 | 2012 to 2021 | yes | yes | no | no | yes | yes | partly |
| Citan W420 | from 2021 | yes | yes | no | no | yes | yes | partly |
| X-Klasse 470 | 2017 to 2020 | yes | yes | no | no | yes | yes | partly |
| EQC N293 | 2019 to 2024 | yes | yes |  | no | yes | yes | partly |
| EQA H243 | from 2021 | yes | yes |  | yes | yes | yes | partly |
| EQB X243 | from 2021 | yes | yes |  | partly | yes | yes | partly |
| EQE V295 | from 2022 | yes | yes |  | no | yes | yes | partly |
| EQS V297 | from 2021 | yes | yes |  | no | yes | yes | partly |
| CLE C236 | from 2023 | yes | yes | no | no | yes | yes | no |
| C-Klasse Electric I | from 2026 | no | no |  | no | yes | yes | no |
| GLC Electric I | from 2026 | yes | no |  | no | yes | yes | no |
| 130 W23 | 1934 to 1936 |  | yes | no |  |  |  |  |
| 150 W30 | 1934 to 1936 |  | no | no |  |  |  |  |
| 170 W15 | 1931 to 1936 |  | partly | no |  |  |  |  |
| 170 H W28 | 1936 to 1939 |  | yes | no |  |  |  |  |
| 170 V W136 | 1935 to 1955 |  | partly | no |  |  |  |  |
| 170 S W191 | 1952 to 1955 |  | no | no |  |  |  |  |
| 200 W21 | 1933 to 1936 |  | partly | no |  |  |  |  |
| 230 W143 | 1937 to 1941 |  | no | no |  |  |  |  |
| 230 W153 | 1938 to 1943 |  | partly | no |  |  |  |  |
| 260 D W138 | 1935 to 1940 |  | partly | no |  |  |  |  |
| 290 W18 | 1933 to 1937 |  | partly | no |  |  |  |  |
| 320 W142 | 1937 to 1942 |  | no | no |  |  |  |  |
| 380 W22 | 1933 to 1934 |  | yes | no |  |  |  |  |
| 500 K W29 | 1934 to 1936 |  | partly | no |  |  |  |  |
| 540 K W29 | 1936 to 1940 |  | partly | no |  |  |  |  |
| 770 W07 | 1930 to 1938 |  | yes | no |  |  |  |  |
| 770 W150 | 1938 to 1944 |  | partly | no |  |  |  |  |
| G4 W31 | 1934 to 1939 |  | partly | no |  |  |  |  |
| W120/W121 W120/W121 | 1953 to 1962 |  | no | no |  |  |  |  |
| 190 SL W121 B II | 1955 to 1963 |  | yes | no |  |  |  |  |
| 219 W105 | 1956 to 1959 |  | yes | no |  |  |  |  |
| 220 W187 | 1951 to 1955 |  | yes | no |  |  |  |  |
| 220 S W180 | 1954 to 1959 |  | no | no |  |  |  |  |
| 220 SE W128 | 1958 to 1960 |  | no | no |  |  |  |  |
| 300 W186 | 1951 to 1957 |  | no | no |  |  |  |  |
| 300 d W189 | 1957 to 1962 |  | yes | no |  |  |  |  |
| 300 S W188 | 1952 to 1958 |  | partly | no |  |  |  |  |
| 300 SL W198 | 1954 to 1963 |  | partly | no |  |  |  |  |
| W110 W110 | 1961 to 1968 |  | partly | no |  |  |  |  |
| W111 W111 | 1959 to 1971 |  | yes | no |  |  |  |  |
| W112 W112 | 1961 to 1967 |  | partly | no |  |  |  |  |
| SL W113 | 1963 to 1971 |  | partly | no |  |  |  |  |
| 600 W100 | 1964 to 1981 | no | partly | no |  |  |  |  |
| S-Klasse W108/W109 | 1965 to 1972 |  | no | no |  |  |  |  |
| W114/W115 W114/W115 | 1968 to 1976 |  | no | no |  |  |  |  |
| S-Klasse W116 | 1972 to 1980 |  | yes | no |  |  |  |  |
| SLC C107 | 1971 to 1981 | no | partly | no |  |  |  |  |
| CLK GTR C297 | 1998 to 1999 | no | yes | no |  |  |  |  |
| AMG GT 4-Door X290 | 2018 to 2025 | yes | no | no | no | yes | yes | no |
| AMG GT 4-Door C590 | from 2026 | no | no |  | no | yes | yes | no |
| AMG GT SUV X591 | from 2026 | no | no |  | no | yes | yes | no |
| AMG One C298 | 2022 to 2025 | no | partly | no | no | yes | yes | no |
| AMG PureSpeed R232 | from 2024 | no | partly | no | no | yes | yes | no |
| GLA H244/H248 | from 2026 | no | no | no | yes | yes | yes | no |
| VLE W449 | from 2026 | no | no |  | no | yes | yes | no |
| L 319 L 319 | 1955 to 1968 |  | no | no |  |  |  |  |
| Harburger Transporter L 206/L 306 | 1970 to 1977 |  | no | no |  |  |  |  |
| T2 T2 (1967) | 1967 to 1986 | no | no | no |  |  |  |  |
| T2 T2N | 1986 to 1996 | yes | no | no |  |  |  |  |
| Vario T2 Vario | 1996 to 2013 | yes | no | no | no | yes | yes | no |
| T1 T1 | 1977 to 1995 | yes | no | no |  |  |  |  |
| N 1000/N 1300 N 1000 | 1975 to 1980 |  | no | no |  |  |  |  |
| MB 100 MB 90 to MB 180 | 1981 to 1987 | no | no | no |  |  |  |  |
| MB 100 W631 | 1987 to 1996 | yes | no | no |  |  |  |  |
| G-Klasse W461 | 1991 to 2022 | yes | no | no | yes | yes | yes | no |
| A-Klasse L (China) Z177 | from 2019 | no | no | no | no | yes | yes | no |
| C-Klasse L (China) V205 | 2014 to 2021 | no | no | no | no | yes | yes | no |
| C-Klasse L (China) V206 | from 2021 | no | no | no | no | yes | yes | no |
| C-Klasse Electric L (China) I | from 2026 | no | no |  | no | yes | yes | no |
| CLA L (China) C178 | from 2025 | no | no |  | no | yes | yes | no |
| E-Klasse L (China) V212 | 2010 to 2016 | no | no | no | no | yes | yes | no |
| E-Klasse L (China) V213 | 2016 to 2023 | no | no | no | no | yes | yes | no |
| E-Klasse L (China) V214 | from 2023 | no | no | no | no | yes | yes | no |
| GLC L (China) V253 | 2018 to 2022 | no | no | no | no | yes | yes | no |
| GLC L (China) V254 | from 2022 | no | no | no | no | yes | yes | no |
| GLC L Electric (China) I | from 2026 | no | no |  | no | yes | yes | no |
| GLE L (China) V167 | from 2026 | no | partly | no | no | yes | yes | no |
| R-Klasse (China) V251 | 2014 to 2017 | no | no | no | no | yes | yes | no |
| 200/230 E lang (China) W123/V123 | 1987 to 1989 | no | no | no |  |  |  |  |
| S-Klasse (South Africa) W126 | 1980 to 1993 | no | no | no |  |  |  |  |
| A-Klasse (Brazil) W168 | 1999 to 2005 | no | partly | no | no |  | yes | no |
| Sprinter Classic (Russia) T1N | 2013 to 2020 | no | no | no | no | yes | yes | no |
| Sprinter (Argentina) W906 | from 2012 | yes | no | no | no | yes | yes | no |
| MB 100/MB 140 (Asia) 661 | 1995 to 2003 | yes | no | no |  |  |  |  |

</details>

<details><summary>Mercury (82)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Grand Marquis III | 1992 to 1997 | yes | no | no | no |  | yes | no |
| Grand Marquis IV | 1998 to 2011 | yes | no | no | no | yes | yes | partly |
| Sable III | 1996 to 1999 | yes | no | no | no |  | yes | partly |
| Sable IV | 2000 to 2005 | yes | no | no | no |  | yes | partly |
| Mountaineer I | 1997 to 2001 | yes | no | no | no |  | yes | partly |
| Mountaineer II | 2002 to 2010 | yes | no | no | no | yes | yes | partly |
| Milan I | 2006 to 2011 | yes | partly | no | no | yes | yes | partly |
| Mariner I | 2005 to 2011 | yes | no | no | no | yes | yes | partly |
| Villager I | 1993 to 2002 | yes | no | no | no |  | yes | no |
| Cougar VIII | 1999 to 2002 | yes | no | no | no |  | yes | partly |
| Montego III | 2005 to 2007 | yes | no | no | no |  | yes | no |
| Monterey Van | 2004 to 2007 | yes | no | no | no |  | yes | no |
| Eight I | 1939 to 1940 |  | no | no |  |  |  |  |
| Eight II | 1941 to 1948 |  | no | no |  |  |  |  |
| Eight III | 1949 to 1951 |  | no | no |  |  |  |  |
| Custom I | 1952 to 1956 |  | no | no |  |  |  |  |
| Medalist I | 1956 to 1958 |  | no | no |  |  |  |  |
| Montclair I | 1955 to 1960 |  | no | no |  |  |  |  |
| Montclair II | 1964 to 1968 |  | no | no |  |  |  |  |
| Monterey I | 1952 to 1954 |  | no | no |  |  |  |  |
| Monterey II | 1955 to 1956 |  | no | no |  |  |  |  |
| Monterey III | 1957 to 1958 |  | no | no |  |  |  |  |
| Monterey IV | 1959 to 1960 |  | no | no |  |  |  |  |
| Monterey V | 1961 to 1964 |  | no | no |  |  |  |  |
| Monterey VI | 1965 to 1968 |  | no | no |  |  |  |  |
| Monterey VII | 1969 to 1974 |  | no | no |  |  |  |  |
| Colony Park I | 1957 to 1958 |  | no | no |  |  |  |  |
| Colony Park II | 1959 to 1960 |  | no | no |  |  |  |  |
| Colony Park III | 1961 to 1964 |  | no | no |  |  |  |  |
| Colony Park IV | 1965 to 1968 |  | no | no |  |  |  |  |
| Colony Park V | 1969 to 1978 |  | no | no |  |  |  |  |
| Colony Park VI | 1979 to 1991 | no | no | no |  |  |  |  |
| Commuter I | 1957 to 1960 |  | no | no |  |  |  |  |
| Commuter II | 1961 to 1968 |  | no | no |  |  |  |  |
| Voyager I | 1957 to 1958 |  | no | no |  |  |  |  |
| Turnpike Cruiser I | 1957 to 1958 |  | partly | no |  |  |  |  |
| Park Lane I | 1958 to 1960 |  | no | no |  |  |  |  |
| Park Lane II | 1964 to 1968 |  | no | no |  |  |  |  |
| Comet I | 1960 to 1963 |  | no | no |  |  |  |  |
| Comet II | 1964 to 1965 |  | no | no |  |  |  |  |
| Comet III | 1966 to 1967 |  | no | no |  |  |  |  |
| Comet IV | 1968 to 1969 |  | no | no |  |  |  |  |
| Comet V | 1971 to 1977 |  | no | no |  |  |  |  |
| Cyclone I | 1964 to 1971 |  | partly | no |  |  |  |  |
| Meteor I | 1961 to 1961 |  | no | no |  |  |  |  |
| Meteor II | 1962 to 1963 |  | no | no |  |  |  |  |
| S-55 I | 1962 to 1967 |  | no | no |  |  |  |  |
| Marauder I | 1963 to 1965 |  | no | no |  |  |  |  |
| Marauder II | 1969 to 1970 |  | no | no |  |  |  |  |
| Marauder III | 2003 to 2004 | no | no | no | no |  | yes | no |
| Cougar I | 1967 to 1970 |  | no | no |  |  |  |  |
| Cougar II | 1971 to 1973 |  | no | no |  |  |  |  |
| Cougar III | 1974 to 1976 |  | no | no |  |  |  |  |
| Cougar IV | 1977 to 1979 |  | yes | no |  |  |  |  |
| Cougar V | 1980 to 1982 | yes | no | no |  |  |  |  |
| Cougar VI | 1983 to 1988 | yes | no | no |  |  |  |  |
| Cougar VII | 1989 to 1997 | yes | no | no | no |  | yes | no |
| Marquis I | 1967 to 1968 |  | no | no |  |  |  |  |
| Marquis II | 1969 to 1978 |  | no | no |  |  |  |  |
| Marquis III | 1979 to 1982 | no | no | no |  |  |  |  |
| Marquis IV | 1983 to 1986 | no | no | no |  |  |  |  |
| Grand Marquis I | 1975 to 1978 |  | no | no |  |  |  |  |
| Grand Marquis II | 1979 to 1991 | yes | no | no |  |  |  |  |
| Montego I | 1968 to 1971 |  | no | no |  |  |  |  |
| Montego II | 1972 to 1976 |  | partly | no |  |  |  |  |
| Capri I | 1970 to 1978 |  | no | no |  |  |  |  |
| Capri II | 1979 to 1986 | no | no | no |  |  |  |  |
| Capri III | 1991 to 1994 | no | no | no |  |  |  |  |
| Bobcat I | 1974 to 1980 |  | partly | no |  |  |  |  |
| Monarch I | 1975 to 1980 |  | yes | no |  |  |  |  |
| Zephyr I | 1978 to 1983 | no | no | no |  |  |  |  |
| Lynx I | 1981 to 1987 | no | partly | no |  |  |  |  |
| LN7 I | 1982 to 1983 | no | no | no |  |  |  |  |
| Topaz I | 1984 to 1994 | no | no | no |  |  |  |  |
| Sable I | 1986 to 1991 | yes | no | no |  |  |  |  |
| Sable II | 1992 to 1995 | yes | no | no |  |  |  |  |
| Sable V | 2008 to 2009 | yes | no | no | no | yes | yes | no |
| Tracer I | 1987 to 1989 | yes | no | no |  |  |  |  |
| Tracer II | 1991 to 1996 | yes | no | no |  |  |  |  |
| Tracer III | 1997 to 1999 | yes | no | no | no |  | yes | no |
| Mystique I | 1995 to 2000 | yes | no | no | no |  | yes | no |
| M-Series I | 1947 to 1968 |  | no | no |  |  |  |  |

</details>

<details><summary>Merkur (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Scorpio I | 1987 to 1989 | no | no | no |  |  |  |  |
| XR4Ti I | 1984 to 1989 | no | no | no |  |  |  |  |

</details>

<details><summary>Messerschmitt (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| KR 175 I | 1953 to 1955 |  | no | no |  |  |  |  |
| KR 200 I | 1955 to 1964 |  | no | no |  |  |  |  |
| Tg 500 I | 1958 to 1961 |  | no | no |  |  |  |  |

</details>

<details><summary>MG (89)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| MGF I | 1995 to 2002 | yes | partly | no | no |  | no | no |
| TF I | 2002 to 2011 | yes | partly | no | no | yes | no | no |
| ZR I | 2001 to 2005 | yes | yes | no | no |  | no | no |
| ZS I | 2001 to 2005 | yes | partly | no | no |  | no | no |
| ZT I | 2001 to 2005 | yes | yes | no | no |  | no | no |
| MG3 I | 2013 to 2024 | yes | no | no | yes | yes | no | no |
| MG3 II | from 2024 | yes | yes | no | yes | yes | no | no |
| ZS II | 2017 to 2024 | yes | yes | no | yes | yes | no | no |
| ZS III | from 2024 | yes | yes | no | yes | yes | no | no |
| HS I | 2018 to 2024 | yes | yes | no | yes | yes | no | no |
| HS II | from 2024 | yes | yes | no | yes | yes | no | no |
| MG5 I | from 2020 | yes | yes |  | yes | yes | no | no |
| MG4 I | from 2022 | yes | yes |  | yes | yes | no | no |
| Marvel R I | 2021 to 2026 | yes | yes |  | no | yes | no | no |
| Cyberster I | from 2024 | yes | yes |  | no | yes | no | no |
| S5 I | from 2025 | yes | yes |  | no | yes | no | partly |
| MG4 EV Urban I | from 2026 | yes | yes |  | no | yes | no | no |
| S6 I | from 2025 | yes | yes |  | no | yes | no | no |
| S9 I | from 2026 | yes | yes | no | yes | yes | no | no |
| MG7 I | 2007 to 2013 | no | no | no | yes | yes | no | no |
| MG7 II | from 2023 | no | no | no | yes | yes | no | no |
| One I | from 2021 | no | partly | no | yes | yes | no | no |
| GS I | 2015 to 2019 | yes | yes | no | no | yes | no | no |
| MG6 I | 2010 to 2017 | yes | no | no | no | yes | no | no |
| IM6 I | from 2025 | yes | no |  | no | yes | no | no |
| U9 I | from 2025 | yes | no | no | no | yes | no | no |
| GT I | 2015 to 2019 | no | no | no | yes | yes | no | no |
| GT II | from 2020 | no | no | no | yes | yes | no | no |
| 18/80 I | 1930 to 1933 |  | partly | no |  |  |  |  |
| M-type Midget I | 1930 to 1932 |  | no | no |  |  |  |  |
| C-type Midget I | 1931 to 1932 |  | no | no |  |  |  |  |
| D-type Midget I | 1931 to 1932 |  | no | no |  |  |  |  |
| F-type Magna I | 1931 to 1932 |  | no | no |  |  |  |  |
| J-type Midget I | 1932 to 1934 |  | no | no |  |  |  |  |
| K-type Magnette I | 1932 to 1934 |  | no | no |  |  |  |  |
| L-type Magna I | 1933 to 1934 |  | no | no |  |  |  |  |
| N-type Magnette I | 1934 to 1936 |  | no | no |  |  |  |  |
| P-type Midget I | 1934 to 1936 |  | no | no |  |  |  |  |
| SA I | 1936 to 1939 |  | partly | no |  |  |  |  |
| VA I | 1937 to 1939 |  | partly | no |  |  |  |  |
| WA I | 1938 to 1939 |  | partly | no |  |  |  |  |
| T-type Midget TA | 1936 to 1939 |  | no | no |  |  |  |  |
| T-type Midget TB | 1939 to 1940 |  | no | no |  |  |  |  |
| T-type Midget TC | 1945 to 1950 |  | no | no |  |  |  |  |
| T-type Midget TD | 1950 to 1953 |  | no | no |  |  |  |  |
| T-type Midget TF | 1953 to 1955 |  | no | no |  |  |  |  |
| Y-type I | 1947 to 1953 |  | partly | no |  |  |  |  |
| Magnette ZA/ZB | 1953 to 1958 |  | no | no |  |  |  |  |
| Magnette Mk III/IV | 1959 to 1968 |  | no | no |  |  |  |  |
| MGA I | 1955 to 1962 |  | yes | no |  |  |  |  |
| Midget I | 1961 to 1979 |  | partly | no |  |  |  |  |
| MGB I | 1962 to 1980 |  | no | no |  |  |  |  |
| MGC I | 1967 to 1969 |  | no | no |  |  |  |  |
| MGB GT V8 I | 1973 to 1976 |  | no | no |  |  |  |  |
| 1100/1300 I | 1962 to 1973 |  | no | no |  |  |  |  |
| Metro I | 1982 to 1990 | yes | no | no |  |  |  |  |
| Maestro I | 1983 to 1991 | no | no | no |  |  |  |  |
| Montego I | 1985 to 1991 | yes | no | no |  |  |  |  |
| RV8 I | 1992 to 1995 | yes | no | no |  |  |  |  |
| XPower SV I | 2003 to 2005 | no | yes | no | no |  | no | no |
| MG6 II | 2017 to 2026 | no | no | no | no | yes | no | no |
| IM5 I | from 2025 | no | no |  | no | yes | no | no |
| 07 I | from 2026 | no | no | no | no | yes | no | no |
| MG3 SW | 2008 to 2011 | no | no | no | partly | yes | no | no |
| MG5 AP12 | 2012 to 2018 | no | no | no | no | yes | no | no |
| MG5 Sedan | from 2020 | yes | no | no | yes | yes | no | no |
| 4X I | from 2026 | no | no |  | no | yes | no | no |
| 350 I | 2010 to 2014 | no | yes | no | no | yes | no | no |
| 360 I | 2017 to 2019 | no | no | no | no | yes | no | no |
| 550 I | 2008 to 2014 | no | no | no | no | yes | no | no |
| 750 I | 2008 to 2016 | no | no | no | no | yes | no | no |
| E50 I | 2012 to 2014 | no | no |  | no | yes | no | no |
| Hector I | from 2019 | no | no | no | no | yes | no | no |
| Hector Tomahawk I | from 2026 | no | no | no | no | yes | no | no |
| Comet EV I | from 2023 | no | no |  | no | yes | no | no |
| Windsor EV I | from 2024 | no | no |  | no | yes | no | no |
| Gloster I | 2020 to 2026 | no | no | no | no | yes | no | no |
| Majestor I | from 2026 | no | no | no | no | yes | no | no |
| Binguo EV I | from 2025 | no | no |  | no | yes | no | no |
| VS I | from 2022 | no | no | no | no | yes | no | no |
| Whale I | from 2024 | no | no | no | no | yes | no | no |
| RX5 I | from 2018 | yes | no | no | no | yes | no | no |
| RX8 I | from 2019 | no | no | no | no | yes | no | no |
| MG8 PHEV I | from 2025 | no | no | no | no | yes | no | no |
| M9 I | from 2023 | no | no |  | no | yes | no | no |
| Maxus 7 I | from 2024 | no | no | no | no | yes | no | no |
| G50 I | from 2024 | no | no | no | no | yes | no | no |
| Extender I | from 2019 | no | no | no | no | yes | no | no |
| V80 I | 2019 to 2021 | no | no | no | no | yes | no | no |

</details>

<details><summary>Mia (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Mia I | 2011 to 2013 | no | no |  | no | no | no | no |

</details>

<details><summary>Micro (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Trend I | 2003 to 2010 | no | no | no | no | no | no | no |

</details>

<details><summary>Microcar (11)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Due I | from 2015 | no | no | no | no | no | no | no |
| F8C I | 2012 to 2017 | no | no | no | no | no | no | no |
| Flex I | 2015 to 2019 | no | no | no | no | no | no | no |
| M.Go I | from 2009 | no | no | no | no | no | no | no |
| M8 I | 2012 to 2018 | no | no | no | no | no | no | no |
| MC Campus I | 2007 to 2015 | no | no | no | no | no | no | no |
| MC Cargo I | 2007 to 2010 | no | no | no | no | no | no | no |
| MC1 I | 2003 to 2011 | no | no | no | no | no | no | no |
| MC2 I | 2005 to 2015 | no | no | no | no | no | no | no |
| New Street I | 1994 to 2005 | no | no | no |  |  |  |  |
| Typ 40 I | 1998 to 2005 | no | no | no |  |  |  |  |

</details>

<details><summary>Microlino (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Lite I | from 2024 | no | no |  | no | no | no | no |
| Microlino I | from 2023 | no | no |  | no | no | no | no |

</details>

<details><summary>Mikrus (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| MR-300 I | 1957 to 1960 |  | yes | no |  |  |  |  |

</details>

<details><summary>Miles Electric (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| ZX40 I | 2005 to 2013 | no | no |  | no | no | no | no |

</details>

<details><summary>Minauto (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| S8 I | 2013 to 2018 | no | no | no | no | no | no | no |

</details>

<details><summary>Mini (12)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Mini Classic | 1959 to 2000 | yes | no | no |  |  |  |  |
| Mini R50 | 2001 to 2006 | yes | partly | no | yes |  | no | no |
| Mini R56 | 2006 to 2014 | yes | no | no | yes | yes | yes | yes |
| Mini F56 | 2014 to 2024 | yes | partly | no | yes | yes | yes | yes |
| Clubman F54 | 2015 to 2024 | yes | yes | no | yes | yes | yes | partly |
| Countryman R60 | 2010 to 2016 | yes | yes | no | yes | yes | yes | partly |
| Countryman F60 | 2017 to 2024 | yes | yes | no | yes | yes | yes | partly |
| Countryman U25 | from 2023 | yes | yes | no | yes | yes | yes | partly |
| Cooper J01 | from 2024 | yes | no |  | yes | yes | yes | partly |
| Cooper F66 | from 2024 | yes | no | no | yes | yes | yes | partly |
| Aceman J05 | from 2024 | yes | yes |  | no | yes | yes | partly |
| Mini E R56 | 2009 to 2010 | no | no |  | no | yes | yes | no |

</details>

<details><summary>Mitsubishi (169)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Starion I | 1982 to 1989 | no | partly | no |  |  |  |  |
| Colt C10 | 1984 to 1988 | no | no | no |  |  |  |  |
| Colt C50 | 1988 to 1992 | no | no | no |  |  |  |  |
| Colt CA0 | 1992 to 1996 | yes | no | no |  |  |  |  |
| Colt CJ0 | 1996 to 2003 | yes | partly | no | partly |  | yes | no |
| Colt Z30 | 2004 to 2012 | yes | yes | no | yes | yes | yes | partly |
| Colt VII | 2023 to 2025 | yes | yes | no | yes | yes | yes | partly |
| Lancer CS | 2003 to 2008 | yes | partly | no | yes | yes | yes | partly |
| Lancer CY | 2007 to 2017 | yes | yes | no | yes | yes | yes | partly |
| Lancer Evolution I-III | 1992 to 1996 | no | no | no |  |  |  |  |
| Lancer Evolution IV-VI | 1996 to 2001 | yes | no | no | no |  | yes | no |
| Lancer Evolution VII-IX | 2001 to 2007 | yes | partly | no | no |  | yes | no |
| Lancer Evolution X | 2007 to 2016 | yes | yes | no | no | yes | yes | partly |
| Galant E30 | 1987 to 1992 | no | no | no |  |  |  |  |
| Galant E50 | 1992 to 1996 | no | no | no |  |  |  |  |
| Galant EA0 | 1996 to 2003 | yes | yes | no | no |  | yes | no |
| Carisma DA0 | 1995 to 2004 | yes | yes | no | no |  | yes | no |
| Space Star DG0 | 1998 to 2005 | yes | partly | no | no |  | yes | no |
| Space Star A00 | from 2012 | yes | yes | no | no | yes | yes | partly |
| Space Wagon N30 | 1991 to 1998 | yes | no | no | no |  | yes | no |
| Space Wagon N80 | 1998 to 2004 | yes | partly | no | no |  | yes | no |
| Space Runner N60 | 1999 to 2002 | no | partly | no | no |  | yes | no |
| Grandis NA0 | 2003 to 2011 | yes | yes | no | no | yes | yes | partly |
| Grandis II | from 2025 | yes | yes | no | no | yes | yes | no |
| Sigma F16 | 1990 to 1996 | no | yes | no |  |  |  |  |
| 3000GT Z16 | 1990 to 2000 | yes | yes | no | no |  | yes | no |
| Pajero L040 | 1982 to 1991 | no | no | no |  |  |  |  |
| Pajero V20 | 1991 to 1999 | yes | no | no | no |  | yes | no |
| Pajero V60 | 1999 to 2006 | yes | no | no | no |  | yes | no |
| Pajero V80 | 2006 to 2021 | yes | yes | no | no | yes | yes | partly |
| Pajero Pinin H60 | 1998 to 2007 | yes | partly | no | no |  | yes | no |
| L200 K74 | 1996 to 2006 | yes | no | no | yes |  | yes | no |
| L200 KB | 2005 to 2015 | yes | partly | no | yes | yes | yes | partly |
| L200 KL | 2015 to 2026 | yes | yes | no | yes | yes | yes | partly |
| Canter I | 1996 to 2005 | no | no | no |  |  |  |  |
| Canter II | 2005 to 2012 | no | partly | no | no | yes | yes | no |
| Canter III | from 2012 | no | no | no | no | yes | yes | no |
| Outlander CU | 2001 to 2006 | yes | partly | no | yes |  | yes | partly |
| Outlander CW | 2006 to 2012 | yes | partly | no | yes | yes | yes | partly |
| Outlander GF | 2012 to 2021 | yes | yes | no | yes | yes | yes | partly |
| Outlander GN | from 2021 | yes | yes | no | yes | yes | yes | partly |
| ASX GA | 2010 to 2022 | yes | yes | no | yes | yes | yes | partly |
| ASX II | from 2023 | yes | yes | no | yes | yes | yes | partly |
| Eclipse Cross GK | from 2017 | yes | yes | no | partly | yes | yes | partly |
| Eclipse Cross II | from 2025 | yes | no |  | yes | yes | yes | no |
| i-MiEV HA | 2009 to 2021 | yes | yes |  | no | yes | yes | partly |
| Eclipse D20 | 1989 to 1994 | no | no | no |  |  |  |  |
| Eclipse D30 | 1995 to 1999 | yes | no | no | no |  | yes | no |
| Eclipse D50 | 2000 to 2005 | yes | no | no | no |  | yes | partly |
| Eclipse DK | 2006 to 2012 | yes | no | no | no | yes | yes | partly |
| Galant DJ | 2004 to 2012 | yes | no | no | no | yes | yes | partly |
| Endeavor I | 2004 to 2011 | yes | partly | no | no | yes | yes | partly |
| Eclipse Sportback I | from 2027 | no | no |  | no | yes | yes | no |
| Montero Sport I | 1997 to 2004 | yes | no | no | no |  | yes | no |
| L200 LC | from 2023 | yes | no | no | yes | yes | yes | no |
| Pajero Sport KH | 2008 to 2015 | yes | no | no | no | yes | yes | no |
| Pajero Sport KS | from 2015 | yes | no | no | no | yes | yes | no |
| L300 P00 | 1986 to 2015 | yes | no | no | no | yes | yes | no |
| Express X82 | 2020 to 2022 | yes | no | no | no | yes | yes | no |
| Raider I | 2006 to 2009 | yes | yes | no | no | yes | yes | no |
| Diamante F30 | 1997 to 2004 | yes | no | no | no |  | yes | no |
| Precis X1 | 1987 to 1994 | no | no | no |  |  |  |  |
| 500 I | 1960 to 1962 |  | yes | no |  |  |  |  |
| Colt 600 I | 1962 to 1965 |  | partly | no |  |  |  |  |
| Colt 800 A80 | 1965 to 1971 |  | no | no |  |  |  |  |
| Colt 1000 A20 | 1963 to 1970 |  | no | no |  |  |  |  |
| 360 LT20 | 1961 to 1972 |  | partly | no |  |  |  |  |
| Minica LA20 | 1962 to 1969 |  | no | no |  |  |  |  |
| Minica A100 | 1969 to 1981 | no | no | no |  |  |  |  |
| Minica A103 | 1972 to 1977 |  | no | no |  |  |  |  |
| Minica A106 | 1977 to 1984 | no | no | no |  |  |  |  |
| Minica H10 | 1984 to 1989 | no | no | no |  |  |  |  |
| Minica H20 | 1989 to 1993 | no | no | no |  |  |  |  |
| Minica H30 | 1993 to 1998 | no | no | no |  |  |  |  |
| Minica H40 | 1998 to 2011 | no | no | no | no | yes | yes | no |
| Toppo H20 | 1990 to 1993 | no | no | no |  |  |  |  |
| Toppo H30 | 1993 to 1998 | no | no | no |  |  |  |  |
| Toppo H40 | 1998 to 2004 | no | no | no | no |  | yes | no |
| Toppo H80 | 2008 to 2013 | no | no | no | no | yes | yes | no |
| Town Box U60 | 1999 to 2011 | no | no | no | no | yes | yes | no |
| Town Box DS64W | 2014 to 2015 | no | no | no | no | yes | yes | no |
| Town Box DS17W | from 2015 | no | no | no | no | yes | yes | no |
| Minicab LT30 | 1966 to 1976 |  | no | no |  |  |  |  |
| Minicab T130 | 1971 to 1976 |  | no | no |  |  |  |  |
| Minicab L010 | 1976 to 1986 | no | no | no |  |  |  |  |
| Minicab U10 | 1984 to 1991 | no | no | no |  |  |  |  |
| Minicab U40 | 1991 to 1999 | no | no | no |  |  |  |  |
| Minicab U60 | 1999 to 2014 | no | no | no | no | yes | yes | no |
| Minicab DS16T | from 2014 | no | no | no | no | yes | yes | no |
| Minicab MiEV U60V | from 2011 | no | no |  | no | yes | yes | no |
| Pajero Mini H50 | 1994 to 1998 | no | no | no |  |  |  |  |
| Pajero Mini H53 | 1998 to 2012 | no | no | no | no | yes | yes | no |
| Pajero Junior H57A | 1995 to 1998 | yes | yes | no |  |  |  |  |
| eK H81W | 2001 to 2006 | no | no | no | no |  | yes | no |
| eK H82W | 2006 to 2013 | no | no | no | no | yes | yes | no |
| eK B11W | 2013 to 2019 | no | no | no | no | yes | yes | no |
| eK B33W | from 2019 | no | no | no | no | yes | yes | no |
| eK Space B11A | 2014 to 2020 | no | no | no | no | yes | yes | no |
| eK Space B34A | 2020 to 2025 | no | no | no | no | yes | yes | no |
| eK Space BA | from 2025 | no | no | no | no | yes | yes | no |
| Delica Mini B30A | 2023 to 2025 | no | no | no | no | yes | yes | no |
| Delica Mini BA | from 2025 | no | no | no | no | yes | yes | no |
| i HA1W | 2006 to 2013 | no | yes | no | no | yes | yes | no |
| Galant A50 | 1969 to 1973 |  | no | no |  |  |  |  |
| Galant A112 | 1973 to 1977 |  | no | no |  |  |  |  |
| Galant A120 | 1976 to 1982 | no | no | no |  |  |  |  |
| Galant A160 | 1980 to 1987 | no | no | no |  |  |  |  |
| Galant E10 | 1983 to 1990 | yes | no | no |  |  |  |  |
| Galant GTO A53 | 1970 to 1977 |  | partly | no |  |  |  |  |
| Galant FTO A61 | 1971 to 1975 |  | partly | no |  |  |  |  |
| Galant Lambda A120 | 1976 to 1984 | no | no | no |  |  |  |  |
| Lancer A70 | 1973 to 1985 | no | yes | no |  |  |  |  |
| Lancer Celeste A70 | 1975 to 1981 | no | no | no |  |  |  |  |
| Lancer A170 | 1979 to 1987 | no | no | no |  |  |  |  |
| Lancer Fiore A150 | 1982 to 1983 | no | no | no |  |  |  |  |
| Lancer C10 | 1983 to 1994 | no | no | no |  |  |  |  |
| Lancer C60 | 1987 to 1995 | yes | no | no |  |  |  |  |
| Lancer CB0 | 1991 to 1996 | no | no | no |  |  |  |  |
| Lancer CD0W | 1992 to 2002 | no | no | no | yes |  | yes | no |
| Lancer CK0 | 1995 to 2012 | no | no | no | yes | yes | yes | no |
| Colt A150 | 1978 to 1989 | no | no | no |  |  |  |  |
| Colt Z20 | 2002 to 2012 | no | no | no | yes | yes | yes | no |
| Colt Plus Z20 | 2004 to 2026 | no | no | no | no | yes | yes | no |
| Mirage Dingo CQ0A | 1998 to 2003 | no | no | no | no |  | yes | no |
| Attrage A10 | from 2013 | yes | yes | no | no | yes | yes | no |
| Grand Lancer CS8A | 2017 to 2024 | no | no | no | no | yes | yes | no |
| Lancer Cargo Y12 | 2008 to 2019 | no | no | no | no | yes | yes | no |
| Cordia A210 | 1982 to 1990 | no | yes | no |  |  |  |  |
| Tredia A210 | 1982 to 1990 | no | yes | no |  |  |  |  |
| FTO DE0A | 1994 to 2000 | no | yes | no |  |  |  |  |
| Debonair A30 | 1964 to 1986 | no | no | no |  |  |  |  |
| Debonair S10 | 1986 to 1992 | no | no | no |  |  |  |  |
| Debonair S20 | 1992 to 1999 | no | no | no |  |  |  |  |
| Proudia S30 | 1999 to 2001 | no | no | no | no |  | yes | no |
| Proudia BY51 | 2012 to 2016 | no | no | no | no | yes | yes | no |
| Diamante F10 | 1990 to 1996 | no | no | no |  |  |  |  |
| Magna TM | 1985 to 1992 | no | no | no |  |  |  |  |
| Magna TR | 1991 to 1997 | yes | no | no |  |  |  |  |
| Magna TE | 1996 to 2005 | yes | no | no | no |  | yes | no |
| 380 DB | 2005 to 2008 | yes | partly | no | no | yes | yes | no |
| Space Wagon D00 | 1983 to 1991 | yes | no | no |  |  |  |  |
| Space Runner N10 | 1991 to 1997 | yes | no | no |  |  |  |  |
| Savrin I | 2001 to 2014 | no | yes | no | no | yes | yes | no |
| Dion CR0W | 2000 to 2005 | no | yes | no | no |  | yes | no |
| Freeca I | 1997 to 2017 | no | partly | no | no | yes | yes | no |
| Zinger I | 2005 to 2015 | no | yes | no | no | yes | yes | no |
| Maven I | 2005 to 2009 | no | yes | no | no | yes | yes | no |
| Delica T100 | 1968 to 1979 |  | no | no |  |  |  |  |
| L300 L03 | from 1979 | no | no | no | no | yes | yes | no |
| L400 PA0 | 1994 to 2007 | yes | no | no | no |  | yes | no |
| Delica D:5 CV0W | from 2007 | yes | no | no | no | yes | yes | no |
| Delica D:2 MB15S | 2011 to 2015 | no | no | no | no | yes | yes | no |
| Delica D:2 MB36S | 2015 to 2020 | no | no | no | no | yes | yes | no |
| Delica D:2 MB37S | from 2020 | no | no | no | no | yes | yes | no |
| Delica D:3 M20 | 2011 to 2019 | no | no | no | no | yes | yes | no |
| Delica Cargo SK | 1999 to 2011 | no | no | no | no | yes | yes | no |
| Versa Van E26 | from 2026 | no | no | no | no | yes | yes | no |
| L200 L02 | 1978 to 1986 | no | no | no |  |  |  |  |
| L200 K00 | 1986 to 2007 | yes | no | no | yes |  | yes | no |
| Pajero LH | from 2026 | no | no | no | no | yes | yes | no |
| Pajero Evolution V55W | 1997 to 1999 | no | yes | no | no |  | yes | no |
| Pajero Sport K90 | 1996 to 2010 | yes | partly | no | no | yes | yes | no |
| Xforce GR1W | from 2023 | no | yes | no | no | yes | yes | no |
| Xpander NC1W | from 2017 | no | yes | no | no | yes | yes | no |
| Destinator GT1W | from 2025 | no | yes | no | no | yes | yes | no |
| Airtrek EV I | 2021 to 2023 | yes | no |  | no | yes | yes | no |
| ASX VR-e I | from 2026 | no | no |  | no | yes | yes | no |
| Jeep J3 | 1953 to 1998 | no | no | no |  |  |  |  |
| Pistachio I | 1999 to 1999 | no | yes | no | no |  | yes | no |

</details>

<details><summary>Mitsuoka (11)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Galue I | from 1996 | no | partly | no | no | no | no | no |
| Himiko I | 2008 to 2018 | no | no | no | no | no | no | no |
| Himiko II | from 2018 | no | no | no | no | no | no | no |
| Nouera I | 2004 to 2008 | no | no | no | no | no | no | no |
| Nouera II | 2008 to 2012 | no | no | no | no | no | no | no |
| Orochi I | 2006 to 2014 | no | partly | no | no | no | no | no |
| Rock Star I | 2018 to 2022 | no | no | no | no | no | no | no |
| Viewt I | 1993 to 2003 | no | no | no |  |  |  |  |
| Viewt II | 2005 to 2010 | no | no | no | no | no | no | no |
| Viewt III | 2012 to 2023 | no | no | no | no | no | no | no |
| Viewt Story IV | from 2023 | no | no | no | no | no | no | no |

</details>

<details><summary>Miura (10)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 787 I | 1986 to 1990 | no | no | no |  |  |  |  |
| Saga I | 1984 to 1988 | no | no | no |  |  |  |  |
| Saga II | 1988 to 1992 | no | no | no |  |  |  |  |
| Spider I | 1983 to 1988 | no | no | no |  |  |  |  |
| Sport I | 1977 to 1979 |  | no | no |  |  |  |  |
| Sport II | 1980 to 1983 | no | no | no |  |  |  |  |
| Targa I | 1982 to 1988 | no | no | no |  |  |  |  |
| Top Sport I | 1989 to 1992 | no | no | no |  |  |  |  |
| X11 I | 1990 to 1992 | no | no | no |  |  |  |  |
| X8 I | 1987 to 1990 | no | no | no |  |  |  |  |

</details>

<details><summary>Mobius (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 3 I | 2021 to 2024 | no | no | no | no | no | no | no |
| II I | 2014 to 2016 | no | no | no | no | no | no | no |

</details>

<details><summary>Moke (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Moke I | from 2013 | no | no | no | no | no | no | no |

</details>

<details><summary>Monteverdi (7)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Berlinetta I | 1972 to 1976 |  | yes | no |  |  |  |  |
| Hai 450 | 1970 to 1973 |  | yes | no |  |  |  |  |
| High Speed 375 I | 1967 to 1976 |  | no | no |  |  |  |  |
| Safari I | 1976 to 1982 | no | yes | no |  |  |  |  |
| Sahara I | 1978 to 1980 |  | yes | no |  |  |  |  |
| Sierra I | 1977 to 1982 | no | partly | no |  |  |  |  |
| Tiara I | 1982 to 1983 | no | yes | no |  |  |  |  |

</details>

<details><summary>Moretti (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 500 Coupe I | 1961 to 1969 |  | no | no |  |  |  |  |
| Sportiva I | 1965 to 1971 |  | no | no |  |  |  |  |

</details>

<details><summary>Morgan (22)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 4/4 Series I | 1936 to 1950 |  | no | no |  |  |  |  |
| 4/4 Series II | 1955 to 1960 |  | no | no |  |  |  |  |
| 4/4 Series III | 1960 to 1961 |  | no | no |  |  |  |  |
| 4/4 Series IV | 1961 to 1963 |  | no | no |  |  |  |  |
| 4/4 Series V | 1963 to 1968 |  | no | no |  |  |  |  |
| 4/4 1600 | 1968 to 1993 | no | no | no |  |  |  |  |
| 4/4 1800 | 1993 to 2009 | no | no | no | no | no | no | no |
| 4/4 1.6 Sigma | 2009 to 2018 | no | no | no | no | no | no | no |
| Plus 4 I | 1950 to 1969 |  | no | no |  |  |  |  |
| Plus 4 II | 1985 to 2000 | no | no | no |  |  |  |  |
| Plus 4 III | 2005 to 2020 | no | yes | no | no | no | no | no |
| Plus 4 Plus I | 1964 to 1967 |  | yes | no |  |  |  |  |
| Plus 8 I | 1968 to 2004 | no | no | no |  |  |  |  |
| Plus 8 II | 2012 to 2018 | no | no | no | no | no | no | no |
| Aero 8 I | 2000 to 2018 | no | partly | no | no | no | no | no |
| Roadster I | 2004 to 2019 | no | yes | no | no | no | no | no |
| 3 Wheeler I | 2012 to 2021 | no | partly | no | no | no | no | no |
| Plus Six I | 2019 to 2025 | no | yes | no | no | no | no | no |
| Plus Four I | from 2020 | no | yes | no | no | no | no | no |
| Super 3 I | from 2022 | no | no | no | no | no | no | no |
| Midsummer I | from 2024 | no | no | no | no | no | no | no |
| Supersport I | from 2025 | no | no | no | no | no | no | no |

</details>

<details><summary>Morris (23)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Minor 1928 | 1930 to 1934 |  | no | no |  |  |  |  |
| Isis 1929 | 1930 to 1935 |  | no | no |  |  |  |  |
| Cowley 1931 | 1931 to 1935 |  | no | no |  |  |  |  |
| Ten I | 1932 to 1948 |  | no | no |  |  |  |  |
| Eight I | 1935 to 1948 |  | no | no |  |  |  |  |
| Fourteen I | 1936 to 1939 |  | no | no |  |  |  |  |
| Minor 1948 | 1948 to 1971 |  | no | no |  |  |  |  |
| Oxford MO | 1948 to 1954 |  | no | no |  |  |  |  |
| Six MS | 1948 to 1953 |  | no | no |  |  |  |  |
| Cowley MCV | 1950 to 1956 |  | no | no |  |  |  |  |
| Oxford Series II to IV | 1954 to 1960 |  | no | no |  |  |  |  |
| Cowley 1954 | 1954 to 1959 |  | no | no |  |  |  |  |
| Isis 1955 | 1955 to 1958 |  | no | no |  |  |  |  |
| Oxford Farina | 1959 to 1971 |  | no | no |  |  |  |  |
| Mini-Minor I | 1959 to 1969 |  | no | no |  |  |  |  |
| 1100/1300 I | 1962 to 1971 |  | no | no |  |  |  |  |
| 1800/2200 I | 1966 to 1975 |  | no | no |  |  |  |  |
| Marina I | 1971 to 1980 |  | no | no |  |  |  |  |
| Ital I | 1980 to 1984 | no | no | no |  |  |  |  |
| J-type I | 1949 to 1961 |  | no | no |  |  |  |  |
| J4 I | 1960 to 1974 |  | no | no |  |  |  |  |
| Major I | 1958 to 1964 |  | no | no |  |  |  |  |
| Nomad I | 1969 to 1972 |  | no | no |  |  |  |  |

</details>

<details><summary>Moskvich (14)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 400 I | 1946 to 1956 |  | no | no |  |  |  |  |
| 402 I | 1956 to 1958 |  | no | no |  |  |  |  |
| 407 I | 1958 to 1963 |  | no | no |  |  |  |  |
| 403 I | 1962 to 1965 |  | yes | no |  |  |  |  |
| 410 I | 1957 to 1961 |  | no | no |  |  |  |  |
| 408 I | 1964 to 1976 |  | no | no |  |  |  |  |
| 412 I | 1967 to 1976 |  | no | no |  |  |  |  |
| 2140 I | 1976 to 1988 | no | no | no |  |  |  |  |
| 2141 Aleko I | 1986 to 2002 | no | no | no |  |  |  |  |
| 2142 I | 1997 to 2002 | no | yes | no |  |  |  |  |
| 2335 I | 1993 to 2003 | no | no | no |  |  |  |  |
| 3 I | from 2022 | no | no | no | no | no | no | no |
| 6 I | from 2023 | no | no | no | no | no | no | no |
| 8 I | from 2024 | no | no | no | no | no | no | no |

</details>

<details><summary>Mosler (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Intruder I | 1993 to 2000 | no | no | no | no |  | no | no |
| MT900 I | 2001 to 2011 | no | yes | no | no | no | no | no |

</details>

<details><summary>MP Lafer (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| MP I | 1974 to 1990 | no | no | no |  |  |  |  |

</details>

<details><summary>Myers (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| NmG I | 2005 to 2012 | no | no |  | no | no | no | no |

</details>

<details><summary>Namco (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Pony I | 1974 to 1983 | no | no | no |  |  |  |  |

</details>

<details><summary>Nash (6)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 600 I | 1940 to 1949 |  | no | no |  |  |  |  |
| Ambassador I | 1932 to 1957 |  | no | no |  |  |  |  |
| Metropolitan I | 1953 to 1961 |  | yes | no |  |  |  |  |
| Nash-Healey I | 1950 to 1954 |  | no | no |  |  |  |  |
| Rambler I | 1950 to 1955 |  | no | no |  |  |  |  |
| Statesman I | 1950 to 1956 |  | no | no |  |  |  |  |

</details>

<details><summary>Nasr (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Şahin I | 1991 to 2009 | no | no | no | no | no | no | no |

</details>

<details><summary>Naza (8)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Bestari I | 2006 to 2011 | no | no | no | no | no | no | no |
| Citra FJ | 2005 to 2012 | no | no | no | no | no | no | no |
| Citra II Rondo UN | 2008 to 2012 | no | no | no | no | no | no | no |
| Forte TD | 2008 to 2013 | no | no | no | no | no | no | no |
| Ria KV-II | 2003 to 2009 | no | no | no | no | no | no | no |
| Sorento I | 2005 to 2012 | no | no | no | no | no | no | no |
| Suria SA | 2006 to 2009 | no | no | no | no | no | no | no |
| Sutera I | 2006 to 2011 | no | no | no | no | no | no | no |

</details>

<details><summary>Neckar (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Adria I | 1965 to 1967 |  | no | no |  |  |  |  |
| Europa I | 1953 to 1968 |  | no | no |  |  |  |  |
| Jagst I | 1956 to 1969 |  | no | no |  |  |  |  |
| Weinsberg 500 I | 1959 to 1963 |  | no | no |  |  |  |  |

</details>

<details><summary>Neta (6)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Aya I | 2020 to 2026 | yes | no |  | no | no | no | no |
| GT I | 2023 to 2024 | no | no |  | no | no | no | no |
| L I | 2024 to 2024 | no | yes | no | no | no | no | no |
| N01 I | 2018 to 2020 | no | no |  | no | no | no | no |
| S I | 2022 to 2024 | no | no | no | no | no | no | no |
| U I | 2020 to 2026 | yes | no |  | no | no | no | no |

</details>

<details><summary>NIO (15)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| ES8 I | 2018 to 2022 | no | no |  | no | no | no | partly |
| ES8 II | from 2023 | no | no |  | no | no | no | partly |
| ES6 I | from 2019 | no | yes |  | no | no | no | partly |
| ES7 I | from 2022 | no | yes |  | no | no | no | partly |
| ET7 I | from 2022 | yes | yes |  | no | no | no | partly |
| ET5 I | from 2022 | no | yes |  | no | no | no | partly |
| Firefly I | from 2025 | no | yes |  | no | no | no | no |
| EC6 I | 2020 to 2023 | no | no |  | no | no | no | no |
| EC6 II | from 2023 | no | no |  | no | no | no | no |
| EC7 I | from 2023 | no | yes |  | no | no | no | no |
| EP9 I | 2016 to 2019 | no | partly |  | no | no | no | no |
| ES6 II | from 2023 | no | no |  | no | no | no | no |
| ES8 III | from 2025 | no | no |  | no | no | no | no |
| ES9 I | from 2026 | no | no |  | no | no | no | no |
| ET9 I | from 2025 | no | no |  | no | no | no | no |

</details>

<details><summary>Nissan (360)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Cherry N12 | 1982 to 1986 | no | no | no |  |  |  |  |
| Sunny B11 | 1981 to 1986 | no | no | no |  |  |  |  |
| Sunny N13 | 1986 to 1991 | yes | no | no |  |  |  |  |
| Sunny N14 | 1990 to 1995 | yes | no | no |  |  |  |  |
| Bluebird T12 | 1985 to 1990 | yes | no | no |  |  |  |  |
| Micra K10 | 1982 to 1992 | yes | partly | no |  |  |  |  |
| Micra K11 | 1992 to 2003 | yes | partly | no | yes |  | yes | no |
| Micra K12 | 2002 to 2010 | yes | yes | no | yes | yes | yes | yes |
| Micra K13 | 2010 to 2020 | yes | yes | no | yes | yes | yes | yes |
| Micra K14 | 2016 to 2023 | yes | yes | no | yes | yes | yes | yes |
| Micra K15 | from 2025 | yes | yes |  | no | yes | yes | partly |
| Almera N15 | 1995 to 2000 | yes | partly | no | no |  | yes | no |
| Almera N16 | 2000 to 2006 | yes | partly | no | no |  | yes | partly |
| Almera Tino V10 | 2000 to 2006 | yes | yes | no | no |  | yes | partly |
| Primera P10 | 1990 to 1996 | yes | partly | no |  |  |  |  |
| Primera P11 | 1996 to 2002 | yes | partly | no | no |  | yes | no |
| Primera P12 | 2001 to 2008 | yes | yes | no | no | yes | yes | partly |
| Tiida C11 | 2004 to 2012 | yes | yes | no | no | yes | yes | partly |
| Pulsar C13 | 2014 to 2018 | yes | yes | no | yes | yes | yes | partly |
| Note E11 | 2004 to 2013 | yes | yes | no | no | yes | yes | partly |
| Note E12 | 2013 to 2020 | yes | yes | no | no | yes | yes | partly |
| Cube Z12 | 2008 to 2019 | yes | yes | no | no | yes | yes | partly |
| Pixo UA0 | 2009 to 2013 | no | yes | no | no | yes | yes | partly |
| Juke F15 | 2010 to 2019 | yes | yes | no | partly | yes | yes | yes |
| Juke F16 | from 2019 | yes | yes | no | yes | yes | yes | yes |
| Qashqai J10 | 2006 to 2013 | yes | yes | no | partly | yes | yes | yes |
| Qashqai J11 | 2013 to 2021 | yes | yes | no | yes | yes | yes | yes |
| Qashqai J12 | from 2021 | yes | yes | no | yes | yes | yes | yes |
| X-Trail T30 | 2000 to 2007 | yes | partly | no | partly |  | yes | partly |
| X-Trail T31 | 2007 to 2015 | yes | partly | no | yes | yes | yes | partly |
| X-Trail T32 | 2013 to 2022 | yes | yes | no | yes | yes | yes | partly |
| X-Trail T33 | from 2021 | yes | yes | no | yes | yes | yes | partly |
| Terrano WD21 | 1986 to 1995 | no | no | no |  |  |  |  |
| Terrano R20 | 1993 to 2006 | yes | no | no | no |  | yes | no |
| Patrol Y60 | 1987 to 1997 | yes | no | no | yes |  | yes | no |
| Patrol Y61 | 1997 to 2010 | yes | no | no | yes | yes | yes | no |
| Patrol Y62 | 2010 to 2024 | yes | no | no | yes | yes | yes | partly |
| Navara D21 | 1985 to 1997 | yes | no | no |  |  |  |  |
| Navara D22 | 1997 to 2005 | yes | no | no | yes |  | yes | no |
| Navara D40 | 2005 to 2015 | yes | no | no | yes | yes | yes | partly |
| Navara D23 | from 2014 | yes | yes | no | yes | yes | yes | partly |
| Murano Z50 | 2002 to 2008 | yes | partly | no | partly | yes | yes | partly |
| Murano Z51 | 2008 to 2014 | yes | partly | no | yes | yes | yes | partly |
| Murano Z52 | 2014 to 2024 | yes | no | no | yes | yes | yes | partly |
| 300ZX Z31 | 1983 to 1989 | yes | no | no |  |  |  |  |
| 300ZX Z32 | 1989 to 2000 | yes | no | no | no |  | yes | no |
| 350Z Z33 | 2002 to 2009 | yes | yes | no | partly | yes | yes | partly |
| 370Z Z34 | 2008 to 2020 | yes | yes | no | partly | yes | yes | partly |
| Z RZ34 | from 2022 | no | yes | no | partly | yes | yes | partly |
| GT-R R35 | 2007 to 2025 | yes | yes | no | no | yes | yes | partly |
| Leaf ZE0 | 2010 to 2017 | yes | no |  | yes | yes | yes | partly |
| Leaf ZE1 | 2017 to 2025 | yes | yes |  | yes | yes | yes | partly |
| Leaf ZE2 | from 2025 | yes | no |  | yes | yes | yes | partly |
| Ariya FE0 | from 2022 | yes | yes |  | yes | yes | yes | partly |
| Serena C23 | 1991 to 2001 | yes | no | no | no |  | yes | no |
| Primastar I | 2002 to 2016 | no | partly | no | no | yes | yes | no |
| Primastar II | 2022 to 2024 | yes | yes | no | no | yes | yes | no |
| Interstar I | 2002 to 2010 | yes | no | no | no | yes | yes | no |
| Interstar II | 2022 to 2024 | yes | yes | no | no | yes | yes | no |
| Interstar III | from 2025 | yes | yes |  | no | yes | yes | no |
| NV200 M20 | from 2009 | yes | yes | no | partly | yes | yes | partly |
| Townstar I | from 2021 | yes | yes | no | no | yes | yes | partly |
| NV300 I | 2016 to 2021 | yes | yes | no | no | yes | yes | no |
| NV400 I | 2012 to 2021 | yes | yes | no | no | yes | yes | no |
| Pathfinder R50 | 1995 to 2004 | yes | no | no | yes |  | yes | partly |
| Pathfinder R51 | 2004 to 2014 | yes | no | no | yes | yes | yes | partly |
| Pathfinder R52 | 2012 to 2021 | yes | no | no | yes | yes | yes | partly |
| Pathfinder R53 | from 2021 | yes | no | no | yes | yes | yes | partly |
| Altima L30 | 1998 to 2001 | yes | no | no | yes |  | yes | partly |
| Altima L31 | 2002 to 2006 | yes | no | no | yes |  | yes | partly |
| Altima L32 | 2007 to 2012 | yes | no | no | yes | yes | yes | partly |
| Altima L33 | 2013 to 2018 | yes | no | no | yes | yes | yes | partly |
| Altima L34 | from 2019 | yes | no | no | yes | yes | yes | partly |
| Maxima A32 | 1995 to 1999 | yes | no | no | yes |  | yes | partly |
| Maxima A33 | 2000 to 2003 | yes | no | no | yes |  | yes | partly |
| Maxima A34 | 2004 to 2008 | yes | no | no | yes | yes | yes | partly |
| Maxima A35 | 2009 to 2015 | yes | no | no | yes | yes | yes | partly |
| Maxima A36 | 2016 to 2023 | yes | no | no | yes | yes | yes | partly |
| Sentra B15 | 2000 to 2006 | yes | no | no | yes |  | yes | partly |
| Sentra B16 | 2007 to 2012 | yes | no | no | yes | yes | yes | partly |
| Sentra B17 | 2013 to 2019 | yes | no | no | yes | yes | yes | partly |
| Sentra B18 | from 2020 | yes | no | no | yes | yes | yes | partly |
| Versa C11 | 2007 to 2012 | yes | no | no | yes | yes | yes | partly |
| Versa N17 | 2012 to 2019 | yes | no | no | yes | yes | yes | partly |
| Versa N18 | 2020 to 2025 | yes | no | no | yes | yes | yes | partly |
| Rogue S35 | 2008 to 2013 | yes | no | no | yes | yes | yes | partly |
| Rogue T32 | 2014 to 2020 | yes | no | no | yes | yes | yes | partly |
| Rogue T33 | from 2021 | yes | no | no | yes | yes | yes | partly |
| Titan A60 | 2004 to 2015 | yes | no | no | yes | yes | yes | partly |
| Titan A61 | 2016 to 2024 | yes | no | no | yes | yes | yes | partly |
| Frontier D40 | 2005 to 2021 | yes | no | no | yes | yes | yes | partly |
| Frontier D41 | from 2022 | yes | no | no | yes | yes | yes | partly |
| Armada TA60 | 2004 to 2015 | yes | no | no | yes | yes | yes | partly |
| Armada Y62 | 2017 to 2024 | yes | no | no | yes | yes | yes | partly |
| Xterra WD22 | 2000 to 2004 | yes | no | no | yes |  | yes | partly |
| Xterra N50 | 2005 to 2015 | yes | no | no | yes | yes | yes | partly |
| Quest V42 | 2004 to 2009 | yes | partly | no | no | yes | yes | partly |
| Murano IV | from 2025 | yes | no | no | yes | yes | yes | no |
| Armada III | from 2025 | yes | no | no | yes | yes | yes | no |
| NV F80 | 2012 to 2021 | yes | partly | no | yes | yes | yes | no |
| Cherry N10 | 1981 to 1982 | yes | no | no |  |  |  |  |
| Sunny Y10 | 1990 to 1999 | yes | no | no |  |  |  |  |
| 200SX S12 | 1983 to 1988 | no | no | no |  |  |  |  |
| 200SX B14 | 1995 to 1998 | no | no | no | no |  | yes | no |
| 240SX S13 | 1989 to 1994 | no | no | no |  |  |  |  |
| 240SX S14 | 1995 to 1998 | yes | no | no | no |  | yes | no |
| Altima U13 | 1993 to 1997 | yes | no | no | yes |  | yes | no |
| Axxess M11 | 1990 to 1995 | no | no | no |  |  |  |  |
| Frontier D22 | 1998 to 2004 | yes | no | no | yes |  | yes | no |
| Kicks P15 | from 2016 | yes | no | no | yes | yes | yes | no |
| Kicks P16 | from 2024 | yes | no | no | yes | yes | yes | no |
| Maxima G910 | 1981 to 1984 | no | no | no |  |  |  |  |
| Maxima PU11 | 1985 to 1988 | no | no | no |  |  |  |  |
| Pathfinder WD21 | 1987 to 1995 | yes | no | no |  |  |  |  |
| Pickup D21 | 1986 to 1997 | no | no | no | no |  | yes | no |
| Quest V40 | 1993 to 1998 | yes | no | no | no |  | yes | no |
| Quest V41 | 1999 to 2002 | yes | no | no | no |  | yes | no |
| Quest RE52 | 2011 to 2017 | yes | no | no | no | yes | yes | no |
| Rogue T34 | from 2027 | no | no | no | yes | yes | yes | no |
| Sentra B11 | 1982 to 1986 | no | no | no |  |  |  |  |
| Sentra B12 | 1987 to 1990 | no | no | no |  |  |  |  |
| Sentra B13 | 1991 to 1994 | no | no | no |  |  |  |  |
| Sentra B14 | 1995 to 1999 | yes | no | no | yes |  | yes | no |
| Sentra B19 | from 2026 | yes | no | no | yes | yes | yes | no |
| Stanza T11 | 1981 to 1986 | no | no | no |  |  |  |  |
| Stanza T12 | 1986 to 1989 | no | no | no |  |  |  |  |
| Stanza U12 | 1989 to 1992 | no | no | no |  |  |  |  |
| 1400 B140 | 1971 to 2008 | no | no | no | no | yes | yes | no |
| 180SX RS13 | 1989 to 1998 | no | no | no |  |  |  |  |
| 200SX S13 | 1988 to 1993 | yes | no | no |  |  |  |  |
| 200SX S14 | 1994 to 2000 | yes | no | no |  |  |  |  |
| AD B11 | 1982 to 1990 | no | no | no |  |  |  |  |
| AD Y10 | 1990 to 1999 | no | no | no |  |  |  |  |
| AD Y11 | 1999 to 2008 | no | no | no | no | yes | yes | no |
| AD Y12 | 2006 to 2025 | no | no | no | no | yes | yes | no |
| Almera N17 | 2011 to 2020 | yes | no | no | no | yes | yes | no |
| Almera N18 | from 2019 | no | no | no | no | yes | yes | no |
| Aprio I | 2007 to 2010 | no | no | no | no | yes | yes | no |
| Auster T12 | 1985 to 1990 | no | no | no |  |  |  |  |
| Avenir W10 | 1990 to 1998 | no | no | no |  |  |  |  |
| Avenir W11 | 1998 to 2005 | no | no | no | no |  | yes | no |
| Bassara JU30 | 1999 to 2003 | no | yes | no | no |  | yes | no |
| Be-1 BK10 | 1987 to 1988 | no | yes | no |  |  |  |  |
| Bluebird 910 | 1979 to 1986 | no | no | no |  |  |  |  |
| Bluebird U11 | 1983 to 1990 | yes | no | no |  |  |  |  |
| Bluebird U12 | 1987 to 1992 | no | no | no |  |  |  |  |
| Bluebird U13 | 1991 to 2007 | no | no | no |  |  |  |  |
| Bluebird U14 | 1996 to 2001 | no | no | no | no |  | yes | no |
| Bluebird Sylphy G10 | 2000 to 2005 | no | no | no | no |  | yes | no |
| Bluebird Sylphy G11 | 2005 to 2018 | no | no | no | no | yes | yes | no |
| Caravan E20 | 1973 to 1980 |  | no | no |  |  |  |  |
| Caravan E23 | 1980 to 1986 | no | no | no |  |  |  |  |
| Caravan E24 | 1986 to 2015 | yes | no | no | no | yes | yes | no |
| Caravan E25 | 2001 to 2014 | yes | no | no | no | yes | yes | no |
| Caravan E26 | from 2012 | yes | no | no | no | yes | yes | no |
| Cedric 30 | 1960 to 1965 |  | no | no |  |  |  |  |
| Cedric 130 | 1965 to 1971 |  | no | no |  |  |  |  |
| Cedric 230 | 1971 to 1975 |  | no | no |  |  |  |  |
| Cedric 330 | 1975 to 1979 |  | no | no |  |  |  |  |
| Cedric 430 | 1979 to 1983 | no | no | no |  |  |  |  |
| Cedric Y30 | 1983 to 1999 | yes | no | no |  |  |  |  |
| Cedric Y31 | 1987 to 2014 | no | no | no | no | yes | yes | no |
| Cedric Y32 | 1991 to 1995 | no | no | no |  |  |  |  |
| Cedric Y33 | 1995 to 1999 | no | no | no |  |  |  |  |
| Cedric Y34 | 1999 to 2004 | no | no | no | no |  | yes | no |
| Cefiro A31 | 1988 to 1994 | no | no | no |  |  |  |  |
| Cefiro A32 | 1994 to 2000 | no | no | no |  |  |  |  |
| Cefiro A33 | 1998 to 2012 | no | partly | no | no | yes | yes | no |
| Cima Y31 | 1988 to 1991 | no | no | no |  |  |  |  |
| Cima Y32 | 1991 to 1996 | no | no | no |  |  |  |  |
| Cima Y33 | 1996 to 2001 | no | no | no | no |  | yes | no |
| Cima F50 | 2001 to 2010 | no | no | no | no | yes | yes | no |
| Cima Y51 | 2012 to 2022 | no | no | no | no | yes | yes | no |
| Civilian C240 | 1966 to 1976 |  | no | no |  |  |  |  |
| Civilian C340 | 1976 to 1982 | no | no | no |  |  |  |  |
| Civilian W40 | 1982 to 1999 | no | no | no |  |  |  |  |
| Civilian W41 | 1999 to 2021 | no | no | no | no | yes | yes | no |
| Clipper U71 | 2003 to 2013 | no | no | no | no | yes | yes | no |
| Clipper EV LE0 | from 2024 | no | no |  | no | yes | yes | no |
| Clipper Rio U71W | 2007 to 2012 | no | no | no | no | yes | yes | no |
| Crew K30 | 1993 to 2009 | no | yes | no | no | yes | yes | no |
| Cube Z10 | 1998 to 2002 | no | no | no | no |  | yes | no |
| Cube Z11 | 2002 to 2008 | no | no | no | no | yes | yes | no |
| Dayz B21W | 2013 to 2019 | no | no | no | no | yes | yes | no |
| Dayz AA1 | from 2019 | no | no | no | no | yes | yes | no |
| Dayz Roox B21A | 2014 to 2020 | no | no | no | no | yes | yes | no |
| EXA N12 | 1982 to 1986 | no | no | no |  |  |  |  |
| EXA N13 | 1986 to 1990 | no | no | no |  |  |  |  |
| Elgrand E50 | 1997 to 2002 | no | no | no |  |  |  |  |
| Elgrand E51 | 2002 to 2010 | no | no | no | no | yes | yes | no |
| Elgrand E52 | 2010 to 2026 | yes | no | no | no | yes | yes | no |
| Elgrand E53 | from 2026 | no | no | no | no | yes | yes | no |
| Expert W11 | 1999 to 2006 | no | no | no | no |  | yes | no |
| Fairlady Z S30 | 1969 to 1978 |  | no | no |  |  |  |  |
| Fairlady Z S130 | 1978 to 1983 | no | partly | no |  |  |  |  |
| Figaro FK10 | 1991 to 1992 | no | yes | no |  |  |  |  |
| Frontier Pro P20 | from 2025 | no | no | no | no | yes | yes | no |
| Fuga Y50 | 2004 to 2009 | no | no | no | no | yes | yes | no |
| Fuga Y51 | 2009 to 2022 | no | no | no | no | yes | yes | no |
| Gloria A30 | 1967 to 1971 |  | no | no |  |  |  |  |
| Gloria 230 | 1971 to 1975 |  | no | no |  |  |  |  |
| Gloria 330 | 1975 to 1979 |  | no | no |  |  |  |  |
| Gloria 430 | 1979 to 1983 | no | no | no |  |  |  |  |
| Gloria Y30 | 1983 to 1999 | no | no | no |  |  |  |  |
| Gloria Y31 | 1987 to 1999 | no | no | no |  |  |  |  |
| Gloria Y32 | 1991 to 1995 | no | no | no |  |  |  |  |
| Gloria Y33 | 1995 to 1999 | no | no | no |  |  |  |  |
| Gloria Y34 | 1999 to 2004 | no | no | no | no |  | yes | no |
| Gravite T15 | from 2026 | no | no | no | no | yes | yes | no |
| Homy B640 | 1965 to 1973 |  | no | no |  |  |  |  |
| Hypermini EA0 | 1999 to 2003 | no | yes |  |  |  |  |  |
| Kait P15 | from 2025 | no | partly | no | no | yes | yes | no |
| Kicks D15 | 2019 to 2023 | no | no | no | yes | yes | yes | no |
| Kix H59A | 2008 to 2012 | no | partly | no | no | yes | yes | no |
| Kubistar X76 | 2003 to 2009 | yes | no | no | no | yes | yes | no |
| Lafesta B30 | 2004 to 2012 | no | no | no | no | yes | yes | no |
| Lafesta B35 | 2011 to 2018 | no | no | no | no | yes | yes | no |
| Lannia U15 | 2015 to 2022 | no | yes | no | no | yes | yes | no |
| Largo GC22 | 1986 to 1992 | no | no | no |  |  |  |  |
| Largo W30 | 1992 to 1999 | no | no | no |  |  |  |  |
| Latio N17 | 2012 to 2016 | no | yes | no | no | yes | yes | no |
| Laurel C30 | 1968 to 1972 |  | no | no |  |  |  |  |
| Laurel C130 | 1972 to 1977 |  | no | no |  |  |  |  |
| Laurel C230 | 1977 to 1980 |  | no | no |  |  |  |  |
| Laurel C31 | 1980 to 1984 | no | no | no |  |  |  |  |
| Laurel C32 | 1984 to 1989 | no | no | no |  |  |  |  |
| Laurel C33 | 1989 to 1993 | no | no | no |  |  |  |  |
| Laurel C34 | 1993 to 1997 | no | no | no |  |  |  |  |
| Laurel C35 | 1997 to 2002 | no | no | no | no |  | yes | no |
| Leopard F30 | 1980 to 1986 | no | no | no |  |  |  |  |
| Leopard F31 | 1986 to 1992 | no | no | no |  |  |  |  |
| Leopard Y32 | 1992 to 1996 | no | no | no |  |  |  |  |
| Leopard Y33 | 1996 to 2000 | no | no | no | no |  | yes | no |
| Liberty M12 | 1998 to 2004 | no | no | no | no |  | yes | no |
| Livina L10 | 2006 to 2020 | no | no | no | no | yes | yes | no |
| Livina ND1W | from 2019 | no | no | no | no | yes | yes | no |
| Lucino B14 | 1994 to 1999 | no | no | no |  |  |  |  |
| Magnite DD0 | from 2020 | no | yes | no | no | yes | yes | no |
| Maxima J30 | 1988 to 1994 | yes | no | no |  |  |  |  |
| Mistral R20 | 1994 to 1998 | no | no | no |  |  |  |  |
| Moco MG21S | 2002 to 2006 | no | no | no | no |  | yes | no |
| Moco MG22S | 2006 to 2011 | no | no | no | no | yes | yes | no |
| Moco MG33S | 2011 to 2016 | no | no | no | no | yes | yes | no |
| N6 I | from 2025 | no | yes | no | no | yes | yes | no |
| N7 I | from 2025 | no | yes |  | no | yes | yes | no |
| NP200 I | 2008 to 2024 | no | no | no | no | yes | yes | no |
| NT100 Clipper DR16T | from 2013 | no | no | no | no | yes | yes | no |
| NV100 Clipper DR64 | 2013 to 2015 | no | no | no | no | yes | yes | no |
| NV100 Clipper DR17 | from 2015 | no | no | no | no | yes | yes | no |
| NV250 I | 2019 to 2021 | no | yes | no | no | yes | yes | no |
| NX B13 | 1990 to 1996 | yes | yes | no |  |  |  |  |
| NX7 I | from 2026 | no | yes | no | no | yes | yes | no |
| NX8 I | from 2026 | no | yes | no | no | yes | yes | no |
| Navara D27 | from 2025 | yes | no | no | yes | yes | yes | no |
| Note E13 | from 2020 | no | no | no | no | yes | yes | no |
| Otti H91W | 2005 to 2006 | no | no | no | no |  | yes | no |
| Otti H92W | 2006 to 2013 | no | no | no | no | yes | yes | no |
| Paladin WD22 | 2003 to 2015 | no | no | no | no | yes | yes | no |
| Pao PK10 | 1989 to 1991 | no | yes | no |  |  |  |  |
| Patrol 4W60 | 1951 to 1960 |  | no | no |  |  |  |  |
| Patrol 60 | 1960 to 1980 |  | no | no |  |  |  |  |
| Patrol 160 | 1980 to 1989 | no | no | no |  |  |  |  |
| Patrol 260 | 1986 to 2002 | no | no | no |  |  |  |  |
| Patrol Y63 | from 2024 | no | no | no | yes | yes | yes | no |
| Pickup 720 | 1983 to 1993 | no | no | no |  |  |  |  |
| Pickup (Mexico) D21 | 1993 to 2008 | no | no | no | no | yes | yes | no |
| Pino HC24S | 2007 to 2010 | no | yes | no | no | yes | yes | no |
| Pintara R31 | 1986 to 1990 | no | no | no |  |  |  |  |
| Pintara U12 | 1989 to 1992 | no | no | no |  |  |  |  |
| Platina I | 2002 to 2010 | no | partly | no | no | yes | yes | no |
| Prairie M10 | 1982 to 1988 | no | no | no |  |  |  |  |
| Prairie M11 | 1988 to 1998 | no | no | no |  |  |  |  |
| Presage U30 | 1998 to 2003 | no | no | no | no |  | yes | no |
| Presage U31 | 2003 to 2009 | no | no | no | no | yes | yes | no |
| Presea R10 | 1990 to 1995 | no | no | no |  |  |  |  |
| Presea R11 | 1995 to 2000 | no | no | no |  |  |  |  |
| President H150 | 1965 to 1973 |  | no | no |  |  |  |  |
| President H250 | 1973 to 1990 | no | no | no |  |  |  |  |
| President HG50 | 1990 to 2002 | no | no | no |  |  |  |  |
| President PGF50 | 2003 to 2010 | no | no | no | no | yes | yes | no |
| Prince Royal A70 | 1966 to 1967 |  | partly | no |  |  |  |  |
| Pulsar N10 | 1978 to 1982 | yes | no | no |  |  |  |  |
| Pulsar N12 | 1982 to 1987 | yes | no | no |  |  |  |  |
| Pulsar N13 | 1986 to 1991 | yes | no | no |  |  |  |  |
| Pulsar N14 | 1990 to 1995 | yes | no | no |  |  |  |  |
| Pulsar N15 | 1995 to 2000 | yes | no | no |  |  |  |  |
| Qashqai (China) J11 | from 2015 | no | no | no | no | yes | yes | no |
| R'nessa N30 | 1997 to 2001 | no | yes | no | no |  | yes | no |
| Rasheen NB14 | 1994 to 2000 | no | partly | no |  |  |  |  |
| Roox ML21S | 2009 to 2013 | no | no | no | no | yes | yes | no |
| Roox BA1 | 2020 to 2025 | no | no | no | no | yes | yes | no |
| Roox BA2 | from 2025 | no | no | no | no | yes | yes | no |
| S-Cargo G20 | 1989 to 1991 | no | yes | no |  |  |  |  |
| Safari Y60 | 1987 to 1997 | no | no | no |  |  |  |  |
| Safari Y61 | 1997 to 2007 | no | no | no | no |  | yes | no |
| Sakura KE0 | from 2022 | no | yes |  | no | yes | yes | no |
| Santana M30 | 1984 to 1989 | no | partly | no |  |  |  |  |
| Serena C24 | 1999 to 2012 | no | no | no | no | yes | yes | no |
| Serena C25 | 2005 to 2010 | no | no | no | no | yes | yes | no |
| Serena C26 | 2010 to 2019 | no | no | no | no | yes | yes | no |
| Serena C27 | 2016 to 2026 | no | no | no | no | yes | yes | no |
| Serena C28 | from 2022 | no | no | no | no | yes | yes | no |
| Silvia CSP311 | 1965 to 1968 |  | no | no |  |  |  |  |
| Silvia S10 | 1975 to 1979 |  | no | no |  |  |  |  |
| Silvia S110 | 1979 to 1983 | no | no | no |  |  |  |  |
| Silvia S12 | 1983 to 1989 | no | no | no |  |  |  |  |
| Silvia S13 | 1988 to 1993 | no | no | no |  |  |  |  |
| Silvia S14 | 1993 to 2000 | no | no | no |  |  |  |  |
| Silvia S15 | 1999 to 2002 | yes | no | no | no |  | yes | no |
| Skyline C10 | 1968 to 1972 |  | no | no |  |  |  |  |
| Skyline C110 | 1972 to 1977 |  | no | no |  |  |  |  |
| Skyline C210 | 1977 to 1981 | no | no | no |  |  |  |  |
| Skyline R30 | 1981 to 1987 | no | no | no |  |  |  |  |
| Skyline R31 | 1985 to 1990 | no | no | no |  |  |  |  |
| Skyline R32 | 1989 to 1994 | no | no | no |  |  |  |  |
| Skyline R33 | 1993 to 1998 | no | no | no |  |  |  |  |
| Skyline R34 | 1998 to 2002 | yes | no | no | no |  | yes | no |
| Skyline V35 | 2001 to 2007 | no | no | no | no |  | yes | no |
| Skyline V36 | 2006 to 2016 | no | no | no | no | yes | yes | no |
| Skyline V37 | from 2014 | no | no | no | no | yes | yes | no |
| Skyline Crossover J50 | 2009 to 2016 | no | partly | no | no | yes | yes | no |
| Stagea WC34 | 1996 to 2001 | no | no | no | no |  | yes | no |
| Stagea M35 | 2001 to 2007 | no | no | no | no |  | yes | no |
| Sunny B12 | 1985 to 1990 | yes | no | no |  |  |  |  |
| Sunny B13 | 1990 to 1993 | no | no | no |  |  |  |  |
| Sunny B14 | 1993 to 2000 | no | no | no |  |  |  |  |
| Sunny B15 | 1998 to 2004 | no | no | no | no |  | yes | no |
| Sylphy B17 | from 2012 | yes | no | no | no | yes | yes | no |
| Sylphy B18 | from 2019 | no | no | no | no | yes | yes | no |
| Sylphy B19 | from 2026 | no | no | no | no | yes | yes | no |
| Teana J31 | 2003 to 2009 | yes | no | no | no | yes | yes | no |
| Teana J32 | 2008 to 2019 | yes | no | no | no | yes | yes | no |
| Teana L33 | 2013 to 2020 | no | no | no | no | yes | yes | no |
| Teana L34 | from 2025 | no | no | no | no | yes | yes | no |
| Tekton I | from 2026 | no | no | no | no | yes | yes | no |
| Terra WD23 | from 2018 | no | yes | no | no | yes | yes | no |
| Terrano R50 | 1995 to 2002 | no | no | no |  |  |  |  |
| Terrano I | 2013 to 2022 | no | no | no | no | yes | yes | no |
| Terrano Pickup D22 | 1998 to 2014 | yes | no | no | no | yes | yes | no |
| Tiida C12 | 2011 to 2023 | yes | no | no | no | yes | yes | no |
| Tiida C13 | 2015 to 2026 | yes | no | no | no | yes | yes | no |
| Tiida Latio C11 | 2004 to 2012 | yes | no | no | no | yes | yes | no |
| Tino V10 | 1998 to 2006 | no | no | no | no |  | yes | no |
| Trade I | 1986 to 2001 | no | no | no |  |  |  |  |
| Tsubame Y10 | 1992 to 2004 | no | no | no |  |  |  |  |
| Tsuru B11 | 1984 to 1987 | no | no | no |  |  |  |  |
| Tsuru B12 | 1987 to 1992 | no | no | no |  |  |  |  |
| Tsuru B13 | 1992 to 2017 | yes | no | no | no | yes | yes | no |
| Ute XFN | 1988 to 1992 | no | no | no |  |  |  |  |
| V-Drive N17 | 2019 to 2026 | no | no | no | no | yes | yes | no |
| Vanette C120 | 1978 to 1988 | no | no | no |  |  |  |  |
| Vanette C22 | 1985 to 2010 | no | no | no | no | yes | yes | no |
| Vanette S20 | 1994 to 1999 | no | no | no |  |  |  |  |
| Vanette S21 | 1998 to 2017 | no | no | no | no | yes | yes | no |
| Verita K11 | 1997 to 2007 | no | partly | no | no |  | yes | no |
| Violet T11 | 1981 to 1986 | no | no | no |  |  |  |  |
| Wingroad Y10 | 1996 to 1999 | no | no | no | no |  | yes | no |
| Wingroad Y11 | 1999 to 2005 | yes | no | no | no |  | yes | no |
| Wingroad Y12 | 2005 to 2018 | yes | no | no | no | yes | yes | no |
| X-Trail T34 | from 2026 | no | no | no | yes | yes | yes | no |

</details>

<details><summary>Niutron (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| NV I | 2022 to 2022 | no | no | no | no | no | no | no |

</details>

<details><summary>Noble (6)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| M10 I | 1999 to 2000 | no | partly | no | no |  | no | no |
| M12 I | 2000 to 2008 | no | no | no | no | no | no | no |
| M15 I | 2006 to 2011 | no | partly | no | no | no | no | no |
| M400 I | 2006 to 2007 | no | no | no | no |  | no | no |
| M500 I | from 2022 | no | no | no | no | no | no | no |
| M600 I | 2010 to 2018 | no | yes | no | no | no | no | no |

</details>

<details><summary>NSU (7)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 1200 I | 1965 to 1973 |  | no | no |  |  |  |  |
| Prinz I to 4 | 1958 to 1973 |  | yes | no |  |  |  |  |
| Prinz 1000 I | 1964 to 1972 |  | no | no |  |  |  |  |
| Ro 80 I | 1967 to 1977 |  | yes | no |  |  |  |  |
| Sport-Prinz I | 1959 to 1967 |  | yes | no |  |  |  |  |
| TT I | 1965 to 1972 |  | no | no |  |  |  |  |
| Wankel Spider I | 1964 to 1967 |  | yes | no |  |  |  |  |

</details>

<details><summary>Nysa (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| N 59 to 522 I | 1959 to 1994 | no | no | no |  |  |  |  |

</details>

<details><summary>Oldsmobile (69)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Cutlass Ciera I | 1982 to 1996 | yes | yes | no |  |  |  |  |
| Cutlass Supreme V | 1988 to 1997 | yes | no | no | no |  | yes | no |
| Eighty-Eight VIII | 1992 to 1999 | yes | partly | no | no |  | yes | no |
| Aurora I | 1995 to 1999 | yes | no | no | no |  | yes | no |
| Aurora II | 2001 to 2003 | yes | no | no | no |  | yes | partly |
| Alero I | 1999 to 2004 | yes | yes | no | no |  | yes | partly |
| Intrigue I | 1998 to 2002 | yes | yes | no | no |  | yes | partly |
| Silhouette II | 1997 to 2004 | yes | no | no | no |  | yes | partly |
| Bravada III | 2002 to 2004 | yes | no | no | no |  | yes | partly |
| Achieva I | 1992 to 1998 | yes | yes | no | no |  | yes | no |
| F-Series I | 1930 to 1938 |  | no | no |  |  |  |  |
| L-Series I | 1932 to 1938 |  | no | no |  |  |  |  |
| Series 60 I | 1939 to 1948 |  | no | no |  |  |  |  |
| Series 70 I | 1939 to 1950 |  | no | no |  |  |  |  |
| 98 I | 1941 to 1941 |  | no | no |  |  |  |  |
| 98 II | 1942 to 1947 |  | no | no |  |  |  |  |
| 98 III | 1948 to 1953 |  | no | no |  |  |  |  |
| 98 IV | 1954 to 1956 |  | no | no |  |  |  |  |
| 98 V | 1957 to 1958 |  | no | no |  |  |  |  |
| 98 VI | 1959 to 1960 |  | no | no |  |  |  |  |
| 98 VII | 1961 to 1964 |  | no | no |  |  |  |  |
| 98 VIII | 1965 to 1970 |  | no | no |  |  |  |  |
| 98 IX | 1971 to 1976 |  | no | no |  |  |  |  |
| 98 X | 1977 to 1984 | no | no | no |  |  |  |  |
| 98 XI | 1985 to 1990 | no | no | no |  |  |  |  |
| 98 XII | 1991 to 1996 | yes | no | no | no |  | yes | no |
| Regency I | 1997 to 1998 | yes | partly | no | no |  | yes | no |
| Eighty-Eight I | 1949 to 1953 |  | no | no |  |  |  |  |
| Eighty-Eight II | 1954 to 1956 |  | no | no |  |  |  |  |
| Eighty-Eight III | 1957 to 1958 |  | no | no |  |  |  |  |
| Eighty-Eight IV | 1959 to 1960 |  | no | no |  |  |  |  |
| Eighty-Eight V | 1961 to 1964 |  | no | no |  |  |  |  |
| Eighty-Eight VI | 1965 to 1970 |  | no | no |  |  |  |  |
| Eighty-Eight VII | 1971 to 1976 |  | no | no |  |  |  |  |
| Eighty-Eight VIIb | 1977 to 1985 | no | no | no |  |  |  |  |
| Eighty-Eight VIIc | 1986 to 1991 | no | no | no |  |  |  |  |
| Starfire I | 1961 to 1966 |  | no | no |  |  |  |  |
| Starfire II | 1975 to 1980 |  | no | no |  |  |  |  |
| Jetstar I I | 1964 to 1965 |  | no | no |  |  |  |  |
| Cutlass I | 1961 to 1963 |  | no | no |  |  |  |  |
| Cutlass II | 1964 to 1967 |  | no | no |  |  |  |  |
| Cutlass III | 1968 to 1972 |  | no | no |  |  |  |  |
| Cutlass IV | 1973 to 1977 |  | no | no |  |  |  |  |
| Cutlass V | 1978 to 1988 | no | no | no |  |  |  |  |
| Cutlass VI | 1997 to 1999 | yes | no | no | no |  | yes | no |
| Cutlass Supreme I | 1966 to 1967 |  | no | no |  |  |  |  |
| Cutlass Supreme II | 1968 to 1972 |  | no | no |  |  |  |  |
| Cutlass Supreme III | 1973 to 1977 |  | no | no |  |  |  |  |
| Cutlass Supreme IV | 1978 to 1988 | no | no | no |  |  |  |  |
| Cutlass Calais I | 1985 to 1991 | no | yes | no |  |  |  |  |
| 442 I | 1964 to 1991 | no | yes | no |  |  |  |  |
| Hurst/Olds I | 1968 to 1984 | no | no | no |  |  |  |  |
| Vista Cruiser I | 1964 to 1967 |  | no | no |  |  |  |  |
| Vista Cruiser II | 1968 to 1972 |  | no | no |  |  |  |  |
| Vista Cruiser III | 1973 to 1977 |  | no | no |  |  |  |  |
| Custom Cruiser I | 1971 to 1976 |  | no | no |  |  |  |  |
| Custom Cruiser II | 1977 to 1990 | no | no | no |  |  |  |  |
| Custom Cruiser III | 1991 to 1992 | no | no | no |  |  |  |  |
| Toronado I | 1966 to 1970 |  | no | no |  |  |  |  |
| Toronado II | 1971 to 1978 |  | no | no |  |  |  |  |
| Toronado III | 1979 to 1985 | no | no | no |  |  |  |  |
| Toronado IV | 1986 to 1992 | no | no | no |  |  |  |  |
| Omega I | 1973 to 1974 |  | no | no |  |  |  |  |
| Omega II | 1975 to 1979 |  | no | no |  |  |  |  |
| Omega III | 1980 to 1984 | no | no | no |  |  |  |  |
| Firenza I | 1982 to 1988 | no | partly | no |  |  |  |  |
| Bravada I | 1991 to 1994 | yes | no | no |  |  |  |  |
| Bravada II | 1996 to 2001 | yes | no | no | no |  | yes | no |
| Silhouette I | 1990 to 1996 | no | no | no | no |  | yes | no |

</details>

<details><summary>Oltcit (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Club I | 1982 to 1996 | no | no | no |  |  |  |  |

</details>

<details><summary>Omoda (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 5 I | from 2022 | yes | yes | no | no | no | no | partly |
| 9 I | from 2025 | yes | yes | no | no | no | no | no |
| C7 I | from 2025 | yes | no | no | no | no | no | no |
| O4 I | from 2026 | no | partly | no | no | no | no | no |

</details>

<details><summary>Onvo (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| L60 I | from 2024 | no | no |  | no | no | no | no |
| L90 I | from 2025 | no | yes |  | no | no | no | no |

</details>

<details><summary>Opel (120)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Rekord E | 1977 to 1986 | yes | partly | no |  |  |  |  |
| Kadett D | 1979 to 1984 | yes | partly | no |  |  |  |  |
| Kadett E | 1984 to 1993 | yes | partly | no |  |  |  |  |
| Ascona C | 1981 to 1988 | yes | partly | no |  |  |  |  |
| Senator B | 1987 to 1993 | yes | no | no |  |  |  |  |
| Omega A | 1986 to 1994 | yes | yes | no |  |  |  |  |
| Omega B | 1994 to 2003 | yes | partly | no | no |  | no | no |
| Vectra A | 1988 to 1995 | yes | yes | no |  |  |  |  |
| Vectra B | 1995 to 2002 | yes | yes | no | no |  | no | no |
| Vectra C | 2002 to 2008 | yes | partly | no | no | yes | no | no |
| Insignia A | 2008 to 2017 | yes | yes | no | no | yes | no | yes |
| Insignia B | 2017 to 2022 | yes | yes | no | no | yes | no | yes |
| Calibra A | 1989 to 1997 | yes | yes | no | no |  | no | no |
| Corsa A | 1982 to 1993 | yes | partly | no |  |  |  |  |
| Corsa B | 1993 to 2000 | yes | yes | no | no |  | no | no |
| Corsa C | 2000 to 2006 | yes | yes | no | no |  | no | yes |
| Corsa D | 2006 to 2014 | yes | yes | yes | no | yes | no | yes |
| Corsa E | 2014 to 2019 | yes | yes | no | no | yes | no | yes |
| Corsa F | from 2019 | yes | yes | no | partly | yes | no | partly |
| Astra F | 1991 to 2003 | yes | yes | no | no |  | no | no |
| Astra G | 1998 to 2009 | yes | yes | no | no | yes | no | yes |
| Astra H | 2004 to 2014 | yes | yes | yes | no | yes | no | yes |
| Astra J | 2009 to 2018 | yes | yes | yes | partly | yes | no | yes |
| Astra K | 2015 to 2021 | yes | yes | no | partly | yes | no | yes |
| Astra L | from 2021 | yes | yes | no | partly | yes | no | partly |
| Tigra A | 1994 to 2001 | yes | yes | no | no |  | no | no |
| Tigra TwinTop B | 2004 to 2009 | yes | yes | no | no | yes | no | no |
| Zafira A | 1999 to 2005 | yes | partly | no | no |  | no | no |
| Zafira B | 2005 to 2014 | yes | yes | no | no | yes | no | yes |
| Zafira Tourer C | 2011 to 2019 | yes | yes | no | no | yes | no | partly |
| Zafira Life I | from 2019 | yes | yes | no | no | yes | no | partly |
| Meriva A | 2003 to 2010 | yes | yes | no | no | yes | no | no |
| Meriva B | 2010 to 2017 | yes | yes | no | no | yes | no | partly |
| Agila A | 2000 to 2007 | yes | partly | no | no |  | no | no |
| Agila B | 2008 to 2014 | yes | yes | no | no | yes | no | partly |
| Frontera A | 1991 to 1998 | yes | no | no | no |  | no | no |
| Frontera B | 1998 to 2004 | yes | no | no | no |  | no | no |
| Frontera I | from 2024 | yes | yes | no | no | yes | no | partly |
| Monterey I | 1992 to 1999 | yes | no | no | no |  | no | no |
| Sintra I | 1996 to 1999 | yes | yes | no | no |  | no | no |
| Speedster I | 2000 to 2005 | yes | yes | no | no |  | no | no |
| GT I | 2007 to 2009 | yes | yes | no | no | yes | no | no |
| Antara I | 2006 to 2015 | yes | partly | no | no | yes | no | no |
| Mokka A | 2012 to 2019 | yes | yes | no | no | yes | no | partly |
| Mokka B | from 2020 | yes | yes | no | yes | yes | no | partly |
| Adam I | 2012 to 2019 | yes | yes | no | no | yes | no | partly |
| Karl I | 2015 to 2019 | yes | yes | no | no | yes | no | partly |
| Crossland I | 2017 to 2024 | yes | yes | no | no | yes | no | partly |
| Grandland I | 2017 to 2024 | yes | yes | no | no | yes | no | partly |
| Grandland II | from 2024 | yes | yes | no | no | yes | no | partly |
| Ampera I | 2011 to 2015 | yes | yes | no | no | yes | no | partly |
| Ampera-e I | 2017 to 2019 | yes | yes |  | no | yes | no | partly |
| Combo B | 1994 to 2001 | yes | no | no | no |  | no | no |
| Combo C | 2001 to 2011 | yes | yes | no | no | yes | no | no |
| Combo D | 2011 to 2018 | yes | yes | no | no | yes | no | partly |
| Combo E | from 2018 | yes | yes | no | no | yes | no | partly |
| Vivaro A | 2001 to 2014 | yes | partly | no | no | yes | no | no |
| Vivaro B | 2014 to 2019 | yes | yes | no | no | yes | no | partly |
| Vivaro C | from 2019 | yes | yes | no | no | yes | no | partly |
| Movano A | 1998 to 2010 | yes | no | no | no | yes | no | no |
| Movano B | 2010 to 2021 | yes | yes | no | no | yes | no | partly |
| Movano C | from 2021 | yes | yes | no | no | yes | no | partly |
| Signum C | 2003 to 2008 | yes | partly | no | no | yes | no | no |
| 1,2 Liter I | 1931 to 1935 |  | no | no |  |  |  |  |
| P4 I | 1935 to 1937 |  | yes | no |  |  |  |  |
| Super 6 I | 1937 to 1938 |  | partly | no |  |  |  |  |
| Olympia OL35 | 1935 to 1937 |  | no | no |  |  |  |  |
| Olympia OL38 | 1937 to 1949 |  | no | no |  |  |  |  |
| Olympia 1950 | 1950 to 1953 |  | no | no |  |  |  |  |
| Olympia A | 1967 to 1970 |  | partly | no |  |  |  |  |
| Olympia Rekord I | 1953 to 1957 |  | partly | no |  |  |  |  |
| Rekord P1 | 1957 to 1960 |  | yes | no |  |  |  |  |
| Rekord P2 | 1960 to 1963 |  | partly | no |  |  |  |  |
| Rekord A | 1963 to 1965 |  | partly | no |  |  |  |  |
| Rekord B | 1965 to 1966 |  | partly | no |  |  |  |  |
| Rekord C | 1966 to 1971 |  | yes | no |  |  |  |  |
| Rekord D | 1972 to 1977 |  | partly | no |  |  |  |  |
| Kadett I | 1936 to 1940 |  | no | no |  |  |  |  |
| Kadett A | 1962 to 1965 |  | yes | no |  |  |  |  |
| Kadett B | 1965 to 1973 |  | partly | no |  |  |  |  |
| Kadett C | 1973 to 1979 |  | partly | no |  |  |  |  |
| Kapitän I | 1938 to 1940 |  | no | no |  |  |  |  |
| Kapitän 1948 | 1948 to 1951 |  | no | no |  |  |  |  |
| Kapitän 1951 | 1951 to 1953 |  | no | no |  |  |  |  |
| Kapitän 1953 | 1953 to 1958 |  | no | no |  |  |  |  |
| Kapitän P1 | 1958 to 1959 |  | no | no |  |  |  |  |
| Kapitän P2 | 1959 to 1963 |  | no | no |  |  |  |  |
| Kapitän A | 1964 to 1968 |  | no | no |  |  |  |  |
| Kapitän B | 1969 to 1970 |  | no | no |  |  |  |  |
| Admiral I | 1937 to 1939 |  | no | no |  |  |  |  |
| Admiral A | 1964 to 1968 |  | no | no |  |  |  |  |
| Admiral B | 1969 to 1977 |  | no | no |  |  |  |  |
| Diplomat A | 1964 to 1968 |  | partly | no |  |  |  |  |
| Diplomat B | 1969 to 1977 |  | no | no |  |  |  |  |
| Commodore A | 1967 to 1971 |  | partly | no |  |  |  |  |
| Commodore B | 1972 to 1977 |  | partly | no |  |  |  |  |
| Commodore C | 1978 to 1986 | no | partly | no |  |  |  |  |
| Ascona A | 1970 to 1975 |  | partly | no |  |  |  |  |
| Ascona B | 1975 to 1981 | no | yes | no |  |  |  |  |
| Manta A | 1970 to 1975 |  | no | no |  |  |  |  |
| Manta B | 1975 to 1988 | yes | no | no |  |  |  |  |
| GT 1968 | 1968 to 1973 |  | no | no |  |  |  |  |
| Senator A | 1978 to 1986 | yes | no | no |  |  |  |  |
| Monza A | 1977 to 1986 | yes | partly | no |  |  |  |  |
| Cascada I | 2013 to 2019 | yes | yes | no | no | yes | no | no |
| Combo A | 1986 to 1993 | no | no | no |  |  |  |  |
| Chevette I | 1980 to 1982 | no | no | no |  |  |  |  |
| Blitz 1952 | 1952 to 1960 |  | no | no |  |  |  |  |
| Blitz A | 1960 to 1965 |  | no | no |  |  |  |  |
| Blitz B | 1965 to 1975 |  | no | no |  |  |  |  |
| Bedford Blitz CF | 1973 to 1987 | no | no | no |  |  |  |  |
| Arena I | 1997 to 2001 | no | partly | no | no |  | no | no |
| Campo TF | 1991 to 2001 | yes | yes | no | no |  | no | no |
| Rocks-e I | from 2021 | no | partly |  | no | yes | no | no |
| Corsa Utility C | 2004 to 2010 | no | no | no | no | yes | no | no |
| Blazer I | 1995 to 2002 | no | no | no | no |  | no | no |
| Kadett (South Africa) F | 1991 to 1999 | no | no | no |  |  |  |  |
| Commodore (South Africa) C | 1982 to 1986 | no | no | no |  |  |  |  |
| Corsa (South Africa) B | 1996 to 2007 | no | no | no | no |  | no | no |
| Corsa (India) B | 2000 to 2005 | no | no | no | no |  | no | no |

</details>

<details><summary>ORA (8)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 03 I | from 2021 | yes | partly |  | no | no | no | partly |
| 07 I | from 2022 | no | no |  | no | no | no | partly |
| 5 I | from 2025 | yes | no | no | no | no | no | no |
| Ballet Cat I | from 2022 | no | no |  | no | no | no | no |
| Black Cat I | 2019 to 2022 | no | partly |  | no | no | no | no |
| iQ I | 2018 to 2020 | no | partly |  | no | no | no | no |
| White Cat I | 2020 to 2022 | no | partly |  | no | no | no | no |
| 7 I | from 2022 | no | no |  | no | no | no | no |

</details>

<details><summary>OSCA (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 1600 GT I | 1960 to 1963 |  | no | no |  |  |  |  |

</details>

<details><summary>Otosan (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| P2 500 I | 1971 to 1991 | no | no | no |  |  |  |  |

</details>

<details><summary>Oullim (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Spirra I | 2008 to 2017 | no | yes | no | no | no | no | no |

</details>

<details><summary>Packard (11)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 200 I | 1951 to 1952 |  | no | no |  |  |  |  |
| 300 I | 1951 to 1952 |  | partly | no |  |  |  |  |
| Caribbean I | 1953 to 1956 |  | partly | no |  |  |  |  |
| Cavalier I | 1953 to 1954 |  | partly | no |  |  |  |  |
| Clipper I to III | 1941 to 1957 |  | no | no |  |  |  |  |
| Executive I | 1956 to 1956 |  | partly | no |  |  |  |  |
| Four Hundred I | 1955 to 1956 |  | no | no |  |  |  |  |
| Hawk I | 1958 to 1958 |  | no | no |  |  |  |  |
| Patrician I | 1951 to 1956 |  | no | no |  |  |  |  |
| Station Sedan I | 1948 to 1950 |  | no | no |  |  |  |  |
| Super Eight I | 1933 to 1951 |  | partly | no |  |  |  |  |

</details>

<details><summary>Pagani (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Huayra I | 2011 to 2020 | no | yes | no | no | no | no | no |
| Utopia I | from 2022 | no | no | no | no | no | no | no |
| Zonda I | 1999 to 2019 | no | yes | no | no | no | no | no |

</details>

<details><summary>Panhard (6)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 24 I | 1963 to 1967 |  | partly | no |  |  |  |  |
| CD I | 1963 to 1965 |  | yes | no |  |  |  |  |
| Dyna X I | 1945 to 1954 |  | yes | no |  |  |  |  |
| Dyna Z I | 1953 to 1960 |  | partly | no |  |  |  |  |
| Junior I | 1952 to 1956 |  | yes | no |  |  |  |  |
| PL 17 I | 1959 to 1965 |  | partly | no |  |  |  |  |

</details>

<details><summary>Panoz (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| AIV Roadster I | 1996 to 1999 | no | no | no | no |  | no | no |
| Esperante I | 2000 to 2007 | no | no | no | no |  | no | no |
| Esperante II | 2014 to 2015 | no | no | no | no | no | no | no |
| Roadster I | 1992 to 1995 | no | no | no |  |  |  |  |

</details>

<details><summary>Panther (6)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| De Ville I | 1974 to 1985 | no | yes | no |  |  |  |  |
| J72 I | 1972 to 1981 | no | partly | no |  |  |  |  |
| Kallista I | 1982 to 1990 | no | yes | no |  |  |  |  |
| Lima I | 1976 to 1982 | no | yes | no |  |  |  |  |
| Rio I | 1975 to 1977 |  | yes | no |  |  |  |  |
| Solo I | 1989 to 1990 | no | no | no |  |  |  |  |

</details>

<details><summary>Passport (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Optima I | 1988 to 1991 | no | no | no |  |  |  |  |

</details>

<details><summary>Paxster (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Paxster I | 2020 to 2025 | no | no |  | no | no | no | no |

</details>

<details><summary>Pegaso (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Z-102 I | 1951 to 1958 |  | partly | no |  |  |  |  |

</details>

<details><summary>Perodua (19)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Kancil L200 | 1994 to 2009 | no | no | no | no | no | no | no |
| Rusa I | 1996 to 2007 | no | partly | no | no |  | no | no |
| Kembara J100 | 1998 to 2008 | no | no | no | no | no | no | no |
| Kenari L900 | 2000 to 2009 | no | no | no | no | no | no | no |
| Kelisa L700 | 2001 to 2007 | no | yes | no | no |  | no | no |
| Myvi M300 | 2005 to 2011 | no | no | no | no | no | no | no |
| Myvi M600 | 2011 to 2017 | no | no | no | no | no | no | no |
| Myvi M800 | from 2017 | no | no | no | no | no | no | no |
| Viva L251 | 2007 to 2014 | no | yes | no | no | no | no | no |
| Nautica J200 | 2008 to 2009 | no | no | no | no | no | no | no |
| Alza M500 | 2009 to 2022 | no | yes | no | no | no | no | no |
| Alza W150 | from 2022 | no | no | no | no | no | no | no |
| Axia B200 | 2014 to 2026 | no | no | no | no | no | no | no |
| Axia A300 | from 2023 | no | no | no | no | no | no | no |
| Bezza B300 | from 2016 | no | partly | no | no | no | no | no |
| Aruz F850 | from 2019 | no | yes | no | no | no | no | no |
| Ativa A270 | from 2021 | no | no | no | no | no | no | no |
| Traz AC200 | from 2025 | no | no | no | no | no | no | no |
| QV-E P101 | from 2025 | no | yes |  | no | no | no | no |

</details>

<details><summary>Peugeot (107)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 104 I | 1972 to 1988 | no | partly | no |  |  |  |  |
| 205 I | 1983 to 1999 | yes | yes | no |  |  |  |  |
| 305 I | 1977 to 1989 | yes | yes | no |  |  |  |  |
| 309 I | 1985 to 1993 | yes | yes | no |  |  |  |  |
| 405 I | 1987 to 1997 | yes | yes | no | no |  | no | no |
| 505 I | 1979 to 1992 | yes | partly | no |  |  |  |  |
| 605 I | 1989 to 1999 | yes | partly | no | no |  | no | no |
| 106 I | 1991 to 2003 | yes | partly | no | no |  | no | no |
| 306 I | 1993 to 2002 | yes | partly | no | no |  | no | no |
| 406 I | 1995 to 2004 | yes | partly | no | no |  | no | partly |
| 806 I | 1994 to 2002 | yes | partly | no | no |  | no | no |
| 206 I | 1998 to 2012 | yes | partly | no | no | yes | no | yes |
| 307 I | 2001 to 2008 | yes | partly | no | no | yes | no | partly |
| 407 I | 2004 to 2011 | yes | partly | no | no | yes | no | partly |
| 607 I | 1999 to 2010 | yes | yes | no | no | yes | no | partly |
| 807 I | 2002 to 2014 | yes | partly | no | no | yes | no | partly |
| 1007 I | 2005 to 2009 | yes | yes | no | no | yes | no | no |
| 107 I | 2005 to 2014 | yes | yes | no | yes | yes | no | no |
| 207 I | 2006 to 2014 | yes | yes | no | yes | yes | no | yes |
| 308 I | 2007 to 2013 | yes | no | no | yes | yes | no | yes |
| 308 II | 2013 to 2021 | yes | yes | no | yes | yes | no | yes |
| 308 III | from 2021 | yes | yes | no | yes | yes | no | no |
| 408 I | from 2022 | yes | yes | no | yes | yes | no | no |
| 508 I | 2010 to 2018 | yes | partly | no | yes | yes | no | no |
| 508 II | 2018 to 2025 | yes | yes | no | yes | yes | no | no |
| 108 I | 2014 to 2021 | yes | yes | no | no | yes | no | no |
| 208 I | 2012 to 2019 | yes | yes | no | yes | yes | no | yes |
| 208 II | from 2019 | yes | yes | no | yes | yes | no | no |
| 2008 I | 2013 to 2019 | yes | yes | no | yes | yes | no | no |
| 2008 II | from 2019 | yes | yes | no | yes | yes | no | no |
| 3008 I | 2009 to 2016 | yes | yes | no | yes | yes | no | yes |
| 3008 II | 2016 to 2024 | yes | yes | no | yes | yes | no | yes |
| 3008 III | from 2023 | yes | yes | no | yes | yes | no | no |
| 5008 I | 2009 to 2017 | yes | yes | no | yes | yes | no | no |
| 5008 II | 2017 to 2024 | yes | yes | no | yes | yes | no | no |
| 5008 III | from 2024 | yes | yes | no | yes | yes | no | no |
| 4007 I | 2007 to 2012 | yes | partly | no | no | yes | no | no |
| iOn I | 2010 to 2020 | yes | yes |  | no | yes | no | no |
| RCZ I | 2010 to 2015 | yes | yes | no | yes | yes | no | no |
| Partner I | 1996 to 2008 | yes | partly | no | partly | yes | no | no |
| Partner II | 2008 to 2018 | yes | yes | no | yes | yes | no | no |
| Partner III | from 2018 | yes | yes | no | yes | yes | no | no |
| Expert I | 1995 to 2007 | yes | partly | no | no |  | no | no |
| Expert II | 2007 to 2016 | yes | yes | no | no | yes | no | no |
| Expert III | from 2016 | yes | yes | no | no | yes | no | no |
| Boxer I | 1994 to 2006 | yes | no | no | no |  | no | no |
| Boxer II | from 2006 | yes | no | no | no | yes | no | no |
| Bipper I | 2008 to 2018 | yes | yes | no | no | yes | no | no |
| 301 I | 2012 to 2022 | yes | no | no | no | yes | no | no |
| 4008 I | 2012 to 2017 | yes | yes | no | no | yes | no | no |
| 207 Compact I | 2008 to 2016 | no | no | no | no | yes | no | no |
| Hoggar I | 2011 to 2015 | no | no | no | no | yes | no | no |
| 504 (Argentina) I | 1969 to 1999 | no | no | no |  |  |  |  |
| 504 I | 1968 to 1983 | no | no | no |  |  |  |  |
| 504 Pick-up I | 1979 to 1993 | no | no | no |  |  |  |  |
| J5 I | 1981 to 1993 | yes | no | no |  |  |  |  |
| 404 I | 1960 to 1975 |  | partly | no |  |  |  |  |
| 404 Pick-up I | 1967 to 1988 | no | no | no |  |  |  |  |
| 304 I | 1969 to 1980 |  | yes | no |  |  |  |  |
| 203 I | 1948 to 1960 |  | partly | no |  |  |  |  |
| 403 I | 1955 to 1966 |  | yes | no |  |  |  |  |
| 204 I | 1965 to 1976 |  | partly | no |  |  |  |  |
| J7 I | 1965 to 1980 |  | yes | no |  |  |  |  |
| 604 I | 1975 to 1985 | no | yes | no |  |  |  |  |
| J9 I | 1981 to 1991 | no | yes | no |  |  |  |  |
| 201 I | 1930 to 1937 |  | partly | no |  |  |  |  |
| 202 I | 1938 to 1949 |  | yes | no |  |  |  |  |
| 301 1932 | 1932 to 1936 |  | no | no |  |  |  |  |
| 302 I | 1936 to 1938 |  | partly | no |  |  |  |  |
| 401 I | 1934 to 1935 |  | partly | no |  |  |  |  |
| 402 I | 1935 to 1942 |  | partly | no |  |  |  |  |
| 601 I | 1934 to 1935 |  | partly | no |  |  |  |  |
| VLV I | 1941 to 1945 |  | no |  |  |  |  |  |
| D3 I | 1950 to 1955 |  | partly | no |  |  |  |  |
| D4 I | 1955 to 1965 |  | no | no |  |  |  |  |
| SK I | 1933 to 1938 |  | no | no |  |  |  |  |
| P4 I | 1981 to 2016 | no | partly | no |  |  |  |  |
| 504 (Africa) Nigeria, Kenya | 1975 to 2006 | no | no | no |  |  |  |  |
| 504 (China) Pick-up | 1989 to 1997 | no | no | no |  |  |  |  |
| J9 (Turkey) Karsan | 1981 to 2010 | no | no | no |  |  |  |  |
| 505 (Argentina) I | 1981 to 1995 | no | no | no |  |  |  |  |
| 505 (China) I | 1990 to 1997 | no | no | no |  |  |  |  |
| 405 (Argentina) I | 1991 to 2002 | no | no | no |  |  |  |  |
| 206 (South America) I | 1999 to 2013 | yes | no | no | no | yes | no | no |
| 207 (China) I | 2008 to 2013 | no | no | no | no | yes | no | no |
| 307 (Argentina) I | 2004 to 2011 | no | no | no | no | yes | no | no |
| 307 (China) I | 2004 to 2014 | no | no | no | no | yes | no | no |
| 308 (Argentina) I | 2011 to 2021 | no | no | no | no | yes | no | no |
| 308 (China) I | 2011 to 2016 | no | no | no | no | yes | no | no |
| 408 (China, Russia) I | 2010 to 2022 | yes | no | no | no | yes | no | no |
| 408 (China) II | from 2014 | no | no | no | no | yes | no | no |
| 308 (China) II | 2016 to 2021 | no | no | no | no | yes | no | no |
| 309 (India) I | 1995 to 1997 | no | no | no |  |  |  |  |
| 3008 (China) I | 2010 to 2019 | no | no | no | no | yes | no | no |
| 4008 (China) II | from 2016 | no | no | no | no | yes | no | no |
| 508 (China) II | from 2018 | no | no | no | no | yes | no | no |
| 208 (Brazil) I | 2013 to 2020 | no | no | no | no | yes | no | no |
| 2008 (Brazil) I | 2015 to 2023 | no | no | no | no | yes | no | no |
| Partner (Argentina) I | 1998 to 2026 | no | no | no | no | yes | no | no |
| Boxer (Brazil) I | 2000 to 2016 | no | no | no | no | yes | no | no |
| Landtrek I | from 2020 | yes | yes | no | no | yes | no | no |
| Pick Up I | 2017 to 2020 | no | no | no | no | yes | no | no |
| 406 (Egypt) I | 1996 to 2008 | no | no | no | no | yes | no | no |
| 405 (Iran) I | 1992 to 2022 | no | no | no | no | yes | no | no |
| Pars I | 2000 to 2024 | no | yes | no | no | yes | no | no |
| Roa I | 1998 to 2012 | no | partly | no | no | yes | no | no |
| 206 (Iran) I | from 2001 | no | no | no | no | yes | no | no |

</details>

<details><summary>PGO (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Cévennes I | from 2008 | no | partly | no | no | no | no | no |
| Hemera I | from 2008 | no | yes | no | no | no | no | no |
| Speedster 356 I | 1998 to 2004 | no | no | no | no |  | no | no |
| Speedster II I | from 2002 | no | no | no | no | no | no | no |

</details>

<details><summary>Piaggio (9)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Ape 50 I | from 1965 | no | no | no | no | no | no | no |
| Ape 501 and 601 I | 1978 to 1996 | no | no | no |  |  |  |  |
| Ape Calessino I | 1969 to 2022 | no | no | no | no | no | no | no |
| Ape Classic I | 2006 to 2022 | no | no | no | no | no | no | no |
| Ape TM I | 2000 to 2016 | no | no | no | no | no | no | no |
| M500 I | 2005 to 2005 | no | no | no |  |  |  |  |
| Porter I | 1992 to 2021 | no | yes | no | no | no | no | no |
| Porter NP6 II | from 2021 | no | no | no | no | no | no | no |
| Quargo I | 2004 to 2016 | no | no | no | no | no | no | no |

</details>

<details><summary>Pilgrim (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Bulldog I | 1985 to 1997 | no | no | no |  |  |  |  |
| Family Tourer I | 1989 to 2000 | no | no | no |  |  |  |  |
| Speedster I | from 2002 | no | no | no | no | no | no | no |
| Sumo I | from 1987 | no | no | no | no | no | no | no |

</details>

<details><summary>Pininfarina (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| B95 I | from 2025 | no | no |  | no | no | no | no |
| Battista I | 2022 to 2025 | no | partly |  | no | no | no | no |
| Spidereuropa I | 1981 to 1986 | no | no | no |  |  |  |  |

</details>

<details><summary>Pinzgauer (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 710 / 712 I | 1971 to 1985 | no | no | no |  |  |  |  |

</details>

<details><summary>Plymouth (70)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Reliant K | 1981 to 1989 | yes | partly | no |  |  |  |  |
| Horizon I | 1978 to 1990 | yes | yes | no |  |  |  |  |
| Acclaim I | 1989 to 1995 | yes | partly | no |  |  |  |  |
| Voyager III | 1996 to 2000 | yes | no | no | no |  | yes | partly |
| Neon I | 1995 to 2001 | yes | no | no | no |  | yes | partly |
| Breeze I | 1996 to 2000 | yes | yes | no | no |  | yes | partly |
| Prowler I | 1997 to 2002 | yes | yes | no | no |  | yes | partly |
| Deluxe I | 1933 to 1942 |  | no | no |  |  |  |  |
| Deluxe II | 1946 to 1950 |  | no | no |  |  |  |  |
| Concord I | 1951 to 1952 |  | partly | no |  |  |  |  |
| Cambridge I | 1951 to 1953 |  | no | no |  |  |  |  |
| Cranbrook I | 1951 to 1953 |  | no | no |  |  |  |  |
| Plaza I | 1954 to 1958 |  | no | no |  |  |  |  |
| Savoy I | 1954 to 1954 |  | no | no |  |  |  |  |
| Savoy II | 1955 to 1956 |  | no | no |  |  |  |  |
| Savoy III | 1957 to 1959 |  | no | no |  |  |  |  |
| Savoy IV | 1960 to 1961 |  | no | no |  |  |  |  |
| Savoy V | 1962 to 1964 |  | no | no |  |  |  |  |
| Belvedere I | 1954 to 1954 |  | no | no |  |  |  |  |
| Belvedere II | 1955 to 1956 |  | no | no |  |  |  |  |
| Belvedere III | 1957 to 1959 |  | no | no |  |  |  |  |
| Belvedere IV | 1960 to 1961 |  | no | no |  |  |  |  |
| Belvedere V | 1962 to 1964 |  | no | no |  |  |  |  |
| Belvedere VI | 1965 to 1967 |  | no | no |  |  |  |  |
| Belvedere VII | 1968 to 1970 |  | no | no |  |  |  |  |
| Fury I | 1959 to 1959 |  | no | no |  |  |  |  |
| Fury II | 1960 to 1961 |  | no | no |  |  |  |  |
| Fury III | 1962 to 1964 |  | no | no |  |  |  |  |
| Fury IV | 1965 to 1968 |  | no | no |  |  |  |  |
| Fury V | 1969 to 1973 |  | no | no |  |  |  |  |
| Fury VI | 1974 to 1974 |  | no | no |  |  |  |  |
| Fury VII | 1975 to 1978 |  | no | no |  |  |  |  |
| Gran Fury I | 1975 to 1977 |  | no | no |  |  |  |  |
| Gran Fury II | 1980 to 1981 | no | no | no |  |  |  |  |
| Gran Fury III | 1982 to 1989 | no | no | no |  |  |  |  |
| Satellite I | 1965 to 1967 |  | no | no |  |  |  |  |
| Satellite II | 1968 to 1970 |  | no | no |  |  |  |  |
| Satellite III | 1971 to 1974 |  | no | no |  |  |  |  |
| GTX I to III | 1967 to 1971 |  | no | no |  |  |  |  |
| Road Runner I | 1968 to 1970 |  | no | no |  |  |  |  |
| Road Runner II | 1971 to 1974 |  | no | no |  |  |  |  |
| Road Runner III | 1975 to 1975 |  | no | no |  |  |  |  |
| Barracuda I | 1964 to 1966 |  | no | no |  |  |  |  |
| Barracuda II | 1967 to 1969 |  | no | no |  |  |  |  |
| Barracuda III | 1970 to 1974 |  | no | no |  |  |  |  |
| Valiant I | 1960 to 1962 |  | no | no |  |  |  |  |
| Valiant II | 1963 to 1966 |  | no | no |  |  |  |  |
| Valiant III | 1967 to 1973 |  | no | no |  |  |  |  |
| Valiant IV | 1974 to 1976 |  | no | no |  |  |  |  |
| Duster I | 1970 to 1976 |  | yes | no |  |  |  |  |
| Volaré I | 1976 to 1980 |  | partly | no |  |  |  |  |
| Caravelle E | 1983 to 1988 | no | yes | no |  |  |  |  |
| Turismo I | 1982 to 1987 | no | partly | no |  |  |  |  |
| Scamp (Pickup) I | 1983 to 1983 | no | no | no |  |  |  |  |
| Sundance I | 1987 to 1994 | yes | yes | no |  |  |  |  |
| Laser I | 1990 to 1994 | yes | partly | no |  |  |  |  |
| Voyager I | 1984 to 1990 | yes | no | no |  |  |  |  |
| Voyager II | 1991 to 1995 | yes | no | no |  |  |  |  |
| Voyager (Bus) B | 1974 to 1983 | no | no | no |  |  |  |  |
| Champ I | 1979 to 1982 | yes | no | no |  |  |  |  |
| Colt IV | 1983 to 1984 | no | no | no |  |  |  |  |
| Colt V | 1985 to 1988 | yes | no | no |  |  |  |  |
| Colt VI | 1989 to 1992 | yes | no | no |  |  |  |  |
| Colt VII | 1993 to 1995 | yes | no | no |  |  |  |  |
| Cricket I | 1971 to 1973 |  | partly | no |  |  |  |  |
| Sapporo I | 1978 to 1983 | no | partly | no |  |  |  |  |
| Trail Duster I | 1974 to 1981 | no | no | no |  |  |  |  |
| Arrow Truck I | 1979 to 1982 | no | no | no |  |  |  |  |
| Conquest I | 1984 to 1986 | yes | no | no |  |  |  |  |
| Arrow I | 1976 to 1980 |  | no | no |  |  |  |  |

</details>

<details><summary>Polaris (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Slingshot I | from 2014 | no | yes | no | no | no | no | no |

</details>

<details><summary>Polarsun (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Century I | 2005 to 2009 | no | partly | no | no | no | no | no |

</details>

<details><summary>Polestar (5)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Polestar 1 I | 2019 to 2021 | yes | yes | no | no | yes | yes | no |
| Polestar 2 I | from 2020 | yes | yes |  | yes | yes | yes | no |
| Polestar 3 I | from 2024 | yes | yes |  | no | yes | yes | no |
| Polestar 4 I | from 2024 | yes | yes |  | yes | yes | yes | no |
| Polestar 5 I | from 2026 | yes | yes |  | no | yes | yes | no |

</details>

<details><summary>Polonez (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Caro / Atu I | 1991 to 2002 | no | no | no | no |  | no | no |

</details>

<details><summary>Polski Fiat (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 125p I | 1967 to 1991 | no | yes | no |  |  |  |  |
| 126p I | 1973 to 2000 | no | partly | no |  |  |  |  |

</details>

<details><summary>Pontiac (96)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Firebird III | 1982 to 1992 | no | no | no |  |  |  |  |
| Firebird IV | 1993 to 2002 | yes | no | no | no |  | yes | no |
| Fiero I | 1984 to 1988 | no | yes | no |  |  |  |  |
| Grand Am IV | 1992 to 1998 | yes | no | no | no |  | yes | no |
| Grand Am V | 1999 to 2005 | yes | no | no | no |  | yes | partly |
| Grand Prix V | 1988 to 1996 | yes | no | no |  |  |  |  |
| Grand Prix VI | 1997 to 2003 | yes | no | no | no |  | yes | partly |
| Grand Prix VII | 2004 to 2008 | yes | no | no | no | yes | yes | partly |
| Bonneville IX | 2000 to 2005 | yes | no | no | no |  | yes | partly |
| Sunfire I | 1995 to 2005 | yes | partly | no | no |  | yes | partly |
| Trans Sport II | 1997 to 2005 | yes | no | no | no |  | yes | partly |
| Aztek I | 2001 to 2005 | yes | yes | no | no |  | yes | partly |
| Vibe I | 2003 to 2008 | yes | no | no | no | yes | yes | partly |
| Vibe II | 2009 to 2010 | yes | no | no | no | yes | yes | partly |
| G6 I | 2005 to 2010 | yes | yes | no | no | yes | yes | partly |
| Solstice I | 2006 to 2010 | yes | yes | no | no | yes | yes | partly |
| GTO V | 2004 to 2006 | yes | yes | no | no |  | yes | partly |
| G8 I | 2008 to 2009 | yes | yes | no | no | yes | yes | partly |
| Torrent I | 2006 to 2009 | yes | partly | no | no | yes | yes | no |
| G3 I | 2009 to 2009 | yes | no | no | no | yes | yes | no |
| G5 I | 2007 to 2009 | yes | partly | no | no | yes | yes | no |
| Montana I | 1999 to 2005 | yes | no | no | no |  | yes | no |
| Montana SV6 II | 2005 to 2009 | no | no | no | no | yes | yes | no |
| 6 Series 6 | 1935 to 1940 |  | no | no |  |  |  |  |
| Eight Series 8 | 1933 to 1940 |  | no | no |  |  |  |  |
| Torpedo I | 1940 to 1948 |  | no | no |  |  |  |  |
| Streamliner I | 1941 to 1951 |  | no | no |  |  |  |  |
| Chieftain I | 1949 to 1954 |  | no | no |  |  |  |  |
| Chieftain II | 1955 to 1957 |  | no | no |  |  |  |  |
| Chieftain III | 1958 to 1958 |  | no | no |  |  |  |  |
| Pathfinder I | 1953 to 1958 |  | no | no |  |  |  |  |
| Star Chief I | 1954 to 1966 |  | no | no |  |  |  |  |
| Safari I | 1955 to 1957 |  | no | no |  |  |  |  |
| Safari II | 1987 to 1989 | no | no | no |  |  |  |  |
| Bonneville I | 1958 to 1958 |  | no | no |  |  |  |  |
| Bonneville II | 1959 to 1960 |  | no | no |  |  |  |  |
| Bonneville III | 1961 to 1964 |  | no | no |  |  |  |  |
| Bonneville IV | 1965 to 1970 |  | no | no |  |  |  |  |
| Bonneville V | 1971 to 1976 |  | no | no |  |  |  |  |
| Bonneville VI | 1977 to 1981 | yes | no | no |  |  |  |  |
| Bonneville VII | 1982 to 1986 | yes | no | no |  |  |  |  |
| Bonneville VIII | 1987 to 1991 | yes | no | no |  |  |  |  |
| Bonneville 1992 | 1992 to 1999 | yes | no | no | no |  | yes | no |
| Catalina I | 1959 to 1960 |  | no | no |  |  |  |  |
| Catalina II | 1961 to 1964 |  | no | no |  |  |  |  |
| Catalina III | 1965 to 1970 |  | no | no |  |  |  |  |
| Catalina IV | 1971 to 1976 |  | no | no |  |  |  |  |
| Catalina V | 1977 to 1981 | no | no | no |  |  |  |  |
| Ventura I | 1960 to 1970 |  | no | no |  |  |  |  |
| Ventura II | 1971 to 1977 |  | no | no |  |  |  |  |
| Executive I | 1966 to 1970 |  | yes | no |  |  |  |  |
| 2+2 I | 1964 to 1967 |  | partly | no |  |  |  |  |
| Parisienne I | 1959 to 1960 |  | no | no |  |  |  |  |
| Parisienne II | 1961 to 1964 |  | no | no |  |  |  |  |
| Parisienne III | 1965 to 1970 |  | no | no |  |  |  |  |
| Parisienne IV | 1971 to 1976 |  | no | no |  |  |  |  |
| Parisienne V | 1977 to 1986 | no | no | no |  |  |  |  |
| Grand Ville I | 1971 to 1975 |  | partly | no |  |  |  |  |
| Grand Safari I | 1971 to 1976 |  | no | no |  |  |  |  |
| Grand Safari II | 1977 to 1978 |  | no | no |  |  |  |  |
| Grand Prix I | 1962 to 1964 |  | no | no |  |  |  |  |
| Grand Prix II | 1965 to 1968 |  | no | no |  |  |  |  |
| Grand Prix III | 1969 to 1972 |  | no | no |  |  |  |  |
| Grand Prix IV | 1973 to 1977 |  | no | no |  |  |  |  |
| Grand Prix IVb | 1978 to 1987 | no | no | no |  |  |  |  |
| Grand Am I | 1973 to 1975 |  | no | no |  |  |  |  |
| Grand Am II | 1978 to 1980 |  | no | no |  |  |  |  |
| Grand Am III | 1985 to 1991 | no | no | no |  |  |  |  |
| Tempest I | 1961 to 1963 |  | no | no |  |  |  |  |
| Tempest II | 1964 to 1967 |  | no | no |  |  |  |  |
| Tempest III | 1968 to 1970 |  | no | no |  |  |  |  |
| Tempest (Canada) I | 1987 to 1991 | no | no | no |  |  |  |  |
| LeMans I | 1961 to 1963 |  | no | no |  |  |  |  |
| LeMans II | 1964 to 1967 |  | no | no |  |  |  |  |
| LeMans III | 1968 to 1972 |  | no | no |  |  |  |  |
| LeMans IV | 1973 to 1977 |  | no | no |  |  |  |  |
| LeMans V | 1978 to 1981 | no | no | no |  |  |  |  |
| LeMans VI | 1988 to 1993 | no | no | no |  |  |  |  |
| GTO I | 1964 to 1967 |  | no | no |  |  |  |  |
| GTO II | 1968 to 1972 |  | no | no |  |  |  |  |
| GTO III | 1973 to 1973 |  | no | no |  |  |  |  |
| GTO IV | 1974 to 1974 |  | no | no |  |  |  |  |
| Firebird I | 1967 to 1969 |  | no | no |  |  |  |  |
| Firebird II | 1970 to 1981 | no | no | no |  |  |  |  |
| Astre I | 1973 to 1977 |  | yes | no |  |  |  |  |
| Phoenix I | 1977 to 1979 |  | no | no |  |  |  |  |
| Phoenix II | 1980 to 1984 | no | no | no |  |  |  |  |
| Sunbird I | 1976 to 1980 |  | no | no |  |  |  |  |
| Sunbird II | 1982 to 1987 | no | no | no |  |  |  |  |
| Sunbird III | 1988 to 1994 | no | no | no |  |  |  |  |
| 1000 I | 1981 to 1987 | no | no | no |  |  |  |  |
| 6000 I | 1982 to 1991 | no | yes | no |  |  |  |  |
| Firefly I | 1985 to 1988 | no | no | no |  |  |  |  |
| Sunrunner I | 1989 to 1998 | no | no | no | no |  | yes | no |
| Trans Sport I | 1990 to 1996 | no | no | no | no |  | yes | no |
| Matiz M200 | 2006 to 2009 | no | no | no | no | yes | yes | no |

</details>

<details><summary>Porsche (42)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 911 G-Modell | 1973 to 1989 | yes | no | no |  |  |  |  |
| 911 964 | 1989 to 1994 | yes | yes | no |  |  |  |  |
| 911 993 | 1993 to 1998 | yes | yes | no | yes |  | yes | no |
| 911 996 | 1997 to 2006 | yes | yes | no | yes |  | yes | no |
| 911 997 | 2004 to 2012 | yes | partly | no | yes | yes | yes | partly |
| 911 991 | 2011 to 2019 | yes | yes | no | yes | yes | yes | partly |
| 911 992 | from 2019 | yes | yes | no | yes | yes | yes | partly |
| 924 I | 1976 to 1988 | yes | partly | no |  |  |  |  |
| 944 I | 1982 to 1991 | yes | yes | no |  |  |  |  |
| 928 I | 1977 to 1995 | yes | yes | no |  |  |  |  |
| 968 I | 1991 to 1995 | yes | partly | no |  |  |  |  |
| Boxster 986 | 1996 to 2004 | yes | yes | no | no |  | yes | no |
| Boxster 987 | 2004 to 2012 | yes | partly | no | no | yes | yes | partly |
| Boxster 981 | 2012 to 2016 | yes | yes | no | no | yes | yes | partly |
| 718 Boxster 982 | 2016 to 2025 | yes | yes | no | yes | yes | yes | partly |
| Cayman 987c | 2005 to 2012 | yes | yes | no | partly | yes | yes | partly |
| Cayman 981c | 2013 to 2016 | yes | yes | no | yes | yes | yes | partly |
| 718 Cayman 982c | 2016 to 2025 | yes | yes | no | yes | yes | yes | partly |
| Cayenne 9PA | 2002 to 2010 | yes | yes | no | partly | yes | yes | no |
| Cayenne 92A | 2010 to 2018 | yes | yes | no | yes | yes | yes | partly |
| Cayenne 9Y0 | from 2017 | yes | yes | no | yes | yes | yes | partly |
| Panamera 970 | 2009 to 2016 | yes | yes | no | yes | yes | yes | partly |
| Panamera 971 | 2016 to 2024 | yes | yes | no | yes | yes | yes | partly |
| Panamera 972 | from 2024 | yes | yes | no | yes | yes | yes | partly |
| Macan 95B | 2014 to 2026 | yes | yes | no | yes | yes | yes | partly |
| Macan Electric XAB | from 2024 | yes | no |  | yes | yes | yes | partly |
| Taycan J1 | from 2019 | yes | yes |  | partly | yes | yes | partly |
| Carrera GT 980 | 2003 to 2006 | yes | yes | no | no |  | yes | no |
| 918 Spyder 918 | 2013 to 2015 | yes | yes | no | no | yes | yes | no |
| Cayenne Electric I | from 2026 | yes | no |  | no | yes | yes | no |
| 356 Vor-A | 1948 to 1955 |  | no | no |  |  |  |  |
| 356 A | 1955 to 1959 |  | no | no |  |  |  |  |
| 356 B | 1959 to 1963 |  | no | no |  |  |  |  |
| 356 C | 1963 to 1965 |  | no | no |  |  |  |  |
| 550 Spyder I | 1953 to 1956 |  | no | no |  |  |  |  |
| 904 I | 1964 to 1965 |  | partly | no |  |  |  |  |
| 911 Urmodell | 1964 to 1973 |  | no | no |  |  |  |  |
| 912 I | 1965 to 1969 |  | no | no |  |  |  |  |
| 912 E | 1975 to 1976 |  | no | no |  |  |  |  |
| 914 I | 1969 to 1976 |  | yes | no |  |  |  |  |
| 959 I | 1986 to 1993 | yes | yes | no |  |  |  |  |
| 911 GT1 Straßenversion | 1996 to 1999 | no | no | no |  |  |  |  |

</details>

<details><summary>Portaro (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 240 to 280 I | 1975 to 1995 | no | no | no |  |  |  |  |

</details>

<details><summary>Praga (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Bohema I | from 2023 | no | no | no | no | no | no | no |
| R1 I | from 2012 | no | partly | no | no | no | no | no |

</details>

<details><summary>Prince (6)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Gloria BLSI | 1959 to 1963 |  | no | no |  |  |  |  |
| Gloria S40 | 1962 to 1967 |  | no | no |  |  |  |  |
| Sedan AISH | 1952 to 1957 |  | partly | no |  |  |  |  |
| Skyline ALSI | 1957 to 1963 |  | no | no |  |  |  |  |
| Skyline S50 | 1963 to 1968 |  | no | no |  |  |  |  |
| Skyway I | 1957 to 1967 |  | no | no |  |  |  |  |

</details>

<details><summary>Protea (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Protea I | 1957 to 1958 |  | no | no |  |  |  |  |

</details>

<details><summary>Proton (31)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Saga III | from 2016 | no | no | no | no | no | no | partly |
| X70 I | from 2018 | no | yes | no | no | no | no | partly |
| X50 I | from 2020 | no | yes | no | no | no | no | partly |
| X90 I | from 2023 | no | no | no | no | no | no | partly |
| e.MAS 7 I | from 2024 | no | yes |  | no | no | no | partly |
| Saga C20 | 1985 to 2008 | yes | no | no | no | no | no | no |
| Saga BT | 2008 to 2016 | no | no | no | no | no | no | no |
| Saga P2-14A | from 2025 | no | no | no | no | no | no | no |
| Wira C90 | 1993 to 2009 | yes | partly | no | no | no | no | no |
| Satria C90 | 1994 to 2005 | yes | no | no | no |  | no | no |
| Satria Neo BS | 2006 to 2015 | no | no | no | no | no | no | no |
| Putra C90 | 1996 to 2004 | no | yes | no | no |  | no | no |
| Perdana I | 1995 to 2010 | no | no | no | no | no | no | no |
| Perdana II | 2013 to 2020 | no | no | no | no | no | no | no |
| Tiara I | 1996 to 2000 | no | no | no | no |  | no | no |
| Juara I | 2001 to 2004 | no | yes | no | no |  | no | no |
| Waja I | 2000 to 2011 | no | yes | no | no | no | no | no |
| Arena C90 | 2002 to 2009 | yes | yes | no | no | no | no | no |
| Gen-2 CM | 2004 to 2012 | no | yes | no | no | no | no | no |
| Savvy I | 2005 to 2011 | no | yes | no | no | no | no | no |
| Persona CM | 2007 to 2016 | no | no | no | no | no | no | no |
| Persona BH | 2016 to 2026 | no | no | no | no | no | no | no |
| Exora I | 2009 to 2023 | no | yes | no | no | no | no | no |
| Inspira I | 2010 to 2015 | no | yes | no | no | no | no | no |
| Prevé I | 2012 to 2018 | no | yes | no | no | no | no | no |
| Suprima S I | 2013 to 2019 | no | yes | no | no | no | no | no |
| Iriz P2-30A | 2014 to 2025 | no | yes | no | no | no | no | no |
| Ertiga ZE | 2016 to 2019 | no | yes | no | no | no | no | no |
| S70 I | from 2023 | no | no | no | no | no | no | no |
| e.MAS 5 E22H | from 2025 | no | no |  | no | no | no | no |
| e.MAS 7 PHEV P145 | from 2026 | no | no | no | no | no | no | no |

</details>

<details><summary>Puma (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| GT DKW and VW | 1967 to 1970 |  | no | no |  |  |  |  |
| GTB I | 1974 to 1987 | no | partly | no |  |  |  |  |
| GTE I | 1970 to 1980 |  | no | no |  |  |  |  |

</details>

<details><summary>Purvis (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Eureka I | 1974 to 1991 | no | partly | no |  |  |  |  |

</details>

<details><summary>Qiantu (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| K50 I | 2018 to 2020 | no | no |  | no | no | no | no |

</details>

<details><summary>Qingling (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Taga I | from 2017 | no | yes | no | no | no | no | no |

</details>

<details><summary>Qoros (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 3 I | 2013 to 2020 | no | no | no | no | no | no | no |
| 5 I | 2016 to 2020 | no | yes | no | no | no | no | no |
| 7 I | 2020 to 2022 | no | no | no | no | no | no | no |

</details>

<details><summary>Qvale (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Mangusta I | 1999 to 2002 | no | yes | no | no |  | no | no |

</details>

<details><summary>Radar (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| RD6 I | from 2022 | yes | no | no | no | no | no | no |

</details>

<details><summary>Ram (17)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 1500 IV | 2009 to 2024 | yes | yes | no | yes | yes | yes | partly |
| 1500 V | from 2019 | yes | yes | no | yes | yes | yes | partly |
| 2500 IV | 2010 to 2018 | yes | no | no | yes | yes | yes | partly |
| 2500 V | from 2019 | yes | no | no | yes | yes | yes | partly |
| ProMaster I | from 2014 | yes | no | no | yes | yes | yes | partly |
| ProMaster City I | 2015 to 2022 | yes | no | no | no | yes | yes | no |
| ProMaster City II | from 2027 | no | no | no | no | yes | yes | no |
| Cargo Van I | 2012 to 2015 | yes | no | no | no | yes | yes | no |
| 700 II | from 2020 | yes | no | no | no | yes | yes | no |
| 1000 I | from 2018 | yes | no | no | no | yes | yes | no |
| 1200 (Emirates) I | 2016 to 2019 | no | no | no | no | yes | yes | no |
| 1200 (Mexico) II | from 2025 | no | no | no | no | yes | yes | no |
| Dakota (South America) IV | from 2025 | no | no | no | no | yes | yes | no |
| ProMaster Rapid I | from 2014 | yes | no | no | no | yes | yes | no |
| V700 City I | from 2018 | no | no | no | no | yes | yes | no |
| 700 I | 2015 to 2021 | yes | no | no | no | yes | yes | no |
| Rampage I | from 2023 | no | no | no | no | yes | yes | no |

</details>

<details><summary>Rambler (5)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| American I to III | 1958 to 1969 |  | no | no |  |  |  |  |
| Classic I and II | 1961 to 1966 |  | no | no |  |  |  |  |
| Marlin I | 1965 to 1967 |  | no | no |  |  |  |  |
| Rebel I | 1957 to 1960 |  | no | no |  |  |  |  |
| Six I | 1956 to 1960 |  | no | no |  |  |  |  |

</details>

<details><summary>Rastrojero (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Rastrojero I | 1952 to 1969 |  | no | no |  |  |  |  |
| Rastrojero II | 1969 to 1979 |  | no | no |  |  |  |  |

</details>

<details><summary>Ravon (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Nexia R3 T250 | 2016 to 2020 | no | no | no | no | no | no | no |
| R2 M300 | 2016 to 2020 | no | yes | no | no | no | no | no |
| R4 I | 2016 to 2020 | no | yes | no | no | no | no | no |

</details>

<details><summary>Rayton Fissore (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Magnum I | 1985 to 1998 | no | no | no | no |  | no | no |

</details>

<details><summary>Reliant (13)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Regal I | 1952 to 1973 |  | no | no |  |  |  |  |
| Sabre I | 1961 to 1964 |  | no | no |  |  |  |  |
| Rebel I | 1964 to 1974 |  | no | no |  |  |  |  |
| Scimitar GT SE4 | 1964 to 1970 |  | no | no |  |  |  |  |
| Scimitar GTE SE5 | 1968 to 1975 |  | no | no |  |  |  |  |
| Scimitar GTE SE6 | 1975 to 1986 | no | no | no |  |  |  |  |
| Scimitar GTC  | 1980 to 1986 | no | no | no |  |  |  |  |
| Robin I | 1973 to 1981 | no | no | no |  |  |  |  |
| Kitten I | 1975 to 1982 | no | no | no |  |  |  |  |
| Rialto I | 1982 to 1996 | no | no | no |  |  |  |  |
| Fox I | 1983 to 1990 | no | no | no |  |  |  |  |
| Scimitar SS1 I | 1984 to 1995 | no | no | no |  |  |  |  |
| Robin II | 1989 to 2002 | no | no | no | no |  | no | no |

</details>

<details><summary>Renault (103)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 4 R4 | 1961 to 1992 | no | partly | no |  |  |  |  |
| 5 I | 1972 to 1985 | no | partly | no |  |  |  |  |
| 5 II | 1984 to 1996 | yes | no | no |  |  |  |  |
| 9 I | 1981 to 1989 | no | partly | no |  |  |  |  |
| 18 I | 1978 to 1986 | no | yes | no |  |  |  |  |
| 19 I | 1988 to 1996 | yes | yes | no |  |  |  |  |
| 21 I | 1986 to 1995 | no | partly | no |  |  |  |  |
| 25 I | 1984 to 1992 | no | partly | no |  |  |  |  |
| Fuego I | 1980 to 1986 | no | yes | no |  |  |  |  |
| Espace I | 1984 to 1991 | no | yes | no |  |  |  |  |
| Espace II | 1991 to 1996 | no | yes | no |  |  |  |  |
| Espace III | 1996 to 2002 | no | partly | no | no |  | no | no |
| Espace IV | 2002 to 2015 | yes | yes | no | no | yes | no | no |
| Espace V | 2015 to 2023 | yes | yes | no | no | yes | no | no |
| Espace VI | from 2023 | yes | yes | no | no | yes | no | no |
| Clio I | 1990 to 1998 | yes | partly | no | yes |  | no | no |
| Clio II | 1998 to 2012 | yes | partly | no | yes | yes | no | yes |
| Clio III | 2005 to 2014 | yes | partly | yes | yes | yes | no | yes |
| Clio IV | 2012 to 2021 | yes | yes | yes | yes | yes | no | no |
| Clio V | 2019 to 2026 | yes | yes | no | yes | yes | no | no |
| Clio VI | from 2025 | yes | yes | no | yes | yes | no | no |
| Twingo I | 1993 to 2007 | yes | yes | no | yes |  | no | no |
| Twingo II | 2007 to 2014 | yes | yes | no | yes | yes | no | no |
| Twingo III | 2014 to 2024 | yes | yes | no | yes | yes | no | no |
| Twingo IV | from 2026 | yes | yes |  | no | yes | no | no |
| Mégane I | 1995 to 2003 | yes | partly | no | yes |  | no | no |
| Scénic I | 1996 to 2003 | yes | partly | no | yes |  | no | no |
| Mégane II | 2002 to 2009 | yes | partly | no | yes | yes | no | no |
| Scénic II | 2003 to 2009 | yes | yes | no | yes | yes | no | no |
| Mégane III | 2008 to 2016 | yes | yes | no | yes | yes | no | no |
| Scénic III | 2009 to 2016 | yes | yes | no | yes | yes | no | no |
| Mégane IV | 2016 to 2024 | yes | yes | no | yes | yes | no | no |
| Scénic IV | 2016 to 2023 | yes | yes | no | yes | yes | no | no |
| Mégane E-Tech I | from 2022 | yes | yes |  | yes | yes | no | no |
| Scenic E-Tech V | from 2024 | yes | yes |  | no | yes | no | no |
| Laguna I | 1993 to 2001 | yes | partly | no | no |  | no | no |
| Laguna II | 2001 to 2007 | yes | partly | no | partly |  | no | no |
| Laguna III | 2007 to 2015 | yes | partly | no | yes | yes | no | no |
| Safrane I | 1992 to 2000 | no | partly | no | no |  | no | no |
| Vel Satis I | 2001 to 2009 | no | yes | no | no | yes | no | no |
| Avantime I | 2001 to 2003 | no | yes | no | no |  | no | no |
| Modus I | 2004 to 2012 | yes | yes | no | no | yes | no | no |
| Kangoo I | 1997 to 2008 | yes | partly | no | no | yes | no | no |
| Kangoo II | 2008 to 2021 | yes | yes | no | no | yes | no | no |
| Kangoo III | from 2021 | yes | yes | no | no | yes | no | no |
| Trafic I | 1980 to 2001 | no | no | no |  |  |  |  |
| Trafic II | 2001 to 2014 | no | partly | no | yes | yes | no | no |
| Trafic III | from 2014 | yes | yes | no | yes | yes | no | no |
| Master I | 1980 to 1997 | no | no | no |  |  |  |  |
| Master II | 1997 to 2010 | yes | no | no | no | yes | no | no |
| Master III | 2010 to 2024 | yes | yes | no | no | yes | no | no |
| Master IV | from 2024 | yes | yes | no | no | yes | no | no |
| Koleos I | 2008 to 2015 | yes | partly | no | no | yes | no | no |
| Koleos II | 2016 to 2023 | yes | yes | no | no | yes | no | no |
| Captur I | 2013 to 2019 | yes | yes | no | yes | yes | no | no |
| Captur II | from 2019 | yes | yes | no | yes | yes | no | no |
| Kadjar I | 2015 to 2022 | yes | yes | no | yes | yes | no | no |
| Austral I | from 2022 | yes | yes | no | no | yes | no | no |
| Arkana I | from 2019 | yes | yes | no | no | yes | no | no |
| Rafale I | from 2024 | yes | yes | no | no | yes | no | no |
| Symbioz I | from 2024 | yes | yes | no | yes | yes | no | no |
| Zoe I | 2012 to 2024 | yes | yes |  | yes | yes | no | no |
| 5 E-Tech I | from 2024 | yes | yes |  | yes | yes | no | no |
| 4 E-Tech I | from 2025 | yes | yes |  | no | yes | no | no |
| Fluence I | 2009 to 2016 | yes | partly | no | no | yes | no | no |
| Wind I | 2010 to 2013 | no | yes | no | no | yes | no | no |
| Express II | 2021 to 2024 | yes | yes | no | no | yes | no | no |
| Talisman I | 2015 to 2022 | yes | yes | no | no | yes | no | no |
| Duster I | 2010 to 2022 | yes | no | no | yes | yes | no | no |
| Duster II | from 2018 | no | no | no | partly | yes | no | no |
| Twizy I | 2012 to 2023 | yes | partly |  | no | yes | no | no |
| Latitude I | 2010 to 2015 | yes | yes | no | no | yes | no | no |
| City K-ZE I | from 2019 | no | partly |  | no | yes | no | no |
| Kwid I | from 2015 | yes | yes | no | no | yes | no | no |
| Duster III | from 2024 | no | no | no | partly | yes | no | no |
| Kardian I | from 2023 | no | yes | no | no | yes | no | no |
| Boreal I | from 2025 | no | partly | no | no | yes | no | no |
| Oroch I | 2015 to 2026 | yes | no | no | no | yes | no | no |
| Niagara I | from 2026 | no | no | no | no | yes | no | no |
| Triber I | from 2019 | no | yes | no | no | yes | no | no |
| Kiger I | from 2021 | no | yes | no | no | yes | no | no |
| Filante I | from 2026 | no | yes | no | no | yes | no | no |
| Sandero I | 2007 to 2019 | yes | no | no | no | yes | no | no |
| Sandero II | from 2013 | yes | no | no | no | yes | no | no |
| Logan I | 2005 to 2015 | yes | no | no | no | yes | no | no |
| Logan II | from 2013 | yes | no | no | no | yes | no | no |
| Tondar 90 I | 2007 to 2021 | no | no | no | no | yes | no | no |
| Symbol I | 1999 to 2008 | yes | no | no | no | yes | no | no |
| Symbol II | 2008 to 2013 | yes | no | no | no | yes | no | no |
| Symbol III | 2013 to 2021 | yes | no | no | no | yes | no | no |
| Taliant I | 2021 to 2025 | no | no | no | no | yes | no | no |
| Dokker I | 2012 to 2021 | yes | no | no | no | yes | no | no |
| Kangoo (Argentina) I | 1998 to 2018 | no | partly | no | no | yes | no | no |
| Kangoo (Argentina) II | from 2018 | no | no | no | no | yes | no | no |
| Lodgy I | 2012 to 2022 | yes | no | no | no | yes | no | no |
| Clio Mio I | 2012 to 2017 | no | no | no | no | yes | no | no |
| Twingo (Colombia) I | 1995 to 2012 | no | no | no | no | yes | no | no |
| Mégane (South America) I | 1997 to 2010 | no | no | no | no | yes | no | no |
| Kaptur I | 2016 to 2023 | yes | yes | no | no | yes | no | no |
| Alaskan I | 2016 to 2025 | no | yes | no | no | yes | no | no |
| Scala I | 2010 to 2013 | no | yes | no | no | yes | no | no |
| Scala (India) I | 2012 to 2017 | no | no | no | no | yes | no | no |
| Pulse I | 2012 to 2017 | no | partly | no | no | yes | no | no |

</details>

<details><summary>Renault Samsung (13)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| SM3 I | 2002 to 2014 | yes | no | no | no | no | no | no |
| SM3 II | 2009 to 2020 | no | no | no | no | no | no | no |
| SM5 I | 1998 to 2005 | yes | no | no | no |  | no | no |
| SM5 II | 2005 to 2010 | yes | no | no | no | no | no | no |
| SM5 III | 2009 to 2019 | no | no | no | no | no | no | no |
| SM7 I | 2004 to 2011 | no | no | no | no | no | no | no |
| SM7 II | 2011 to 2019 | no | no | no | no | no | no | no |
| SM6 I | 2016 to 2025 | no | no | no | no | no | no | no |
| QM3 I | 2013 to 2019 | no | yes | no | no | no | no | no |
| QM5 I | 2007 to 2016 | no | no | no | no | no | no | no |
| QM6 I | 2016 to 2025 | no | no | no | no | no | no | no |
| XM3 I | 2020 to 2024 | no | no | no | no | no | no | no |
| Grand Koleos I | from 2024 | no | no | no | no | no | no | no |

</details>

<details><summary>Reva (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Reva I | 2001 to 2012 | no | no |  | no | no | no | no |

</details>

<details><summary>Riley (9)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Nine I | 1930 to 1938 |  | no | no |  |  |  |  |
| 12/4 I | 1935 to 1938 |  | no | no |  |  |  |  |
| RM I | 1945 to 1955 |  | no | no |  |  |  |  |
| Pathfinder I | 1953 to 1957 |  | no | no |  |  |  |  |
| Two-Point-Six I | 1957 to 1959 |  | no | no |  |  |  |  |
| One-Point-Five I | 1957 to 1965 |  | no | no |  |  |  |  |
| 4 I | 1959 to 1969 |  | no | no |  |  |  |  |
| Elf I | 1961 to 1969 |  | no | no |  |  |  |  |
| Kestrel 1965 | 1965 to 1969 |  | no | no |  |  |  |  |

</details>

<details><summary>Rimac (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Concept One I | 2013 to 2016 | no | yes |  | no | no | no | no |
| Nevera I | 2022 to 2026 | no | yes |  | no | no | no | no |

</details>

<details><summary>Rising (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| F7 I | from 2022 | no | no |  | no | no | no | no |
| R7 I | from 2022 | no | no |  | no | no | no | no |

</details>

<details><summary>Rivian (5)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| R1T I | from 2021 | yes | partly |  | no | no | no | no |
| R1S I | from 2021 | yes | no |  | no | no | no | no |
| R2 I | from 2027 | no | no |  | no | no | no | no |
| EDV I | from 2021 | yes | no |  | no | no | no | no |
| RCV I | from 2023 | no | no |  | no | no | no | no |

</details>

<details><summary>Roding (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Roadster 23 I | 2012 to 2013 | no | no | no | no | no | no | no |

</details>

<details><summary>Roewe (23)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 350 I | 2010 to 2014 | no | yes | no | no | no | no | no |
| 550 I | 2008 to 2014 | no | yes | no | no | no | no | no |
| 750 I | 2006 to 2016 | no | yes | no | no | no | no | no |
| 950 I | 2012 to 2022 | no | partly | no | no | no | no | no |
| Clever I | 2020 to 2025 | no | yes |  | no | no | no | no |
| D6 I | from 2025 | no | no |  | no | no | no | no |
| D7 I | from 2023 | no | yes | no | no | no | no | no |
| M7 I | from 2025 | no | no | no | no | no | no | no |
| E50 I | 2012 to 2016 | no | yes |  | no | no | no | no |
| i5 I | from 2017 | no | no | no | no | no | no | no |
| i6 I | 2017 to 2025 | no | no | no | no | no | no | no |
| i6 II | from 2026 | no | no | no | no | no | no | no |
| iMAX8 I | from 2020 | no | yes | no | no | no | no | no |
| Jiayue 07 I | from 2026 | no | no | no | no | no | no | no |
| Jing I | from 2022 | no | no | no | no | no | no | no |
| Marvel X I | 2018 to 2026 | no | no |  | no | no | no | no |
| RX3 I | 2017 to 2023 | no | partly | no | no | no | no | no |
| RX5 I | from 2016 | no | no | no | no | no | no | no |
| RX5 II | 2019 to 2023 | no | no | no | no | no | no | no |
| RX5 III | 2022 to 2026 | no | no | no | no | no | no | no |
| RX8 I | from 2018 | no | partly | no | no | no | no | no |
| RX9 I | from 2023 | no | no | no | no | no | no | no |
| W5 I | 2011 to 2017 | no | yes | no | no | no | no | no |

</details>

<details><summary>Rolls-Royce (26)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Silver Spirit I | 1980 to 1998 | yes | partly | no |  |  |  |  |
| Silver Seraph I | 1998 to 2002 | yes | yes | no | no |  | no | no |
| Phantom VII | 2003 to 2017 | yes | partly | no | no | yes | yes | no |
| Ghost I | 2009 to 2020 | yes | yes | no | no | yes | yes | no |
| Wraith I | 2013 to 2023 | yes | yes | no | no | yes | yes | no |
| Phantom VIII | from 2017 | yes | partly | no | no | yes | yes | no |
| Cullinan I | from 2018 | yes | yes | no | no | yes | yes | no |
| Ghost II | from 2020 | yes | yes | no | no | yes | yes | no |
| Spectre I | from 2023 | yes | yes |  | no | yes | yes | no |
| Dawn I | 2015 to 2023 | yes | yes | no | no | yes | yes | no |
| 20/25 I | 1930 to 1936 |  | partly | no |  |  |  |  |
| 25/30 I | 1936 to 1938 |  | partly | no |  |  |  |  |
| Phantom I | 1930 to 1931 |  | partly | no |  |  |  |  |
| Phantom II | 1930 to 1935 |  | partly | no |  |  |  |  |
| Phantom III | 1936 to 1939 |  | partly | no |  |  |  |  |
| Wraith 1938 | 1938 to 1939 |  | no | no |  |  |  |  |
| Silver Wraith I | 1946 to 1958 |  | partly | no |  |  |  |  |
| Silver Dawn 1949 | 1949 to 1955 |  | partly | no |  |  |  |  |
| Phantom IV | 1950 to 1956 |  | yes | no |  |  |  |  |
| Silver Cloud I to III | 1955 to 1966 |  | partly | no |  |  |  |  |
| Phantom V | 1959 to 1968 |  | yes | no |  |  |  |  |
| Silver Shadow I and II | 1965 to 1980 |  | yes | no |  |  |  |  |
| Phantom VI | 1968 to 1990 | no | yes | no |  |  |  |  |
| Corniche I to IV | 1971 to 1995 | yes | no | no |  |  |  |  |
| Camargue I | 1975 to 1986 | no | yes | no |  |  |  |  |
| Corniche 2000 | 1999 to 2002 | yes | no | no | no |  | no | no |

</details>

<details><summary>Rossion (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Q1 I | 2008 to 2018 | no | no | no | no | no | no | no |

</details>

<details><summary>Rover (24)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| SD1 I | 1976 to 1986 | no | yes | no |  |  |  |  |
| 200 I | 1984 to 1989 | no | no | no |  |  |  |  |
| 800 I | 1986 to 1999 | yes | yes | no |  |  |  |  |
| 200 II | 1989 to 1995 | yes | no | no |  |  |  |  |
| 100 I | 1990 to 1998 | yes | partly | no | no |  | no | no |
| 400 I | 1990 to 1995 | yes | no | no |  |  |  |  |
| 600 I | 1993 to 1999 | yes | partly | no | no |  | no | no |
| 200 III | 1995 to 1999 | yes | partly | no | no |  | no | no |
| 400 II | 1995 to 1999 | yes | partly | no | no |  | no | no |
| 75 I | 1999 to 2005 | yes | yes | no | no |  | no | no |
| 25 I | 1999 to 2005 | yes | partly | no | no |  | no | no |
| 45 I | 1999 to 2005 | yes | partly | no | no |  | no | no |
| 10 I | 1930 to 1947 |  | no | no |  |  |  |  |
| 12 I | 1934 to 1948 |  | no | no |  |  |  |  |
| 14 I | 1933 to 1948 |  | partly | no |  |  |  |  |
| 16 I | 1937 to 1948 |  | partly | no |  |  |  |  |
| P3 I | 1948 to 1949 |  | yes | no |  |  |  |  |
| P4 I | 1949 to 1964 |  | yes | no |  |  |  |  |
| P5 I | 1958 to 1973 |  | partly | no |  |  |  |  |
| P6 I | 1963 to 1977 |  | partly | no |  |  |  |  |
| 200 Coupé I | 1992 to 1998 | no | partly | no | no |  | no | no |
| 400 Tourer I | 1994 to 1998 | no | no | no | no |  | no | no |
| Streetwise I | 2003 to 2005 | no | yes | no | no |  | no | no |
| CityRover I | 2003 to 2005 | no | yes | no | no |  | no | no |

</details>

<details><summary>Rox (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 01 I | from 2023 | no | no | no | no | no | no | no |

</details>

<details><summary>Ruf (17)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| BTR I | 1983 to 1989 | no | no | no |  |  |  |  |
| BTR2 I | 1993 to 1998 | no | no | no |  |  |  |  |
| CTR I | 1987 to 1996 | no | yes | no |  |  |  |  |
| CTR Anniversary I | from 2019 | no | partly | no | no | no | no | no |
| CTR2 I | 1995 to 1997 | no | no | no |  |  |  |  |
| CTR3 I | from 2007 | no | partly | no | no | no | no | no |
| R Kompressor I | 2006 to 2009 | no | no | no | no | no | no | no |
| RCT I | 1992 to 1997 | no | no | no |  |  |  |  |
| RGT I | from 2000 | no | no | no | no | no | no | no |
| RK I | 2005 to 2008 | no | no | no | no | no | no | no |
| RTurbo I | 2001 to 2005 | no | no | no | no |  | no | no |
| Rt 12 I | 2004 to 2012 | no | no | no | no | no | no | no |
| RtR I | 2013 to 2017 | no | no | no | no | no | no | no |
| SCR I | 1978 to 1981 | no | no | no |  |  |  |  |
| SCR II | from 2018 | no | no | no | no | no | no | no |
| Turbo Florio I | 2015 to 2020 | no | no | no | no | no | no | no |
| Turbo R I | 1998 to 1998 | no | no | no | no |  | no | no |

</details>

<details><summary>Ruichi (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| EC75 I | from 2024 | no | no |  | no | no | no | no |

</details>

<details><summary>Ruixiang (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Hoen O2 I | from 2023 | no | no |  | no | no | no | no |

</details>

<details><summary>Saab (17)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 900 I | 1978 to 1993 | yes | no | no |  |  |  |  |
| 99 I | 1968 to 1984 | yes | partly | no |  |  |  |  |
| 9000 I | 1984 to 1998 | yes | partly | no |  |  |  |  |
| 900 II | 1993 to 1998 | yes | partly | no | no |  | yes | no |
| 9-3 I | 1998 to 2003 | yes | yes | no | no |  | yes | no |
| 9-5 I | 1997 to 2010 | yes | partly | no | no | no | yes | no |
| 9-3 II | 2002 to 2014 | yes | yes | no | no | no | yes | no |
| 9-7X I | 2005 to 2009 | yes | yes | no | no | no | yes | no |
| 9-5 II | 2010 to 2012 | yes | partly | no | no | no | yes | no |
| 9-4X I | 2011 to 2012 | yes | yes | no | no | no | yes | no |
| 92 I | 1949 to 1957 |  | yes | no |  |  |  |  |
| 96 I | 1960 to 1980 |  | yes | no |  |  |  |  |
| Sonett II | 1966 to 1969 |  | no | no |  |  |  |  |
| Sonett III | 1970 to 1974 |  | no | no |  |  |  |  |
| 90 I | 1984 to 1987 | yes | yes | no |  |  |  |  |
| 600 I | 1980 to 1982 | no | no | no |  |  |  |  |
| 9-2X I | 2004 to 2006 | yes | yes | no | no |  | yes | no |

</details>

<details><summary>Sabra (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Sport I | 1961 to 1968 |  | partly | no |  |  |  |  |

</details>

<details><summary>Saipa (7)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Atlas I | from 2023 | no | no | no | no | no | no | no |
| Pride I | 1993 to 2020 | no | no | no | no | no | no | no |
| 151 I | from 2011 | no | no | no | no | no | no | no |
| Tiba I | 2009 to 2022 | no | partly | no | no | no | no | no |
| Saina I | from 2016 | no | no | no | no | no | no | no |
| Quik I | from 2018 | no | no | no | no | no | no | no |
| Shahin I | from 2020 | no | partly | no | no | no | no | no |

</details>

<details><summary>Saleen (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 302 I | 2007 to 2009 | no | no | no | no | no | no | no |
| S281 I | 1996 to 2010 | no | no | no | no | no | no | no |
| S7 I | 2000 to 2009 | no | yes | no | no | no | no | no |

</details>

<details><summary>Santa Matilde (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| SM 4.1 I | 1978 to 1995 | no | no | no |  |  |  |  |
| SM Cabriolet I | 1984 to 1990 | no | no | no |  |  |  |  |

</details>

<details><summary>Santana (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 2500 I | 1983 to 1994 | no | no | no |  |  |  |  |
| 400 I | from 2025 | no | no | no | no | no | no | no |
| 88 / 109 Series II to III | 1958 to 1983 | no | no | no |  |  |  |  |
| PS-10 I | 2002 to 2011 | no | partly | no | no | no | no | no |

</details>

<details><summary>Sao Penza (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 323 BF | 1991 to 1993 | no | no | no |  |  |  |  |

</details>

<details><summary>Saturn (10)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| S-Series I | 1991 to 2002 | yes | no | no | no |  | yes | no |
| L-Series I | 2000 to 2005 | yes | partly | no | no |  | yes | partly |
| Ion I | 2003 to 2007 | yes | no | no | no |  | yes | partly |
| Vue I | 2002 to 2007 | yes | no | no | no |  | yes | partly |
| Vue II | 2008 to 2010 | yes | no | no | no | yes | yes | partly |
| Aura I | 2007 to 2009 | yes | no | no | no | yes | yes | partly |
| Sky I | 2007 to 2010 | yes | yes | no | no | yes | yes | partly |
| Outlook I | 2007 to 2010 | yes | partly | no | no | yes | yes | partly |
| Astra I | 2008 to 2009 | yes | yes | no | no | yes | yes | partly |
| Relay I | 2005 to 2007 | yes | partly | no | no |  | yes | no |

</details>

<details><summary>Scion (10)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| xA XP60 | 2003 to 2006 | yes | no | no | no |  | yes | partly |
| xB XP30 | 2003 to 2006 | yes | no | no | partly |  | yes | partly |
| xB E150 | 2007 to 2015 | yes | no | no | yes | yes | yes | partly |
| tC AT10 | 2004 to 2010 | yes | no | no | partly | yes | yes | partly |
| tC AGT20 | 2010 to 2016 | yes | no | no | yes | yes | yes | partly |
| xD XP110 | 2007 to 2014 | yes | yes | no | no | yes | yes | partly |
| iQ AJ10 | 2011 to 2015 | yes | yes | no | partly | yes | yes | partly |
| FR-S ZN6 | 2012 to 2016 | yes | yes | no | partly | yes | yes | partly |
| iA I | 2015 to 2016 | yes | no | no | no | yes | yes | partly |
| iM E180 | 2015 to 2016 | yes | no | no | no | yes | yes | partly |

</details>

<details><summary>SEAT (44)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Ronda I | 1982 to 1986 | no | yes | no |  |  |  |  |
| Ibiza I | 1984 to 1993 | no | no | no |  |  |  |  |
| Malaga I | 1985 to 1993 | no | yes | no |  |  |  |  |
| Marbella I | 1986 to 1998 | no | yes | no |  |  |  |  |
| Toledo I | 1991 to 1999 | yes | yes | no | no |  | yes | no |
| Ibiza II | 1993 to 2002 | yes | partly | no | yes |  | yes | no |
| Cordoba I | 1993 to 2002 | yes | partly | no | no |  | yes | no |
| Inca I | 1995 to 2003 | yes | yes | no | no |  | yes | no |
| Alhambra I | 1996 to 2010 | yes | no | no | yes | yes | yes | no |
| Arosa I | 1997 to 2004 | yes | yes | no | no |  | yes | no |
| Toledo II | 1998 to 2005 | yes | yes | no | no |  | yes | no |
| Leon I | 1999 to 2006 | yes | yes | no | yes |  | yes | no |
| Ibiza III | 2002 to 2008 | yes | yes | no | yes | yes | yes | no |
| Cordoba II | 2002 to 2009 | yes | partly | no | no | yes | yes | no |
| Altea I | 2004 to 2015 | yes | partly | no | no | yes | yes | partly |
| Toledo III | 2004 to 2009 | yes | yes | no | no | yes | yes | partly |
| Leon II | 2005 to 2012 | yes | yes | no | yes | yes | yes | yes |
| Ibiza IV | 2008 to 2017 | yes | no | no | yes | yes | yes | yes |
| Exeo I | 2008 to 2013 | yes | partly | no | no | yes | yes | no |
| Alhambra II | 2010 to 2020 | yes | yes | no | yes | yes | yes | partly |
| Mii I | 2011 to 2021 | yes | yes | no | yes | yes | yes | partly |
| Toledo IV | 2012 to 2019 | yes | yes | no | no | yes | yes | partly |
| Leon III | 2012 to 2020 | yes | partly | yes | yes | yes | yes | yes |
| Ateca I | from 2016 | yes | yes | no | yes | yes | yes | yes |
| Ibiza V | from 2017 | yes | yes | no | yes | yes | yes | yes |
| Arona I | from 2017 | yes | yes | no | yes | yes | yes | yes |
| Tarraco I | 2018 to 2024 | yes | yes | no | yes | yes | yes | partly |
| Leon IV | from 2020 | yes | no | no | yes | yes | yes | yes |
| 1400 I | 1953 to 1963 |  | yes | no |  |  |  |  |
| 600 I | 1957 to 1973 |  | partly | no |  |  |  |  |
| 1500 I | 1963 to 1973 |  | yes | no |  |  |  |  |
| 850 I | 1966 to 1974 |  | partly | no |  |  |  |  |
| 124 I | 1968 to 1980 |  | yes | no |  |  |  |  |
| 1430 I | 1969 to 1975 |  | yes | no |  |  |  |  |
| 127 I | 1972 to 1982 | no | yes | no |  |  |  |  |
| 132 I | 1973 to 1982 | no | yes | no |  |  |  |  |
| 133 I | 1974 to 1981 | no | yes | no |  |  |  |  |
| 131 I | 1975 to 1984 | no | yes | no |  |  |  |  |
| 1200 Sport I | 1976 to 1979 |  | yes | no |  |  |  |  |
| 128 I | 1976 to 1980 |  | no | no |  |  |  |  |
| Ritmo I | 1979 to 1982 | no | yes | no |  |  |  |  |
| Panda I | 1980 to 1986 | no | yes | no |  |  |  |  |
| Fura I | 1981 to 1986 | no | partly | no |  |  |  |  |
| Terra I | 1987 to 1996 | no | partly | no |  |  |  |  |

</details>

<details><summary>Sebring-Vanguard (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| CitiCar I | 1974 to 1977 |  | partly |  |  |  |  |  |

</details>

<details><summary>Secma (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| F16 I | from 2008 | no | partly | no | no | no | no | no |
| Fun I | 2003 to 2007 | no | no | no |  |  |  |  |
| Fun Buggy I | from 2017 | no | no | no | no | no | no | no |
| Fun Tech I | 1997 to 2005 | no | no | no |  |  |  |  |

</details>

<details><summary>Seres (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| SF5 I | from 2019 | yes | yes | no | no | no | no | no |
| E1 I | from 2023 | no | no |  | no | no | no | no |

</details>

<details><summary>Shanghai (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| SH760 I | 1964 to 1991 | no | yes | no |  |  |  |  |

</details>

<details><summary>Share NGO (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| ZD I | 2019 to 2022 | no | no |  | no | no | no | no |

</details>

<details><summary>Shelby (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Cobra I | 1962 to 1967 |  | no | no |  |  |  |  |
| Mustang I | 1965 to 1971 |  | no | no |  |  |  |  |
| Series 1 I | 1998 to 2005 | no | no | no | no |  | no | no |

</details>

<details><summary>Shineray (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| E3 I | from 2024 | no | no |  | no | no | no | no |
| Jinhaishi I | from 2021 | no | no | no | no | no | no | no |
| Jinhaishi M I | from 2022 | no | no | no | no | no | no | no |

</details>

<details><summary>Shuanghuan (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Laibao I | 2003 to 2010 | no | no | no | no | no | no | no |
| Laiwang I | 1998 to 2003 | no | no | no | no |  | no | no |
| Noble I | 2004 to 2016 | no | yes | no | no | no | no | no |
| SCEO I | 2005 to 2011 | yes | yes | no | no | no | no | no |

</details>

<details><summary>Siam Di Tella (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 1500 I | 1959 to 1966 |  | no | no |  |  |  |  |
| Argenta I | 1961 to 1963 |  | no | no |  |  |  |  |
| Magnette I | 1964 to 1966 |  | no | no |  |  |  |  |
| Traveller I | 1963 to 1966 |  | no | no |  |  |  |  |

</details>

<details><summary>Siata (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 208 I | 1952 to 1955 |  | no | no |  |  |  |  |
| 850 Spring I | 1967 to 1970 |  | no | no |  |  |  |  |
| Daina I | 1950 to 1958 |  | no | no |  |  |  |  |

</details>

<details><summary>Silence (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| S04 I | from 2023 | no | no |  | no | no | no | no |

</details>

<details><summary>Simca (12)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 1000 I | 1961 to 1978 |  | yes | no |  |  |  |  |
| 1000 Coupe I | 1962 to 1971 |  | no | no |  |  |  |  |
| 1100 I | 1967 to 1985 | no | yes | no |  |  |  |  |
| 1300 / 1500 I | 1963 to 1976 |  | partly | no |  |  |  |  |
| 1307 / 1308 C6 | 1975 to 1980 |  | no | no |  |  |  |  |
| 160 / 180 C180 | 1970 to 1981 | no | no | no |  |  |  |  |
| 5 I | 1936 to 1948 |  | yes | no |  |  |  |  |
| 6 I | 1947 to 1950 |  | yes | no |  |  |  |  |
| 8 I | 1938 to 1951 |  | partly | no |  |  |  |  |
| Ariane I | 1957 to 1963 |  | yes | no |  |  |  |  |
| Aronde I to III | 1951 to 1964 |  | partly | no |  |  |  |  |
| Vedette I | 1954 to 1961 |  | partly | no |  |  |  |  |

</details>

<details><summary>Simca do Brasil (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Chambord I | 1958 to 1967 |  | no | no |  |  |  |  |
| Esplanada I | 1966 to 1969 |  | no | no |  |  |  |  |

</details>

<details><summary>Singer (5)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Chamois I | 1964 to 1970 |  | no | no |  |  |  |  |
| Gazelle I to VI | 1956 to 1967 |  | no | no |  |  |  |  |
| Gazelle VII | 1967 to 1970 |  | yes | no |  |  |  |  |
| Vogue I to IV | 1961 to 1966 |  | no | no |  |  |  |  |
| Vogue New Vogue | 1966 to 1970 |  | no | no |  |  |  |  |

</details>

<details><summary>Sinogold (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| GM3 I | 2018 to 2023 | no | no |  | no | no | no | no |

</details>

<details><summary>Sinotruk (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Bolden I | from 2024 | no | no | no | no | no | no | no |
| Pioneer V I | from 2024 | no | no | no | no | no | no | no |
| VGV U70 I | from 2019 | no | no | no | no | no | no | no |

</details>

<details><summary>SiTech (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| DEV1 I | 2018 to 2026 | no | no |  | no | no | no | no |

</details>

<details><summary>Škoda (59)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 105/120/130 Estelle | 1976 to 1990 | no | yes | no |  |  |  |  |
| Favorit 781 | 1987 to 1995 | no | yes | no |  |  |  |  |
| Felicia 6U | 1994 to 2001 | yes | partly | no | no |  | yes | no |
| Octavia I | 1996 to 2010 | yes | partly | no | yes | yes | yes | no |
| Octavia II | 2004 to 2013 | yes | yes | yes | yes | yes | yes | yes |
| Octavia III | 2012 to 2020 | yes | yes | yes | yes | yes | yes | yes |
| Octavia IV | from 2019 | yes | yes | no | yes | yes | yes | yes |
| Fabia I | 1999 to 2007 | yes | partly | no | no |  | yes | no |
| Fabia II | 2007 to 2014 | yes | yes | yes | no | yes | yes | yes |
| Fabia III | 2014 to 2021 | yes | yes | no | no | yes | yes | yes |
| Fabia IV | from 2021 | yes | yes | no | no | yes | yes | yes |
| Roomster I | 2006 to 2015 | yes | partly | no | no | yes | yes | partly |
| Superb I | 2001 to 2008 | yes | yes | no | no | yes | yes | no |
| Superb II | 2008 to 2015 | yes | partly | no | no | yes | yes | yes |
| Superb III | 2015 to 2023 | yes | yes | no | no | yes | yes | yes |
| Superb IV | from 2023 | yes | yes | no | no | yes | yes | yes |
| Yeti I | 2009 to 2017 | yes | yes | no | no | yes | yes | partly |
| Rapid NH | 2012 to 2019 | yes | yes | no | no | yes | yes | partly |
| Citigo I | 2011 to 2020 | yes | yes | no | partly | yes | yes | partly |
| Kodiaq I | 2016 to 2024 | yes | yes | no | no | yes | yes | yes |
| Kodiaq II | from 2024 | yes | yes | no | no | yes | yes | partly |
| Karoq I | from 2017 | yes | yes | no | yes | yes | yes | yes |
| Kamiq I | from 2019 | yes | yes | no | no | yes | yes | yes |
| Scala I | from 2019 | yes | yes | no | no | yes | yes | yes |
| Enyaq I | from 2020 | yes | yes |  | yes | yes | yes | partly |
| Elroq I | from 2024 | yes | yes |  | no | yes | yes | partly |
| Epiq I | from 2026 | yes | yes |  | no | yes | yes | no |
| Peaq I | from 2026 | yes | yes |  | no | yes | yes | no |
| 633 I | 1931 to 1934 |  | no | no |  |  |  |  |
| 637 I | 1932 to 1935 |  | no | no |  |  |  |  |
| Popular I | 1934 to 1946 |  | no | no |  |  |  |  |
| Superb Typ 640 to 956 | 1934 to 1949 |  | no | no |  |  |  |  |
| Rapid Typ 901 to 922 | 1935 to 1947 |  | no | no |  |  |  |  |
| Favorit Typ 904 and 923 | 1936 to 1941 |  | no | no |  |  |  |  |
| 1101/1102 I | 1946 to 1952 |  | partly | no |  |  |  |  |
| VOS I | 1949 to 1952 |  | partly | no |  |  |  |  |
| 1200 I | 1952 to 1956 |  | partly | no |  |  |  |  |
| 1201 I | 1954 to 1961 |  | yes | no |  |  |  |  |
| 440/445/450 I | 1955 to 1959 |  | no | no |  |  |  |  |
| Octavia Typ 985 | 1959 to 1971 |  | partly | no |  |  |  |  |
| Felicia Typ 994 | 1959 to 1964 |  | no | no |  |  |  |  |
| 1202 I | 1961 to 1973 |  | yes | no |  |  |  |  |
| 1000 MB/1100 MB I | 1964 to 1969 |  | partly | no |  |  |  |  |
| 1203 I | 1968 to 1997 | no | yes | no |  |  |  |  |
| 100/110 I | 1969 to 1977 |  | no | no |  |  |  |  |
| 110 R I | 1970 to 1980 |  | yes | no |  |  |  |  |
| Rapid Typ 743 | 1981 to 1990 | no | no | no |  |  |  |  |
| Beta I | 1994 to 1999 | no | no | no |  |  |  |  |
| Rapid (India) I | 2011 to 2021 | no | yes | no | no | yes | yes | no |
| Rapid (China) NH | 2012 to 2023 | no | no | no | no | yes | yes | no |
| Rapid (Russia) NH | 2014 to 2022 | no | no | no | no | yes | yes | no |
| Octavia (China) III | 2014 to 2023 | no | no | no | no | yes | yes | no |
| Octavia Pro IV | 2021 to 2026 | no | no | no | no | yes | yes | no |
| Superb (China) III | 2016 to 2026 | no | no | no | no | yes | yes | no |
| Kodiaq (China) I | 2016 to 2026 | no | no | no | no | yes | yes | no |
| Kamiq (China) I | 2018 to 2026 | no | no | no | no | yes | yes | no |
| Kushaq I | from 2021 | no | partly | no | no | yes | yes | no |
| Slavia I | from 2022 | no | partly | no | no | yes | yes | no |
| Kylaq I | from 2024 | no | yes | no | no | yes | yes | no |

</details>

<details><summary>Skywell (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| D11 I | from 2015 | no | partly | no | no | no | no | no |
| EV6 I | from 2021 | yes | no | no | no | no | no | no |

</details>

<details><summary>Smart (11)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Fortwo 450 | 1998 to 2007 | yes | partly | no | yes |  | yes | no |
| Roadster 452 | 2003 to 2005 | yes | yes | no | no |  | yes | no |
| Forfour 454 | 2004 to 2006 | yes | no | no | no |  | yes | no |
| Fortwo 451 | 2007 to 2015 | yes | yes | no | yes | yes | yes | partly |
| Fortwo 453 | 2014 to 2024 | yes | yes | no | yes | yes | yes | partly |
| Forfour 453 | 2014 to 2021 | yes | yes | no | no | yes | yes | partly |
| #1 HX11 | from 2022 | yes | yes |  | no | yes | yes | partly |
| #3 HC11 | from 2023 | yes | yes |  | no | yes | yes | partly |
| #5 I | from 2025 | yes | yes | no | no | yes | yes | partly |
| #2 I | from 2026 | no | no |  | no | yes | yes | no |
| #6 (China) I | from 2026 | no | no | no | no | yes | yes | no |

</details>

<details><summary>Solectria (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Force I | 1991 to 2004 | no | no |  |  |  |  |  |

</details>

<details><summary>Soueast (6)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| A5 I | 2018 to 2023 | no | no | no | no | no | no | no |
| DX3 I | from 2016 | no | no | no | no | no | no | no |
| DX5 I | from 2019 | no | no | no | no | no | no | no |
| DX7 I | 2015 to 2023 | no | no | no | no | no | no | no |
| V5 I | 2012 to 2020 | no | no | no | no | no | no | no |
| Lioncel I | 2003 to 2008 | yes | no | no | no | no | no | no |

</details>

<details><summary>Sportequipe (7)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 5 I | 2023 to 2025 | no | yes | no | no | no | no | no |
| 6 I | 2023 to 2026 | no | yes | no | no | no | no | no |
| 6 GT I | from 2024 | no | yes | no | no | no | no | no |
| 7 I | 2023 to 2025 | no | yes | no | no | no | no | no |
| 7 GTW I | from 2024 | no | yes | no | no | no | no | no |
| 8 I | 2023 to 2026 | no | yes | no | no | no | no | no |
| 8 GT I | from 2025 | no | yes | no | no | no | no | no |

</details>

<details><summary>Spyker (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| C8 I | 2000 to 2014 | no | partly | no | no | no | no | no |

</details>

<details><summary>SsangYong (22)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Musso FJ | 1993 to 2005 | yes | no | no | no |  | no | no |
| Musso EV I | from 2025 | yes | yes |  | no | no | no | no |
| Korando KJ | 1996 to 2006 | yes | no | no | no |  | no | no |
| Rexton Y200 | 2001 to 2017 | yes | partly | no | no | no | no | no |
| Kyron D100 | 2005 to 2014 | yes | yes | no | no | no | no | partly |
| Actyon C100 | 2005 to 2012 | yes | partly | no | no | no | no | partly |
| Rodius A100 | 2004 to 2019 | yes | partly | no | no | no | no | partly |
| Korando C200 | 2010 to 2019 | yes | yes | no | no | no | no | partly |
| Tivoli X100 | from 2015 | yes | partly | no | no | no | no | partly |
| Rexton Y400 | from 2017 | yes | yes | no | no | no | no | partly |
| Korando C300 | from 2019 | yes | yes | no | no | no | no | partly |
| Torres J100 | from 2022 | yes | yes | no | no | no | no | partly |
| Korando K4 | 1983 to 1996 | no | no | no |  |  |  |  |
| Istana I | 1995 to 2003 | no | partly | no | no |  | no | no |
| Chairman H | 1997 to 2014 | no | no | no | no | no | no | no |
| Chairman W | 2008 to 2017 | no | no | no | no | no | no | no |
| Kallista I | 1991 to 1993 | no | no | no |  |  |  |  |
| Musso Sports P100 | 2002 to 2006 | no | no | no | no |  | no | no |
| Actyon Sports Q100 | 2006 to 2018 | yes | no | no | no | no | no | no |
| Musso Q200 | 2018 to 2026 | yes | partly | no | no | no | no | no |
| Musso Q300 | from 2026 | yes | no | no | no | no | no | no |
| Actyon J120 | from 2024 | no | yes | no | no | no | no | no |

</details>

<details><summary>SSC (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Tuatara I | from 2020 | no | yes | no | no | no | no | no |
| Ultimate Aero I | 2004 to 2013 | no | no | no | no | no | no | no |

</details>

<details><summary>Standard (9)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Eight 1938 | 1938 to 1948 |  | no | no |  |  |  |  |
| Ten Flying | 1937 to 1939 |  | no | no |  |  |  |  |
| Vanguard Phase I | 1948 to 1953 |  | no | no |  |  |  |  |
| Vanguard Phase II | 1953 to 1956 |  | no | no |  |  |  |  |
| Eight 1953 | 1953 to 1959 |  | no | no |  |  |  |  |
| Ten 1954 | 1954 to 1960 |  | no | no |  |  |  |  |
| Vanguard Phase III | 1955 to 1963 |  | no | no |  |  |  |  |
| Ensign I | 1957 to 1963 |  | no | no |  |  |  |  |
| Atlas I | 1958 to 1968 |  | no | no |  |  |  |  |

</details>

<details><summary>Steyr-Puch (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 500 I | 1957 to 1975 |  | no | no |  |  |  |  |
| G 460 and 461 | 1979 to 2000 | no | no | no | no |  | no | no |
| Haflinger I | 1959 to 1974 |  | partly | no |  |  |  |  |

</details>

<details><summary>Stint (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Bus I | from 2020 | no | no |  | no | no | no | no |
| Cargo I | 2023 to 2025 | no | no |  | no | no | no | no |

</details>

<details><summary>StreetScooter (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| B14 I | 2014 to 2016 | no | no |  | no | no | no | no |
| Work I | 2016 to 2022 | no | yes |  | no | no | no | no |

</details>

<details><summary>Studebaker (13)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 2R / 3R I | 1948 to 1954 |  | no | no |  |  |  |  |
| Avanti I | 1962 to 1963 |  | yes | no |  |  |  |  |
| Champ I | 1960 to 1964 |  | no | no |  |  |  |  |
| Champion II | 1946 to 1958 |  | no | no |  |  |  |  |
| Commander II | 1947 to 1958 |  | no | no |  |  |  |  |
| GT Hawk I | 1962 to 1963 |  | no | no |  |  |  |  |
| Golden Hawk I | 1956 to 1958 |  | partly | no |  |  |  |  |
| Lark I | 1959 to 1966 |  | no | no |  |  |  |  |
| President II | 1955 to 1958 |  | no | no |  |  |  |  |
| Scotsman I | 1957 to 1958 |  | no | no |  |  |  |  |
| Silver Hawk I | 1957 to 1961 |  | no | no |  |  |  |  |
| Transtar E | 1955 to 1960 |  | no | no |  |  |  |  |
| Wagonaire I | 1963 to 1966 |  | no | no |  |  |  |  |

</details>

<details><summary>Stutz (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Blackhawk I | 1971 to 1987 | no | yes | no |  |  |  |  |

</details>

<details><summary>Subaru (97)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Leone III | 1984 to 1994 | yes | partly | no |  |  |  |  |
| Justy KAD | 1984 to 1994 | yes | no | no |  |  |  |  |
| Justy II | 1996 to 2003 | no | partly | no | no |  | yes | no |
| Justy III | 2003 to 2007 | yes | no | no | no |  | yes | no |
| Justy IV | 2007 to 2011 | yes | yes | no | no | yes | yes | no |
| SVX CXW | 1991 to 1997 | yes | yes | no | no |  | yes | no |
| Legacy BC | 1989 to 1994 | yes | no | no |  |  |  |  |
| Legacy BD | 1994 to 1999 | yes | no | no | yes |  | yes | no |
| Legacy BE | 1998 to 2003 | yes | partly | no | yes |  | yes | partly |
| Legacy BL | 2003 to 2009 | yes | partly | no | yes | yes | yes | partly |
| Legacy BM | 2009 to 2014 | yes | partly | no | yes | yes | yes | partly |
| Legacy BN | 2014 to 2020 | yes | no | no | yes | yes | yes | partly |
| Legacy BW | from 2019 | yes | no | no | partly | yes | yes | partly |
| Outback BG | 1994 to 1999 | yes | no | no | yes |  | yes | no |
| Outback BH | 1998 to 2003 | yes | no | no | yes |  | yes | partly |
| Outback BP | 2003 to 2009 | yes | no | no | yes | yes | yes | partly |
| Outback BR | 2009 to 2014 | yes | no | no | yes | yes | yes | partly |
| Outback BS | 2014 to 2020 | yes | yes | no | yes | yes | yes | partly |
| Outback BT | 2019 to 2025 | yes | yes | no | yes | yes | yes | partly |
| Impreza GC | 1992 to 2000 | yes | partly | no | yes |  | yes | no |
| Impreza GD | 2000 to 2007 | yes | partly | no | yes |  | yes | partly |
| Impreza GE | 2007 to 2011 | yes | yes | no | yes | yes | yes | partly |
| Impreza GJ | 2011 to 2016 | yes | no | no | yes | yes | yes | partly |
| Impreza GK | 2016 to 2023 | yes | yes | no | yes | yes | yes | partly |
| Impreza GU | from 2023 | yes | no | no | yes | yes | yes | partly |
| WRX VA | 2014 to 2021 | yes | partly | no | yes | yes | yes | partly |
| WRX VB | from 2021 | yes | no | no | yes | yes | yes | partly |
| Forester SF | 1997 to 2002 | yes | no | no | yes |  | yes | partly |
| Forester SG | 2002 to 2008 | yes | yes | no | yes | yes | yes | partly |
| Forester SH | 2008 to 2013 | yes | yes | no | yes | yes | yes | partly |
| Forester SJ | 2012 to 2018 | yes | yes | no | yes | yes | yes | partly |
| Forester SK | 2018 to 2024 | yes | yes | no | yes | yes | yes | partly |
| Forester SL | from 2024 | yes | no | no | yes | yes | yes | partly |
| XV GP | 2012 to 2017 | yes | yes | no | partly | yes | yes | partly |
| XV GT | 2017 to 2023 | yes | yes | no | yes | yes | yes | partly |
| Crosstrek GU | from 2023 | yes | yes | no | yes | yes | yes | partly |
| BRZ ZC6 | 2012 to 2020 | yes | no | no | yes | yes | yes | partly |
| BRZ ZD8 | from 2021 | yes | yes | no | yes | yes | yes | partly |
| Levorg VM | 2014 to 2020 | yes | yes | no | no | yes | yes | partly |
| Levorg VN | from 2020 | yes | no | no | no | yes | yes | partly |
| Trezia P120 | 2010 to 2016 | yes | yes | no | no | yes | yes | partly |
| Solterra I | from 2022 | yes | yes |  | partly | yes | yes | partly |
| E-Outback I | from 2026 | yes | yes |  | no | yes | yes | no |
| Uncharted I | from 2026 | yes | yes |  | no | yes | yes | no |
| Tribeca WX | 2005 to 2014 | yes | partly | no | partly | yes | yes | partly |
| Ascent WM | from 2018 | yes | partly | no | partly | yes | yes | partly |
| Baja I | 2003 to 2006 | yes | yes | no | no |  | yes | no |
| Outback BU | from 2025 | yes | no | no | yes | yes | yes | no |
| BRAT I | 1978 to 1981 | no | no | no |  |  |  |  |
| BRAT II | 1981 to 1994 | yes | no | no |  |  |  |  |
| Impreza WRX GR | 2007 to 2014 | yes | partly | no | no | yes | yes | no |
| Leone I | 1971 to 1979 |  | no | no |  |  |  |  |
| Leone II | 1979 to 1989 | yes | no | no |  |  |  |  |
| Libero I | 1983 to 1994 | yes | no | no |  |  |  |  |
| Libero II | 1993 to 1998 | yes | no | no |  |  |  |  |
| Rex I | 1972 to 1981 | no | no | no |  |  |  |  |
| Rex II | 1981 to 1986 | yes | no | no |  |  |  |  |
| Rex III | 1986 to 1992 | yes | no | no |  |  |  |  |
| Sambar III | 1973 to 1982 | no | no | no |  |  |  |  |
| Sambar IV | 1982 to 1990 | no | no | no |  |  |  |  |
| Vivio I | 1992 to 1998 | yes | yes | no |  |  |  |  |
| XT I | 1985 to 1991 | yes | yes | no |  |  |  |  |
| 1000 A12 | 1966 to 1969 |  | yes | no |  |  |  |  |
| 360 K111 | 1958 to 1971 |  | partly | no |  |  |  |  |
| 450 K112 | 1960 to 1966 |  | no | no |  |  |  |  |
| Bighorn I | 1988 to 1992 | no | no | no |  |  |  |  |
| Bighorn II | 1992 to 1993 | no | no | no |  |  |  |  |
| Chiffon LA600 | 2016 to 2019 | no | no | no | no | yes | yes | no |
| Chiffon LA650 | from 2019 | no | no | no | no | yes | yes | no |
| Dex M401F | 2008 to 2012 | no | no | no | no | yes | yes | no |
| Exiga YA | 2008 to 2018 | yes | yes | no | no | yes | yes | no |
| FF-1 A14 | 1969 to 1972 |  | yes | no |  |  |  |  |
| Justy (Japan) M900 | from 2016 | no | no | no | no | yes | yes | no |
| Leone Van Y10 | 1994 to 1999 | no | no | no |  |  |  |  |
| Leone Van Y11 | 1999 to 2001 | no | no | no | no |  | yes | no |
| Lucra L455 | 2010 to 2015 | no | yes | no | no | yes | yes | no |
| Pleo I | 1998 to 2010 | no | no | no | no | yes | yes | no |
| Pleo II | 2010 to 2018 | no | no | no | no | yes | yes | no |
| Pleo Plus LA300 | 2012 to 2017 | no | no | no | no | yes | yes | no |
| Pleo Plus LA350 | from 2017 | no | no | no | no | yes | yes | no |
| R-2 K12 | 1969 to 1973 |  | yes | no |  |  |  |  |
| R1 RJ | 2005 to 2010 | no | yes | no | no | yes | yes | no |
| R2 RC | 2003 to 2010 | no | partly | no | no | yes | yes | no |
| Rex IV | from 2022 | no | no | no | no | yes | yes | no |
| Sambar I | 1961 to 1966 |  | no | no |  |  |  |  |
| Sambar II | 1966 to 1973 |  | no | no |  |  |  |  |
| Sambar V | 1990 to 1999 | no | no | no |  |  |  |  |
| Sambar VI | 1999 to 2012 | no | no | no | no | yes | yes | no |
| Sambar VII | 2012 to 2014 | no | no | no | no | yes | yes | no |
| Sambar VIII | from 2014 | no | no | no | no | yes | yes | no |
| Sambar Van VII | 2012 to 2022 | no | no | no | no | yes | yes | no |
| Sambar Van VIII | from 2022 | no | no | no | no | yes | yes | no |
| Stella I | 2006 to 2011 | no | no | no | no | yes | yes | no |
| Stella II | 2011 to 2014 | no | no | no | no | yes | yes | no |
| Stella III | 2014 to 2023 | no | no | no | no | yes | yes | no |
| Stella IV | from 2025 | no | no | no | no | yes | yes | no |
| Traviq XM | 2001 to 2005 | no | no | no | no |  | yes | no |

</details>

<details><summary>Sunbeam (8)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Alpine Mark I and III | 1953 to 1955 |  | no | no |  |  |  |  |
| Alpine Series I to V | 1959 to 1968 |  | no | no |  |  |  |  |
| Alpine Fastback | 1969 to 1975 |  | no | no |  |  |  |  |
| Tiger Mark I and II | 1964 to 1967 |  | yes | no |  |  |  |  |
| Rapier Series I to V | 1955 to 1967 |  | no | no |  |  |  |  |
| Rapier Fastback | 1967 to 1976 |  | no | no |  |  |  |  |
| Sunbeam-Talbot 90 I to III | 1948 to 1957 |  | no | no |  |  |  |  |
| Imp Sport and Stiletto I | 1966 to 1976 |  | no | no |  |  |  |  |

</details>

<details><summary>Superformance (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| MKIII I | from 1996 | no | no | no | no | no | no | no |

</details>

<details><summary>Sussita (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Carmel I | 1962 to 1964 |  | no | no |  |  |  |  |
| Sussita I | 1960 to 1966 |  | no | no |  |  |  |  |
| Sussita 12 II | 1964 to 1970 |  | no | no |  |  |  |  |
| Sussita 13/60 III | 1970 to 1975 |  | no | no |  |  |  |  |

</details>

<details><summary>Suzuki (171)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| SJ SJ410 | 1981 to 1998 | yes | partly | no |  |  |  |  |
| Alto SS80 | 1984 to 1994 | yes | no | no |  |  |  |  |
| Alto HA11 | 1994 to 2005 | yes | partly | no | no |  | yes | no |
| Alto RF410 | 2002 to 2008 | yes | no | no | no | no | yes | no |
| Alto GF | 2009 to 2014 | yes | yes | no | no | no | yes | partly |
| Swift SA | 1983 to 1989 | yes | no | no |  |  |  |  |
| Swift AA | 1989 to 2003 | yes | partly | no | no |  | yes | no |
| Swift RS | 2004 to 2010 | yes | yes | no | no | no | yes | partly |
| Swift FZ | 2010 to 2017 | yes | yes | no | no | no | yes | partly |
| Swift AZ | 2017 to 2026 | yes | yes | no | partly | no | yes | partly |
| Swift AZH | from 2024 | yes | yes | no | no | no | yes | partly |
| Vitara ET | 1988 to 1998 | yes | no | no | yes |  | yes | no |
| Grand Vitara FT | 1998 to 2005 | yes | no | no | no |  | yes | no |
| Grand Vitara JT | 2005 to 2019 | yes | no | no | no | no | yes | partly |
| Vitara LY | from 2015 | yes | yes | no | yes | no | yes | partly |
| e Vitara I | from 2025 | yes | yes |  | no | no | yes | partly |
| X-90 LB | 1995 to 1998 | yes | yes | no | no |  | yes | no |
| Jimny JB43 | 1998 to 2018 | yes | yes | no | yes | no | yes | no |
| Jimny JB74 | from 2018 | yes | yes | no | yes | no | yes | partly |
| Baleno EG | 1995 to 2002 | yes | partly | no | no |  | yes | no |
| Baleno EW | 2016 to 2022 | yes | yes | no | yes | no | yes | partly |
| Liana ER | 2001 to 2007 | yes | partly | no | no |  | yes | no |
| Ignis FH | 2000 to 2008 | yes | no | no | no | no | yes | no |
| Ignis MF | from 2016 | yes | yes | no | no | no | yes | partly |
| Wagon R+ MM | 1997 to 2008 | yes | partly | no | no | no | yes | no |
| Splash EX | 2008 to 2014 | yes | yes | no | yes | no | yes | partly |
| SX4 EY | 2006 to 2014 | yes | yes | no | yes | no | yes | partly |
| SX4 S-Cross JY | 2013 to 2021 | yes | no | no | no | no | yes | partly |
| S-Cross JY2 | from 2021 | yes | yes | no | no | no | yes | partly |
| Celerio LF | 2014 to 2020 | yes | yes | no | no | no | yes | partly |
| Kizashi RE | 2009 to 2016 | yes | yes | no | no | no | yes | partly |
| Cappuccino EA11R | 1991 to 1998 | no | yes | no | no |  | yes | no |
| Across AXAP54 | 2020 to 2026 | yes | yes | no | no | no | yes | partly |
| Across II | from 2026 | no | no | no | no | no | yes | no |
| Swace ZWE211 | from 2020 | yes | yes | no | no | no | yes | partly |
| Fronx I | from 2023 | yes | yes | no | no | no | yes | no |
| APV GD | from 2004 | yes | yes | no | no | no | yes | no |
| Forenza JD5 | 2004 to 2008 | yes | no | no | no | no | yes | no |
| Reno JD6 | 2005 to 2008 | yes | no | no | no | no | yes | no |
| Verona VJ | 2004 to 2006 | yes | no | no | no |  | yes | no |
| XL7 DA | 2007 to 2009 | yes | yes | no | yes | no | yes | no |
| Equator AD | 2009 to 2012 | yes | partly | no | no | no | yes | no |
| Suzulight SS | 1955 to 1959 |  | no | no |  |  |  |  |
| Suzulight TL | 1959 to 1969 |  | no | no |  |  |  |  |
| Fronte TLA | 1962 to 1967 |  | no | no |  |  |  |  |
| Fronte LC10 | 1967 to 1973 |  | no | no |  |  |  |  |
| Fronte LC20 | 1973 to 1976 |  | no | no |  |  |  |  |
| Fronte SS10 | 1976 to 1979 |  | no | no |  |  |  |  |
| Fronte SS40S | 1979 to 1984 | no | no | no |  |  |  |  |
| Fronte CB71S | 1984 to 1988 | no | no | no |  |  |  |  |
| Fronte CN11S | 1988 to 1989 | no | no | no |  |  |  |  |
| Fronte 800 C10 | 1965 to 1965 |  | yes | no |  |  |  |  |
| Fronte Van LS10 | 1969 to 1973 |  | no | no |  |  |  |  |
| Fronte Van LS30 | 1973 to 1979 |  | no | no |  |  |  |  |
| Carry FB | 1961 to 1965 |  | no | no |  |  |  |  |
| Carry L20 | 1965 to 1966 |  | no | no |  |  |  |  |
| Carry L30 | 1966 to 1969 |  | no | no |  |  |  |  |
| Carry L40 | 1969 to 1972 |  | no | no |  |  |  |  |
| Carry L50 | 1972 to 1976 |  | no | no |  |  |  |  |
| Carry ST10 | 1976 to 1979 |  | no | no |  |  |  |  |
| Carry ST30T | 1979 to 1985 | no | no | no |  |  |  |  |
| Carry DA71T | 1985 to 1991 | no | no | no |  |  |  |  |
| Carry DC51T | 1991 to 1999 | no | no | no |  |  |  |  |
| Carry DA16T | from 2013 | no | no | no | no | no | yes | no |
| Carry Van FBD | 1964 to 1966 |  | no | no |  |  |  |  |
| Carry Van L20V | 1966 to 1968 |  | no | no |  |  |  |  |
| Carry Van L30V | 1968 to 1969 |  | no | no |  |  |  |  |
| Carry Van L40V | 1969 to 1972 |  | no | no |  |  |  |  |
| Carry Van L50V | 1972 to 1976 |  | no | no |  |  |  |  |
| Carry Van ST20V | 1976 to 1979 |  | no | no |  |  |  |  |
| Every ST30V | 1979 to 1985 | no | no | no |  |  |  |  |
| Every DA71V | 1985 to 1991 | no | no | no |  |  |  |  |
| Every DE51V | 1991 to 1999 | no | no | no |  |  |  |  |
| Every DA52V | 1999 to 2005 | no | no | no | no |  | yes | no |
| Every DA64V | 2005 to 2015 | no | no | no | no | no | yes | no |
| Every DA17V | from 2015 | no | no | no | no | no | yes | no |
| e SKY I | from 2026 | no | yes |  | no | no | yes | no |
| Baleno WB2 | from 2022 | yes | no | no | yes | no | yes | no |
| Ravi (Pakistan) I | 1979 to 2025 | no | no | no |  |  |  |  |
| Every Plus DA32W | 1999 to 2002 | no | no | no | no |  | yes | no |
| e Every S781Z | from 2026 | no | no |  | no | no | yes | no |
| Alto SS30V | 1979 to 1984 | no | no | no |  |  |  |  |
| Alto (Japan) CA71V | 1984 to 1988 | no | no | no |  |  |  |  |
| Alto (Japan) CL11V | 1988 to 1994 | no | no | no |  |  |  |  |
| Alto (Japan) HA11S | 1994 to 1998 | no | no | no |  |  |  |  |
| Alto (Japan) HA12S | 1998 to 2004 | no | no | no | no |  | yes | no |
| Alto (Japan) HA24S | 2004 to 2009 | no | no | no | no | no | yes | no |
| Alto (Japan) HA25S | 2009 to 2014 | no | no | no | no | no | yes | no |
| Alto HA36S | 2014 to 2021 | no | no | no | no | no | yes | no |
| Alto HA37S | from 2021 | no | no | no | no | no | yes | no |
| Lapin HE21S | 2002 to 2008 | no | no | no | no | no | yes | no |
| Lapin HE22S | 2008 to 2015 | no | no | no | no | no | yes | no |
| Lapin HE33S | from 2015 | no | no | no | no | no | yes | no |
| Mighty Boy SS40T | 1983 to 1988 | no | no | no |  |  |  |  |
| Cervo SS20 | 1977 to 1982 | no | no | no |  |  |  |  |
| Cervo SS40 | 1982 to 1988 | no | no | no |  |  |  |  |
| Cervo CG72V | 1988 to 1990 | no | no | no |  |  |  |  |
| Cervo CN22S | 1990 to 1998 | no | no | no |  |  |  |  |
| Cervo HG21S | 2006 to 2009 | no | no | no | no | no | yes | no |
| Cara PG6SS | 1993 to 1993 | no | no | no |  |  |  |  |
| Hustler MR31S | 2014 to 2019 | no | no | no | no | no | yes | no |
| Hustler MR52S | from 2019 | no | no | no | no | no | yes | no |
| Xbee MN71S | 2017 to 2023 | no | yes | no | no | no | yes | no |
| Jimny LJ10 | 1970 to 1976 |  | no | no |  |  |  |  |
| Jimny SJ10 | 1976 to 1981 | no | no | no |  |  |  |  |
| Jimny SJ20 | 1977 to 1982 | no | no | no |  |  |  |  |
| Jimny SJ30 | 1981 to 1995 | no | no | no |  |  |  |  |
| Jimny JA22W | 1995 to 1998 | no | no | no |  |  |  |  |
| Jimny (Japan) JB23W | 1998 to 2018 | no | no | no | no | no | yes | no |
| Jimny (Japan) JB64W | from 2018 | no | no | no | no | no | yes | no |
| Jimny 5-door JC74W | from 2023 | yes | no | no | no | no | yes | no |
| Kei HN22S | 1998 to 2009 | no | yes | no | no | no | yes | no |
| Twin EC22S | 2003 to 2005 | no | partly | no | no |  | yes | no |
| MR Wagon MF21S | 2001 to 2006 | no | no | no | no |  | yes | no |
| MR Wagon MF22S | 2006 to 2011 | no | no | no | no | no | yes | no |
| MR Wagon MF33S | 2011 to 2015 | no | no | no | no | no | yes | no |
| Palette MK21S | 2008 to 2013 | no | partly | no | no | no | yes | no |
| Spacia MK32S | 2013 to 2017 | no | no | no | no | no | yes | no |
| Spacia MK53S | 2017 to 2023 | no | no | no | no | no | yes | no |
| Spacia MK94S | from 2023 | no | no | no | no | no | yes | no |
| Spacia Base MK33V | from 2022 | no | no | no | no | no | yes | no |
| Wagon R (Japan) CT21S | 1993 to 1998 | no | no | no |  |  |  |  |
| Wagon R (Japan) MC21S | 1998 to 2003 | no | no | no | no |  | yes | no |
| Wagon R (Japan) MH21S | 2003 to 2008 | no | no | no | no | no | yes | no |
| Wagon R MH23S | 2008 to 2012 | no | no | no | no | no | yes | no |
| Wagon R MH34S | 2012 to 2017 | no | no | no | no | no | yes | no |
| Wagon R MH55S | from 2017 | no | no | no | no | no | yes | no |
| Wagon R Smile MX81S | from 2021 | no | yes | no | no | no | yes | no |
| Solio MA34S | 2000 to 2010 | no | no | no | no | no | yes | no |
| Solio MA15S | 2011 to 2015 | no | no | no | no | no | yes | no |
| Solio MA36S | 2015 to 2020 | no | no | no | no | no | yes | no |
| Solio MA37S | 2020 to 2023 | no | no | no | no | no | yes | no |
| Solio MAD7S | from 2024 | no | no | no | no | no | yes | no |
| Landy C25 | 2007 to 2010 | no | no | no | no | no | yes | no |
| Landy C26 | 2010 to 2016 | no | no | no | no | no | yes | no |
| Landy C27 | 2016 to 2022 | no | no | no | no | no | yes | no |
| Landy R90 | from 2022 | no | no | no | no | no | yes | no |
| 800 (India) I | 1983 to 2014 | no | no | no | no | no | yes | no |
| Omni (India) I | 1984 to 2019 | no | no | no | no | no | yes | no |
| Gypsy (India) I | 1985 to 2018 | no | no | no | no | no | yes | no |
| Cultus Sedan SF413 | 1989 to 2005 | no | no | no | no |  | yes | no |
| Zen (India) I | 1993 to 2006 | no | no | no | no |  | yes | no |
| Zen Estilo (India) I | 2006 to 2012 | no | no | no | no | no | yes | no |
| Alto (India) I | 2000 to 2012 | yes | no | no | no | no | yes | no |
| Alto (India) 800 | 2012 to 2022 | yes | no | no | no | no | yes | no |
| Alto (India) K10 | 2010 to 2022 | yes | no | no | no | no | yes | no |
| Alto (India) III | from 2022 | no | no | no | no | no | yes | no |
| Wagon R (India) I | from 1999 | no | no | no | no | no | yes | no |
| Ritz (India) I | 2009 to 2012 | no | no | no | no | no | yes | no |
| Dzire I | 2008 to 2012 | no | no | no | no | no | yes | no |
| Dzire II | 2012 to 2017 | yes | no | no | no | no | yes | no |
| Dzire III | 2017 to 2024 | yes | no | no | no | no | yes | no |
| Dzire IV | from 2024 | no | no | no | no | no | yes | no |
| Eeco I | from 2010 | no | no | no | no | no | yes | no |
| Ertiga I | 2012 to 2018 | no | no | no | no | no | yes | no |
| Ertiga II | from 2018 | yes | no | no | no | no | yes | no |
| XL6 I | from 2019 | yes | no | no | yes | no | yes | no |
| Ciaz I | 2014 to 2025 | yes | yes | no | no | no | yes | no |
| Celerio III | from 2021 | no | no | no | no | no | yes | no |
| Brezza I | 2016 to 2022 | no | no | no | no | no | yes | no |
| Brezza II | from 2022 | no | no | no | no | no | yes | no |
| S-Presso I | from 2019 | yes | yes | no | no | no | yes | no |
| Grand Vitara 2022 | from 2022 | no | no | no | no | no | yes | no |
| Invicto I | from 2023 | no | no | no | no | no | yes | no |
| Victoris I | from 2025 | no | yes | no | no | no | yes | no |
| Super Carry (India) I | from 2017 | no | no | no | no | no | yes | no |
| Super Carry (Export) ED | 1989 to 1997 | yes | no | no |  |  |  |  |
| Super Carry (Export) FD | 1999 to 2006 | yes | no | no | no |  | yes | no |
| Mehran CA71 | 1989 to 2018 | no | no | no | no | no | yes | no |
| Alto (Pakistan) 660 | from 2019 | no | no | no | no | no | yes | no |
| Fun I | 2003 to 2011 | no | no | no | no | no | yes | no |

</details>

<details><summary>SWM (5)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| G01 I | from 2018 | no | partly | no | no | no | no | no |
| G05 I | from 2019 | no | yes | no | no | no | no | no |
| Tiger I | from 2022 | no | no | no | no | no | no | no |
| X3 I | 2018 to 2023 | no | no | no | no | no | no | no |
| X7 I | 2016 to 2021 | no | partly | no | no | no | no | no |

</details>

<details><summary>TAC (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Stark I | from 2009 | no | yes | no | no | no | no | no |

</details>

<details><summary>Talbot (10)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Horizon I | 1977 to 1987 | no | yes | no |  |  |  |  |
| Samba I | 1981 to 1986 | no | partly | no |  |  |  |  |
| Solara I | 1980 to 1986 | no | partly | no |  |  |  |  |
| Avenger I | 1979 to 1981 | no | no | no |  |  |  |  |
| Sunbeam I | 1979 to 1981 | no | no | no |  |  |  |  |
| Alpine C6 | 1979 to 1986 | no | no | no |  |  |  |  |
| Tagora C9 | 1980 to 1983 | no | yes | no |  |  |  |  |
| Murena I | 1980 to 1983 | no | no | no |  |  |  |  |
| 1100 I | 1979 to 1985 | no | no | no |  |  |  |  |
| Express I | 1981 to 1993 | no | no | no |  |  |  |  |

</details>

<details><summary>Tarpan (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 233 to 239 I | 1973 to 1991 | no | no | no |  |  |  |  |
| Honker I | 1988 to 2016 | no | no | no | no | no | no | no |

</details>

<details><summary>Tata (29)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Tiago I | from 2016 | no | yes | no | no | no | no | partly |
| Nexon I | from 2017 | no | yes | no | no | no | no | partly |
| Harrier I | from 2019 | no | no | no | no | no | no | partly |
| Safari II | from 2021 | no | no | no | no | no | no | partly |
| Punch I | from 2021 | no | yes | no | no | no | no | partly |
| Curvv I | from 2024 | no | no | no | no | no | no | partly |
| Indica I | 1998 to 2008 | no | no | no | no | no | no | no |
| Indica II | 2008 to 2015 | no | no | no | no | no | no | no |
| Indigo I | 2002 to 2018 | no | partly | no | no | no | no | no |
| Indigo Manza I | 2009 to 2016 | no | no | no | no | no | no | no |
| Sumo I | 1994 to 2019 | no | no | no | no | no | no | no |
| Sumo Grande I | 2008 to 2016 | no | no | no | no | no | no | no |
| Safari I | 1998 to 2019 | no | no | no | no | no | no | no |
| Sierra I | 1991 to 2003 | no | no | no |  |  |  |  |
| Sierra II | from 2025 | no | no | no | no | no | no | no |
| Estate I | 1992 to 2000 | no | partly | no |  |  |  |  |
| Telcoline I | 1988 to 2008 | no | no | no | no | no | no | no |
| Xenon I | from 2006 | no | no | no | no | no | no | no |
| Nano I | 2008 to 2018 | no | yes | no | no | no | no | no |
| Aria I | 2010 to 2017 | no | yes | no | no | no | no | no |
| Zest I | 2014 to 2019 | no | yes | no | no | no | no | no |
| Bolt I | 2014 to 2019 | no | yes | no | no | no | no | no |
| Tigor I | from 2017 | no | yes | no | no | no | no | no |
| Hexa I | 2016 to 2020 | no | yes | no | no | no | no | no |
| Altroz I | from 2020 | no | no | no | no | no | no | no |
| Ace I | from 2005 | no | no | no | no | no | no | no |
| Magic I | from 2007 | no | no | no | no | no | no | no |
| Venture I | 2010 to 2017 | no | no | no | no | no | no | no |
| Winger I | from 2007 | no | yes | no | no | no | no | no |

</details>

<details><summary>Tatra (8)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 107 I | 1946 to 1947 |  | yes | no |  |  |  |  |
| 57 I | 1931 to 1949 |  | partly | no |  |  |  |  |
| 600 I | 1948 to 1952 |  | partly | no |  |  |  |  |
| 603 I and II | 1956 to 1975 |  | yes | no |  |  |  |  |
| 613 I | 1974 to 1996 | no | partly | no |  |  |  |  |
| 700 I | 1996 to 1999 | no | yes | no | no |  | no | no |
| 87 I | 1937 to 1950 |  | yes | no |  |  |  |  |
| Beta I | 1996 to 1999 | no | yes | no | no |  | no | no |

</details>

<details><summary>Tazzari (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Opensky I | from 2025 | no | no |  | no | no | no | no |
| Zero I | 2010 to 2011 | no | partly |  | no | no | no | no |

</details>

<details><summary>TD Cars (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| TD2000 I | 2000 to 2019 | no | no | no | no | no | no | no |

</details>

<details><summary>Teilhol (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Tangara I | 1987 to 1990 | no | no | no |  |  |  |  |

</details>

<details><summary>Tempo (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Land Rover 80 and 86 | 1952 to 1955 |  | no | no |  |  |  |  |
| Matador I | 1949 to 1967 |  | no | no |  |  |  |  |

</details>

<details><summary>Tesla (12)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Roadster I | 2008 to 2012 | yes | yes |  |  |  |  |  |
| Model S I | 2012 to 2021 | yes | yes |  |  |  |  |  |
| Model X I | 2015 to 2021 | yes | yes |  |  |  |  |  |
| Model 3 I | 2017 to 2023 | yes | yes |  |  |  |  |  |
| Model Y I | 2020 to 2025 | yes | yes |  |  |  |  |  |
| Cybertruck I | from 2023 | yes | yes |  |  |  |  |  |
| Cybercab I | from 2026 | yes | no |  |  |  |  |  |
| Model 3 Highland | from 2024 | yes | yes |  |  |  |  |  |
| Model Y Juniper | from 2025 | yes | yes |  |  |  |  |  |
| Model S 2021 | 2022 to 2026 | yes | yes |  |  |  |  |  |
| Model X 2021 | 2022 to 2026 | yes | yes |  |  |  |  |  |
| Model Y L I | from 2025 | yes | no |  |  |  |  |  |

</details>

<details><summary>Thai Rung (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Adventure Master I | 2002 to 2012 | no | no | no | no | no | no | no |
| Allroader I | 2007 to 2012 | no | no | no | no | no | no | no |
| Grand Adventure I | 1997 to 2002 | no | no | no | no |  | no | no |

</details>

<details><summary>Think (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| City A266 | 2000 to 2002 | no | no |  | no |  | no | no |
| City II | 2007 to 2012 | no | partly |  | no | no | no | no |

</details>

<details><summary>Tiger (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Eight I | from 2024 | no | yes | no | no | no | no | no |
| Nine I | from 2025 | no | yes | no | no | no | no | no |
| Six I | from 2024 | no | yes | no | no | no | no | no |

</details>

<details><summary>Timor (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| S515 I | 1996 to 2000 | no | no | no | no |  | no | no |

</details>

<details><summary>Tofaş (6)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Doğan I and II | 1981 to 2002 | no | no | no |  |  |  |  |
| Kartal I and II | 1981 to 2002 | no | no | no |  |  |  |  |
| Murat 124 I | 1971 to 1977 |  | no | no |  |  |  |  |
| Serçe I | 1984 to 1994 | no | no | no |  |  |  |  |
| Şahin I | 1977 to 1988 | no | no | no |  |  |  |  |
| Şahin II | 1988 to 2010 | no | no | no | no | no | no | no |

</details>

<details><summary>Togg (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| T10F I | from 2025 | no | no |  | no | no | no | no |
| T10X I | from 2022 | no | no |  | no | no | no | no |

</details>

<details><summary>Tommykaira (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| ZZ I | 1996 to 2000 | no | partly | no |  |  |  |  |

</details>

<details><summary>Toyota (377)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Corolla E70 | 1979 to 1983 | no | no | no |  |  |  |  |
| Corolla E80 | 1983 to 1987 | no | no | no |  |  |  |  |
| Corolla E90 | 1987 to 1992 | no | no | no |  |  |  |  |
| Corolla E100 | 1991 to 1997 | yes | no | no | yes |  | yes | no |
| Corolla E110 | 1995 to 2002 | yes | partly | no | yes |  | yes | partly |
| Corolla E120 | 2000 to 2007 | yes | yes | yes | yes |  | yes | yes |
| Corolla E140 | 2006 to 2013 | yes | partly | no | yes | yes | yes | yes |
| Corolla E170 | 2013 to 2019 | yes | yes | no | yes | yes | yes | yes |
| Corolla E210 | from 2018 | yes | no | no | yes | yes | yes | yes |
| Corolla Verso AR10 | 2001 to 2009 | yes | no | no | no | yes | yes | partly |
| Verso AR20 | 2009 to 2018 | yes | yes | no | no | yes | yes | partly |
| Verso-S I | 2011 to 2016 | yes | yes | no | no | yes | yes | no |
| Auris E150 | 2006 to 2012 | yes | yes | yes | yes | yes | yes | yes |
| Auris E180 | 2012 to 2018 | yes | yes | no | yes | yes | yes | yes |
| Starlet P80 | 1989 to 1996 | no | no | no |  |  |  |  |
| Starlet P90 | 1996 to 1999 | yes | partly | no | no |  | yes | no |
| Yaris XP10 | 1999 to 2005 | yes | partly | no | yes |  | yes | yes |
| Yaris XP90 | 2005 to 2011 | yes | no | yes | yes | yes | yes | yes |
| Yaris XP130 | 2011 to 2020 | yes | yes | no | yes | yes | yes | yes |
| Yaris XP210 | from 2020 | yes | yes | no | yes | yes | yes | yes |
| Yaris Cross XP210 | from 2021 | yes | yes | no | yes | yes | yes | partly |
| Aygo AB10 | 2005 to 2014 | yes | yes | no | yes | yes | yes | yes |
| Aygo AB40 | 2014 to 2022 | yes | yes | no | yes | yes | yes | yes |
| Aygo X AB70 | from 2022 | yes | yes | no | no | yes | yes | partly |
| iQ AJ10 | 2008 to 2015 | yes | yes | no | no | yes | yes | partly |
| Urban Cruiser XP110 | 2008 to 2014 | yes | yes | no | no | yes | yes | partly |
| Urban Cruiser II | from 2026 | yes | yes |  | no | yes | yes | no |
| Carina E | 1992 to 1997 | yes | no | no | no |  | yes | no |
| Avensis T220 | 1997 to 2003 | yes | partly | no | no |  | yes | partly |
| Avensis T250 | 2003 to 2009 | yes | no | no | no | yes | yes | partly |
| Avensis T270 | 2009 to 2018 | yes | yes | no | no | yes | yes | partly |
| Camry XV10 | 1991 to 1996 | yes | no | no |  |  |  |  |
| Camry XV20 | 1996 to 2001 | yes | partly | no | yes |  | yes | partly |
| Camry XV30 | 2001 to 2006 | yes | no | no | yes |  | yes | partly |
| Camry XV40 | 2006 to 2011 | yes | no | no | yes | yes | yes | partly |
| Camry XV50 | 2011 to 2017 | yes | no | no | yes | yes | yes | partly |
| Camry XV70 | 2017 to 2024 | yes | yes | no | yes | yes | yes | partly |
| Camry XV80 | from 2024 | yes | no | no | yes | yes | yes | partly |
| Celica T160 | 1985 to 1989 | no | no | no |  |  |  |  |
| Celica T180 | 1989 to 1993 | no | no | no |  |  |  |  |
| Celica T200 | 1993 to 1999 | yes | no | no | no |  | yes | no |
| Celica T230 | 1999 to 2006 | yes | partly | no | no |  | yes | partly |
| Supra A70 | 1986 to 1993 | no | yes | no |  |  |  |  |
| Supra A80 | 1993 to 2002 | no | yes | no | no |  | yes | no |
| Supra A90 | 2019 to 2026 | yes | yes | no | yes | yes | yes | partly |
| MR2 W10 | 1984 to 1989 | no | no | no |  |  |  |  |
| MR2 W20 | 1989 to 1999 | no | partly | no | no |  | yes | no |
| MR2 W30 | 1999 to 2007 | yes | partly | no | no |  | yes | partly |
| GT86 ZN6 | 2012 to 2021 | yes | yes | no | yes | yes | yes | partly |
| GR86 ZN8 | from 2021 | yes | yes | no | yes | yes | yes | partly |
| RAV4 XA10 | 1994 to 2000 | yes | partly | no | yes |  | yes | no |
| RAV4 XA20 | 2000 to 2005 | yes | no | no | yes |  | yes | yes |
| RAV4 XA30 | 2005 to 2012 | yes | yes | no | yes | yes | yes | yes |
| RAV4 XA40 | 2012 to 2018 | yes | yes | no | yes | yes | yes | yes |
| RAV4 XA50 | 2018 to 2025 | yes | yes | no | yes | yes | yes | yes |
| RAV4 XA60 | from 2025 | yes | no | no | yes | yes | yes | partly |
| C-HR AX10 | 2016 to 2023 | yes | yes | no | yes | yes | yes | yes |
| C-HR AX20 | from 2023 | yes | yes | no | yes | yes | yes | partly |
| Prius XW10 | 1997 to 2003 | yes | partly | no | yes |  | yes | partly |
| Prius XW20 | 2003 to 2009 | yes | yes | no | yes | yes | yes | partly |
| Prius XW30 | 2009 to 2015 | yes | yes | no | yes | yes | yes | yes |
| Prius XW50 | 2015 to 2022 | yes | yes | no | yes | yes | yes | yes |
| Prius XW60 | from 2022 | yes | yes | no | yes | yes | yes | partly |
| Prius+ ZVW40 | 2011 to 2021 | yes | yes | no | partly | yes | yes | partly |
| Previa XR10 | 1990 to 2000 | yes | no | no | no |  | yes | no |
| Previa XR30 | 2000 to 2006 | yes | no | no | no |  | yes | partly |
| Picnic XM10 | 1996 to 2001 | yes | yes | no | no |  | yes | no |
| Land Cruiser J70 | from 1984 | yes | no | no | yes | yes | yes | no |
| Land Cruiser J80 | 1990 to 1997 | yes | partly | no | yes |  | yes | no |
| Land Cruiser J100 | 1998 to 2007 | yes | partly | no | yes |  | yes | partly |
| Land Cruiser J200 | 2007 to 2021 | yes | partly | no | yes | yes | yes | partly |
| Land Cruiser J300 | from 2021 | yes | partly | no | yes | yes | yes | partly |
| Land Cruiser Prado J90 | 1996 to 2002 | yes | no | no | no |  | yes | no |
| Land Cruiser Prado J120 | 2002 to 2009 | yes | no | no | partly | yes | yes | partly |
| Land Cruiser Prado J150 | 2009 to 2023 | yes | no | no | yes | yes | yes | partly |
| Land Cruiser J250 | from 2023 | yes | no | no | yes | yes | yes | partly |
| Hilux N80 | 1988 to 1997 | yes | no | no | yes |  | yes | no |
| Hilux N140 | 1997 to 2005 | yes | no | no | yes |  | yes | no |
| Hilux AN10 | 2004 to 2015 | yes | yes | no | yes | yes | yes | partly |
| Hilux AN120 | 2015 to 2026 | yes | yes | no | yes | yes | yes | partly |
| Hilux IX | from 2026 | yes | no | no | yes | yes | yes | no |
| Proace I | 2013 to 2016 | yes | yes | no | no | yes | yes | no |
| Proace II | from 2016 | yes | yes | no | no | yes | yes | no |
| Proace City I | from 2019 | yes | yes | no | no | yes | yes | no |
| Mirai JPD10 | 2014 to 2020 | yes | yes |  | yes | yes | yes | partly |
| Mirai JPD20 | from 2020 | yes | yes |  | yes | yes | yes | partly |
| bZ4X EA10 | from 2022 | yes | yes |  | yes | yes | yes | partly |
| C-HR+ I | from 2026 | no | yes |  | no | yes | yes | no |
| bZ4X Touring I | from 2026 | yes | yes |  | no | yes | yes | no |
| Tacoma N140 | 1995 to 2004 | yes | no | no | yes |  | yes | no |
| Tacoma N220 | 2004 to 2015 | yes | no | no | yes | yes | yes | partly |
| Tacoma N300 | 2015 to 2023 | yes | no | no | yes | yes | yes | partly |
| Tacoma N400 | from 2023 | yes | no | no | yes | yes | yes | partly |
| Tundra XK30 | 1999 to 2006 | yes | no | no | yes |  | yes | partly |
| Tundra XK50 | 2007 to 2021 | yes | no | no | yes | yes | yes | partly |
| Tundra XK70 | from 2021 | yes | no | no | yes | yes | yes | partly |
| Sienna XL10 | 1997 to 2003 | yes | no | no | partly |  | yes | partly |
| Sienna XL20 | 2003 to 2010 | yes | no | no | yes | yes | yes | partly |
| Sienna XL30 | 2010 to 2020 | yes | no | no | yes | yes | yes | partly |
| Sienna XL40 | from 2020 | yes | no | no | yes | yes | yes | partly |
| 4Runner N180 | 1995 to 2002 | yes | no | no | yes |  | yes | partly |
| 4Runner N210 | 2002 to 2009 | yes | no | no | yes | yes | yes | partly |
| 4Runner N280 | 2009 to 2024 | yes | no | no | yes | yes | yes | partly |
| 4Runner N500 | from 2024 | yes | no | no | yes | yes | yes | partly |
| Sequoia XK30 | 2000 to 2007 | yes | no | no | yes |  | yes | partly |
| Sequoia XK60 | 2007 to 2022 | yes | no | no | yes | yes | yes | partly |
| Sequoia XK80 | from 2022 | yes | no | no | yes | yes | yes | partly |
| Highlander XU20 | 2000 to 2007 | yes | no | no | partly |  | yes | partly |
| Highlander XU40 | 2007 to 2013 | yes | yes | no | yes | yes | yes | partly |
| Highlander XU50 | 2013 to 2019 | yes | no | no | yes | yes | yes | partly |
| Highlander XU70 | from 2019 | yes | yes | no | yes | yes | yes | partly |
| FJ Cruiser XJ10 | 2006 to 2014 | yes | yes | no | yes | yes | yes | partly |
| Venza AV10 | 2008 to 2015 | yes | no | no | partly | yes | yes | partly |
| Matrix E130 | 2002 to 2008 | yes | no | no | partly | yes | yes | partly |
| Matrix E140 | 2008 to 2013 | yes | no | no | yes | yes | yes | partly |
| Avalon XX20 | 1999 to 2004 | yes | no | no | yes |  | yes | partly |
| Avalon XX30 | 2004 to 2012 | yes | no | no | yes | yes | yes | partly |
| Avalon XX50 | 2018 to 2022 | yes | no | no | yes | yes | yes | partly |
| Venza II | 2021 to 2024 | yes | no | no | yes | yes | yes | no |
| Corolla Cross I | from 2020 | yes | yes | no | yes | yes | yes | no |
| Crown XVI | from 2023 | yes | no | no | yes | yes | yes | no |
| Crown Signia I | from 2025 | yes | yes | no | no | yes | yes | no |
| Grand Highlander I | from 2024 | yes | yes | no | yes | yes | yes | no |
| Yaris iA I | 2017 to 2018 | yes | no | no | yes | yes | yes | no |
| Avensis Verso XM20 | 2001 to 2009 | yes | partly | no | no | yes | yes | no |
| T100 I | 1993 to 1998 | yes | partly | no | no |  | yes | no |
| Avalon XX10 | 1995 to 1999 | yes | no | no | yes |  | yes | no |
| Avalon XX40 | 2013 to 2018 | yes | no | no | yes | yes | yes | no |
| Camry Solara I | 1999 to 2003 | yes | no | no | no |  | yes | no |
| Camry Solara II | 2004 to 2008 | yes | no | no | no | yes | yes | no |
| Hiace H10 | 1967 to 1977 |  | no | no |  |  |  |  |
| Hiace H20 | 1977 to 1985 | no | no | no |  |  |  |  |
| Hiace H50 | 1982 to 2007 | no | no | no | partly |  | yes | no |
| Hiace H100 | 1989 to 2004 | yes | no | no | partly |  | yes | no |
| Hiace XH10 | 1995 to 2012 | yes | no | no | partly | yes | yes | no |
| Hiace H200 | from 2004 | yes | no | no | yes | yes | yes | no |
| Hiace H300 | from 2019 | yes | no | no | yes | yes | yes | no |
| Innova AN40 | 2004 to 2016 | no | no | no | no | yes | yes | no |
| Innova AN140 | from 2015 | no | no | no | no | yes | yes | no |
| Innova AG10 | from 2022 | no | no | no | no | yes | yes | no |
| Kijang F10 | 1976 to 1981 | no | no | no |  |  |  |  |
| Kijang F20 | 1981 to 1986 | no | no | no |  |  |  |  |
| Kijang F40 | 1986 to 2005 | no | no | no |  |  |  |  |
| Kijang F60 | 1996 to 2007 | no | no | no | no |  | yes | no |
| Avanza F600 | 2003 to 2011 | no | no | no | no | yes | yes | no |
| Avanza F650 | 2011 to 2023 | no | no | no | partly | yes | yes | no |
| Avanza W100 | from 2021 | no | no | no | yes | yes | yes | no |
| Rush J200 | 2006 to 2017 | yes | no | no | no | yes | yes | no |
| Rush F800 | from 2017 | yes | no | no | no | yes | yes | no |
| Cami J100 | 1999 to 2006 | no | yes | no | no |  | yes | no |
| Calya B400 | from 2016 | no | yes | no | no | yes | yes | no |
| Agya B100 | 2013 to 2023 | no | no | no | no | yes | yes | no |
| Agya A350 | from 2023 | no | no | no | no | yes | yes | no |
| Raize A200 | from 2019 | yes | yes | no | no | yes | yes | no |
| Roomy M900 | from 2016 | no | yes | no | no | yes | yes | no |
| Passo AC10 | 2004 to 2010 | no | no | no | no | yes | yes | no |
| Passo AC30 | 2010 to 2016 | no | no | no | no | yes | yes | no |
| Passo M700 | 2016 to 2023 | no | no | no | no | yes | yes | no |
| Passo Sette M502 | 2008 to 2012 | no | yes | no | no | yes | yes | no |
| Duet M100 | 1998 to 2005 | no | yes | no | no |  | yes | no |
| Vios XP40 | 2002 to 2014 | yes | no | no | partly | yes | yes | no |
| Vios AC100 | from 2022 | yes | no | no | partly | yes | yes | no |
| Vios XP90 | 2005 to 2016 | yes | no | no | partly | yes | yes | no |
| Vios XP150 | from 2013 | yes | partly | no | partly | yes | yes | no |
| Yaris XP150 | from 2013 | yes | partly | no | yes | yes | yes | no |
| Yaris Cross AC200 | from 2023 | no | no | no | yes | yes | yes | no |
| Platz XP10 | 1999 to 2012 | no | partly | no | no | yes | yes | no |
| Etios AK10 | 2010 to 2023 | no | partly | no | no | yes | yes | no |
| Hilux Champ AN110 | from 2023 | no | yes | no | no | yes | yes | no |
| Hilux N10 | 1968 to 1972 |  | no | no |  |  |  |  |
| Hilux N20 | 1972 to 1978 |  | no | no |  |  |  |  |
| Hilux N30 | 1978 to 1988 | yes | no | no |  |  |  |  |
| Hilux N50 | 1983 to 1998 | yes | no | no |  |  |  |  |
| Corolla E10 | 1966 to 1970 |  | partly | no |  |  |  |  |
| Corolla E20 | 1970 to 1978 |  | no | no |  |  |  |  |
| Corolla E30 | 1974 to 1981 | no | no | no |  |  |  |  |
| Corolla E160 | 2012 to 2025 | no | yes | no | yes | yes | yes | no |
| Corolla Rumion E150 | 2007 to 2015 | no | partly | no | no | yes | yes | no |
| Corolla Spacio E110 | 1997 to 2001 | no | no | no | no |  | yes | no |
| Corolla Spacio E120 | 2001 to 2007 | no | no | no | no |  | yes | no |
| Sprinter Carib AL25 | 1982 to 1987 | no | no | no |  |  |  |  |
| Sprinter Carib AE95 | 1987 to 1995 | no | no | no |  |  |  |  |
| Sprinter Carib E110 | 1995 to 2002 | no | no | no |  |  |  |  |
| Sprinter Marino E100 | 1992 to 1998 | no | no | no |  |  |  |  |
| Tercel L10 | 1978 to 1982 | no | no | no |  |  |  |  |
| Tercel L20 | 1982 to 1988 | no | no | no |  |  |  |  |
| Tercel L30 | 1986 to 1990 | no | no | no |  |  |  |  |
| Tercel L40 | 1990 to 1994 | no | no | no |  |  |  |  |
| Tercel L50 | 1994 to 2003 | yes | no | no | no |  | yes | no |
| Paseo L40 | 1991 to 1995 | no | no | no |  |  |  |  |
| Paseo L50 | 1995 to 1999 | no | partly | no | no |  | yes | no |
| Ist XP60 | 2002 to 2007 | no | no | no | no |  | yes | no |
| Ist XP110 | 2007 to 2016 | no | no | no | no | yes | yes | no |
| bB XP30 | 2000 to 2005 | no | no | no | no |  | yes | no |
| bB QNC20 | 2005 to 2016 | no | no | no | no | yes | yes | no |
| WiLL Vi NCP19 | 2000 to 2001 | no | partly | no | no |  | yes | no |
| WiLL VS E12 | 2001 to 2004 | no | no | no | no |  | yes | no |
| WiLL Cypha NCP7 | 2002 to 2005 | no | no | no | no |  | yes | no |
| Raum XZ10 | 1997 to 2003 | no | no | no | no |  | yes | no |
| Raum XZ20 | 2003 to 2011 | no | no | no | no | yes | yes | no |
| Porte AP10 | 2004 to 2012 | no | no | no | no | yes | yes | no |
| Porte XP140 | 2012 to 2020 | no | no | no | no | yes | yes | no |
| Ractis XP100 | 2005 to 2010 | no | no | no | no | yes | yes | no |
| Ractis XP120 | 2010 to 2017 | no | no | no | no | yes | yes | no |
| Probox XP50 | 2002 to 2014 | no | no | no | no | yes | yes | no |
| Probox XP160 | from 2014 | no | no | no | no | yes | yes | no |
| Sienta XP80 | 2003 to 2015 | no | no | no | no | yes | yes | no |
| Sienta XP170 | 2015 to 2025 | no | no | no | no | yes | yes | no |
| Sienta XP210 | from 2022 | no | no | no | no | yes | yes | no |
| Isis ZGM10 | 2004 to 2017 | no | yes | no | no | yes | yes | no |
| Wish AE10 | 2003 to 2009 | no | no | no | no | yes | yes | no |
| Wish AE20 | 2009 to 2017 | no | no | no | no | yes | yes | no |
| Gaia XM10 | 1998 to 2004 | no | yes | no | no |  | yes | no |
| Nadia XN10 | 1998 to 2003 | no | no | no | no |  | yes | no |
| Opa XT10 | 2000 to 2005 | no | yes | no | no |  | yes | no |
| Caldina T190 | 1992 to 2002 | no | no | no |  |  |  |  |
| Caldina T210 | 1997 to 2002 | no | no | no | no |  | yes | no |
| Caldina T240 | 2002 to 2007 | no | no | no | no |  | yes | no |
| Premio T240 | 2001 to 2007 | no | no | no | yes |  | yes | no |
| Premio T260 | 2007 to 2021 | no | no | no | yes | yes | yes | no |
| Corona T10 | 1957 to 1960 |  | no | no |  |  |  |  |
| Corona T20 | 1960 to 1964 |  | no | no |  |  |  |  |
| Corona T40 | 1964 to 1970 |  | no | no |  |  |  |  |
| Corona T80 | 1970 to 1973 |  | no | no |  |  |  |  |
| Corona T100 | 1973 to 1979 |  | no | no |  |  |  |  |
| Corona T130 | 1978 to 1983 | no | no | no |  |  |  |  |
| Corona T140 | 1982 to 1998 | no | no | no |  |  |  |  |
| Corona T150 | 1983 to 1987 | no | no | no |  |  |  |  |
| Corona T170 | 1987 to 1995 | no | no | no |  |  |  |  |
| Corona T190 | 1992 to 1997 | no | no | no |  |  |  |  |
| Corona T210 | 1996 to 2001 | no | no | no | no |  | yes | no |
| Corona EXiV T180 | 1989 to 1993 | no | no | no |  |  |  |  |
| Corona EXiV T200 | 1993 to 1998 | no | no | no |  |  |  |  |
| Carina A10 | 1970 to 1977 |  | no | no |  |  |  |  |
| Carina A40 | 1977 to 1981 | no | no | no |  |  |  |  |
| Carina A60 | 1981 to 1988 | no | no | no |  |  |  |  |
| Carina T150 | 1984 to 1988 | no | no | no |  |  |  |  |
| Carina T170 | 1988 to 1992 | no | no | no |  |  |  |  |
| Carina T210 | 1996 to 2001 | no | no | no | no |  | yes | no |
| Carina II T150 | 1984 to 1988 | no | no | no |  |  |  |  |
| Carina II T170 | 1988 to 1992 | no | no | no |  |  |  |  |
| Carina ED T160 | 1985 to 1989 | no | no | no |  |  |  |  |
| Carina ED T180 | 1989 to 1993 | no | no | no |  |  |  |  |
| Carina ED T200 | 1993 to 1998 | no | no | no |  |  |  |  |
| Curren T200 | 1994 to 1998 | no | yes | no |  |  |  |  |
| Camry A40 | 1979 to 1982 | no | no | no |  |  |  |  |
| Camry V10 | 1982 to 1986 | no | no | no |  |  |  |  |
| Camry V20 | 1986 to 1992 | no | no | no |  |  |  |  |
| Camry V30 | 1990 to 1994 | no | no | no |  |  |  |  |
| Camry V40 | 1994 to 1998 | no | no | no |  |  |  |  |
| Vista V50 | 1998 to 2003 | no | no | no | no |  | yes | no |
| Aurion XV50 | 2012 to 2017 | no | no | no | no | yes | yes | no |
| Aurion XV40 | 2006 to 2012 | yes | no | no | no | yes | yes | no |
| Crown S10 | 1955 to 1962 |  | no | no |  |  |  |  |
| Crown S40 | 1962 to 1967 |  | no | no |  |  |  |  |
| Crown S50 | 1967 to 1971 |  | no | no |  |  |  |  |
| Crown S60 | 1971 to 1974 |  | no | no |  |  |  |  |
| Crown S80 | 1974 to 1979 |  | no | no |  |  |  |  |
| Crown S110 | 1979 to 1983 | no | no | no |  |  |  |  |
| Crown S120 | 1983 to 1987 | no | no | no |  |  |  |  |
| Crown S130 | 1987 to 2000 | no | no | no |  |  |  |  |
| Crown S140 | 1991 to 1995 | no | no | no |  |  |  |  |
| Crown S150 | 1995 to 2001 | no | no | no |  |  |  |  |
| Crown S170 | 1999 to 2007 | no | no | no | partly |  | yes | no |
| Crown S180 | 2003 to 2009 | no | no | no | partly | yes | yes | no |
| Crown S200 | 2008 to 2015 | no | no | no | yes | yes | yes | no |
| Crown S210 | 2012 to 2020 | no | no | no | yes | yes | yes | no |
| Crown S220 | 2018 to 2022 | no | no | no | yes | yes | yes | no |
| Crown Sport S236 | from 2023 | no | yes | no | no | yes | yes | no |
| Crown Sedan S230 | from 2023 | no | no | no | no | yes | yes | no |
| Crown Majesta S140 | 1991 to 1995 | no | no | no |  |  |  |  |
| Crown Majesta S150 | 1995 to 1999 | no | no | no |  |  |  |  |
| Crown Majesta S170 | 1999 to 2004 | no | no | no | no |  | yes | no |
| Crown Majesta S180 | 2004 to 2010 | no | no | no | no | yes | yes | no |
| Crown Majesta S200 | 2009 to 2015 | no | no | no | no | yes | yes | no |
| Crown Majesta S210 | 2013 to 2020 | no | no | no | no | yes | yes | no |
| Comfort XS10 | 1995 to 2018 | no | yes | no |  |  |  |  |
| JPN Taxi NTP10 | from 2017 | no | yes | no | no | yes | yes | no |
| Century G20 | 1967 to 1997 | no | no | no |  |  |  |  |
| Century G50 | 1997 to 2017 | no | no | no | no | yes | yes | no |
| Century G60 | from 2018 | no | no | no | no | yes | yes | no |
| Century SUV G70 | from 2023 | no | no | no | no | yes | yes | no |
| Mark II T60 | 1968 to 1974 |  | no | no |  |  |  |  |
| Mark II X10 | 1972 to 1976 |  | no | no |  |  |  |  |
| Mark II X30 | 1976 to 1980 |  | no | no |  |  |  |  |
| Mark II X60 | 1980 to 1984 | no | no | no |  |  |  |  |
| Mark II X70 | 1984 to 1997 | no | no | no |  |  |  |  |
| Mark II X80 | 1988 to 1995 | no | no | no |  |  |  |  |
| Mark II X90 | 1992 to 1996 | no | no | no |  |  |  |  |
| Mark II X100 | 1996 to 2000 | no | no | no | no |  | yes | no |
| Mark II X110 | 2000 to 2007 | no | no | no | no |  | yes | no |
| Mark X X120 | 2004 to 2010 | no | no | no | no | yes | yes | no |
| Mark X X130 | 2009 to 2019 | no | no | no | no | yes | yes | no |
| Mark X ZiO NA10 | 2007 to 2013 | no | yes | no | no | yes | yes | no |
| Progrès XG10 | 1998 to 2007 | no | yes | no | no |  | yes | no |
| Brevis XG10 | 2001 to 2007 | no | partly | no | no |  | yes | no |
| Altezza XE10 | 1998 to 2005 | no | no | no | no |  | yes | no |
| Aristo S140 | 1991 to 1997 | no | no | no |  |  |  |  |
| Aristo S160 | 1997 to 2005 | no | no | no | no |  | yes | no |
| Celsior XF10 | 1989 to 1994 | no | no | no |  |  |  |  |
| Celsior XF20 | 1994 to 2000 | no | no | no |  |  |  |  |
| Celsior XF30 | 2000 to 2006 | no | no | no | no |  | yes | no |
| Harrier XU10 | 1997 to 2003 | no | no | no | no |  | yes | no |
| Harrier XU30 | 2003 to 2013 | no | no | no | no | yes | yes | no |
| Harrier XU60 | 2013 to 2020 | no | no | no | no | yes | yes | no |
| Harrier XU80 | from 2020 | no | no | no | no | yes | yes | no |
| Voltz E130 | 2002 to 2004 | no | yes | no | no |  | yes | no |
| Cavalier III | 1995 to 2000 | no | no | no |  |  |  |  |
| Soarer Z10 | 1981 to 1985 | no | no | no |  |  |  |  |
| Soarer Z20 | 1986 to 1991 | no | no | no |  |  |  |  |
| Soarer Z30 | 1991 to 2001 | no | no | no |  |  |  |  |
| Soarer Z40 | 2001 to 2005 | no | no | no | no |  | yes | no |
| Alphard AH10 | 2002 to 2008 | no | no | no | no | yes | yes | no |
| Alphard AH20 | 2008 to 2015 | no | no | no | no | yes | yes | no |
| Alphard AH30 | 2015 to 2023 | no | no | no | no | yes | yes | no |
| Alphard AH40 | from 2023 | no | no | no | no | yes | yes | no |
| Noah R60 | 2001 to 2007 | no | no | no | no |  | yes | no |
| Noah R70 | 2007 to 2017 | no | no | no | no | yes | yes | no |
| Noah R80 | 2014 to 2021 | no | no | no | no | yes | yes | no |
| Noah R90 | from 2022 | no | no | no | no | yes | yes | no |
| LiteAce M10 | 1970 to 1979 |  | no | no |  |  |  |  |
| LiteAce M20 | 1979 to 1986 | no | no | no |  |  |  |  |
| LiteAce M30 | 1985 to 2007 | no | no | no |  |  |  |  |
| LiteAce R10 | 1976 to 1982 | no | no | no |  |  |  |  |
| LiteAce R20 | 1982 to 1996 | no | no | no |  |  |  |  |
| LiteAce R40 | 1996 to 2007 | no | no | no | no |  | yes | no |
| LiteAce S400 | from 2008 | no | no | no | no | yes | yes | no |
| Coaster U10 | 1969 to 1982 | no | no | no |  |  |  |  |
| Coaster B20 | 1982 to 1993 | no | no | no |  |  |  |  |
| Coaster B40 | 1993 to 2016 | no | no | no |  |  |  |  |
| Coaster B60 | from 2016 | no | no | no | no | yes | yes | no |
| Publica P10 | 1961 to 1966 |  | no | no |  |  |  |  |
| Publica P20 | 1966 to 1971 |  | no | no |  |  |  |  |
| Publica P30 | 1969 to 1988 | no | no | no |  |  |  |  |
| Sports 800 UP15 | 1965 to 1969 |  | yes | no |  |  |  |  |
| 2000GT F10 | 1967 to 1970 |  | yes | no |  |  |  |  |
| Starlet P40 | 1973 to 1978 |  | no | no |  |  |  |  |
| Starlet P60 | 1978 to 1984 | no | no | no |  |  |  |  |
| Starlet P70 | 1984 to 1989 | no | no | no |  |  |  |  |
| Celica A20 | 1970 to 1977 |  | no | no |  |  |  |  |
| Celica A40 | 1977 to 1981 | no | no | no |  |  |  |  |
| Celica A60 | 1981 to 1985 | no | no | no |  |  |  |  |
| Supra A40 | 1978 to 1981 | no | no | no |  |  |  |  |
| Supra A60 | 1981 to 1985 | no | no | no |  |  |  |  |
| Sera EXY10 | 1990 to 1995 | no | yes | no |  |  |  |  |
| Mega Cruiser BXD20 | 1995 to 2001 | no | yes | no |  |  |  |  |
| Blizzard LD10 | 1980 to 1984 | no | no | no |  |  |  |  |
| Blizzard LD20 | 1984 to 1990 | no | no | no |  |  |  |  |
| Land Cruiser J20 | 1955 to 1968 |  | no | no |  |  |  |  |
| Land Cruiser J40 | 1960 to 2001 | no | no | no |  |  |  |  |
| Land Cruiser J50 | 1967 to 1980 |  | no | no |  |  |  |  |
| Land Cruiser J60 | 1980 to 1992 | no | partly | no |  |  |  |  |
| Land Cruiser FJ J240 | from 2026 | no | yes | no | no | yes | yes | no |
| Stout K40 | 1960 to 1978 |  | no | no |  |  |  |  |
| Stout K110 | 1978 to 2000 | no | no | no |  |  |  |  |
| Sai AZK10 | 2009 to 2017 | no | yes | no | no | yes | yes | no |
| C+pod RMV12 | 2021 to 2024 | no | yes |  | no | yes | yes | no |
| bZ3 EA10 | from 2023 | no | yes |  | no | yes | yes | no |
| bZ3X EG10 | from 2025 | no | no |  | no | yes | yes | no |
| bZ5 EA11 | from 2025 | no | no |  | no | yes | yes | no |
| bZ7 EP10 | from 2026 | no | no |  | no | yes | yes | no |
| Glanza WB1 | 2019 to 2022 | no | no | no | no | yes | yes | no |
| Glanza WB2 | from 2022 | no | no | no | no | yes | yes | no |
| Rumion NC | from 2021 | no | no | no | no | yes | yes | no |
| Urban Cruiser YF | 2020 to 2022 | no | no | no | no | yes | yes | no |
| Urban Cruiser Hyryder YM | from 2022 | no | no | no | no | yes | yes | no |
| Urban Cruiser Taisor WDB3S | from 2024 | no | no | no | no | yes | yes | no |
| Belta AVB | 2021 to 2025 | no | yes | no | no | yes | yes | no |
| Yaris Verso XP20 | 1999 to 2005 | no | yes | no | no |  | yes | no |
| 4Runner N60 | 1983 to 1989 | no | no | no |  |  |  |  |
| 4Runner N120 | 1989 to 1995 | no | no | no |  |  |  |  |
| Deliboy XC10 | 1989 to 1995 | no | yes | no |  |  |  |  |
| Fortuner AN50 | 2004 to 2015 | no | no | no | partly | yes | yes | no |
| Fortuner AN150 | from 2015 | yes | no | no | yes | yes | yes | no |
| Aqua NHP10 | 2011 to 2021 | yes | no | no | yes | yes | yes | no |
| Aqua XP210 | from 2021 | no | no | no | yes | yes | yes | no |
| Previa XR50 | 2006 to 2019 | yes | no | no | no | yes | yes | no |

</details>

<details><summary>Trabant (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 601 P601 | 1964 to 1990 | no | yes | no |  |  |  |  |
| 1.1 P1.1 | 1989 to 1991 | no | partly | no |  |  |  |  |

</details>

<details><summary>Tramontana (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Tramontana I | from 2007 | no | no | no | no | no | no | no |

</details>

<details><summary>Trekka (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Trekka I | 1966 to 1972 |  | no | no |  |  |  |  |

</details>

<details><summary>Triumph (27)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Super 7 I | 1930 to 1934 |  | no | no |  |  |  |  |
| Super 9 I | 1931 to 1933 |  | partly | no |  |  |  |  |
| Gloria I | 1933 to 1938 |  | no | no |  |  |  |  |
| Dolomite I | 1934 to 1940 |  | no | no |  |  |  |  |
| Renown I | 1946 to 1954 |  | partly | no |  |  |  |  |
| Roadster I | 1946 to 1949 |  | partly | no |  |  |  |  |
| Mayflower I | 1949 to 1953 |  | yes | no |  |  |  |  |
| TR2 I | 1953 to 1955 |  | yes | no |  |  |  |  |
| TR3 I | 1955 to 1962 |  | yes | no |  |  |  |  |
| Italia I | 1959 to 1962 |  | yes | no |  |  |  |  |
| TR4 I | 1961 to 1965 |  | yes | no |  |  |  |  |
| TR4A I | 1965 to 1967 |  | no | no |  |  |  |  |
| TR5 I | 1967 to 1968 |  | yes | no |  |  |  |  |
| TR6 I | 1968 to 1976 |  | yes | no |  |  |  |  |
| TR7 I | 1974 to 1981 | no | partly | no |  |  |  |  |
| TR8 I | 1978 to 1981 | no | no | no |  |  |  |  |
| Herald I | 1959 to 1971 |  | yes | no |  |  |  |  |
| Vitesse I | 1962 to 1971 |  | yes | no |  |  |  |  |
| Spitfire I | 1962 to 1980 |  | yes | no |  |  |  |  |
| GT6 I | 1966 to 1973 |  | partly | no |  |  |  |  |
| 2000 I | 1963 to 1977 |  | partly | no |  |  |  |  |
| 1300 I | 1965 to 1970 |  | yes | no |  |  |  |  |
| 1500 I | 1970 to 1976 |  | yes | no |  |  |  |  |
| Toledo I | 1970 to 1976 |  | yes | no |  |  |  |  |
| Dolomite II | 1972 to 1980 |  | no | no |  |  |  |  |
| Stag I | 1970 to 1977 |  | yes | no |  |  |  |  |
| Acclaim I | 1981 to 1984 | no | yes | no |  |  |  |  |

</details>

<details><summary>Troller (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Pantanal I | 2006 to 2008 | no | no | no | no | no | no | no |
| RF Sport I | 1996 to 2001 | no | no | no |  |  |  |  |
| T4 I | 2001 to 2014 | no | no | no | no | no | no | no |
| T4 II | 2014 to 2021 | no | no | no | no | no | no | no |

</details>

<details><summary>Tucker (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 48 I | 1947 to 1948 |  | yes | no |  |  |  |  |

</details>

<details><summary>TVR (19)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Grantura I | 1958 to 1967 |  | no | no |  |  |  |  |
| Vixen I | 1967 to 1973 |  | no | no |  |  |  |  |
| Tuscan I | 1967 to 1971 |  | no | no |  |  |  |  |
| M Series I | 1972 to 1979 |  | partly | no |  |  |  |  |
| Tasmin I | 1980 to 1987 | no | yes | no |  |  |  |  |
| 350i I | 1983 to 1989 | no | no | no |  |  |  |  |
| 390SE I | 1984 to 1989 | no | yes | no |  |  |  |  |
| 420 SEAC I | 1986 to 1988 | no | yes | no |  |  |  |  |
| S I | 1987 to 1994 | no | no | no |  |  |  |  |
| 400SE I | 1988 to 1991 | no | no | no |  |  |  |  |
| 450 SEAC I | 1988 to 1989 | no | yes | no |  |  |  |  |
| Griffith I | 1991 to 2002 | yes | partly | no |  |  |  |  |
| Chimaera I | 1992 to 2003 | yes | yes | no |  |  |  |  |
| Cerbera I | 1996 to 2006 | yes | yes | no |  |  |  |  |
| Tuscan II | 1999 to 2006 | yes | no | no |  |  |  |  |
| Typhon I | 2000 to 2006 | no | no | no |  |  |  |  |
| Tamora I | 2002 to 2006 | no | yes | no |  |  |  |  |
| T350 I | 2002 to 2006 | yes | yes | no |  |  |  |  |
| Sagaris I | 2005 to 2006 | no | yes | no |  |  |  |  |

</details>

<details><summary>Twike (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Twike III I | from 1995 | no | no |  | no | no | no | no |

</details>

<details><summary>UAZ (9)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 469 I | 1972 to 2013 | no | yes | no | no | no | no | no |
| 452 Bukhanka I | from 1965 | no | no | no | no | no | no | no |
| Hunter I | from 2003 | no | no | no | no | no | no | no |
| Patriot I | from 2005 | no | partly | no | no | no | no | no |
| Pickup I | from 2008 | no | no | no | no | no | no | no |
| Profi I | from 2017 | no | no | no | no | no | no | no |
| Simbir I | 2000 to 2005 | no | no | no |  |  |  |  |
| 3160 I | 1997 to 2004 | no | no | no |  |  |  |  |
| Bars I | 1999 to 2010 | no | no | no |  |  |  |  |

</details>

<details><summary>UMM (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Alter I and II | 1985 to 1996 | no | no | no |  |  |  |  |
| Alter 2000 I | 2000 to 2004 | no | no | no | no |  | no | no |
| Cournil I | 1977 to 1985 | no | no | no |  |  |  |  |

</details>

<details><summary>Unilli (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| AX-50 I | 2002 to 2015 | no | no | no | no | no | no | no |

</details>

<details><summary>VAM (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| American I | 1975 to 1983 | no | no | no |  |  |  |  |
| Classic I | 1972 to 1976 |  | no | no |  |  |  |  |
| Lerma I | 1981 to 1983 | no | no | no |  |  |  |  |

</details>

<details><summary>Vanden Plas (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Princess 3-Litre I | 1959 to 1964 |  | no | no |  |  |  |  |
| Princess R I | 1964 to 1968 |  | no | no |  |  |  |  |
| Princess 1100/1300 I | 1964 to 1974 |  | no | no |  |  |  |  |
| 1500 I | 1974 to 1982 | no | no | no |  |  |  |  |

</details>

<details><summary>Vanderhall (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Carmel I | from 2019 | no | no | no | no | no | no | no |
| Laguna I | from 2016 | no | no | no | no | no | no | no |
| Venice I | from 2017 | no | no | no | no | no | no | no |

</details>

<details><summary>Vauxhall (35)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Cadet VY | 1930 to 1933 |  | partly | no |  |  |  |  |
| Eighty T | 1930 to 1933 |  | no | no |  |  |  |  |
| Light Six AS | 1933 to 1935 |  | no | no |  |  |  |  |
| Light Six D | 1935 to 1938 |  | no | no |  |  |  |  |
| Big Six BX | 1934 to 1936 |  | no | no |  |  |  |  |
| 25 G | 1937 to 1940 |  | no | no |  |  |  |  |
| 10-4 H | 1937 to 1947 |  | partly | no |  |  |  |  |
| 12-4 I | 1939 to 1946 |  | no | no |  |  |  |  |
| 14-6 J | 1939 to 1948 |  | partly | no |  |  |  |  |
| Wyvern LIX | 1948 to 1951 |  | no | no |  |  |  |  |
| Wyvern E | 1951 to 1957 |  | no | no |  |  |  |  |
| Velox L | 1948 to 1951 |  | no | no |  |  |  |  |
| Velox E | 1951 to 1957 |  | no | no |  |  |  |  |
| Velox PA | 1957 to 1962 |  | no | no |  |  |  |  |
| Velox PB | 1962 to 1965 |  | no | no |  |  |  |  |
| Cresta E | 1954 to 1957 |  | no | no |  |  |  |  |
| Cresta PA | 1957 to 1962 |  | no | no |  |  |  |  |
| Cresta PB | 1962 to 1965 |  | no | no |  |  |  |  |
| Cresta PC | 1965 to 1972 |  | no | no |  |  |  |  |
| Viscount PC | 1966 to 1972 |  | no | no |  |  |  |  |
| Victor F | 1957 to 1961 |  | no | no |  |  |  |  |
| Victor FB | 1961 to 1964 |  | no | no |  |  |  |  |
| Victor FC | 1963 to 1967 |  | no | no |  |  |  |  |
| Victor FD | 1967 to 1972 |  | no | no |  |  |  |  |
| Victor FE | 1972 to 1978 |  | no | no |  |  |  |  |
| Ventora FD | 1968 to 1972 |  | no | no |  |  |  |  |
| Ventora FE | 1972 to 1976 |  | no | no |  |  |  |  |
| Viva HA | 1963 to 1966 |  | no | no |  |  |  |  |
| Viva HB | 1966 to 1970 |  | no | no |  |  |  |  |
| Viva HC | 1970 to 1979 |  | no | no |  |  |  |  |
| Firenza HC | 1970 to 1975 |  | yes | no |  |  |  |  |
| Magnum HC | 1973 to 1978 |  | yes | no |  |  |  |  |
| Chevette I | 1975 to 1984 | no | no | no |  |  |  |  |
| Monaro I | 2004 to 2006 | no | no | no | no |  | no | no |
| VXR8 I | 2007 to 2017 | no | no | no | no | yes | no | no |

</details>

<details><summary>Vector (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| M12 I | 1995 to 1999 | no | partly | no | no |  | no | no |
| W8 I | 1989 to 1993 | no | partly | no |  |  |  |  |

</details>

<details><summary>Vemag (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Belcar I | 1958 to 1967 |  | no | no |  |  |  |  |
| Candango I | 1958 to 1963 |  | no | no |  |  |  |  |
| Vemaguet I | 1958 to 1967 |  | no | no |  |  |  |  |

</details>

<details><summary>Vencer (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Sarthe I | 2015 to 2015 | no | yes | no | no | no | no | no |

</details>

<details><summary>Venturi (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 400 GT I | 1994 to 1997 | no | yes | no |  |  |  |  |
| Atlantique I | 1991 to 2000 | no | yes | no |  |  |  |  |
| Fétish I | 2004 to 2015 | no | yes |  | no | no | no | no |
| MVS Coupé I | 1987 to 1996 | no | no | no |  |  |  |  |

</details>

<details><summary>Venucia (13)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| D50 I | 2012 to 2016 | no | yes | no | no | no | no | no |
| D60 I | from 2017 | no | yes | no | no | no | no | no |
| M50V I | 2016 to 2020 | no | partly | no | no | no | no | no |
| R30 I | 2014 to 2017 | no | yes | no | no | no | no | no |
| R50 I | 2012 to 2016 | no | yes | no | no | no | no | no |
| T60 I | from 2018 | no | no | no | no | no | no | no |
| T70 I | 2014 to 2020 | no | partly | no | no | no | no | no |
| T90 I | 2016 to 2022 | no | partly | no | no | no | no | no |
| V-Online I | from 2021 | no | no | no | no | no | no | no |
| VX6 I | from 2023 | no | no |  | no | no | no | no |
| Xing I | from 2020 | no | no | no | no | no | no | no |
| e30 I | 2014 to 2017 | no | no |  | no | no | no | no |
| e30 II | 2019 to 2023 | no | no |  | no | no | no | no |

</details>

<details><summary>Vespa (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 400 I | 1957 to 1961 |  | yes | no |  |  |  |  |

</details>

<details><summary>VinFast (13)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Fadil I | 2019 to 2022 | no | no | no | no | no | no | partly |
| Lux A2.0 I | 2019 to 2022 | no | partly | no | no | no | no | partly |
| Lux SA2.0 I | 2019 to 2022 | no | partly | no | no | no | no | partly |
| VF e34 I | 2021 to 2023 | no | no |  | no | no | no | partly |
| VF 8 I | from 2022 | yes | yes |  | no | no | no | partly |
| VF 9 I | from 2023 | no | no |  | no | no | no | partly |
| VF 6 I | from 2023 | no | yes |  | no | no | no | partly |
| VF 3 I | from 2024 | no | no |  | no | no | no | partly |
| VF 7 I | from 2025 | no | no |  | no | no | no | no |
| EC Van I | from 2025 | no | no |  | no | no | no | no |
| VF 2 I | from 2025 | no | no |  | no | no | no | no |
| VF 5 I | from 2023 | no | no |  | no | no | no | no |
| VF MPV 7 I | from 2025 | no | no |  | no | no | no | no |

</details>

<details><summary>Volga (8)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| GAZ-21 I | 1956 to 1970 |  | no | no |  |  |  |  |
| GAZ-24 I | 1970 to 1992 | no | no | no |  |  |  |  |
| GAZ-3102 I | 1982 to 2009 | no | no | no | no | no | no | no |
| GAZ-3110 I | 1997 to 2009 | no | no | no | no | no | no | no |
| Siber I | 2008 to 2010 | no | yes | no | no | no | no | no |
| GAZ-3105 I | 1992 to 1996 | no | no | no |  |  |  |  |
| GAZ-3111 I | 2000 to 2004 | no | no | no |  |  |  |  |
| K50 I | from 2026 | no | no | no | no | no | no | no |

</details>

<details><summary>Volkswagen (204)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Käfer Typ 1 | 1938 to 2003 | no | partly | no |  |  |  |  |
| Golf I | 1974 to 1983 | yes | yes | no |  |  |  |  |
| Golf Cabriolet I | 1979 to 1993 | yes | no | no |  |  |  |  |
| Golf II | 1983 to 1992 | yes | yes | no |  |  |  |  |
| Golf III | 1991 to 1998 | yes | yes | no | yes |  | yes | no |
| Golf Variant III | 1993 to 1999 | yes | no | no | no |  | yes | no |
| Golf Cabriolet III | 1993 to 2002 | yes | no | no | no |  | yes | no |
| Golf IV | 1997 to 2006 | yes | yes | yes | yes |  | yes | yes |
| Golf V | 2003 to 2009 | yes | yes | yes | yes | yes | yes | yes |
| Golf Plus I | 2005 to 2014 | yes | yes | no | no | yes | yes | yes |
| Golf VI | 2008 to 2013 | yes | yes | yes | yes | yes | yes | yes |
| Golf Variant VI | 2009 to 2013 | yes | no | no | no | yes | yes | partly |
| Golf Cabriolet VI | 2011 to 2016 | no | no | no | no | yes | yes | partly |
| Golf VII | 2012 to 2020 | yes | yes | yes | yes | yes | yes | yes |
| Golf Sportsvan I | 2014 to 2020 | yes | yes | no | no | yes | yes | partly |
| Golf VIII | from 2019 | yes | yes | yes | yes | yes | yes | yes |
| Jetta I | 1979 to 1984 | yes | yes | no |  |  |  |  |
| Jetta II | 1984 to 1992 | yes | partly | no |  |  |  |  |
| Vento III | 1991 to 1998 | yes | partly | no | no |  | yes | no |
| Bora IV | 1998 to 2005 | yes | partly | no | no |  | yes | partly |
| Jetta V | 2005 to 2010 | yes | yes | no | yes | yes | yes | partly |
| Jetta VI | 2010 to 2018 | yes | partly | no | yes | yes | yes | partly |
| Jetta VII | from 2018 | yes | partly | no | yes | yes | yes | partly |
| Polo I | 1975 to 1981 | yes | yes | no |  |  |  |  |
| Polo II | 1981 to 1994 | yes | partly | no |  |  |  |  |
| Polo III | 1994 to 2001 | yes | yes | no | yes |  | yes | no |
| Polo Classic III | 1995 to 2001 | yes | partly | no | no |  | yes | no |
| Polo IV | 2001 to 2009 | yes | yes | yes | yes | yes | yes | no |
| Polo V | 2009 to 2017 | yes | yes | yes | yes | yes | yes | yes |
| Polo VI | from 2017 | yes | yes | yes | yes | yes | yes | yes |
| Passat B2 | 1980 to 1988 | yes | yes | no |  |  |  |  |
| Passat B3 | 1988 to 1993 | yes | partly | no |  |  |  |  |
| Passat B4 | 1993 to 1997 | yes | partly | no | yes |  | yes | no |
| Passat B5 | 1996 to 2005 | yes | no | yes | yes |  | yes | no |
| Passat B6 | 2005 to 2010 | yes | partly | yes | yes | yes | yes | yes |
| Passat B7 | 2010 to 2015 | yes | partly | yes | yes | yes | yes | yes |
| Passat B8 | 2014 to 2023 | yes | yes | yes | yes | yes | yes | yes |
| Passat B9 | from 2023 | yes | yes | no | yes | yes | yes | yes |
| Passat NMS I | 2011 to 2022 | yes | partly | no | no | yes | yes | partly |
| Atlas I | from 2017 | yes | yes | no | yes | yes | yes | partly |
| Atlas Cross Sport I | from 2019 | yes | no | no | no | yes | yes | partly |
| Routan I | 2008 to 2014 | yes | yes | no | no | yes | yes | no |
| Taos I | from 2022 | yes | partly | no | yes | yes | yes | no |
| Passat CC I | 2008 to 2016 | yes | partly | no | yes | yes | yes | partly |
| Arteon I | from 2017 | yes | yes | no | partly | yes | yes | yes |
| Phaeton I | 2002 to 2016 | yes | partly | no | no | yes | yes | no |
| Corrado I | 1988 to 1995 | yes | yes | no |  |  |  |  |
| Scirocco I | 1974 to 1981 | yes | yes | no |  |  |  |  |
| Scirocco II | 1981 to 1992 | yes | yes | no |  |  |  |  |
| Scirocco III | 2008 to 2017 | yes | yes | no | yes | yes | yes | partly |
| Lupo I | 1998 to 2005 | yes | yes | no | no |  | yes | no |
| Fox I | 2005 to 2011 | yes | yes | no | no | yes | yes | no |
| up! I | 2011 to 2023 | yes | yes | no | yes | yes | yes | yes |
| New Beetle I | 1997 to 2010 | yes | yes | no | no | yes | yes | no |
| New Beetle Cabriolet I | 2002 to 2010 | yes | yes | no | no | yes | yes | no |
| Beetle II | 2011 to 2019 | yes | yes | no | yes | yes | yes | partly |
| Eos I | 2006 to 2015 | yes | yes | no | no | yes | yes | partly |
| Touran I | 2003 to 2015 | yes | yes | yes | yes | yes | yes | yes |
| Touran II | from 2015 | yes | yes | no | yes | yes | yes | yes |
| Sharan I | 1995 to 2010 | yes | no | no | yes | yes | yes | no |
| Sharan II | 2010 to 2022 | yes | yes | no | yes | yes | yes | yes |
| Touareg I | 2002 to 2010 | yes | yes | no | yes | yes | yes | no |
| Touareg II | 2010 to 2018 | yes | yes | no | yes | yes | yes | partly |
| Touareg III | from 2018 | yes | yes | no | yes | yes | yes | partly |
| Tiguan I | 2007 to 2016 | yes | yes | yes | yes | yes | yes | yes |
| Tiguan II | 2016 to 2024 | yes | yes | yes | yes | yes | yes | yes |
| Tiguan III | from 2024 | yes | yes | no | yes | yes | yes | yes |
| Tayron I | from 2024 | yes | yes | no | yes | yes | yes | partly |
| T-Roc I | 2017 to 2025 | yes | yes | no | yes | yes | yes | yes |
| T-Roc II | from 2025 | yes | no | no | yes | yes | yes | no |
| T-Cross I | from 2018 | yes | yes | no | yes | yes | yes | yes |
| Taigo I | from 2021 | yes | yes | no | yes | yes | yes | partly |
| ID.3 I | from 2019 | yes | yes |  | partly | yes | yes | partly |
| ID.4 I | from 2020 | yes | yes |  | yes | yes | yes | partly |
| ID.5 I | from 2021 | yes | yes |  | partly | yes | yes | partly |
| ID.7 I | from 2023 | yes | yes |  | partly | yes | yes | partly |
| ID. Buzz I | from 2022 | yes | yes |  | yes | yes | yes | partly |
| Caddy I | 1979 to 1992 | yes | no | no |  |  |  |  |
| Caddy II | 1995 to 2004 | yes | no | no | partly |  | yes | no |
| Caddy III | 2003 to 2020 | yes | yes | yes | yes | yes | yes | yes |
| Caddy V | from 2020 | yes | yes | no | yes | yes | yes | yes |
| Transporter T3 | 1979 to 1992 | yes | partly | no |  |  |  |  |
| Transporter T4 | 1990 to 2003 | yes | partly | no | yes |  | yes | no |
| Transporter T5 | 2003 to 2015 | yes | yes | yes | yes | yes | yes | yes |
| Transporter T6 | 2015 to 2019 | yes | yes | no | yes | yes | yes | yes |
| Transporter T6.1 | 2019 to 2024 | yes | yes | no | yes | yes | yes | yes |
| Transporter VII | from 2024 | yes | yes | no | yes | yes | yes | no |
| Multivan T7 | from 2021 | yes | yes | no | yes | yes | yes | partly |
| LT I | 1975 to 1996 | no | no | no |  |  |  |  |
| LT II | 1996 to 2006 | yes | no | no | no |  | yes | no |
| Crafter I | 2006 to 2016 | yes | yes | no | yes | yes | yes | partly |
| Crafter II | from 2016 | yes | yes | no | yes | yes | yes | partly |
| Amarok I | 2010 to 2020 | yes | yes | no | yes | yes | yes | partly |
| Amarok II | from 2022 | yes | yes | no | yes | yes | yes | partly |
| ID. Polo I | from 2026 | yes | yes |  | no | yes | yes | no |
| ID. Cross I | from 2026 | yes | yes |  | no | yes | yes | no |
| Virtus I | from 2018 | yes | yes | no | yes | yes | yes | no |
| 1500 I | 1982 to 1991 | no | no | no |  |  |  |  |
| Apollo I | 1989 to 1992 | no | yes | no |  |  |  |  |
| Brasília I | 1973 to 1982 | no | yes | no |  |  |  |  |
| Carat I | 1987 to 1991 | no | no | no |  |  |  |  |
| Citi Golf I | 1984 to 2009 | no | yes | no |  |  |  |  |
| Corsar I | 1984 to 1988 | no | no | no |  |  |  |  |
| Gacel I | 1983 to 1993 | no | no | no |  |  |  |  |
| Gol G1 | 1980 to 1996 | no | no | no |  |  |  |  |
| Gol G2 to G4 | 1994 to 2015 | yes | no | no | no | yes | yes | no |
| Gol G5 to G8 | 2008 to 2023 | yes | no | no | no | yes | yes | no |
| Logus I | 1993 to 1997 | no | no | no |  |  |  |  |
| Parati I | 1982 to 2012 | no | partly | no | no | yes | yes | no |
| Pointer I | 1993 to 1996 | no | no | no |  |  |  |  |
| Polo Vivo II | from 2018 | no | no | no | no | yes | yes | no |
| SP2 I | 1972 to 1975 |  | yes | no |  |  |  |  |
| Santana Quantum I | 1985 to 2003 | no | no | no |  |  |  |  |
| Saveiro G1 to G4 | 1982 to 2009 | no | no | no |  |  |  |  |
| Saveiro G5 and later | from 2009 | yes | no | no | no | yes | yes | no |
| Senda I | 1991 to 1997 | no | no | no |  |  |  |  |
| SpaceFox I | 2006 to 2019 | yes | no | no | no | yes | yes | no |
| Tera I | from 2025 | no | partly | no | no | yes | yes | no |
| Voyage I | 1981 to 1996 | no | no | no |  |  |  |  |
| Voyage II | 2008 to 2023 | yes | no | no | no | yes | yes | no |
| 1600 (Brazil) I | 1968 to 1975 |  | no | no |  |  |  |  |
| Fox (Brazil) I | 2003 to 2021 | yes | no | no | no | yes | yes | no |
| Kombi (Brazil) T1 and T2 | 1950 to 2013 | no | no | no | no | yes | yes | no |
| Santana (Brazil) I | 1984 to 2006 | no | no | no |  |  |  |  |
| Kübelwagen Typ 82 | 1940 to 1945 |  | no | no |  |  |  |  |
| Schwimmwagen Typ 166 | 1942 to 1944 |  | no | no |  |  |  |  |
| Kommandeurswagen Typ 87 | 1941 to 1946 |  | yes | no |  |  |  |  |
| Hebmüller Cabriolet Typ 14A | 1949 to 1953 |  | no | no |  |  |  |  |
| Transporter T1 | 1950 to 1967 |  | partly | no |  |  |  |  |
| Transporter T2 | 1967 to 1979 |  | no | no |  |  |  |  |
| Karmann Ghia Typ 14 | 1955 to 1974 |  | partly | no |  |  |  |  |
| Karmann Ghia Typ 34 I | 1961 to 1969 |  | yes | no |  |  |  |  |
| Karmann Ghia TC Typ 145 | 1972 to 1975 |  | no | no |  |  |  |  |
| 1500/1600 Typ 3 | 1961 to 1973 |  | no | no |  |  |  |  |
| 411/412 Typ 4 | 1968 to 1974 |  | no | no |  |  |  |  |
| K70 I | 1970 to 1975 |  | partly | no |  |  |  |  |
| 181 Typ 181 | 1968 to 1983 | no | yes | no |  |  |  |  |
| Fridolin Typ 147 | 1964 to 1974 |  | partly | no |  |  |  |  |
| Hormiga EA489 | 1976 to 1979 |  | no | no |  |  |  |  |
| Country Buggy I | 1967 to 1980 |  | partly | no |  |  |  |  |
| Iltis Typ 183 | 1978 to 1988 | no | no | no |  |  |  |  |
| Passat B1 | 1973 to 1981 | no | yes | no |  |  |  |  |
| Derby I | 1977 to 1984 | no | no | no |  |  |  |  |
| Taro I | 1989 to 1997 | no | no | no |  |  |  |  |
| Golf Variant IV | 1999 to 2006 | no | no | no | no |  | yes | no |
| Golf Variant V | 2007 to 2009 | no | no | no | no | yes | yes | no |
| Golf Variant VII | 2013 to 2020 | no | no | no | no | yes | yes | no |
| Golf Variant VIII | from 2020 | no | no | no | no | yes | yes | no |
| XL1 I | 2013 to 2016 | no | no | no | no | yes | yes | no |
| Fox (North America) I | 1987 to 1993 | no | no | no |  |  |  |  |
| Polo Playa I | 1996 to 2002 | no | no | no |  |  |  |  |
| Santana 2000 I | 1995 to 2004 | no | no | no |  |  |  |  |
| ID. Tiguan I | from 2026 | no | no |  | no | yes | yes | no |
| Transporter (South Africa) T3 | 1992 to 2002 | no | no | no |  |  |  |  |
| Bora (Mexico) IV | 2005 to 2015 | yes | no | no | no | yes | yes | no |
| Golf (Brazil) IV | 1999 to 2014 | yes | no | no | no | yes | yes | no |
| Polo (Brazil) IV | 2002 to 2014 | yes | no | no | no | yes | yes | no |
| Polo Classic (Argentina) III | 1997 to 2009 | no | no | no | no | yes | yes | no |
| Fox (South Africa) I | 1982 to 1999 | no | no | no |  |  |  |  |
| Caddy (South Africa) I | 1981 to 2007 | no | no | no |  |  |  |  |
| Polo Vivo I | 2010 to 2017 | no | no | no | no | yes | yes | no |
| Polo Sedan A05 | 2010 to 2022 | no | partly | no | no | yes | yes | no |
| Ameo I | 2016 to 2020 | no | yes | no | no | yes | yes | no |
| Taigun I | from 2021 | no | yes | no | no | yes | yes | no |
| Santana (China) B2 | 1983 to 2013 | no | no | no | no | yes | yes | no |
| Santana 3000 I | 2004 to 2008 | no | no | no | no | yes | yes | no |
| Santana Vista I | 2008 to 2013 | no | no | no | no | yes | yes | no |
| Santana (China) A05 | 2012 to 2022 | no | no | no | no | yes | yes | no |
| Jetta (China) II | 1991 to 2013 | no | no | no | no | yes | yes | no |
| Jetta (China) NF | 2013 to 2020 | no | no | no | no | yes | yes | no |
| Bora (China) II | 2008 to 2015 | no | no | no | no | yes | yes | no |
| Bora (China) III | 2015 to 2022 | no | no | no | no | yes | yes | no |
| Bora (China) IV | 2018 to 2026 | no | no | no | no | yes | yes | no |
| Lavida I | 2008 to 2012 | no | no | no | no | yes | yes | no |
| Lavida II | 2012 to 2023 | no | no | no | no | yes | yes | no |
| Lavida III | from 2018 | no | no | no | no | yes | yes | no |
| Lavida Pro IV | from 2025 | no | no | no | no | yes | yes | no |
| Sagitar L I | from 2025 | no | yes | no | no | yes | yes | no |
| Sagitar S I | from 2026 | no | yes | no | no | yes | yes | no |
| Lamando I | 2014 to 2022 | no | no | no | no | yes | yes | no |
| Lamando II | from 2022 | no | no | no | no | yes | yes | no |
| Passat Lingyu I | 2005 to 2011 | no | yes | no | no | yes | yes | no |
| Passat (China) NMS | 2011 to 2019 | no | no | no | no | yes | yes | no |
| Passat (China) II | from 2019 | no | no | no | no | yes | yes | no |
| Passat Pro I | from 2024 | no | no | no | no | yes | yes | no |
| Magotan B9 | from 2024 | no | no | no | no | yes | yes | no |
| Phideon I | 2016 to 2023 | no | yes | no | no | yes | yes | no |
| Tharu I | from 2018 | no | partly | no | no | yes | yes | no |
| Tayron (China) I | from 2018 | no | no | no | no | yes | yes | no |
| Tavendor I | from 2022 | no | no | no | no | yes | yes | no |
| Talagon I | from 2021 | no | yes | no | no | yes | yes | no |
| Viloran I | from 2020 | no | no | no | no | yes | yes | no |
| Atlas II | from 2025 | no | no | no | yes | yes | yes | no |
| ID.6 I | 2021 to 2026 | no | partly |  | no | yes | yes | no |
| ID. Unyx 06 I | from 2024 | no | no |  | no | yes | yes | no |
| ID. Unyx 07 I | from 2026 | no | no |  | no | yes | yes | no |
| ID. Unyx 08 I | from 2026 | no | partly |  | no | yes | yes | no |
| ID. Unyx 09 I | from 2026 | no | no |  | no | yes | yes | no |
| ID. Aura T6 I | from 2026 | no | no |  | no | yes | yes | no |
| ID. Aura L5 I | from 2026 | no | no |  | no | yes | yes | no |
| ID. Era 5S I | from 2026 | no | partly | no | no | yes | yes | no |
| ID. Era 5X I | from 2026 | no | no |  | no | yes | yes | no |
| ID. Era 8X I | from 2026 | no | no | no | no | yes | yes | no |
| ID. Era 9X I | from 2026 | no | no | no | no | yes | yes | no |

</details>

<details><summary>Volvo (66)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 240 I | 1974 to 1993 | yes | partly | no |  |  |  |  |
| 340 I | 1976 to 1991 | yes | partly | no |  |  |  |  |
| 740 I | 1984 to 1992 | yes | partly | no |  |  |  |  |
| 760 I | 1982 to 1990 | yes | partly | no |  |  |  |  |
| 940 I | 1990 to 1998 | yes | no | no | no |  | yes | no |
| 480 I | 1986 to 1995 | yes | yes | no |  |  |  |  |
| 440 I | 1988 to 1996 | yes | yes | no |  |  |  |  |
| 850 I | 1991 to 1997 | yes | partly | no | no |  | yes | no |
| S40 I | 1995 to 2004 | yes | partly | no | yes |  | yes | no |
| S70 I | 1996 to 2000 | yes | yes | no | no |  | yes | no |
| S80 I | 1998 to 2006 | yes | yes | no | no |  | yes | no |
| V70 II | 2000 to 2007 | yes | yes | no | no |  | yes | no |
| S60 I | 2000 to 2009 | yes | yes | no | yes | yes | yes | no |
| C70 II | 2006 to 2013 | yes | yes | no | no | yes | yes | no |
| S40 II | 2004 to 2012 | yes | partly | no | yes | yes | yes | no |
| C30 I | 2006 to 2013 | yes | yes | no | no | yes | yes | no |
| XC90 I | 2002 to 2014 | yes | yes | no | yes | yes | yes | no |
| XC90 II | from 2015 | yes | yes | no | partly | yes | yes | no |
| XC60 I | 2008 to 2017 | yes | yes | no | yes | yes | yes | yes |
| XC60 II | from 2017 | yes | yes | no | yes | yes | yes | yes |
| S80 II | 2006 to 2016 | yes | yes | no | partly | yes | yes | no |
| V70 III | 2007 to 2016 | yes | yes | no | no | yes | yes | yes |
| S60 II | 2010 to 2018 | yes | yes | no | yes | yes | yes | yes |
| V40 II | 2012 to 2019 | yes | yes | no | yes | yes | yes | yes |
| S90 II | from 2016 | yes | yes | no | partly | yes | yes | no |
| S60 III | from 2018 | yes | yes | no | partly | yes | yes | no |
| XC40 I | from 2017 | yes | yes | no | yes | yes | yes | no |
| EX30 I | from 2023 | yes | yes |  | yes | yes | yes | no |
| EX90 I | from 2024 | yes | yes |  | no | yes | yes | no |
| ES90 I | from 2025 | yes | yes |  | no | yes | yes | partly |
| EX60 I | from 2026 | yes | yes |  | no | yes | yes | no |
| TR670 I | 1930 to 1937 |  | no | no |  |  |  |  |
| PV36 Carioca | 1935 to 1938 |  | partly | no |  |  |  |  |
| PV51 I | 1936 to 1945 |  | partly | no |  |  |  |  |
| PV800 I | 1938 to 1958 |  | no | no |  |  |  |  |
| TP21 I | 1953 to 1958 |  | no | no |  |  |  |  |
| PV60 I | 1946 to 1950 |  | yes | no |  |  |  |  |
| PV444 I | 1944 to 1958 |  | partly | no |  |  |  |  |
| PV544 I | 1958 to 1966 |  | yes | no |  |  |  |  |
| Duett I | 1953 to 1969 |  | no | no |  |  |  |  |
| P1900 I | 1956 to 1957 |  | no | no |  |  |  |  |
| Amazon I | 1956 to 1970 |  | yes | no |  |  |  |  |
| P1800 I | 1961 to 1973 |  | yes | no |  |  |  |  |
| 140 I | 1966 to 1974 |  | partly | no |  |  |  |  |
| 164 I | 1968 to 1975 |  | partly | no |  |  |  |  |
| 66 I | 1975 to 1980 |  | yes | no |  |  |  |  |
| 260 I | 1974 to 1985 | yes | partly | no |  |  |  |  |
| 262C I | 1977 to 1981 | yes | yes | no |  |  |  |  |
| L3314 I | 1959 to 1967 |  | no | no |  |  |  |  |
| C202 I | 1977 to 1981 | no | no | no |  |  |  |  |
| C303 I | 1974 to 1984 | no | no | no |  |  |  |  |
| 780 I | 1986 to 1990 | yes | yes | no |  |  |  |  |
| 960 I | 1990 to 1998 | yes | no | no | no |  | yes | no |
| V40 I | 1995 to 2004 | yes | partly | no | no |  | yes | no |
| V70 I | 1996 to 2000 | yes | yes | no | no |  | yes | no |
| C70 I | 1996 to 2005 | yes | yes | no | no |  | yes | no |
| XC70 I | 2000 to 2007 | yes | yes | no | no |  | yes | no |
| XC70 II | 2007 to 2016 | yes | yes | no | no | yes | yes | no |
| V50 I | 2004 to 2012 | yes | yes | no | yes | yes | yes | no |
| V60 I | 2010 to 2018 | yes | yes | no | yes | yes | yes | no |
| V60 II | from 2018 | yes | yes | no | yes | yes | yes | no |
| V90 II | 2016 to 2025 | yes | yes | no | yes | yes | yes | no |
| C40 I | from 2021 | yes | yes |  | no | yes | yes | no |
| EM90 I | from 2024 | no | yes |  | no | yes | yes | no |
| XC70 (China) III | from 2025 | no | no | no | no | yes | yes | no |
| XC Classic (China) I | 2014 to 2016 | no | no | no | no | yes | yes | no |

</details>

<details><summary>Voyah (7)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Free I | 2021 to 2025 | yes | yes | no | no | no | no | partly |
| Dreamer I | from 2022 | yes | partly | no | no | no | no | partly |
| Courage I | from 2024 | no | yes |  | no | no | no | partly |
| Free II | from 2025 | no | no | no | no | no | no | no |
| Passion I | from 2022 | no | no | no | no | no | no | no |
| Passion S I | from 2026 | no | no |  | no | no | no | no |
| Taishan I | from 2025 | no | no | no | no | no | no | no |

</details>

<details><summary>VPG (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| MV-1 I | 2011 to 2016 | no | no | no | no | no | no | no |

</details>

<details><summary>VUHL (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 05 I | 2015 to 2020 | no | no | no | no | no | no | no |

</details>

<details><summary>W Motors (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Fenyr SuperSport I | from 2019 | no | no | no | no | no | no | no |
| Lykan HyperSport I | 2013 to 2018 | no | no | no | no | no | no | no |

</details>

<details><summary>Wallyscar (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 216 I | from 2022 | no | no | no | no | no | no | no |
| 619 I | from 2021 | no | no | no | no | no | no | no |
| Iris I | from 2017 | no | no | no | no | no | no | no |
| Izis I | 2008 to 2014 | no | yes | no | no | no | no | no |

</details>

<details><summary>Wartburg (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 353 353 | 1966 to 1988 | no | partly | no |  |  |  |  |
| 1.3 1.3 | 1988 to 1991 | no | yes | no |  |  |  |  |

</details>

<details><summary>Weltmeister (5)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| E5 I | 2021 to 2022 | no | no |  | no | no | no | no |
| EX5 I | 2018 to 2022 | yes | no |  | no | no | no | no |
| EX6 I | 2019 to 2022 | yes | no |  | no | no | no | no |
| M7 I | 2022 to 2022 | no | no |  | no | no | no | no |
| W6 I | 2021 to 2022 | yes | no |  | no | no | no | no |

</details>

<details><summary>Westfield (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| SE I | 1989 to 2026 | no | no | no | no | no | no | no |
| SEight I | 1991 to 2010 | no | no | no | no | no | no | no |
| XTR2 I | 2001 to 2010 | no | no | no | no | no | no | no |

</details>

<details><summary>Wheego (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| LiFe I | 2011 to 2013 | no | no |  | no | no | no | no |
| Whip I | 2011 to 2013 | no | no |  | no | no | no | no |

</details>

<details><summary>Wiesmann (5)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| GT MF4 I | 2007 to 2012 | no | no | no | no | no | no | no |
| GT MF5 I | 2009 to 2010 | no | yes | no | no | no | no | no |
| Roadster MF3 I | 1993 to 2011 | no | no | no | no | no | no | no |
| Roadster MF4 I | 2009 to 2013 | no | no | no | no | no | no | no |
| Roadster MF5 I | 2007 to 2013 | no | no | no | no | no | no | no |

</details>

<details><summary>Willys (10)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| MB I | 1941 to 1945 |  | partly | no |  |  |  |  |
| CJ-2A I | 1945 to 1949 |  | no | no |  |  |  |  |
| CJ-3A I | 1949 to 1953 |  | no | no |  |  |  |  |
| CJ-3B I | 1953 to 1968 |  | no | no |  |  |  |  |
| Jeep Station Wagon I | 1946 to 1964 |  | yes | no |  |  |  |  |
| Jeep Truck I | 1947 to 1965 |  | yes | no |  |  |  |  |
| Jeepster VJ | 1948 to 1950 |  | no | no |  |  |  |  |
| Aero (Brazil) I | 1960 to 1971 |  | no | no |  |  |  |  |
| Interlagos I | 1962 to 1966 |  | no | no |  |  |  |  |
| Rural (Brazil) I | 1958 to 1977 |  | no | no |  |  |  |  |

</details>

<details><summary>Wolseley (16)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Hornet 1930 | 1930 to 1936 |  | no | no |  |  |  |  |
| 18/85 1938 | 1938 to 1948 |  | no | no |  |  |  |  |
| Ten I | 1939 to 1948 |  | no | no |  |  |  |  |
| Eight I | 1946 to 1948 |  | no | no |  |  |  |  |
| 4/50 I | 1948 to 1953 |  | no | no |  |  |  |  |
| 6/80 I | 1948 to 1954 |  | no | no |  |  |  |  |
| 4/44 I | 1953 to 1956 |  | no | no |  |  |  |  |
| 6/90 I | 1954 to 1959 |  | no | no |  |  |  |  |
| 15/50 I | 1956 to 1958 |  | no | no |  |  |  |  |
| 1500 I | 1957 to 1965 |  | no | no |  |  |  |  |
| 15/60 I | 1958 to 1971 |  | no | no |  |  |  |  |
| 6/99 I | 1959 to 1968 |  | no | no |  |  |  |  |
| Hornet 1961 | 1961 to 1969 |  | no | no |  |  |  |  |
| 1100/1300 I | 1965 to 1973 |  | no | no |  |  |  |  |
| 18/85 1967 | 1967 to 1972 |  | no | no |  |  |  |  |
| Six I | 1972 to 1975 |  | no | no |  |  |  |  |

</details>

<details><summary>Wuling (40)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Hongguang Mini EV I | from 2020 | no | yes |  | no | no | no | partly |
| Air EV I | from 2022 | no | yes |  | no | no | no | partly |
| Bingo I | from 2023 | no | no |  | no | no | no | partly |
| Asta I | from 2021 | no | yes | no | no | no | no | no |
| Bingo Plus I | from 2024 | no | no |  | no | no | no | no |
| Binguo I | from 2023 | no | no |  | no | no | no | no |
| Binguo Pro I | from 2026 | no | no |  | no | no | no | no |
| Binguo S I | from 2025 | no | no |  | no | no | no | no |
| E10 EV I | 2023 to 2025 | no | partly |  | no | no | no | no |
| EV80 I | from 2018 | no | no |  | no | no | no | no |
| Hongguang I | from 2010 | no | no | no | no | no | no | no |
| Hongguang II | from 2018 | no | no | no | no | no | no | no |
| Hongguang III | from 2024 | no | no | no | no | no | no | no |
| Hongguang Mini EV II | from 2024 | no | no |  | no | no | no | no |
| Hongguang Plus I | from 2019 | no | no | no | no | no | no | no |
| Hongguang S1 I | from 2015 | no | partly | no | no | no | no | no |
| Hongguang S3 I | from 2017 | no | no | no | no | no | no | no |
| Hongguang V I | 2015 to 2019 | no | no | no | no | no | no | no |
| Hongguang V II | from 2019 | no | no | no | no | no | no | no |
| Jiachen I | from 2022 | no | yes | no | no | no | no | no |
| Nebula I | from 2023 | no | yes | no | no | no | no | no |
| Starlight I | from 2023 | no | yes | no | no | no | no | no |
| Starlight 560 I | from 2025 | no | no | no | no | no | no | no |
| Starlight 730 I | from 2025 | no | yes | no | no | no | no | no |
| Starlight L I | from 2026 | no | no | no | no | no | no | no |
| Starlight M I | from 2026 | no | no | no | no | no | no | no |
| Starlight S I | from 2024 | no | yes | no | no | no | no | no |
| Rongguang EV I | 2022 to 2023 | yes | no |  | no | no | no | no |
| Sunshine I | from 2002 | no | no | no | no | no | no | no |
| Sunshine II | 2010 to 2022 | no | no | no | no | no | no | no |
| Sunshine III | 2015 to 2020 | no | no | no | no | no | no | no |
| Sunshine IV | from 2025 | no | no |  | no | no | no | no |
| Victory I | from 2020 | no | yes | no | no | no | no | no |
| Xingchi I | from 2022 | no | yes | no | no | no | no | no |
| Yangguang I | from 2024 | no | no |  | no | no | no | no |
| Yangguang L I | from 2026 | no | no |  | no | no | no | no |
| Yangguang Pro I | from 2026 | no | no | no | no | no | no | no |
| Zhengcheng I | 2014 to 2018 | no | no | no | no | no | no | no |
| Zhengcheng II | from 2021 | no | no | no | no | no | no | no |
| Zhengtu I | 2021 to 2025 | no | no | no | no | no | no | no |

</details>

<details><summary>XEV (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Yoyo I | from 2022 | no | no |  | no | no | no | no |

</details>

<details><summary>Xiaomi (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| SU7 I | from 2024 | yes | yes |  | no | no | no | partly |
| YU7 I | from 2025 | yes | yes |  | no | no | no | partly |
| SkyNomad N70 I | from 2026 | no | no | no | no | no | no | no |
| SkyNomad N90 I | from 2026 | no | no | no | no | no | no | no |

</details>

<details><summary>Xpeng (14)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| G3 I | 2018 to 2023 | no | partly |  | no | no | no | partly |
| P7 I | from 2020 | yes | yes |  | no | no | no | partly |
| P5 I | from 2021 | no | yes |  | no | no | no | partly |
| G9 I | from 2022 | yes | yes |  | no | no | no | partly |
| G6 I | from 2023 | yes | yes |  | no | no | no | partly |
| X9 I | from 2023 | yes | yes |  | no | no | no | partly |
| Mona M03 I | from 2024 | no | yes |  | no | no | no | partly |
| P7+ I | from 2024 | yes | yes |  | no | no | no | partly |
| G7 I | from 2025 | no | no |  | no | no | no | partly |
| L03 I | from 2026 | yes | yes |  | no | no | no | no |
| G9L I | from 2026 | no | yes | no | no | no | no | no |
| GX I | from 2026 | no | no | no | no | no | no | no |
| L05 I | from 2026 | no | yes | no | no | no | no | no |
| P7 II | from 2025 | no | no |  | no | no | no | no |

</details>

<details><summary>Yangwang (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| U7 I | from 2025 | yes | no | no | no | no | no | no |
| U8 I | from 2023 | yes | yes | no | no | no | no | no |
| U9 I | from 2024 | no | no |  | no | no | no | no |

</details>

<details><summary>Yema (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| T60 I | 2019 to 2023 | no | no | no | no | no | no | no |
| T70 I | 2015 to 2019 | no | partly | no | no | no | no | no |
| T80 I | 2017 to 2020 | no | no | no | no | no | no | no |

</details>

<details><summary>YES! (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Roadster I | 2001 to 2006 | no | no | no | no |  | no | no |
| Roadster II | 2006 to 2009 | no | no | no | no | no | no | no |

</details>

<details><summary>Youngman (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Lotus L5 I | 2010 to 2015 | no | no | no | no | no | no | no |

</details>

<details><summary>Yuanhang (4)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| H8 I | 2023 to 2024 | no | no |  | no | no | no | no |
| H9 I | 2024 to 2024 | no | no |  | no | no | no | no |
| Y6 I | 2023 to 2024 | no | no |  | no | no | no | no |
| Y7 I | 2023 to 2024 | no | no |  | no | no | no | no |

</details>

<details><summary>Yudo (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Yuntu I | from 2023 | yes | no |  | no | no | no | no |
| π1 I | 2018 to 2023 | no | no |  | no | no | no | no |
| π3 I | 2018 to 2022 | no | no |  | no | no | no | no |

</details>

<details><summary>Yugo (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Koral I | 1980 to 2008 | no | no | no | no | no | no | no |

</details>

<details><summary>Yulon (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Feeling 101/102 | 1986 to 1995 | no | no | no |  |  |  |  |

</details>

<details><summary>Yutong (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Tianjun I | from 2024 | no | no | no | no | no | no | no |

</details>

<details><summary>Zacua (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| MX2 I | from 2018 | no | no |  | no | no | no | no |

</details>

<details><summary>Zap (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Xebra I | 2006 to 2009 | no | yes |  | no | no | no | no |

</details>

<details><summary>Zastava (5)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 10 I | 2006 to 2008 | no | yes | no | no | no | no | no |
| 1300 I | 1962 to 1979 |  | no | no |  |  |  |  |
| 750 I | 1955 to 1985 | no | yes | no |  |  |  |  |
| Florida I | 1987 to 2008 | no | yes | no | no | no | no | no |
| Skala I | 1971 to 2008 | no | yes | no | no | no | no | no |

</details>

<details><summary>ZAZ (11)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 965 I | 1960 to 1969 |  | yes | no |  |  |  |  |
| 966 I | 1966 to 1972 |  | partly | no |  |  |  |  |
| 968 I | 1970 to 1994 | no | partly | no |  |  |  |  |
| 1102 Tavria I | 1987 to 2007 | no | no | no |  |  |  |  |
| 1103 Slavuta I | 1999 to 2011 | no | partly | no |  |  |  |  |
| 1105 Dana I | 1994 to 1997 | no | no | no |  |  |  |  |
| 11055 Pick-up I | 1999 to 2010 | no | no | no |  |  |  |  |
| Sens T100 | 2000 to 2020 | no | no | no | no | no | no | no |
| Lanos T150 | 1998 to 2020 | no | no | no | no | no | no | no |
| Vida I | 2012 to 2016 | no | no | no | no | no | no | no |
| Forza I | 2011 to 2017 | no | no | no | no | no | no | no |

</details>

<details><summary>Zedriv (3)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| GC1 I | 2020 to 2022 | no | no |  | no | no | no | no |
| GC2 I | 2020 to 2020 | no | no |  | no | no | no | no |
| GX5 I | 2020 to 2020 | no | no |  | no | no | no | no |

</details>

<details><summary>Zeekr (8)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 001 I | from 2021 | yes | yes |  | no | no | no | partly |
| 009 I | from 2022 | yes | partly |  | no | no | no | partly |
| X I | from 2023 | yes | yes |  | no | no | no | partly |
| 7X I | from 2024 | yes | yes |  | no | no | no | partly |
| 7GT I | from 2026 | yes | yes |  | no | no | no | no |
| 8X I | from 2026 | yes | partly | no | no | no | no | no |
| 9X I | from 2025 | yes | yes | no | no | no | no | no |
| Mix I | from 2024 | yes | no |  | no | no | no | no |

</details>

<details><summary>ZENN (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| ZENN I | 2006 to 2010 | no | no |  | no | no | no | no |

</details>

<details><summary>Zenvo (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| ST1 I | 2009 to 2016 | no | partly | no | no | no | no | no |
| TS1 GT I | 2016 to 2025 | no | no | no | no | no | no | no |

</details>

<details><summary>Zhidou (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| D2 I | 2014 to 2020 | no | partly |  | no | no | no | no |
| Rainbow I | from 2024 | no | yes |  | no | no | no | no |

</details>

<details><summary>Zimmer (2)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Golden Spirit I | 1980 to 1988 | no | no | no |  |  |  |  |
| Quicksilver I | 1986 to 1988 | no | no | no |  |  |  |  |

</details>

<details><summary>Zinoro (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 60H I | 2017 to 2020 | no | yes | no | no | no | no | no |

</details>

<details><summary>Zotye (17)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| 2008 I | 2005 to 2016 | no | partly | no | no | no | no | no |
| Domy X5 I | 2015 to 2021 | no | no | no | no | no | no | no |
| Domy X7 I | 2016 to 2021 | no | partly | no | no | no | no | no |
| E200 I | 2016 to 2021 | no | no |  | no | no | no | no |
| E30 I | 2016 to 2021 | no | no |  | no | no | no | no |
| SR7 I | 2015 to 2021 | no | partly | no | no | no | no | no |
| SR9 I | 2016 to 2019 | no | no | no | no | no | no | no |
| T300 I | 2016 to 2021 | no | partly | no | no | no | no | no |
| T500 I | 2017 to 2021 | no | partly | no | no | no | no | no |
| T600 I | from 2013 | no | partly | no | no | no | no | no |
| T700 I | 2017 to 2021 | no | partly | no | no | no | no | no |
| T800 I | 2018 to 2021 | no | partly | no | no | no | no | no |
| Traum Meet3 I | 2018 to 2021 | no | no | no | no | no | no | no |
| Traum S70 I | 2017 to 2021 | no | no | no | no | no | no | no |
| Traum SEEK5 I | 2018 to 2021 | no | no | no | no | no | no | no |
| Z100 I | 2013 to 2019 | yes | partly | no | no | no | no | no |
| Z300 I | 2012 to 2017 | no | yes | no | no | no | no | no |

</details>

<details><summary>Żuk (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| A 03 to A 18 I | 1959 to 1998 | no | no | no |  |  |  |  |

</details>

<details><summary>Zündapp (1)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Janus I | 1957 to 1958 |  | yes | no |  |  |  |  |

</details>

<details><summary>ZX Auto (5)</summary>

| Generation | Years | Generation from the VIN | Dimensions | Engine codes | OBDb values | Control units | Maker codes | OBD socket |
|---|---|---|---|---|---|---|---|---|
| Admiral I | 2000 to 2010 | yes | no | no | no | no | no | no |
| C3 Urban Ark I | 2013 to 2021 | no | no | no | no | no | no | no |
| Grand Tiger I | from 2012 | no | no | no | no | no | no | no |
| Landmark I | 2006 to 2013 | yes | no | no | no | no | no | no |
| Terralord I | from 2016 | no | no | no | no | no | no | no |

</details>
