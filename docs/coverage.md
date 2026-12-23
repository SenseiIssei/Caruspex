# Abdeckung: was Caruspex über welches Auto weiß

Geschrieben von `tools/coverage.py` aus den Dateien im Repo, nicht von Hand ändern. Nach neuen Daten: `py -I tools/coverage.py`.

| Stand | Anzahl |
|---|---:|
| Marken im Katalog (Pkw und Transporter) | 115 |
| Modelle | 1.563 |
| Baureihen | 2.585 |
| Baureihen, die 2024 oder später gebaut werden | 799 |
| Modelljahre (Baureihe mal Baujahr, bis 2027) | 20.509 |
| OBDb: Autos mit Werten | 643 |
| OBDb: Werte | 185.736 |

## Übersicht

Anteil der Baureihen, für die etwas da ist. "Gewichtet" zählt jede Baureihe so oft, wie sie auf der Straße ist: Europa steht für die Niederlande und das Vereinigte Königreich, USA für die Unfallstichprobe der NHTSA. Baureihen, bei denen die Frage nicht passt (ein E-Auto hat keinen Motorcode), zählen nicht mit.

| Was | alle Baureihen | gebaut ab 2024 | gewichtet Europa | gewichtet USA | zählt für |
|---|---:|---:|---:|---:|---:|
| Baureihe aus der VIN | 92 % | 90 % | 100 % | 99 % | 346 |
| Maße | 57 % | 69 % | 87 % | 43 % | 2585 |
| Motorcodes | 2 % | 1 % | 17 % | 3 % | 2366 |
| OBDb-Werte | 50 % | 53 % | 76 % | 94 % | 2308 |
| Steuergeräte | 84 % | 75 % | 97 % | 100 % | 1783 |
| Herstellercodes | 75 % | 65 % | 76 % | 100 % | 2308 |
| OBD-Buchse | 33 % | 35 % | 66 % | 58 % | 2308 |

Der Katalog selbst kennt 97,8 % der gezählten Autos in Europa und 98,7 % in den USA (Baujahre ab 1990).

## Lückenliste

### Fehlende Baureihen und Modelljahre

Autos aus den Zähldaten, zu denen der Katalog nichts hat. "Name" heißt: kein Modell passt. "Jahr" heißt: das Modell ist da, aber keine Baureihe für dieses Baujahr. Anteile je 1.000 Autos.

Neu zugelassen oder angeboten ab 2024 (30, die häufigsten 60):

| Marke | Name | Fehlt | Europa | USA | zuletzt NL | zuletzt EPA |
|---|---|---|---:|---:|---:|---:|
| Suzuki | SX4 | Jahr | 0,84 | 0,00 | 2024 |  |
| Dodge | Ram | Jahr | 0,29 | 0,01 | 2024 |  |
| Porsche | 718 | Name | 0,18 | 0,00 |  | 2025 |
| Audi | A6 allroad | Jahr | 0,05 | 0,00 | 2026 | 2026 |
| Volkswagen | BUSINESS VAN | Name | 0,04 | 0,00 | 2026 |  |
| Ford | BUSINESS VAN | Name | 0,02 | 0,00 | 2025 |  |
| Fiat | 500 | Jahr | 0,02 | 0,00 | 2026 |  |
| Volkswagen | VENTJE | Name | 0,01 | 0,00 | 2024 |  |
| Maxus | EDELIVER 7 | Name | 0,01 | 0,00 | 2026 |  |
| DS | DS 3 | Jahr | 0,00 | 0,00 | 2025 |  |
| Bentley | CONTINENTAL GTC SPEED | Name | 0,00 | 0,00 | 2025 |  |
| Maxus | EDELIVER 5 | Name | 0,00 | 0,00 | 2025 |  |
| Porsche | 718 SPYDER RS | Name | 0,00 | 0,00 | 2024 |  |
| Aston Martin | Vanquish | Jahr | 0,00 | 0,00 |  | 2027 |
| Volkswagen | E-VENTJE | Name | 0,00 | 0,00 | 2026 |  |
| Volkswagen | up! | Jahr | 0,00 | 0,00 | 2025 |  |
| BMW | 4er Gran Coupé | Jahr | 0,00 | 0,00 |  | 2027 |
| Aston Martin | VALOUR | Name | 0,00 | 0,00 |  | 2024 |
| Bentley | CONTINENTAL | Name | 0,00 | 0,00 |  | 2027 |
| Bentley | SUPERSPORTS | Name | 0,00 | 0,00 |  | 2027 |
| BMW | 8 SERIES | Name | 0,00 | 0,00 |  | 2025 |
| BMW | X7 | Name | 0,00 | 0,00 |  | 2026 |
| Bugatti | MISTRAL | Name | 0,00 | 0,00 |  | 2025 |
| Bugatti | NEVERA | Name | 0,00 | 0,00 |  | 2026 |
| Ferrari | DAYTONA SP3 | Name | 0,00 | 0,00 |  | 2025 |
| Maserati | GT2 STRADALE | Name | 0,00 | 0,00 |  | 2027 |
| Mercedes-Benz | S-CLASS | Name | 0,00 | 0,00 |  | 2027 |
| Mercedes-Benz | SL-CLASS | Name | 0,00 | 0,00 |  | 2027 |
| Volkswagen | GLI | Name | 0,00 | 0,00 |  | 2027 |
| Volkswagen | GOLF/GTI | Name | 0,00 | 0,00 |  | 2026 |

Ältere (122, die häufigsten 25):

| Marke | Name | Fehlt | Europa | USA | zuletzt NL | zuletzt EPA |
|---|---|---|---:|---:|---:|---:|
| Chevrolet | GMT-400 | Name | 0,00 | 1,91 |  |  |
| Mercedes-Benz | AMG CLASS | Name | 0,69 | 0,00 |  |  |
| Toyota | MODEL MISSING | Name | 0,58 | 0,00 |  |  |
| Ford | TOURNEO | Name | 0,54 | 0,00 | 2013 |  |
| BMW | X REIHE | Name | 0,52 | 0,00 | 2014 |  |
| Opel | ASTRA+ | Name | 0,37 | 0,00 | 2022 |  |
| Toyota | Aygo | Jahr | 0,35 | 0,00 |  |  |
| Nissan | MODEL MISSING | Name | 0,33 | 0,00 |  |  |
| Citroën | C5 | Jahr | 0,32 | 0,00 |  |  |
| BMW | Z REIHE | Name | 0,31 | 0,00 | 2014 |  |
| Fiat | 230 | Name | 0,29 | 0,00 | 2003 |  |
| Opel | Zafira | Jahr | 0,20 | 0,00 |  |  |
| Fiat | MODEL MISSING | Name | 0,19 | 0,00 |  |  |
| Peugeot | MODEL MISSING | Name | 0,17 | 0,00 |  |  |
| Volkswagen | MODEL MISSING | Name | 0,17 | 0,00 |  |  |
| Ford | MODEL MISSING | Name | 0,17 | 0,00 |  |  |
| Hyundai | Ioniq | Jahr | 0,14 | 0,02 |  |  |
| Mazda | MODEL MISSING | Name | 0,16 | 0,00 |  |  |
| Toyota | HIACE | Name | 0,15 | 0,00 |  |  |
| Mitsubishi | Eclipse | Jahr | 0,15 | 0,00 |  |  |
| Mercedes-Benz | MODEL MISSING | Name | 0,14 | 0,00 |  |  |
| Volkswagen | URBAN | Name | 0,14 | 0,00 |  |  |
| Isuzu | GRAFTER | Name | 0,13 | 0,00 |  |  |
| Honda | MODEL MISSING | Name | 0,13 | 0,00 |  |  |
| Mercedes-Benz | CLC CLASS | Name | 0,11 | 0,00 |  |  |

Marken ohne Katalogeintrag (viele sind Wohnmobil-Ausbauten): Iveco, Man, Other British, Knaus, Adria, Weinsberg, Van Blitterswijk, Fuso, Poessl, Chausson, Westfalia, Capron, Goupil, Caterham, Kawasaki, Dethleffs, Hymer, Morgan, Toth Es Fiai, Automobili Lamborghini S..

### Lücken bei bekannten Baureihen

Nutzen = Anteil auf der Straße (Europa plus USA, je 1.000) mal Gewicht der fehlenden Angaben (OBDb-Werte und Steuergeräte 3, VIN und Herstellercodes 2, Maße, Motorcodes und Buchse 1), für Baureihen ab 2024 mal 1,5.

| Nr. | Baureihe | Baujahre | Europa | USA | Fehlt (teils = nur für einen Teil) | Nutzen |
|---:|---|---|---:|---:|---|---:|
| 1 | Opel Corsa D | 2006 bis 2014 | 7,8 | 0,0 | OBDb-Werte, Herstellercodes | 38,9 |
| 2 | Toyota Corolla E210 | ab 2018 | 3,2 | 8,2 | Maße, Motorcodes | 34,1 |
| 3 | Opel Corsa E | 2014 bis 2019 | 5,5 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes | 33,3 |
| 4 | Citroën C1 I | 2005 bis 2014 | 4,6 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse | 32,0 |
| 5 | Opel Corsa F | ab 2019 | 5,3 | 0,0 | Motorcodes, OBDb-Werte teils, Herstellercodes, OBD-Buchse teils | 30,7 |
| 6 | Mercedes-Benz Sprinter W907 | ab 2018 | 4,4 | 0,6 | Motorcodes, OBDb-Werte | 30,0 |
| 7 | Citroën C3 III | 2016 bis 2024 | 3,0 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes | 27,3 |
| 8 | Nissan Altima L33 | 2013 bis 2018 | 0,0 | 10,8 | Maße, Motorcodes, OBD-Buchse teils | 27,1 |
| 9 | Chevrolet Equinox III | 2018 bis 2024 | 0,0 | 7,2 | Maße, Motorcodes, OBD-Buchse teils | 27,0 |
| 10 | Chevrolet Malibu IX | 2016 bis 2025 | 0,0 | 6,4 | Maße, Motorcodes, OBDb-Werte teils, OBD-Buchse teils | 26,8 |
| 11 | Renault Master III | 2010 bis 2024 | 2,4 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse | 25,4 |
| 12 | Toyota Camry XV50 | 2011 bis 2017 | 0,0 | 10,1 | Maße, Motorcodes, OBD-Buchse teils | 25,2 |
| 13 | Opel Mokka A | 2012 bis 2019 | 3,8 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse teils | 24,8 |
| 14 | Peugeot 108 I | 2014 bis 2021 | 3,4 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse | 24,1 |
| 15 | Dodge Ram III | 2002 bis 2008 | 0,1 | 4,3 | Maße, Motorcodes, OBDb-Werte, OBD-Buchse teils | 24,0 |
| 16 | Peugeot 208 II | ab 2019 | 3,9 | 0,0 | Motorcodes, Herstellercodes, OBD-Buchse | 23,3 |
| 17 | Opel Vivaro C | ab 2019 | 2,4 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse teils | 23,3 |
| 18 | Opel Crossland I | ab 2017 | 2,4 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse teils | 23,3 |
| 19 | Renault Trafic III | ab 2014 | 3,8 | 0,0 | Motorcodes, Herstellercodes, OBD-Buchse | 23,0 |
| 20 | Lynk & Co 01 I | ab 2017 | 1,6 | 0,0 | Motorcodes, OBDb-Werte, Steuergeräte, Herstellercodes, OBD-Buchse teils | 22,9 |
| 21 | Toyota Camry XV70 | 2017 bis 2024 | 0,0 | 10,1 | Motorcodes, OBD-Buchse teils | 22,8 |
| 22 | Peugeot 107 I | 2005 bis 2014 | 5,7 | 0,0 | Motorcodes, Herstellercodes, OBD-Buchse | 22,8 |
| 23 | Opel Astra K | 2015 bis 2021 | 3,6 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes | 21,9 |
| 24 | Chevrolet Silverado K2XX | 2014 bis 2018 | 0,0 | 8,7 | Maße, Motorcodes, OBD-Buchse teils | 21,9 |
| 25 | Peugeot Boxer II | ab 2006 | 1,8 | 0,0 | Maße, Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse | 21,6 |
| 26 | Opel Astra J | 2009 bis 2015 | 4,3 | 0,0 | OBDb-Werte, Herstellercodes | 21,6 |
| 27 | Nissan Rogue T32 | 2014 bis 2020 | 0,0 | 8,5 | Maße, Motorcodes, OBD-Buchse teils | 21,4 |
| 28 | Mercedes-Benz V-Klasse W447 | ab 2014 | 3,9 | 0,0 | Maße teils, Motorcodes, OBDb-Werte teils, OBD-Buchse teils | 20,9 |
| 29 | Peugeot 2008 II | ab 2019 | 3,5 | 0,0 | Motorcodes, Herstellercodes, OBD-Buchse | 20,7 |
| 30 | Opel Grandland I | 2017 bis 2024 | 2,1 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse teils | 20,4 |
| 31 | Peugeot Expert III | ab 2016 | 1,9 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse | 20,4 |
| 32 | Mini Mini F56 | 2014 bis 2024 | 7,0 | 0,5 | Maße teils, Motorcodes | 19,8 |
| 33 | Volvo XC40 I | ab 2017 | 6,1 | 0,3 | Motorcodes, OBD-Buchse | 19,4 |
| 34 | Renault Captur II | ab 2019 | 3,2 | 0,0 | Motorcodes, Herstellercodes, OBD-Buchse | 19,0 |
| 35 | Ford F-150 XIII | 2015 bis 2020 | 0,0 | 9,3 | Maße, Motorcodes | 18,7 |
| 36 | Chevrolet Silverado T1XX | ab 2019 | 0,0 | 8,0 | Motorcodes, OBD-Buchse teils | 18,1 |
| 37 | Nissan Altima L34 | ab 2019 | 0,0 | 4,8 | Maße, Motorcodes, OBD-Buchse teils | 18,0 |
| 38 | Mitsubishi Space Star A00 | ab 2012 | 1,4 | 1,2 | Motorcodes, OBDb-Werte, OBD-Buchse teils | 17,8 |
| 39 | Renault Captur I | 2013 bis 2019 | 4,4 | 0,0 | Motorcodes, Herstellercodes, OBD-Buchse | 17,7 |
| 40 | Ford F-150 XII | 2009 bis 2014 | 0,0 | 7,0 | Maße, Motorcodes, OBD-Buchse teils | 17,6 |
| 41 | Ford Explorer V | 2011 bis 2019 | 0,0 | 6,9 | Maße, Motorcodes, OBD-Buchse teils | 17,3 |
| 42 | Toyota Camry XV40 | 2006 bis 2011 | 0,0 | 6,9 | Maße, Motorcodes, OBD-Buchse teils | 17,2 |
| 43 | Suzuki Alto GF | 2009 bis 2014 | 2,3 | 0,0 | Motorcodes, OBDb-Werte, Steuergeräte, OBD-Buchse teils | 17,1 |
| 44 | Chevrolet Silverado GMT800 | 1999 bis 2006 | 0,0 | 6,8 | Maße, Motorcodes, OBD-Buchse teils | 16,9 |
| 45 | Hyundai Tucson NX4 | ab 2020 | 2,9 | 2,7 | Maße, Motorcodes | 16,8 |
| 46 | Toyota 4Runner N280 | 2009 bis 2024 | 0,0 | 4,4 | Maße, Motorcodes, OBD-Buchse teils | 16,6 |
| 47 | Ford Escape III | 2013 bis 2019 | 0,0 | 6,6 | Maße, Motorcodes, OBD-Buchse teils | 16,6 |
| 48 | Kia Forte BD | 2018 bis 2024 | 0,0 | 4,4 | Maße, Motorcodes, OBD-Buchse teils | 16,5 |
| 49 | Citroën C1 II | 2014 bis 2022 | 2,3 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse | 16,4 |
| 50 | Fiat 500 I | 2007 bis 2024 | 10,6 | 0,3 | Motorcodes | 16,4 |
| 51 | Chevrolet Silverado GMT900 | 2007 bis 2013 | 0,0 | 6,5 | Maße, Motorcodes, OBD-Buchse teils | 16,4 |
| 52 | Citroën Jumper II | ab 2006 | 1,3 | 0,0 | Maße, Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse | 15,9 |
| 53 | Opel Combo E | ab 2018 | 1,6 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse teils | 15,9 |
| 54 | Dodge Charger VII | 2011 bis 2023 | 0,0 | 6,4 | Maße, Motorcodes, OBD-Buchse teils | 15,9 |
| 55 | Suzuki Vitara LY | ab 2015 | 2,3 | 0,0 | Motorcodes, Steuergeräte, OBD-Buchse teils | 15,8 |
| 56 | Chevrolet Equinox II | 2010 bis 2017 | 0,0 | 6,2 | Maße, Motorcodes, OBD-Buchse teils | 15,6 |
| 57 | Suzuki Ignis MF | ab 2016 | 1,4 | 0,0 | Motorcodes, OBDb-Werte, Steuergeräte, OBD-Buchse teils | 15,3 |
| 58 | Renault Clio V | 2019 bis 2025 | 2,6 | 0,0 | Motorcodes, Herstellercodes, OBD-Buchse | 15,3 |
| 59 | Citroën C3 II | 2009 bis 2016 | 2,5 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes | 15,2 |
| 60 | Ford Fusion II | 2013 bis 2020 | 0,0 | 7,6 | Maße, Motorcodes | 15,2 |
| 61 | Chevrolet Express II | ab 1996 | 0,0 | 4,0 | Maße, Motorcodes, OBD-Buchse teils | 15,2 |
| 62 | Toyota RAV4 XA50 | 2018 bis 2025 | 1,7 | 8,3 | Motorcodes | 15,1 |
| 63 | Citroën Berlingo III | ab 2018 | 1,6 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes | 14,8 |
| 64 | Nissan Sentra B17 | 2013 bis 2019 | 0,0 | 5,9 | Maße, Motorcodes, OBD-Buchse teils | 14,7 |
| 65 | Ford Edge II (USA) | 2015 bis 2024 | 0,0 | 3,2 | Maße, Motorcodes, OBD-Buchse | 14,6 |
| 66 | Ram 1500 V | ab 2019 | 0,2 | 6,2 | Motorcodes, OBD-Buchse teils | 14,3 |
| 67 | Opel Zafira B | 2005 bis 2014 | 2,4 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes | 14,3 |
| 68 | Peugeot 206 I | 1998 bis 2012 | 2,2 | 0,0 | Maße teils, Motorcodes, OBDb-Werte, Herstellercodes | 14,1 |
| 69 | Opel Insignia A | 2008 bis 2017 | 2,4 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes | 14,1 |
| 70 | Opel Karl I | 2015 bis 2019 | 2,1 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse teils | 13,9 |
| 71 | Mercedes-Benz Sprinter W906 | 2006 bis 2018 | 3,2 | 0,3 | Motorcodes, OBDb-Werte | 13,9 |
| 72 | DS DS 3 I | 2009 bis 2019 | 1,7 | 0,0 | Maße, Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse | 13,9 |
| 73 | Ford Focus Mk3 | 2010 bis 2018 | 8,5 | 5,2 | Motorcodes | 13,7 |
| 74 | Ford Transit Mk8 | ab 2013 | 5,2 | 3,8 | Motorcodes | 13,5 |
| 75 | Renault Clio IV | 2012 bis 2019 | 4,5 | 0,0 | Herstellercodes, OBD-Buchse | 13,4 |
| 76 | Honda Accord IX | 2012 bis 2017 | 0,0 | 8,9 | Motorcodes, OBD-Buchse teils | 13,4 |
| 77 | Toyota Tacoma N300 | 2015 bis 2023 | 0,0 | 5,3 | Maße, Motorcodes, OBD-Buchse teils | 13,3 |
| 78 | Peugeot 208 I | 2012 bis 2019 | 4,4 | 0,0 | Motorcodes, Herstellercodes | 13,2 |
| 79 | Citroën Jumpy III | ab 2016 | 1,2 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse | 13,1 |
| 80 | Chrysler Voyager V | 2008 bis 2016 | 0,1 | 2,8 | Motorcodes, OBDb-Werte, OBD-Buchse teils | 13,0 |

### Lücken je Markenfamilie

Steuergeräte-Adressen und Herstellercodes gelten für eine ganze Familie. Marken ohne Liste, nach Anteil auf der Straße:

| Marke | Familie | Steuergeräte | Herstellercodes | Anteil je 1.000 |
|---|---|---:|---:|---:|
| Opel | OPEL | 6 | fehlt | 69,3 |
| Peugeot | PSA | 15 | fehlt | 52,1 |
| Renault | RENAULT | 16 | fehlt | 49,0 |
| Citroën | PSA | 15 | fehlt | 29,9 |
| Suzuki | SUZUKI | fehlt | 8 | 18,5 |
| Tesla | keine | fehlt | fehlt | 17,1 |
| Dacia | RENAULT | 16 | fehlt | 7,9 |
| MG | MG | 14 | fehlt | 5,8 |
| DS | PSA | 15 | fehlt | 2,6 |
| Saab | SAAB | fehlt | 101 | 1,8 |
| Daihatsu | keine | fehlt | fehlt | 1,8 |
| Lynk & Co | keine | fehlt | fehlt | 1,7 |
| BYD | BYD | fehlt | fehlt | 1,6 |
| Polestar | keine | fehlt | fehlt | 1,4 |
| Isuzu | ISUZU | fehlt | 10 | 1,1 |
| Jaecoo | keine | fehlt | fehlt | 0,5 |
| Maserati | keine | fehlt | fehlt | 0,5 |
| SsangYong | keine | fehlt | fehlt | 0,5 |
| Bentley | keine | fehlt | fehlt | 0,4 |
| Maxus | MAXUS | fehlt | fehlt | 0,4 |
| Omoda | keine | fehlt | fehlt | 0,4 |
| Leapmotor | keine | fehlt | fehlt | 0,3 |
| Ferrari | keine | fehlt | fehlt | 0,3 |
| Aston Martin | keine | fehlt | fehlt | 0,2 |
| Rover | keine | fehlt | fehlt | 0,2 |
| Xpeng | keine | fehlt | fehlt | 0,2 |
| Zeekr | keine | fehlt | fehlt | 0,2 |
| Lotus | keine | fehlt | fehlt | 0,2 |
| Daewoo | keine | fehlt | fehlt | 0,2 |
| Rivian | keine | fehlt | fehlt | 0,1 |

## Offen: klärt nur ein Test am Auto

Werte, bei denen sich die Quellen widersprechen oder keine Antwort eines echten Autos aufgezeichnet ist, aus `data/open_on_car.csv`. Ein Testbericht mit den abgelesenen Werten (als Issue) klärt sie.

| Marke | Was | Warum offen |
|---|---|---|
| BYD | Atto 3: Geschwindigkeit 0x1F0 und Raddrehzahlen 0x122 am CAN-Bus | opendbc rechnet 0,1 km/h je Schritt, andere Mitschnitte 0,0713 und 0,06875; hinten rechts ist vielleicht ein Bit ein Gültigkeitsbit. Test: bei gleichmäßiger Fahrt mit der OBD-Geschwindigkeit vergleichen. |
| GM | Volt, ELR, Bolt EV und Bolt EUV: Hochvoltstrom 7E7 22 40D4 | OBDb gibt Volt und ELR das umgekehrte Vorzeichen wie dem Bolt. Test: beim Laden ablesen. |
| GM | Volt und Ampera: Ladeenergie gesamt 7E4 22 4389 | OVMS nennt Wh bis 2018 und kWh beim Volt 2019, im Paket steht keine Einheit. |
| Hyundai und Kia | Kona Electric und Niro EV ab der zweiten Generation: Reifen hinten links und rechts (7A0 22 C00B) | OVMS und evDash nennen nur die erste Generation. Test: an einem Reifen Luft ablassen. |
| Hyundai und Kia | Avante, Elantra, i30, Kona, Santa Fe Hybrid, Ceed, Optima, Soul, Soul EV, XCeed: Reifen hinten links und rechts | dieselbe Anordnung wie bei Kona Electric und Niro EV vor der Berichtigung, keine zweite Quelle. |
| Mazda | Tankinhalt 22 61B1 | OBDb nennt ihn je nach Auto in Litern oder Prozent. |
| MG | ZS EV und MG5: Motordrehmoment 7E3 22 B401 | OVMS und OBDb rechnen Rohwert minus 32767 in Nm, ein anderes Projekt teilt dazu durch 10; eine aufgezeichnete Antwort eines ZS EV wären 2050 Nm, was für /10 spricht. Bis zu einem Test zeigt Caruspex den Wert nicht. |
| MG | MG4 und MG5: Ladespannung 7E4 22 B010 | OBDb teilt durch 97, OVMS für diese Modelle durch 93 (4 Prozent Unterschied). Test: an einer Ladesäule mit bekannter Spannung. |
| MG | MG-ZS und ZS EV: Ladestrom 7E4 22 B001 | OBDb rechnet Rohwert/5 minus 409,6, OVMS beim ZS EV Rohwert/10. |
| MG | MG-ZS und MG3: 22 B048 "HV battery is charging?" | bei EHS und ZS EV ist B048 ein Zustand (dort entfernt), beim MG3 eine andere Zahl; was das Bit beim MG-ZS heißt, sagt keine Quelle. |
| Mitsubishi | Eclipse Cross, Outlander, Outlander PHEV, Outlander Sport, RVR: Geschwindigkeit 688 21 13 | geteilt durch 128 wie bei ASX, Lancer, Montero Sport und Triton, deren Antworten das zeigen; von diesen fünf gibt es keine Antwort. |
| Mitsubishi | Colt und Triton: einzelne Werte mit Rohwert FF (Klopfregelung, Leerlaufdrehzahl, Raildruck, Schlupf, Temperaturwahl) | wahrscheinlich nicht verbaut, eine Grenze für "kein Wert" fehlt in der Quelle. |
| Opel | Corsa-e: Werte an 6A8 wie Lader und Zündung | der Satz ist über mehrere Modelle gemischt, ob ein Elektroauto 6A8 hat, ist offen. |
| PSA | e-208: mögliche Lade- und Entladeleistung 6B4 22 D871 und D873 | OBDb rechnet Rohwert/128 minus 500 kW, evDash Rohwert/1000; die aufgezeichneten Antworten bestätigen keines von beiden. |
| PSA | e-208: Batteriestrom 6B4 22 D816 | OBDb Rohwert/64 minus 1200 A, evDash (76800 minus Rohwert) mal 0,018, also anderes Vorzeichen. Test: beim Laden mit bekanntem Strom. |
| PSA | e-208: 6A2 22 D8EF | OBDb nennt es Batterietemperatur, evDash Außentemperatur. |
| PSA | 207, 2008, 3008, 5008: Geschwindigkeit 6A2 22 D402 durch 10 | beim 208 und e-208 durch 128, aufgezeichnet sind nur diese beiden. |
| PSA | 508: alle Werte | in den aufgezeichneten Antworten zweier Jahrgänge antwortet der 508 auf keine Anfrage des Pakets. |
| Renault | Clio, Captur, Symbioz: Ruhespannung 22 9005 | geteilt durch 10 wie beim R5, dessen Antworten das zeigen; von diesen drei gibt es keine Antwort. |
| Suzuki | Vitara, Baleno, XL7, Jimny: Anfragen 21 01, 21 03 bis 21 06, 21 24, 21 51, 21 82, 21 85, 21 DA | keine aufgezeichnete Antwort. |
| Tesla | Model 3 und Y: Energie voll und verbleibend 0x352 | älterer Softwarestand nutzt 10 Bit je Wert, das Paket 11 Bit; über 110 kWh zeigt es "kein Wert", die verbleibende Energie lässt sich so nicht prüfen. |
| Tesla | Model 3 und Y: Anzeige-Ladestand 0x292 | zwei Quellen nennen die Felder in umgekehrter Reihenfolge. |
| Tesla | Model S und X: Türen 0x318 | opendbc und OVMS nennen links und rechts vertauscht. |
| Volvo | S40, V50, erster XC90: Kraftstoffdruck 18DA10F1 22 F40A | jetzt 3 kPa je Schritt wie der genormte Wert 0A, den die Kennungen F4xx sonst überall wiederholen; am Auto nicht gesehen. |
| Fiat | Alfa Romeo Giulia: Öldruck 18DA10F1 22 130A | OBDb liest zwei Bytes, ObdMetrics (Apache-2.0) eines, mit demselben Faktor; eine aufgezeichnete Antwort gibt es nicht. |
| Fiat | MiTo, 500, Bravo: Öltemperatur 22 198E und Partikelfilter 22 18E4 | bei der Giulia rechnet eine andere Quelle 40 Grad Versatz und den zehnfachen Faktor; ob das auch für diese Motoren gilt, ist offen. |
| Nissan | Ariya: Ladestand 22 9002, Gesundheit 9003 und Restenergie 91C8 | OBDb fragt 18DADAF1, open-ariya 18DADBF1; OBDb nennt 91C8 Kapazität, open-ariya Restenergie. |
| Nissan | Ariya: Packstrom 18DADAF1 22 21CC | OBDb rechnet 500 minus ein Viertel, open-ariya vorzeichenbehaftet mal 0,25. |

## Grenzen der Messung

- Gezählt wird, ob Daten da sind, nicht ob sie stimmen. Nichts davon ist am Auto geprüft.
- "OBDb-Werte: ja" heißt, dass ein Paket für jedes Baujahr gilt. OBDb lässt viele Pakete nach oben offen; ein neues Modelljahr ist dann angenommen, nicht belegt. Wie viele Werte das Auto wirklich beantwortet, steht hier nicht.
- Steuergeräte und Herstellercodes werden je Markenfamilie gezählt. "ja" heißt, dass die Familie eine Liste hat, nicht dass sie für diese Baureihe vollständig ist. Bei BMW und Mini sind es die eigenen Fehlernummern, die erst Autos ab etwa 2008 melden; die zwei Codes des Opel Ampera zählen nicht. Bei Suzuki, Saab, BYD und Maxus sind nur zwei bis vier Steuergeräte bekannt, das zählt als Lücke.
- Die Baureihe aus der VIN zählt nur bei Herstellern, die sie in die Nummer schreiben (VW-Konzern, Mercedes, Porsche). Bei den anderen liefert die VIN Marke und Modelljahr.
- Für Europa gibt es keine freie Zählung je Modell über alle Länder. Niederlande und Vereinigtes Königreich stehen stellvertretend; Marken wie Dacia, Renault oder Fiat sind im Süden und Osten häufiger, E-Autos in den Niederlanden häufiger als im Schnitt.
- Die USA sind die Autos in polizeilich erfassten Unfällen 2024, hochgerechnet. Das ist ein Ersatz für den Bestand, keine Zulassungszahl, und seltene Modelle fehlen darin.
- Namen aus den Zähldaten werden nach Regeln zugeordnet. Überschneiden sich zwei Baureihen in einem Jahr, wird geteilt. Einzelne Zeilen können falsch zugeordnet sein.
- Lkw und Motorräder sind nicht enthalten, andere Märkte (China, Indien, Japan) nicht gewichtet.
- Baujahr und Modelljahr werden gleich behandelt; in den USA beginnt ein Modelljahr im Sommer davor.

Quellen der Zählung: Open Data RDW (CC0), DfT und DVLA VEH0124 (Contains public sector information licensed under the Open Government Licence v3.0), NHTSA CRSS und EPA fueleconomy.gov (gemeinfrei). Genaueres im Kopf von `tools/coverage.py`.

## Je Marke

Anteil der Baureihen mit Daten; leer, wo die Frage nicht passt.

| Marke | Baureihen | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse | Anteil je 1.000 |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Abarth | 4 | 2008 bis heute |  | 50 % | 0 % | 0 % | 100 % | 100 % | 0 % | 0,4 |
| Acura | 28 | 1986 bis heute |  | 10 % | 0 % | 76 % | 100 % | 100 % | 46 % | 10,9 |
| Aito | 3 | 2022 bis heute |  | 33 % | 0 % | 0 % | 0 % | 0 % | 50 % | 0,0 |
| Aiways | 2 | 2019 bis heute |  | 100 % |  | 28 % | 0 % | 0 % | 50 % | 0,0 |
| Alfa Romeo | 22 | 1971 bis heute |  | 89 % | 0 % | 12 % | 100 % | 100 % | 0 % | 3,0 |
| Alpina | 4 | 2013 bis 2025 |  | 25 % | 0 % | 25 % | 0 % | 0 % | 50 % | 0,0 |
| Alpine | 4 | 1991 bis heute |  | 100 % | 0 % | 0 % | 100 % | 0 % | 0 % | 0,1 |
| Aston Martin | 13 | 1972 bis heute |  | 88 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,2 |
| Audi | 59 | 1978 bis heute | 98 % | 75 % | 8 % | 80 % | 100 % | 100 % | 49 % | 52,0 |
| Austin | 3 | 1980 bis 1994 |  | 100 % | 0 % |  |  |  |  | 0,0 |
| Avatr | 3 | 2022 bis heute |  | 67 % | 0 % | 0 % | 0 % | 0 % | 50 % | 0,0 |
| Bentley | 8 | 1980 bis heute |  | 84 % | 0 % | 14 % | 0 % | 0 % | 0 % | 0,4 |
| BMW | 77 | 1975 bis heute |  | 86 % | 8 % | 86 % | 100 % | 91 % | 54 % | 62,3 |
| Bugatti | 3 | 1991 bis 2024 |  | 100 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Buick | 25 | 1992 bis heute |  | 31 % | 0 % | 40 % | 100 % | 100 % | 36 % | 14,1 |
| BYD | 15 | 2020 bis heute |  | 80 % | 0 % | 13 % | 0 % | 0 % | 33 % | 1,6 |
| Cadillac | 33 | 1992 bis heute |  | 46 % | 0 % | 54 % | 100 % | 100 % | 41 % | 9,9 |
| Chery | 4 | 2016 bis heute |  | 100 % | 0 % | 0 % | 0 % | 0 % | 50 % | 0,0 |
| Chevrolet | 101 | 1976 bis heute |  | 31 % | 0 % | 69 % | 100 % | 100 % | 40 % | 129,1 |
| Chrysler | 25 | 1987 bis heute |  | 31 % | 0 % | 26 % | 100 % | 100 % | 37 % | 15,2 |
| Citroën | 52 | 1948 bis heute |  | 73 % | 0 % | 2 % | 100 % | 0 % | 16 % | 29,9 |
| Cupra | 7 | 2018 bis heute | 100 % | 100 % | 0 % | 71 % | 100 % | 100 % | 43 % | 3,1 |
| Dacia | 15 | 1969 bis heute |  | 97 % | 7 % | 57 % | 100 % | 0 % | 0 % | 7,9 |
| Daewoo | 11 | 1990 bis 2008 |  | 98 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,2 |
| Daihatsu | 20 | 1983 bis heute |  | 59 % | 0 % | 6 % | 0 % | 0 % | 18 % | 1,8 |
| Deepal | 2 | 2026 bis heute |  | 100 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| DeLorean | 1 | 1981 bis 1983 |  | 100 % | 0 % |  |  |  |  | 0,0 |
| Dodge | 34 | 1992 bis heute |  | 21 % | 0 % | 41 % | 100 % | 100 % | 38 % | 36,5 |
| Dongfeng | 3 | 2024 bis heute |  | 33 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| DS | 9 | 2009 bis heute |  | 86 % | 0 % | 0 % | 100 % | 0 % | 0 % | 2,6 |
| Ferrari | 29 | 1975 bis heute |  | 91 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,3 |
| Fiat | 54 | 1969 bis heute |  | 62 % | 0 % | 24 % | 100 % | 100 % | 7 % | 24,1 |
| Fisker | 2 | 2011 bis 2024 |  | 100 % | 0 % | 0 % | 0 % | 0 % | 25 % | 0,0 |
| Ford | 142 | 1976 bis heute |  | 32 % | 1 % | 78 % | 100 % | 100 % | 45 % | 221,7 |
| GAC | 1 | 2024 bis heute | 0 % | 0 % |  | 100 % | 0 % | 0 % | 0 % | 0,0 |
| Geely | 5 | 2009 bis heute |  | 100 % | 0 % | 0 % | 0 % | 0 % | 20 % | 0,1 |
| Genesis | 8 | 2016 bis heute |  | 47 % | 0 % | 61 % | 100 % | 100 % | 50 % | 1,1 |
| GMC | 26 | 1988 bis heute |  | 6 % | 0 % | 73 % | 100 % | 100 % | 35 % | 30,7 |
| Great Wall | 9 | 2014 bis heute |  | 3 % | 0 % | 19 % | 0 % | 0 % | 28 % | 0,0 |
| Holden | 20 | 2002 bis 2021 |  | 5 % | 0 % | 35 % | 100 % | 100 % | 10 % | 0,0 |
| Honda | 76 | 1981 bis heute |  | 54 % | 0 % | 82 % | 100 % | 100 % | 43 % | 114,4 |
| Hongqi | 4 | 2019 bis heute |  | 44 % | 0 % | 0 % | 0 % | 0 % | 50 % | 0,0 |
| Hummer | 3 | 1992 bis 2010 |  | 75 % | 0 % | 0 % | 100 % | 100 % | 33 % | 0,4 |
| Hyundai | 81 | 1975 bis heute |  | 49 % | 0 % | 74 % | 100 % | 100 % | 39 % | 77,0 |
| INEOS | 2 | 2022 bis heute |  | 50 % | 0 % | 0 % | 0 % | 0 % | 50 % | 0,1 |
| Infiniti | 26 | 1990 bis heute |  | 32 % | 0 % | 49 % | 100 % | 100 % | 40 % | 8,9 |
| Isuzu | 10 | 1981 bis heute |  | 35 % | 0 % | 0 % | 0 % | 100 % | 29 % | 1,1 |
| JAC | 2 | 2022 bis heute |  | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Jaecoo | 3 | 2023 bis heute |  | 100 % | 0 % | 0 % | 0 % | 0 % | 50 % | 0,5 |
| Jaguar | 17 | 1975 bis heute |  | 90 % | 0 % | 42 % | 100 % | 100 % | 0 % | 5,9 |
| Jeep | 24 | 1984 bis heute |  | 59 % | 0 % | 83 % | 100 % | 100 % | 37 % | 41,3 |
| Kia | 66 | 1987 bis heute |  | 61 % | 0 % | 77 % | 100 % | 100 % | 43 % | 79,6 |
| Lada | 9 | 1977 bis heute |  | 78 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Lamborghini | 9 | 1974 bis heute |  | 97 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,1 |
| Lancia | 19 | 1979 bis heute |  | 53 % | 0 % | 0 % | 100 % | 100 % | 0 % | 0,3 |
| Land Rover | 21 | 1970 bis heute |  | 70 % | 0 % | 70 % | 100 % | 100 % | 0 % | 18,1 |
| Leapmotor | 6 | 2020 bis heute |  | 83 % | 0 % | 0 % | 0 % | 0 % | 33 % | 0,3 |
| Lexus | 43 | 1989 bis heute |  | 58 % | 0 % | 67 % | 100 % | 100 % | 40 % | 21,8 |
| Li Auto | 5 | 2022 bis heute |  | 40 % | 0 % | 0 % | 0 % | 0 % | 50 % | 0,0 |
| Lincoln | 19 | 1990 bis heute |  | 18 % | 0 % | 66 % | 100 % | 100 % | 42 % | 4,9 |
| Lotus | 9 | 1976 bis heute |  | 92 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,2 |
| Lucid | 2 | 2021 bis heute |  | 100 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Lynk & Co | 4 | 2017 bis heute |  | 94 % | 0 % | 0 % | 0 % | 0 % | 50 % | 1,7 |
| Mahindra | 6 | 2020 bis heute |  | 46 % | 0 % | 0 % | 0 % | 0 % | 50 % | 0,0 |
| Maserati | 13 | 1981 bis heute |  | 98 % | 0 % | 8 % | 0 % | 0 % | 0 % | 0,5 |
| Matra | 1 | 1980 bis 1984 |  | 75 % | 0 % |  |  |  |  | 0,0 |
| Maxus | 13 | 2011 bis heute |  | 31 % | 0 % | 0 % | 0 % | 0 % | 23 % | 0,4 |
| Maybach | 1 | 2002 bis 2012 | 100 % | 0 % | 0 % | 0 % | 100 % | 100 % | 0 % | 0,0 |
| Mazda | 64 | 1978 bis heute |  | 50 % | 0 % | 64 % | 100 % | 100 % | 35 % | 32,8 |
| McLaren | 9 | 1992 bis heute |  | 81 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Mercedes-Benz | 86 | 1971 bis heute | 94 % | 79 % | 6 % | 63 % | 100 % | 100 % | 49 % | 67,9 |
| Mercury | 12 | 1992 bis 2011 |  | 8 % | 0 % | 0 % | 100 % | 100 % | 33 % | 2,4 |
| MG | 30 | 1995 bis heute |  | 57 % | 0 % | 47 % | 100 % | 0 % | 2 % | 5,8 |
| Mini | 11 | 1959 bis heute |  | 43 % | 0 % | 90 % | 100 % | 90 % | 55 % | 20,1 |
| Mitsubishi | 58 | 1982 bis heute |  | 44 % | 0 % | 34 % | 100 % | 100 % | 23 % | 16,4 |
| NIO | 7 | 2018 bis heute |  | 71 % |  | 0 % | 0 % | 0 % | 43 % | 0,0 |
| Nissan | 109 | 1981 bis heute |  | 33 % | 0 % | 72 % | 100 % | 100 % | 41 % | 115,6 |
| Oldsmobile | 10 | 1982 bis 2004 |  | 35 % | 0 % | 0 % |  | 100 % | 28 % | 0,4 |
| Omoda | 2 | 2022 bis heute |  | 100 % | 0 % | 0 % | 0 % | 0 % | 25 % | 0,4 |
| Opel | 63 | 1977 bis heute |  | 83 % | 5 % | 3 % | 100 % | 0 % | 38 % | 69,3 |
| ORA | 2 | 2021 bis heute |  | 38 % |  | 0 % | 0 % | 0 % | 50 % | 0,0 |
| Peugeot | 50 | 1972 bis heute |  | 77 % | 0 % | 47 % | 100 % | 0 % | 21 % | 52,1 |
| Plymouth | 7 | 1978 bis 2002 |  | 61 % | 0 % | 0 % |  | 0 % | 50 % | 0,1 |
| Polestar | 5 | 2019 bis heute |  | 100 % | 0 % | 40 % | 0 % | 0 % | 0 % | 1,4 |
| Pontiac | 23 | 1982 bis 2010 |  | 28 % | 0 % | 0 % | 100 % | 100 % | 32 % | 3,5 |
| Porsche | 30 | 1973 bis heute | 77 % | 63 % | 0 % | 74 % | 100 % | 100 % | 35 % | 6,3 |
| Proton | 5 | 2016 bis heute |  | 65 % | 0 % | 0 % | 0 % | 0 % | 50 % | 0,0 |
| Ram | 7 | 2009 bis heute |  | 29 % | 0 % | 71 % | 100 % | 100 % | 36 % | 19,6 |
| Renault | 70 | 1961 bis heute |  | 75 % | 3 % | 51 % | 100 % | 0 % | 4 % | 49,0 |
| Rivian | 3 | 2021 bis heute |  | 25 % |  | 0 % | 0 % | 0 % | 0 % | 0,1 |
| Rolls-Royce | 9 | 1980 bis heute |  | 83 % | 0 % | 0 % | 100 % | 88 % | 0 % | 0,1 |
| Rover | 12 | 1976 bis 2005 |  | 56 % | 0 % | 0 % |  | 0 % | 0 % | 0,2 |
| Saab | 10 | 1968 bis 2014 |  | 72 % | 0 % | 0 % | 0 % | 100 % | 0 % | 1,8 |
| Saturn | 10 | 1991 bis 2010 |  | 32 % | 0 % | 0 % | 100 % | 100 % | 40 % | 2,1 |
| Scion | 10 | 2003 bis 2016 |  | 30 % | 0 % | 52 % | 100 % | 100 % | 50 % | 3,0 |
| SEAT | 28 | 1982 bis heute | 86 % | 83 % | 4 % | 58 % | 100 % | 100 % | 42 % | 18,4 |
| Škoda | 28 | 1976 bis heute | 93 % | 96 % | 12 % | 24 % | 100 % | 100 % | 63 % | 26,7 |
| Smart | 9 | 1998 bis heute | 67 % | 83 % | 0 % | 33 % | 100 % | 100 % | 33 % | 2,0 |
| SsangYong | 13 | 1993 bis heute |  | 60 % | 0 % | 0 % | 0 % | 0 % | 35 % | 0,5 |
| Subaru | 45 | 1984 bis heute |  | 52 % | 0 % | 82 % | 100 % | 100 % | 40 % | 20,5 |
| Suzuki | 43 | 1981 bis heute |  | 51 % | 0 % | 32 % | 0 % | 100 % | 24 % | 18,5 |
| Talbot | 3 | 1977 bis 1987 |  | 75 % | 0 % |  |  |  |  | 0,0 |
| Tata | 6 | 2016 bis heute |  | 67 % | 0 % | 0 % | 0 % | 0 % | 50 % | 0,0 |
| Tesla | 7 | 2008 bis heute |  | 86 % |  |  |  |  |  | 17,1 |
| Toyota | 145 | 1979 bis heute |  | 38 % | 2 % | 73 % | 100 % | 100 % | 39 % | 194,2 |
| Trabant | 2 | 1964 bis 1991 |  | 62 % | 0 % |  |  |  |  | 0,0 |
| VinFast | 9 | 2019 bis heute |  | 33 % | 0 % | 0 % | 0 % | 0 % | 44 % | 0,0 |
| Volkswagen | 97 | 1938 bis heute | 94 % | 75 % | 19 % | 72 % | 100 % | 100 % | 51 % | 127,0 |
| Volvo | 31 | 1974 bis heute |  | 83 % | 0 % | 50 % | 100 % | 100 % | 22 % | 32,4 |
| Voyah | 3 | 2021 bis heute |  | 83 % | 0 % | 0 % | 0 % | 0 % | 50 % | 0,0 |
| Wartburg | 2 | 1966 bis 1991 |  | 88 % | 0 % |  |  |  |  | 0,0 |
| Wuling | 3 | 2020 bis heute |  | 67 % |  | 0 % | 0 % | 0 % | 50 % | 0,0 |
| Xiaomi | 2 | 2024 bis heute |  | 100 % |  | 0 % | 0 % | 0 % | 50 % | 0,0 |
| Xpeng | 10 | 2018 bis heute |  | 85 % |  | 0 % | 0 % | 0 % | 45 % | 0,2 |
| Zeekr | 5 | 2021 bis heute |  | 95 % |  | 0 % | 0 % | 0 % | 40 % | 0,2 |

## Je Baureihe

<details><summary>Abarth (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 500 I | 2008 bis 2024 |  | ja | nein | nein | ja | ja | nein |
| 500e II | ab 2023 |  | nein |  | nein | ja | ja | nein |
| 124 Spider II | 2016 bis 2019 |  | nein | nein | nein | ja | ja | nein |
| 600e I | ab 2025 |  | ja |  | nein | ja | ja | nein |

</details>

<details><summary>Acura (28)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Legend I | 1986 bis 1990 |  | nein | nein |  |  |  |  |
| Legend II | 1991 bis 1995 |  | nein | nein |  |  |  |  |
| Integra II | 1990 bis 1993 |  | nein | nein |  |  |  |  |
| Integra III | 1994 bis 2001 |  | nein | nein | ja |  | ja | teils |
| Integra V | ab 2023 |  | nein | nein | ja | ja | ja | teils |
| RSX I | 2002 bis 2006 |  | teils | nein | nein |  | ja | teils |
| TL I | 1996 bis 1998 |  | nein | nein | ja |  | ja | teils |
| TL II | 1999 bis 2003 |  | nein | nein | ja |  | ja | teils |
| TL III | 2004 bis 2008 |  | nein | nein | ja | ja | ja | teils |
| TL IV | 2009 bis 2014 |  | nein | nein | ja | ja | ja | teils |
| TSX I | 2004 bis 2008 |  | nein | nein | ja | ja | ja | teils |
| TSX II | 2009 bis 2014 |  | nein | nein | ja | ja | ja | teils |
| RL I | 1996 bis 2004 |  | nein | nein | nein |  | ja | teils |
| RL II | 2005 bis 2012 |  | nein | nein | nein | ja | ja | teils |
| MDX I | 2001 bis 2006 |  | nein | nein | ja |  | ja | teils |
| MDX II | 2007 bis 2013 |  | nein | nein | ja | ja | ja | teils |
| MDX III | 2014 bis 2020 |  | nein | nein | ja | ja | ja | teils |
| MDX IV | ab 2022 |  | nein | nein | ja | ja | ja | teils |
| RDX I | 2007 bis 2012 |  | nein | nein | ja | ja | ja | teils |
| RDX II | 2013 bis 2018 |  | nein | nein | ja | ja | ja | teils |
| RDX III | ab 2019 |  | nein | nein | ja | ja | ja | teils |
| ILX I | 2013 bis 2022 |  | ja | nein | ja | ja | ja | teils |
| TLX I | 2015 bis 2020 |  | nein | nein | ja | ja | ja | teils |
| TLX II | ab 2021 |  | nein | nein | teils | ja | ja | teils |
| ZDX I | 2010 bis 2013 |  | ja | nein | nein | ja | ja | teils |
| ZDX II | ab 2024 |  | nein |  | teils | ja | ja | teils |
| ADX I | ab 2025 |  | nein | nein | nein | ja | ja | nein |
| CSX I | 2006 bis 2011 |  | nein | nein | ja | ja | ja | nein |

</details>

<details><summary>Aito (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| M5 I | ab 2022 |  | nein | nein | nein | nein | nein | teils |
| M7 I | ab 2022 |  | ja | nein | nein | nein | nein | teils |
| M9 I | ab 2023 |  | nein | nein | nein | nein | nein | teils |

</details>

<details><summary>Aiways (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| U5 I | ab 2019 |  | ja |  | teils | nein | nein | teils |
| U6 I | ab 2022 |  | ja |  | nein | nein | nein | teils |

</details>

<details><summary>Alfa Romeo (22)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Alfasud I | 1971 bis 1989 |  | ja | nein |  |  |  |  |
| Giulietta 116 | 1977 bis 1985 |  | ja | nein |  |  |  |  |
| Alfetta I | 1972 bis 1984 |  | teils | nein |  |  |  |  |
| 33 I | 1983 bis 1995 |  | teils | nein |  |  |  |  |
| 75 I | 1985 bis 1992 |  | ja | nein |  |  |  |  |
| 164 I | 1987 bis 1998 |  | ja | nein | nein |  | ja | nein |
| 155 I | 1992 bis 1998 |  | ja | nein | nein |  | ja | nein |
| 145 I | 1994 bis 2001 |  | ja | nein | nein |  | ja | nein |
| GTV 916 | 1995 bis 2005 |  | teils | nein | nein |  | ja | nein |
| 156 I | 1997 bis 2006 |  | ja | nein | nein |  | ja | nein |
| 166 I | 1998 bis 2007 |  | ja | nein | nein |  | ja | nein |
| 147 I | 2000 bis 2010 |  | ja | nein | nein | ja | ja | nein |
| GT I | 2003 bis 2010 |  | ja | nein | nein | ja | ja | nein |
| 159 I | 2005 bis 2011 |  | ja | nein | nein | ja | ja | nein |
| Brera I | 2005 bis 2010 |  | ja | nein | nein | ja | ja | nein |
| MiTo I | 2008 bis 2018 |  | ja | nein | ja | ja | ja | nein |
| Giulietta 940 | 2010 bis 2020 |  | nein | nein | nein | ja | ja | nein |
| 4C I | 2013 bis 2020 |  | ja | nein | nein | ja | ja | nein |
| Giulia 952 | ab 2016 |  | ja | nein | ja | ja | ja | nein |
| Stelvio 949 | ab 2017 |  | ja | nein | nein | ja | ja | nein |
| Tonale I | ab 2022 |  | ja | nein | nein | ja | ja | nein |
| Junior I | ab 2024 |  | ja | nein | nein | ja | ja | nein |

</details>

<details><summary>Alpina (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| B3 F30 | 2013 bis 2019 |  | nein | nein | nein | nein | nein | teils |
| B3 G20 | 2019 bis 2025 |  | nein | nein | nein | nein | nein | teils |
| B5 G30 | 2017 bis 2024 |  | nein | nein | nein | nein | nein | teils |
| XB7 G07 | 2020 bis 2025 |  | ja | nein | ja | nein | nein | teils |

</details>

<details><summary>Alpine (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| A610 I | 1991 bis 1995 |  | ja | nein |  |  |  |  |
| A110 II | ab 2017 |  | ja | nein | nein | ja | nein | nein |
| A290 I | ab 2024 |  | ja |  | nein | ja | nein | nein |
| A390 I | ab 2026 |  | ja |  | nein | ja | nein | nein |

</details>

<details><summary>Aston Martin (13)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| V8 I | 1972 bis 1990 |  | ja | nein |  |  |  |  |
| Virage I | 1988 bis 2000 |  | ja | nein | nein |  | nein | nein |
| DB7 I | 1994 bis 2004 |  | ja | nein | nein |  | nein | nein |
| Vanquish I | 2001 bis 2007 |  | teils | nein | nein |  | nein | nein |
| DB9 I | 2004 bis 2016 |  | ja | nein | nein | nein | nein | nein |
| V8 Vantage I | 2005 bis 2017 |  | ja | nein | nein | nein | nein | nein |
| Rapide I | 2010 bis 2020 |  | ja | nein | nein | nein | nein | nein |
| Vanquish II | 2012 bis 2018 |  | ja | nein | nein | nein | nein | nein |
| DB11 I | 2016 bis 2023 |  | ja | nein | nein | nein | nein | nein |
| Vantage II | ab 2018 |  | ja | nein | nein | nein | nein | nein |
| DBX I | ab 2020 |  | ja | nein | nein | nein | nein | nein |
| DB12 I | ab 2023 |  | ja | nein | nein | nein | nein | nein |
| Valhalla I | ab 2026 |  | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Audi (59)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 80 B2 | 1978 bis 1986 | ja | ja | nein |  |  |  |  |
| Quattro Ur-quattro | 1980 bis 1991 | ja | ja | nein |  |  |  |  |
| 80 B3 | 1986 bis 1991 | ja | teils | nein |  |  |  |  |
| Coupé B3 | 1988 bis 1996 | ja | ja | nein |  |  |  |  |
| 80 B4 | 1991 bis 1996 | ja | teils | nein |  |  |  |  |
| Cabriolet B4 | 1991 bis 2000 | ja | ja | nein | nein |  | ja | nein |
| 100 C3 | 1982 bis 1991 | ja | ja | nein |  |  |  |  |
| 100 C4 | 1990 bis 1994 | ja | teils | nein |  |  |  |  |
| V8 D1 | 1988 bis 1994 | ja | teils | nein |  |  |  |  |
| A6 C4 | 1994 bis 1997 | ja | nein | nein | ja |  | ja | nein |
| A6 C5 | 1997 bis 2005 | ja | ja | nein | ja |  | ja | nein |
| A6 allroad C5 | 2000 bis 2005 | ja | nein | nein | nein |  | ja | nein |
| A6 C6 | 2004 bis 2011 | ja | teils | ja | ja | ja | ja | ja |
| A6 C7 | 2011 bis 2018 | ja | ja | nein | ja | ja | ja | ja |
| A6 C8 | 2018 bis 2025 | ja | ja | nein | ja | ja | ja | ja |
| A6 C9 | ab 2025 | ja | nein | nein | ja | ja | ja | nein |
| A6 e-tron C9 | ab 2024 | ja | ja |  | nein | ja | ja | teils |
| A7 4G | 2010 bis 2018 | ja | ja | nein | ja | ja | ja | teils |
| A7 4K | ab 2018 | ja | ja | nein | ja | ja | ja | teils |
| A8 D2 | 1994 bis 2002 | ja | teils | nein | nein |  | ja | nein |
| A8 D3 | 2002 bis 2010 | ja | teils | nein | nein | ja | ja | nein |
| A8 D4 | 2010 bis 2017 | ja | ja | nein | teils | ja | ja | teils |
| A8 D5 | ab 2017 | ja | ja | nein | ja | ja | ja | teils |
| A4 B5 | 1994 bis 2001 | ja | nein | nein | ja |  | ja | nein |
| A4 B6 | 2000 bis 2004 | ja | teils | nein | ja |  | ja | nein |
| A4 B7 | 2004 bis 2008 | ja | teils | nein | ja | ja | ja | nein |
| A4 B8 | 2007 bis 2015 | ja | nein | ja | ja | ja | ja | ja |
| A4 B9 | 2015 bis 2024 | ja | ja | nein | ja | ja | ja | ja |
| A5 B8 | 2007 bis 2016 | ja | teils | nein | ja | ja | ja | teils |
| A5 F5 | 2016 bis 2024 | ja | ja | nein | ja | ja | ja | teils |
| A5 B10 | ab 2024 | ja | ja | nein | ja | ja | ja | teils |
| A3 8L | 1996 bis 2003 | ja | teils | nein | ja |  | ja | nein |
| A3 8P | 2003 bis 2013 | ja | teils | ja | ja | ja | ja | ja |
| A3 8V | 2012 bis 2020 | ja | ja | ja | ja | ja | ja | ja |
| A3 8Y | ab 2020 | ja | ja | nein | ja | ja | ja | ja |
| A2 8Z | 2000 bis 2005 | ja | ja | nein | nein |  | ja | teils |
| A1 8X | 2010 bis 2018 | ja | ja | nein | ja | ja | ja | ja |
| A1 GB | ab 2018 | ja | ja | nein | ja | ja | ja | ja |
| TT 8N | 1998 bis 2006 | ja | ja | nein | ja |  | ja | nein |
| TT 8J | 2006 bis 2014 | ja | teils | nein | ja | ja | ja | teils |
| TT FV | 2014 bis 2023 | ja | ja | nein | ja | ja | ja | teils |
| Q2 GA | ab 2016 | ja | ja | nein | ja | ja | ja | ja |
| Q3 8U | 2011 bis 2018 | ja | ja | nein | ja | ja | ja | ja |
| Q3 F3 | 2018 bis 2025 | ja | ja | nein | ja | ja | ja | ja |
| Q3 III | ab 2025 | ja | nein | nein | ja | ja | ja | nein |
| Q5 8R | 2008 bis 2017 | ja | ja | nein | ja | ja | ja | ja |
| Q5 FY | 2017 bis 2024 | ja | ja | nein | ja | ja | ja | ja |
| Q5 GU | ab 2024 | ja | ja | nein | ja | ja | ja | teils |
| Q7 4L | 2005 bis 2015 | ja | teils | nein | teils | ja | ja | teils |
| Q7 4M | ab 2015 | ja | ja | nein | ja | ja | ja | teils |
| Q8 4M | ab 2018 | ja | ja | nein | ja | ja | ja | teils |
| e-tron GE | 2018 bis 2025 | ja | ja |  | ja | ja | ja | teils |
| Q4 e-tron F4 | ab 2021 | ja | ja |  | ja | ja | ja | teils |
| Q6 e-tron GF | ab 2024 | ja | ja |  | ja | ja | ja | teils |
| e-tron GT F8 | ab 2021 | ja | ja |  | ja | ja | ja | teils |
| R8 42 | 2006 bis 2015 | ja | teils | nein | nein | ja | ja | nein |
| R8 4S | 2015 bis 2024 | ja | ja | nein | nein | ja | ja | teils |
| A2 e-tron I | ab 2026 | ja | ja |  | nein | ja | ja | nein |
| Q9 I | ab 2027 | nein | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Austin (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Metro I | 1980 bis 1990 |  | ja | nein |  |  |  |  |
| Maestro I | 1983 bis 1994 |  | ja | nein |  |  |  |  |
| Montego I | 1984 bis 1994 |  | ja | nein |  |  |  |  |

</details>

<details><summary>Avatr (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 11 I | ab 2022 |  | ja | nein | nein | nein | nein | teils |
| 12 I | ab 2023 |  | nein | nein | nein | nein | nein | teils |
| 07 I | ab 2024 |  | ja | nein | nein | nein | nein | teils |

</details>

<details><summary>Bentley (8)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Mulsanne I | 1980 bis 1992 |  | nein | nein |  |  |  |  |
| Arnage I | 1998 bis 2009 |  | ja | nein | nein | nein | nein | nein |
| Continental GT I | 2003 bis 2011 |  | ja | nein | nein | nein | nein | nein |
| Continental GT II | 2011 bis 2018 |  | ja | nein | nein | nein | nein | nein |
| Continental GT III | ab 2018 |  | ja | nein | nein | nein | nein | nein |
| Flying Spur III | ab 2019 |  | teils | nein | nein | nein | nein | nein |
| Mulsanne II | 2010 bis 2020 |  | ja | nein | nein | nein | nein | nein |
| Bentayga I | ab 2015 |  | ja | nein | ja | nein | nein | nein |

</details>

<details><summary>BMW (77)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 3er E21 | 1975 bis 1983 |  | ja | nein |  |  |  |  |
| 3er E30 | 1982 bis 1994 |  | nein | nein |  |  |  |  |
| 3er E36 | 1990 bis 2000 |  | nein | nein |  |  |  |  |
| 3er E46 | 1998 bis 2006 |  | ja | ja | ja |  | nein | ja |
| 3er E90 | 2005 bis 2013 |  | ja | ja | ja | ja | ja | ja |
| 3er F30 | 2012 bis 2019 |  | ja | ja | ja | ja | ja | ja |
| 3er G20 | ab 2019 |  | ja | nein | ja | ja | ja | ja |
| 1er E87 | 2004 bis 2013 |  | ja | ja | ja | ja | ja | ja |
| 1er F20 | 2011 bis 2019 |  | ja | ja | ja | ja | ja | ja |
| 1er F40 | 2019 bis 2024 |  | ja | nein | ja | ja | ja | ja |
| 1er F70 | ab 2024 |  | ja | nein | ja | ja | ja | teils |
| 2er Coupé F22 | 2014 bis 2021 |  | ja | nein | ja | ja | ja | teils |
| 2er Coupé G42 | ab 2021 |  | ja | nein | ja | ja | ja | teils |
| 2er Active Tourer F45 | 2014 bis 2021 |  | ja | nein | ja | ja | ja | teils |
| 2er Gran Tourer F46 | 2015 bis 2022 |  | ja | nein | ja | ja | ja | teils |
| 2er Active Tourer U06 | ab 2021 |  | ja | nein | ja | ja | ja | teils |
| 2er Gran Coupé F44 | ab 2019 |  | nein | nein | ja | ja | ja | teils |
| 2er Gran Coupé F74 | ab 2024 |  | nein | nein | ja | ja | ja | nein |
| 4er F32 | 2013 bis 2020 |  | ja | nein | teils | ja | ja | teils |
| 4er Gran Coupé F36 | 2014 bis 2021 |  | ja | nein | nein | ja | ja | teils |
| 4er G22 | ab 2020 |  | ja | nein | ja | ja | ja | teils |
| i4 G26 | ab 2021 |  | ja |  | ja | ja | ja | teils |
| 5er E28 | 1981 bis 1988 |  | ja | nein |  |  |  |  |
| 5er E34 | 1988 bis 1996 |  | teils | nein |  |  |  |  |
| 5er E39 | 1995 bis 2004 |  | ja | nein | ja |  | nein | nein |
| 5er E60 | 2003 bis 2010 |  | ja | nein | ja | ja | ja | ja |
| 5er F10 | 2010 bis 2017 |  | ja | ja | ja | ja | ja | ja |
| 5er G30 | 2017 bis 2023 |  | ja | nein | ja | ja | ja | ja |
| 5er G60 | ab 2023 |  | ja | nein | ja | ja | ja | teils |
| 5er Gran Turismo F07 | 2009 bis 2017 |  | nein | nein | nein | ja | ja | teils |
| 6er E24 | 1976 bis 1989 |  | teils | nein |  |  |  |  |
| 6er E63 | 2003 bis 2010 |  | ja | nein | teils | ja | ja | teils |
| 6er F12 | 2011 bis 2018 |  | ja | nein | ja | ja | ja | teils |
| 6er Gran Turismo G32 | 2017 bis 2023 |  | ja | nein | ja | ja | ja | teils |
| 7er E23 | 1977 bis 1986 |  | ja | nein |  |  |  |  |
| 7er E32 | 1986 bis 1994 |  | teils | nein |  |  |  |  |
| 7er E38 | 1994 bis 2001 |  | teils | nein | ja |  | nein | nein |
| 7er E65 | 2001 bis 2008 |  | ja | nein | ja | ja | ja | teils |
| 7er F01 | 2008 bis 2015 |  | ja | nein | ja | ja | ja | teils |
| 7er G11 | 2015 bis 2022 |  | ja | nein | ja | ja | ja | teils |
| 7er G70 | ab 2022 |  | ja | nein | ja | ja | ja | teils |
| 8er E31 | 1989 bis 1999 |  | ja | nein |  |  |  |  |
| 8er G15 | ab 2018 |  | ja | nein | nein | ja | ja | teils |
| X1 E84 | 2009 bis 2015 |  | ja | nein | ja | ja | ja | ja |
| X1 F48 | 2015 bis 2022 |  | ja | nein | ja | ja | ja | ja |
| X1 U11 | ab 2022 |  | ja | nein | ja | ja | ja | ja |
| X2 F39 | 2017 bis 2023 |  | ja | nein | teils | ja | ja | teils |
| X2 U10 | ab 2023 |  | ja | nein | ja | ja | ja | teils |
| X3 E83 | 2003 bis 2010 |  | ja | nein | ja | ja | ja | ja |
| X3 F25 | 2010 bis 2017 |  | ja | nein | ja | ja | ja | ja |
| X3 G01 | 2017 bis 2024 |  | ja | nein | ja | ja | ja | ja |
| X3 G45 | ab 2024 |  | ja | nein | ja | ja | ja | teils |
| X4 F26 | 2014 bis 2018 |  | ja | nein | ja | ja | ja | teils |
| X4 G02 | ab 2018 |  | ja | nein | teils | ja | ja | teils |
| X5 E53 | 1999 bis 2006 |  | teils | nein | ja |  | nein | nein |
| X5 E70 | 2006 bis 2013 |  | ja | nein | ja | ja | ja | teils |
| X5 F15 | 2013 bis 2018 |  | ja | nein | ja | ja | ja | teils |
| X5 G05 | 2018 bis 2026 |  | ja | nein | ja | ja | ja | teils |
| X5 V | ab 2026 |  | nein | nein | ja | ja | ja | nein |
| X6 E71 | 2008 bis 2014 |  | ja | nein | ja | ja | ja | teils |
| X6 F16 | 2014 bis 2019 |  | ja | nein | ja | ja | ja | teils |
| X6 G06 | ab 2019 |  | ja | nein | ja | ja | ja | teils |
| X7 G07 | ab 2018 |  | ja | nein | ja | ja | ja | teils |
| XM G09 | ab 2022 |  | ja | nein | teils | ja | ja | teils |
| iX I20 | ab 2021 |  | ja |  | ja | ja | ja | teils |
| iX3 NA5 | ab 2025 |  | ja |  | teils | ja | ja | teils |
| Z1 E30/Z | 1989 bis 1991 |  | ja | nein |  |  |  |  |
| Z3 E36/7 | 1995 bis 2002 |  | teils | nein | nein |  | nein | nein |
| Z4 E85 | 2002 bis 2008 |  | ja | nein | ja | ja | ja | teils |
| Z4 E89 | 2009 bis 2016 |  | ja | nein | ja | ja | ja | teils |
| Z4 G29 | ab 2018 |  | ja | nein | ja | ja | ja | teils |
| Z8 E52 | 2000 bis 2003 |  | ja | nein | nein |  | nein | nein |
| i3 I01 | 2013 bis 2022 |  | ja | nein | ja | ja | ja | teils |
| i3 II | ab 2026 |  | ja |  | nein | ja | ja | nein |
| i8 I12 | 2014 bis 2020 |  | ja | nein | ja | ja | ja | teils |
| iX5 I | ab 2027 |  | nein |  | nein | ja | ja | nein |
| iX4 I | ab 2027 |  | nein |  | nein | ja | ja | nein |

</details>

<details><summary>Bugatti (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| EB110 I | 1991 bis 1995 |  | ja | nein |  |  |  |  |
| Veyron I | 2005 bis 2015 |  | ja | nein | nein | nein | nein | nein |
| Chiron I | 2016 bis 2024 |  | ja | nein | nein | nein | nein | nein |

</details>

<details><summary>Buick (25)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| LeSabre VII | 1992 bis 1999 |  | nein | nein | nein |  | ja | nein |
| LeSabre VIII | 2000 bis 2005 |  | nein | nein | nein |  | ja | teils |
| Park Avenue II | 1997 bis 2005 |  | nein | nein | nein |  | ja | teils |
| Century VI | 1997 bis 2005 |  | teils | nein | nein |  | ja | teils |
| Regal IV | 1997 bis 2004 |  | nein | nein | nein |  | ja | teils |
| Regal V | 2011 bis 2017 |  | nein | nein | nein | ja | ja | teils |
| Regal VI | 2018 bis 2020 |  | nein | nein | nein | ja | ja | teils |
| LaCrosse I | 2005 bis 2009 |  | nein | nein | ja | ja | ja | teils |
| LaCrosse II | 2010 bis 2016 |  | nein | nein | ja | ja | ja | teils |
| LaCrosse III | 2017 bis 2019 |  | nein | nein | ja | ja | ja | teils |
| Lucerne I | 2006 bis 2011 |  | ja | nein | ja | ja | ja | teils |
| Rendezvous I | 2002 bis 2007 |  | ja | nein | nein |  | ja | teils |
| Rainier I | 2004 bis 2007 |  | ja | nein | nein |  | ja | teils |
| Enclave I | 2008 bis 2017 |  | teils | nein | ja | ja | ja | teils |
| Enclave II | 2018 bis 2024 |  | ja | nein | ja | ja | ja | teils |
| Enclave III | ab 2025 |  | nein | nein | ja | ja | ja | nein |
| Encore I | 2013 bis 2022 |  | ja | nein | ja | ja | ja | teils |
| Encore GX I | ab 2020 |  | teils | nein | nein | ja | ja | teils |
| Envision I | 2016 bis 2020 |  | teils | nein | ja | ja | ja | teils |
| Envision II | ab 2021 |  | nein | nein | ja | ja | ja | nein |
| Verano I | 2012 bis 2017 |  | teils | nein | nein | ja | ja | teils |
| Envista I | ab 2024 |  | nein | nein | nein | ja | ja | nein |
| Terraza I | 2005 bis 2007 |  | nein | nein | nein |  | ja | nein |
| Riviera VIII | 1995 bis 1999 |  | nein | nein | nein |  | ja | nein |
| Cascada I | 2016 bis 2019 |  | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>BYD (15)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Han I | ab 2020 |  | ja | nein | nein | nein | nein | teils |
| Tang II | ab 2021 |  | ja | nein | nein | nein | nein | teils |
| Atto 3 I | ab 2022 |  | ja |  | ja | nein | nein | teils |
| Dolphin I | ab 2021 |  | ja |  | nein | nein | nein | teils |
| Dolphin Surf I | ab 2025 |  | ja |  | nein | nein | nein | teils |
| Seal I | ab 2022 |  | ja |  | nein | nein | nein | teils |
| Seal U I | ab 2023 |  | ja | nein | ja | nein | nein | teils |
| Seal 6 I | ab 2024 |  | ja | nein | nein | nein | nein | teils |
| Sealion 7 I | ab 2024 |  | ja |  | nein | nein | nein | teils |
| Atto 2 I | ab 2024 |  | ja | nein | nein | nein | nein | teils |
| Dolphin G I | ab 2026 |  | ja | nein | nein | nein | nein | nein |
| ETP3 I | ab 2022 |  | ja |  | nein | nein | nein | nein |
| Shark 6 I | ab 2024 |  | nein | nein | nein | nein | nein | nein |
| Sealion 5 I | ab 2025 |  | nein | nein | nein | nein | nein | nein |
| Sealion 8 I | ab 2025 |  | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Cadillac (33)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| DeVille VII | 1994 bis 1999 |  | nein | nein | nein |  | ja | nein |
| DeVille VIII | 2000 bis 2005 |  | nein | nein | nein |  | ja | teils |
| DTS I | 2006 bis 2011 |  | ja | nein | ja | ja | ja | teils |
| Seville V | 1998 bis 2004 |  | ja | nein | nein |  | ja | teils |
| STS I | 2005 bis 2011 |  | nein | nein | nein | ja | ja | teils |
| Eldorado XII | 1992 bis 2002 |  | ja | nein | nein |  | ja | nein |
| Catera I | 1997 bis 2001 |  | teils | nein | nein |  | ja | teils |
| CTS I | 2003 bis 2007 |  | teils | nein | ja |  | ja | teils |
| CTS II | 2008 bis 2014 |  | teils | nein | ja | ja | ja | teils |
| CTS III | 2014 bis 2019 |  | nein | nein | ja | ja | ja | teils |
| ATS I | 2013 bis 2019 |  | teils | nein | ja | ja | ja | teils |
| BLS I | 2006 bis 2010 |  | teils | nein | nein | ja | ja | teils |
| XTS I | 2013 bis 2019 |  | ja | nein | nein | ja | ja | teils |
| CT4 I | ab 2020 |  | nein | nein | teils | ja | ja | teils |
| CT5 I | ab 2020 |  | ja | nein | ja | ja | ja | teils |
| CT6 I | 2016 bis 2020 |  | ja | nein | ja | ja | ja | teils |
| Escalade I | 1999 bis 2000 |  | nein | nein | ja |  | ja | teils |
| Escalade II | 2002 bis 2006 |  | nein | nein | ja |  | ja | teils |
| Escalade III | 2007 bis 2014 |  | nein | nein | ja | ja | ja | teils |
| Escalade IV | 2015 bis 2020 |  | nein | nein | ja | ja | ja | teils |
| Escalade V | ab 2021 |  | nein | nein | ja | ja | ja | teils |
| SRX I | 2004 bis 2009 |  | teils | nein | ja | ja | ja | teils |
| SRX II | 2010 bis 2016 |  | nein | nein | ja | ja | ja | teils |
| XT5 I | ab 2017 |  | ja | nein | ja | ja | ja | teils |
| XT4 I | 2019 bis 2025 |  | ja | nein | nein | ja | ja | teils |
| XT6 I | 2020 bis 2025 |  | teils | nein | nein | ja | ja | teils |
| XLR I | 2004 bis 2009 |  | ja | nein | nein | ja | ja | teils |
| Lyriq I | ab 2023 |  | ja |  | ja | ja | ja | teils |
| Escalade IQ I | ab 2025 |  | nein |  | nein | ja | ja | teils |
| Optiq I | ab 2026 |  | nein |  | nein | ja | ja | nein |
| Vistiq I | ab 2026 |  | nein |  | nein | ja | ja | nein |
| Celestiq I | ab 2025 |  | teils |  | nein | ja | ja | nein |
| ELR I | 2014 bis 2016 |  | ja | nein | ja | ja | ja | nein |

</details>

<details><summary>Chery (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Tiggo 4 I | ab 2017 |  | ja | nein | nein | nein | nein | teils |
| Tiggo 7 I | ab 2016 |  | ja | nein | nein | nein | nein | teils |
| Tiggo 8 I | ab 2018 |  | ja | nein | nein | nein | nein | teils |
| Arrizo 5 I | ab 2016 |  | ja | nein | nein | nein | nein | teils |

</details>

<details><summary>Chevrolet (101)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Matiz M200 | 2005 bis 2010 |  | ja | nein | nein | ja | ja | teils |
| Spark M300 | 2010 bis 2015 |  | ja | nein | ja | ja | ja | teils |
| Kalos T200 | 2004 bis 2008 |  | ja | nein | nein | ja | ja | teils |
| Aveo T250 | 2006 bis 2011 |  | nein | nein | ja | ja | ja | teils |
| Aveo T300 | 2011 bis 2015 |  | nein | nein | ja | ja | ja | teils |
| Lacetti J200 | 2004 bis 2009 |  | ja | nein | nein | ja | ja | teils |
| Cruze J300 | 2009 bis 2015 |  | teils | nein | ja | ja | ja | teils |
| Epica V250 | 2006 bis 2011 |  | ja | nein | nein | ja | ja | teils |
| Captiva C100 | 2006 bis 2018 |  | teils | nein | nein | ja | ja | teils |
| Orlando J309 | 2011 bis 2018 |  | ja | nein | ja | ja | ja | teils |
| Trax U200 | 2013 bis 2022 |  | ja | nein | ja | ja | ja | teils |
| Rezzo U100 | 2004 bis 2008 |  | ja | nein | nein | ja | ja | teils |
| Camaro III | 1982 bis 1992 |  | teils | nein |  |  |  |  |
| Camaro IV | 1993 bis 2002 |  | teils | nein | ja |  | ja | nein |
| Camaro V | 2010 bis 2015 |  | ja | nein | ja | ja | ja | teils |
| Camaro VI | 2016 bis 2024 |  | ja | nein | ja | ja | ja | teils |
| Corvette C4 | 1984 bis 1996 |  | teils | nein |  |  |  |  |
| Corvette C5 | 1997 bis 2004 |  | ja | nein | ja |  | ja | teils |
| Corvette C6 | 2005 bis 2013 |  | teils | nein | ja | ja | ja | teils |
| Corvette C7 | 2014 bis 2019 |  | teils | nein | ja | ja | ja | teils |
| Corvette C8 | ab 2020 |  | ja | nein | ja | ja | ja | teils |
| Silverado GMT400 | 1988 bis 1998 |  | nein | nein | nein |  | ja | nein |
| Silverado GMT800 | 1999 bis 2006 |  | nein | nein | ja |  | ja | teils |
| Silverado GMT900 | 2007 bis 2013 |  | nein | nein | ja | ja | ja | teils |
| Silverado K2XX | 2014 bis 2018 |  | nein | nein | ja | ja | ja | teils |
| Silverado T1XX | ab 2019 |  | ja | nein | ja | ja | ja | teils |
| Silverado EV I | ab 2024 |  | nein |  | nein | ja | ja | teils |
| Tahoe GMT400 | 1995 bis 1999 |  | nein | nein | ja |  | ja | nein |
| Tahoe GMT800 | 2000 bis 2006 |  | teils | nein | ja |  | ja | teils |
| Tahoe GMT900 | 2007 bis 2014 |  | nein | nein | ja | ja | ja | teils |
| Tahoe K2XX | 2015 bis 2020 |  | nein | nein | ja | ja | ja | teils |
| Tahoe T1XX | ab 2021 |  | nein | nein | ja | ja | ja | teils |
| Suburban GMT400 | 1992 bis 1999 |  | nein | nein | nein |  | ja | nein |
| Suburban GMT800 | 2000 bis 2006 |  | nein | nein | nein |  | ja | teils |
| Suburban GMT900 | 2007 bis 2014 |  | nein | nein | nein | ja | ja | teils |
| Suburban K2XX | 2015 bis 2020 |  | nein | nein | nein | ja | ja | teils |
| Suburban T1XX | ab 2021 |  | nein | nein | nein | ja | ja | teils |
| Blazer S-10 | 1983 bis 1994 |  | nein | nein |  |  |  |  |
| Blazer II | 1995 bis 2005 |  | teils | nein | ja |  | ja | teils |
| Blazer III | ab 2019 |  | teils | nein | ja | ja | ja | teils |
| S-10 I | 1982 bis 1993 |  | nein | nein |  |  |  |  |
| S-10 II | 1994 bis 2004 |  | nein | nein | ja |  | ja | teils |
| Colorado I | 2004 bis 2012 |  | nein | nein | ja | ja | ja | teils |
| Colorado II | 2015 bis 2022 |  | nein | nein | ja | ja | ja | teils |
| Colorado III | ab 2023 |  | nein | nein | ja | ja | ja | teils |
| TrailBlazer GMT360 | 2002 bis 2009 |  | nein | nein | ja | ja | ja | teils |
| Equinox I | 2005 bis 2009 |  | nein | nein | ja | ja | ja | teils |
| Equinox II | 2010 bis 2017 |  | nein | nein | ja | ja | ja | teils |
| Equinox III | 2018 bis 2024 |  | nein | nein | ja | ja | ja | teils |
| Equinox IV | ab 2025 |  | nein | nein | ja | ja | ja | teils |
| Equinox EV I | ab 2024 |  | ja |  | ja | ja | ja | teils |
| Traverse I | 2009 bis 2017 |  | nein | nein | ja | ja | ja | teils |
| Traverse II | 2018 bis 2023 |  | nein | nein | ja | ja | ja | teils |
| Traverse III | ab 2024 |  | nein | nein | ja | ja | ja | teils |
| Avalanche I | 2002 bis 2006 |  | nein | nein | ja |  | ja | teils |
| Avalanche II | 2007 bis 2013 |  | nein | nein | ja | ja | ja | teils |
| Malibu V | 1997 bis 2003 |  | nein | nein | ja |  | ja | teils |
| Malibu VI | 2004 bis 2007 |  | nein | nein | ja |  | ja | teils |
| Malibu VII | 2008 bis 2012 |  | nein | nein | ja | ja | ja | teils |
| Malibu VIII | 2013 bis 2015 |  | nein | nein | ja | ja | ja | teils |
| Malibu IX | 2016 bis 2025 |  | nein | nein | teils | ja | ja | teils |
| Impala VIII | 2000 bis 2005 |  | nein | nein | ja |  | ja | teils |
| Impala IX | 2006 bis 2013 |  | nein | nein | ja | ja | ja | teils |
| Impala X | 2014 bis 2020 |  | nein | nein | ja | ja | ja | teils |
| Caprice IV | 1991 bis 1996 |  | nein | nein |  |  |  |  |
| Lumina I | 1990 bis 2001 |  | nein | nein | nein |  | ja | nein |
| Monte Carlo V | 1995 bis 1999 |  | nein | nein | nein |  | ja | teils |
| Monte Carlo VI | 2000 bis 2007 |  | ja | nein | nein |  | ja | teils |
| Cavalier I | 1982 bis 1994 |  | nein | nein |  |  |  |  |
| Cavalier II | 1995 bis 2005 |  | nein | nein | nein |  | ja | teils |
| Cobalt I | 2005 bis 2010 |  | nein | nein | ja | ja | ja | teils |
| Cruze J400 | 2016 bis 2019 |  | teils | nein | ja | ja | ja | teils |
| Sonic T300 | 2012 bis 2020 |  | teils | nein | ja | ja | ja | teils |
| Spark M400 | 2016 bis 2022 |  | teils | nein | ja | ja | ja | teils |
| Volt I | 2011 bis 2015 |  | teils | nein | ja | ja | ja | teils |
| Volt II | 2016 bis 2019 |  | nein | nein | ja | ja | ja | teils |
| Bolt EV I | 2017 bis 2023 |  | ja |  | ja | ja | ja | teils |
| HHR I | 2006 bis 2011 |  | ja | nein | ja | ja | ja | teils |
| SSR I | 2003 bis 2006 |  | teils | nein | nein |  | ja | teils |
| Astro II | 1995 bis 2005 |  | ja | nein | nein |  | ja | nein |
| Express II | ab 1996 |  | nein | nein | ja | ja | ja | teils |
| Venture I | 1997 bis 2005 |  | teils | nein | nein |  | ja | teils |
| Uplander I | 2005 bis 2009 |  | teils | nein | nein | ja | ja | teils |
| Trax II | ab 2023 |  | nein | nein | ja | ja | ja | teils |
| Trailblazer II | ab 2021 |  | nein | nein | ja | ja | ja | teils |
| Citation I | 1980 bis 1985 |  | ja | nein |  |  |  |  |
| Chevette I | 1976 bis 1987 |  | teils | nein |  |  |  |  |
| Celebrity I | 1982 bis 1990 |  | ja | nein |  |  |  |  |
| Beretta I | 1987 bis 1996 |  | ja | nein |  |  |  |  |
| Bolt II | ab 2027 |  | nein |  | nein | ja | ja | nein |
| Onix I | 2012 bis 2019 |  | nein | nein | ja | ja | ja | nein |
| Onix II | ab 2019 |  | nein | nein | ja | ja | ja | nein |
| Sail II | 2010 bis 2015 |  | nein | nein | ja | ja | ja | nein |
| Sail III | ab 2015 |  | nein | nein | ja | ja | ja | nein |
| Spin I | ab 2012 |  | nein | nein | ja | ja | ja | nein |
| Tracker I | 1989 bis 1998 |  | nein | nein | nein |  | ja | nein |
| Tracker II | 1999 bis 2004 |  | nein | nein | nein |  | ja | nein |
| Prizm II | 1998 bis 2002 |  | nein | nein | nein |  | ja | nein |
| SS I | 2014 bis 2017 |  | nein | nein | nein | ja | ja | nein |
| Caprice PPV I | 2011 bis 2017 |  | nein | nein | nein | ja | ja | nein |
| City Express I | 2015 bis 2018 |  | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Chrysler (25)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| LeBaron III | 1987 bis 1995 |  | nein | nein |  |  |  |  |
| Voyager II | 1991 bis 1995 |  | nein | nein |  |  |  |  |
| Voyager III | 1996 bis 2000 |  | teils | nein | nein |  | ja | teils |
| Voyager IV | 2001 bis 2007 |  | teils | nein | nein |  | ja | teils |
| Voyager V | 2008 bis 2016 |  | ja | nein | nein | ja | ja | teils |
| Pacifica II | ab 2017 |  | nein | nein | ja | ja | ja | teils |
| Neon II | 2000 bis 2005 |  | teils | nein | nein |  | ja | teils |
| PT Cruiser I | 2000 bis 2010 |  | teils | nein | nein | ja | ja | teils |
| Sebring I | 1995 bis 2000 |  | teils | nein | nein |  | ja | teils |
| Sebring II | 2001 bis 2006 |  | teils | nein | nein |  | ja | teils |
| Sebring III | 2007 bis 2010 |  | teils | nein | nein | ja | ja | teils |
| 200 I | 2011 bis 2014 |  | nein | nein | ja | ja | ja | teils |
| 200 II | 2015 bis 2017 |  | nein | nein | ja | ja | ja | teils |
| 300M I | 1999 bis 2004 |  | ja | nein | nein |  | ja | teils |
| 300C I | 2005 bis 2010 |  | teils | nein | ja | ja | ja | teils |
| 300C II | 2011 bis 2023 |  | nein | nein | ja | ja | ja | teils |
| Concorde II | 1998 bis 2004 |  | teils | nein | nein |  | ja | teils |
| Crossfire I | 2003 bis 2008 |  | ja | nein | nein | ja | ja | teils |
| Pacifica I | 2004 bis 2008 |  | nein | nein | ja | ja | ja | teils |
| Aspen I | 2007 bis 2009 |  | nein | nein | nein | ja | ja | nein |
| Cirrus I | 1995 bis 2000 |  | nein | nein | nein |  | ja | nein |
| LHS I | 1994 bis 1997 |  | nein | nein | nein |  | ja | nein |
| LHS II | 1999 bis 2001 |  | nein | nein | nein |  | ja | nein |
| Stratus I | 1995 bis 2000 |  | nein | nein | nein |  | ja | nein |
| Neon I | 1995 bis 1999 |  | nein | nein | nein |  | ja | nein |

</details>

<details><summary>Citroën (52)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 2CV I | 1948 bis 1990 |  | ja | nein |  |  |  |  |
| Visa I | 1978 bis 1988 |  | ja | nein |  |  |  |  |
| GSA I | 1979 bis 1986 |  | nein | nein |  |  |  |  |
| CX I | 1974 bis 1991 |  | teils | nein |  |  |  |  |
| BX I | 1982 bis 1994 |  | ja | nein |  |  |  |  |
| AX I | 1986 bis 1998 |  | ja | nein |  |  |  |  |
| XM I | 1989 bis 2000 |  | ja | nein | nein |  | nein | nein |
| ZX I | 1991 bis 1998 |  | teils | nein | nein |  | nein | nein |
| Xantia I | 1993 bis 2001 |  | ja | nein | nein |  | nein | nein |
| Saxo I | 1996 bis 2003 |  | teils | nein | nein |  | nein | nein |
| Xsara I | 1997 bis 2006 |  | ja | nein | nein |  | nein | nein |
| Xsara Picasso I | 1999 bis 2012 |  | ja | nein | nein | ja | nein | nein |
| Evasion I | 1994 bis 2002 |  | teils | nein | nein |  | nein | nein |
| C5 I | 2001 bis 2008 |  | teils | nein | nein | ja | nein | nein |
| C5 II | 2008 bis 2017 |  | ja | nein | nein | ja | nein | nein |
| C5 X I | ab 2021 |  | ja | nein | nein | ja | nein | nein |
| C3 I | 2002 bis 2009 |  | teils | nein | nein | ja | nein | ja |
| C3 Pluriel I | 2003 bis 2010 |  | nein | nein | nein | ja | nein | nein |
| C3 II | 2009 bis 2016 |  | ja | nein | nein | ja | nein | ja |
| C3 Picasso I | 2009 bis 2017 |  | nein | nein | nein | ja | nein | nein |
| C3 III | 2016 bis 2024 |  | ja | nein | nein | ja | nein | ja |
| C3 IV | ab 2024 |  | ja | nein | nein | ja | nein | nein |
| C2 I | 2003 bis 2009 |  | teils | nein | nein | ja | nein | nein |
| C1 I | 2005 bis 2014 |  | ja | nein | nein | ja | nein | nein |
| C1 II | 2014 bis 2022 |  | ja | nein | nein | ja | nein | nein |
| C4 I | 2004 bis 2010 |  | teils | nein | nein | ja | nein | ja |
| C4 II | 2010 bis 2018 |  | ja | nein | nein | ja | nein | ja |
| C4 III | ab 2020 |  | ja | nein | nein | ja | nein | nein |
| C4 X I | ab 2022 |  | ja | nein | ja | ja | nein | nein |
| C4 Picasso I | 2006 bis 2013 |  | teils | nein | nein | ja | nein | nein |
| C4 Picasso II | 2013 bis 2022 |  | nein | nein | nein | ja | nein | nein |
| C4 Cactus I | 2014 bis 2020 |  | ja | nein | nein | ja | nein | nein |
| C4 Aircross I | 2012 bis 2017 |  | nein | nein | nein | ja | nein | nein |
| C-Elysée I | 2012 bis 2022 |  | nein | nein | nein | ja | nein | nein |
| C6 I | 2005 bis 2012 |  | ja | nein | nein | ja | nein | nein |
| C8 I | 2002 bis 2014 |  | teils | nein | nein | ja | nein | nein |
| C-Crosser I | 2007 bis 2012 |  | teils | nein | nein | ja | nein | nein |
| C-Zero I | 2010 bis 2020 |  | ja |  | nein | ja | nein | nein |
| C3 Aircross I | 2017 bis 2024 |  | ja | nein | nein | ja | nein | nein |
| C3 Aircross II | ab 2025 |  | ja | nein | nein | ja | nein | nein |
| C5 Aircross I | 2018 bis 2025 |  | ja | nein | nein | ja | nein | nein |
| C5 Aircross II | ab 2025 |  | nein | nein | nein | ja | nein | nein |
| Berlingo I | 1996 bis 2008 |  | ja | nein | nein | ja | nein | nein |
| Berlingo II | 2008 bis 2018 |  | ja | nein | nein | ja | nein | ja |
| Berlingo III | ab 2018 |  | ja | nein | nein | ja | nein | ja |
| Jumpy I | 1995 bis 2007 |  | nein | nein | nein |  | nein | nein |
| Jumpy II | 2007 bis 2016 |  | ja | nein | nein | ja | nein | nein |
| Jumpy III | ab 2016 |  | ja | nein | nein | ja | nein | nein |
| Jumper I | 1994 bis 2006 |  | nein | nein | nein |  | nein | nein |
| Jumper II | ab 2006 |  | nein | nein | nein | ja | nein | nein |
| Ami I | ab 2020 |  | teils |  |  |  |  |  |
| Nemo I | 2008 bis 2018 |  | ja | nein | nein | ja | nein | nein |

</details>

<details><summary>Cupra (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Ateca I | 2018 bis 2024 | ja | ja | nein | nein | ja | ja | teils |
| Leon IV | ab 2020 | ja | ja | nein | ja | ja | ja | teils |
| Formentor I | ab 2020 | ja | ja | nein | ja | ja | ja | teils |
| Born I | ab 2021 | ja | ja |  | ja | ja | ja | teils |
| Tavascan I | ab 2024 | ja | ja |  | ja | ja | ja | teils |
| Terramar I | ab 2024 | ja | ja | nein | ja | ja | ja | teils |
| Raval I | ab 2026 | ja | ja |  | nein | ja | ja | nein |

</details>

<details><summary>Dacia (15)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 1300 I | 1969 bis 2004 |  | ja | nein |  |  |  |  |
| Logan I | 2004 bis 2012 |  | teils | nein | nein | ja | nein | nein |
| Logan II | 2012 bis 2020 |  | ja | nein | nein | ja | nein | nein |
| Logan III | ab 2020 |  | ja | nein | nein | ja | nein | nein |
| Sandero I | 2008 bis 2012 |  | ja | nein | ja | ja | nein | nein |
| Sandero II | 2012 bis 2020 |  | ja | ja | ja | ja | nein | nein |
| Sandero III | ab 2020 |  | ja | nein | ja | ja | nein | nein |
| Duster I | 2010 bis 2017 |  | ja | nein | ja | ja | nein | nein |
| Duster II | 2017 bis 2024 |  | ja | nein | ja | ja | nein | nein |
| Duster III | ab 2024 |  | ja | nein | ja | ja | nein | nein |
| Lodgy I | 2012 bis 2022 |  | ja | nein | nein | ja | nein | nein |
| Dokker I | 2012 bis 2021 |  | ja | nein | ja | ja | nein | nein |
| Jogger I | ab 2021 |  | ja | nein | nein | ja | nein | nein |
| Spring I | ab 2021 |  | ja |  | ja | ja | nein | nein |
| Bigster I | ab 2025 |  | ja | nein | nein | ja | nein | nein |

</details>

<details><summary>Daewoo (11)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Espero I | 1990 bis 1999 |  | ja | nein | nein |  | nein | nein |
| Tico I | 1991 bis 2001 |  | ja | nein | nein |  | nein | nein |
| Nexia I | 1994 bis 2008 |  | teils | nein | nein | nein | nein | nein |
| Lanos T100 | 1997 bis 2002 |  | ja | nein | nein |  | nein | nein |
| Nubira J100 | 1997 bis 2003 |  | ja | nein | nein |  | nein | nein |
| Leganza V100 | 1997 bis 2002 |  | ja | nein | nein |  | nein | nein |
| Matiz M100 | 1998 bis 2005 |  | ja | nein | nein |  | nein | nein |
| Tacuma U100 | 2000 bis 2004 |  | ja | nein | nein |  | nein | nein |
| Kalos T200 | 2002 bis 2004 |  | ja | nein | nein |  | nein | nein |
| Evanda V200 | 2002 bis 2004 |  | ja | nein | nein |  | nein | nein |
| Lacetti J200 | 2003 bis 2004 |  | ja | nein | nein |  | nein | nein |

</details>

<details><summary>Daihatsu (20)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Charade G11 | 1983 bis 1987 |  | nein | nein |  |  |  |  |
| Charade G100 | 1987 bis 1993 |  | nein | nein |  |  |  |  |
| Charade G200 | 1993 bis 2000 |  | teils | nein | nein |  | nein | nein |
| Cuore L200 | 1990 bis 1995 |  | nein | nein |  |  |  |  |
| Cuore L500 | 1995 bis 1998 |  | nein | nein | nein |  | nein | nein |
| Cuore L700 | 1998 bis 2003 |  | teils | nein | nein |  | nein | nein |
| Cuore L250 | 2003 bis 2007 |  | ja | nein | nein |  | nein | teils |
| Cuore L276 | 2007 bis 2012 |  | nein | nein | nein | nein | nein | teils |
| Sirion M1 | 1998 bis 2004 |  | teils | nein | nein |  | nein | nein |
| Sirion M3 | 2005 bis 2013 |  | ja | nein | nein | nein | nein | teils |
| Terios J1 | 1997 bis 2005 |  | teils | nein | nein |  | nein | nein |
| Terios J2 | 2006 bis 2017 |  | teils | nein | teils | nein | nein | teils |
| YRV M2 | 2000 bis 2005 |  | ja | nein | nein |  | nein | nein |
| Materia M4 | 2006 bis 2011 |  | ja | nein | nein | nein | nein | teils |
| Copen L880 | 2002 bis 2012 |  | ja | nein | nein | nein | nein | nein |
| Feroza F300 | 1988 bis 1999 |  | ja | nein | nein |  | nein | nein |
| Applause A101 | 1989 bis 2000 |  | ja | nein | nein |  | nein | nein |
| Gran Move G300 | 1996 bis 2002 |  | ja | nein | nein |  | nein | nein |
| Trevis L650 | 2006 bis 2011 |  | ja | nein | nein | nein | nein | teils |
| Hijet S500 | ab 2014 |  | nein | nein | ja | nein | nein | nein |

</details>

<details><summary>Deepal (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| S05 I | ab 2026 |  | ja | nein | nein | nein | nein | nein |
| S07 I | ab 2026 |  | ja |  | nein | nein | nein | nein |

</details>

<details><summary>DeLorean (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| DMC-12 I | 1981 bis 1983 |  | ja | nein |  |  |  |  |

</details>

<details><summary>Dodge (34)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Neon I | 1994 bis 1999 |  | nein | nein | nein |  | ja | nein |
| Neon II | 2000 bis 2005 |  | nein | nein | nein |  | ja | teils |
| Caliber I | 2006 bis 2012 |  | ja | nein | teils | ja | ja | teils |
| Dart I | 2013 bis 2016 |  | ja | nein | ja | ja | ja | teils |
| Avenger II | 2007 bis 2014 |  | ja | nein | nein | ja | ja | teils |
| Stratus I | 1995 bis 2000 |  | nein | nein | nein |  | ja | teils |
| Intrepid II | 1998 bis 2004 |  | nein | nein | nein |  | ja | teils |
| Charger VI | 2006 bis 2010 |  | nein | nein | ja | ja | ja | teils |
| Charger VII | 2011 bis 2023 |  | nein | nein | ja | ja | ja | teils |
| Charger VIII | ab 2024 |  | ja | nein | ja | ja | ja | teils |
| Challenger III | 2008 bis 2023 |  | nein | nein | ja | ja | ja | teils |
| Magnum I | 2005 bis 2008 |  | teils | nein | nein | ja | ja | teils |
| Viper I | 1992 bis 2002 |  | nein | nein | nein |  | ja | nein |
| Viper III | 2003 bis 2010 |  | nein | nein | nein | ja | ja | teils |
| Viper V | 2013 bis 2017 |  | nein | nein | nein | ja | ja | teils |
| Caravan III | 1996 bis 2000 |  | nein | nein | nein |  | ja | teils |
| Caravan IV | 2001 bis 2007 |  | nein | nein | nein |  | ja | teils |
| Grand Caravan V | 2008 bis 2020 |  | nein | nein | ja | ja | ja | teils |
| Journey I | 2008 bis 2020 |  | ja | nein | teils | ja | ja | teils |
| Nitro I | 2007 bis 2011 |  | ja | nein | nein | ja | ja | teils |
| Durango I | 1998 bis 2003 |  | nein | nein | ja |  | ja | teils |
| Durango II | 2004 bis 2009 |  | nein | nein | ja | ja | ja | teils |
| Durango III | ab 2011 |  | teils | nein | ja | ja | ja | teils |
| Dakota II | 1997 bis 2004 |  | nein | nein | ja |  | ja | teils |
| Dakota III | 2005 bis 2011 |  | nein | nein | ja | ja | ja | teils |
| Ram II | 1994 bis 2001 |  | nein | nein | nein |  | ja | teils |
| Ram III | 2002 bis 2008 |  | nein | nein | nein | ja | ja | teils |
| Hornet I | 2023 bis 2025 |  | nein | nein | ja | ja | ja | teils |
| Stratus II | 2001 bis 2006 |  | nein | nein | nein |  | ja | nein |
| Avenger I | 1995 bis 2000 |  | nein | nein | nein |  | ja | nein |
| Intrepid I | 1993 bis 1997 |  | nein | nein | nein |  | ja | nein |
| Ram Van III | 1994 bis 2003 |  | nein | nein | nein |  | ja | nein |
| Sprinter T1N | 2003 bis 2006 |  | nein | nein | nein |  | ja | nein |
| Sprinter NCV3 | 2007 bis 2009 |  | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Dongfeng (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Box I | ab 2024 |  | ja |  | nein | nein | nein | nein |
| 007 I | ab 2024 |  | nein | nein | nein | nein | nein | nein |
| Vigo I | ab 2024 |  | nein |  | nein | nein | nein | nein |

</details>

<details><summary>DS (9)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| DS 3 I | 2009 bis 2019 |  | nein | nein | nein | ja | nein | nein |
| DS 4 I | 2011 bis 2018 |  | ja | nein | nein | ja | nein | nein |
| DS 5 I | 2011 bis 2018 |  | teils | nein | nein | ja | nein | nein |
| DS 3 Crossback I | 2019 bis 2023 |  | ja | nein | nein | ja | nein | nein |
| DS 7 I | ab 2017 |  | ja | nein | nein | ja | nein | nein |
| DS 4 II | ab 2021 |  | ja | nein | nein | ja | nein | nein |
| DS 9 I | ab 2021 |  | ja | nein | nein | ja | nein | nein |
| N°8 I | ab 2025 |  | ja |  | nein | ja | nein | nein |
| N°7 I | ab 2026 |  | ja | nein | nein | ja | nein | nein |

</details>

<details><summary>Ferrari (29)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 308 I | 1975 bis 1985 |  | ja | nein |  |  |  |  |
| Testarossa I | 1984 bis 1996 |  | teils | nein |  |  |  |  |
| 328 I | 1985 bis 1989 |  | ja | nein |  |  |  |  |
| F40 I | 1987 bis 1992 |  | ja | nein |  |  |  |  |
| 348 I | 1989 bis 1995 |  | ja | nein |  |  |  |  |
| F355 I | 1994 bis 1999 |  | ja | nein | nein |  | nein | nein |
| 456 I | 1992 bis 2003 |  | ja | nein | nein |  | nein | nein |
| 550 I | 1996 bis 2002 |  | ja | nein | nein |  | nein | nein |
| 360 I | 1999 bis 2005 |  | ja | nein | nein |  | nein | nein |
| 575M I | 2002 bis 2006 |  | nein | nein | nein |  | nein | nein |
| Enzo I | 2002 bis 2004 |  | ja | nein | nein |  | nein | nein |
| F430 I | 2004 bis 2009 |  | ja | nein | nein | nein | nein | nein |
| 612 Scaglietti I | 2004 bis 2011 |  | ja | nein | nein | nein | nein | nein |
| 599 I | 2006 bis 2012 |  | ja | nein | nein | nein | nein | nein |
| California I | 2008 bis 2017 |  | ja | nein | nein | nein | nein | nein |
| 458 I | 2009 bis 2015 |  | ja | nein | nein | nein | nein | nein |
| FF I | 2011 bis 2016 |  | ja | nein | nein | nein | nein | nein |
| F12 I | 2012 bis 2017 |  | ja | nein | nein | nein | nein | nein |
| 488 I | 2015 bis 2019 |  | ja | nein | nein | nein | nein | nein |
| 812 I | 2017 bis 2024 |  | ja | nein | nein | nein | nein | nein |
| Portofino I | 2017 bis 2023 |  | ja | nein | nein | nein | nein | nein |
| F8 I | 2019 bis 2023 |  | ja | nein | nein | nein | nein | nein |
| Roma I | ab 2019 |  | ja | nein | nein | nein | nein | nein |
| SF90 I | ab 2019 |  | ja | nein | nein | nein | nein | nein |
| 296 I | ab 2021 |  | ja | nein | nein | nein | nein | nein |
| Purosangue I | ab 2022 |  | ja | nein | nein | nein | nein | nein |
| 12Cilindri I | ab 2025 |  | ja | nein | nein | nein | nein | nein |
| F80 I | ab 2026 |  | teils | nein | nein | nein | nein | nein |
| Amalfi I | ab 2027 |  | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Fiat (54)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 126 I | 1972 bis 2000 |  | teils | nein |  |  |  |  |
| 127 I | 1971 bis 1983 |  | ja | nein |  |  |  |  |
| 128 I | 1969 bis 1985 |  | ja | nein |  |  |  |  |
| 131 I | 1974 bis 1984 |  | teils | nein |  |  |  |  |
| Panda I | 1980 bis 2003 |  | teils | nein | ja |  | ja | nein |
| Panda II | 2003 bis 2012 |  | teils | nein | ja | ja | ja | ja |
| Panda III | ab 2011 |  | nein | nein | ja | ja | ja | ja |
| Grande Panda I | ab 2024 |  | nein | nein | nein | ja | ja | nein |
| Uno I | 1983 bis 1995 |  | ja | nein |  |  |  |  |
| Ritmo I | 1978 bis 1988 |  | ja | nein |  |  |  |  |
| Regata I | 1983 bis 1990 |  | teils | nein |  |  |  |  |
| Croma I | 1985 bis 1996 |  | nein | nein |  |  |  |  |
| Croma II | 2005 bis 2011 |  | nein | nein | nein | ja | ja | nein |
| Tipo I | 1988 bis 1995 |  | nein | nein |  |  |  |  |
| Tipo II | ab 2015 |  | ja | nein | nein | ja | ja | nein |
| Punto I | 1993 bis 1999 |  | nein | nein | nein |  | ja | nein |
| Punto II | 1999 bis 2010 |  | nein | nein | nein | ja | ja | nein |
| Grande Punto III | 2005 bis 2018 |  | nein | nein | nein | ja | ja | nein |
| Cinquecento I | 1991 bis 1998 |  | ja | nein | nein |  | ja | nein |
| Seicento I | 1998 bis 2010 |  | ja | nein | nein | ja | ja | nein |
| Bravo I | 1995 bis 2001 |  | teils | nein | ja |  | ja | nein |
| Bravo II | 2007 bis 2014 |  | ja | nein | ja | ja | ja | nein |
| Marea I | 1996 bis 2002 |  | teils | nein | nein |  | ja | nein |
| Multipla I | 1998 bis 2010 |  | ja | nein | nein | ja | ja | nein |
| Stilo I | 2001 bis 2007 |  | teils | nein | nein |  | ja | nein |
| Idea I | 2003 bis 2012 |  | teils | nein | nein | ja | ja | nein |
| Ulysse I | 1994 bis 2002 |  | nein | nein | nein |  | ja | nein |
| Ulysse II | 2002 bis 2010 |  | teils | nein | nein | ja | ja | nein |
| Ulysse III | 2022 bis 2024 |  | ja |  | nein | ja | ja | nein |
| Barchetta I | 1995 bis 2005 |  | ja | nein | nein |  | ja | nein |
| Coupé I | 1993 bis 2000 |  | ja | nein | nein |  | ja | nein |
| 500 I | 2007 bis 2024 |  | ja | nein | ja | ja | ja | ja |
| 500e II | ab 2020 |  | ja | nein | ja | ja | ja | nein |
| 500L I | 2012 bis 2022 |  | ja | nein | nein | ja | ja | nein |
| 500X I | 2014 bis 2024 |  | teils | nein | ja | ja | ja | nein |
| 600 II | ab 2023 |  | ja | nein | nein | ja | ja | nein |
| Sedici I | 2006 bis 2014 |  | ja | nein | nein | ja | ja | nein |
| Freemont I | 2011 bis 2016 |  | ja | nein | nein | ja | ja | nein |
| Fullback I | 2016 bis 2019 |  | ja | nein | nein | ja | ja | nein |
| 124 Spider II | 2016 bis 2019 |  | ja | nein | nein | ja | ja | nein |
| Doblò I | 2000 bis 2010 |  | ja | nein | nein | ja | ja | nein |
| Doblò II | 2010 bis 2022 |  | ja | nein | nein | ja | ja | nein |
| Doblò III | ab 2022 |  | ja | nein | nein | ja | ja | nein |
| Fiorino III | ab 2007 |  | ja | nein | teils | ja | ja | nein |
| Scudo I | 1995 bis 2007 |  | teils | nein | nein |  | ja | nein |
| Scudo II | 2007 bis 2016 |  | ja | nein | nein | ja | ja | nein |
| Scudo III | ab 2022 |  | ja | nein | nein | ja | ja | nein |
| Ducato II | 1994 bis 2006 |  | nein | nein | nein |  | ja | nein |
| Ducato III | ab 2006 |  | nein | nein | nein | ja | ja | nein |
| Talento I | 2016 bis 2021 |  | ja | nein | nein | ja | ja | nein |
| Fastback I | ab 2022 |  | nein | nein | ja | ja | ja | nein |
| Linea I | 2007 bis 2015 |  | nein | nein | nein | ja | ja | nein |
| Albea I | 2002 bis 2012 |  | nein | nein | nein | ja | ja | nein |
| 500e I | 2013 bis 2019 |  | nein |  | ja | ja | ja | nein |

</details>

<details><summary>Fisker (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Karma I | 2011 bis 2012 |  | ja | nein | nein | nein | nein | teils |
| Ocean I | 2022 bis 2024 |  | ja |  | nein | nein | nein | nein |

</details>

<details><summary>Ford (142)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Fiesta Mk1 | 1976 bis 1983 |  | ja | nein |  |  |  |  |
| Fiesta Mk2 | 1983 bis 1989 |  | teils | nein |  |  |  |  |
| Fiesta Mk3 | 1989 bis 1997 |  | teils | nein | ja |  | ja | nein |
| Fiesta Mk4 | 1995 bis 2002 |  | teils | nein | ja |  | ja | nein |
| Fiesta Mk5 | 2002 bis 2008 |  | teils | nein | ja | ja | ja | ja |
| Fiesta Mk6 | 2008 bis 2017 |  | ja | ja | ja | ja | ja | ja |
| Fiesta Mk7 | 2017 bis 2023 |  | ja | nein | ja | ja | ja | ja |
| Ka I | 1996 bis 2008 |  | teils | nein | ja | ja | ja | nein |
| Ka II | 2008 bis 2016 |  | nein | nein | ja | ja | ja | teils |
| Ka+ III | 2016 bis 2021 |  | ja | nein | nein | ja | ja | teils |
| Fusion JU | 2002 bis 2012 |  | nein | nein | teils | ja | ja | teils |
| B-Max JK | 2012 bis 2017 |  | ja | nein | ja | ja | ja | teils |
| Puma I | 1997 bis 2002 |  | teils | nein | ja |  | ja | nein |
| Puma II | ab 2019 |  | ja | nein | ja | ja | ja | teils |
| EcoSport B515 | 2013 bis 2022 |  | ja | nein | ja | ja | ja | teils |
| Escort Mk3 | 1980 bis 1986 |  | ja | nein |  |  |  |  |
| Escort Mk4 | 1986 bis 1990 |  | nein | nein |  |  |  |  |
| Escort Mk5 | 1990 bis 1995 |  | nein | nein |  |  |  |  |
| Escort Mk6 | 1995 bis 2000 |  | teils | nein | nein |  | ja | nein |
| Orion I | 1983 bis 1993 |  | teils | nein |  |  |  |  |
| Focus Mk1 | 1998 bis 2004 |  | teils | nein | ja |  | ja | ja |
| Focus Mk2 | 2004 bis 2011 |  | ja | ja | ja | ja | ja | ja |
| Focus Mk3 | 2010 bis 2018 |  | ja | nein | ja | ja | ja | ja |
| Focus Mk4 | 2018 bis 2025 |  | ja | nein | ja | ja | ja | ja |
| C-Max I | 2003 bis 2010 |  | nein | nein | ja | ja | ja | teils |
| C-Max II | 2010 bis 2019 |  | nein | nein | ja | ja | ja | teils |
| Sierra I | 1982 bis 1993 |  | ja | nein |  |  |  |  |
| Mondeo Mk1 | 1993 bis 1996 |  | nein | nein |  |  |  |  |
| Mondeo Mk2 | 1996 bis 2000 |  | nein | nein | ja |  | ja | nein |
| Mondeo Mk3 | 2000 bis 2007 |  | nein | nein | ja |  | ja | ja |
| Mondeo Mk4 | 2007 bis 2014 |  | nein | nein | ja | ja | ja | ja |
| Mondeo Mk5 | 2014 bis 2022 |  | nein | nein | ja | ja | ja | ja |
| Granada Mk3 | 1977 bis 1985 |  | nein | nein |  |  |  |  |
| Scorpio I | 1985 bis 1994 |  | nein | nein |  |  |  |  |
| Scorpio II | 1994 bis 1998 |  | teils | nein | nein |  | ja | nein |
| Taunus TC3 | 1979 bis 1982 |  | nein | nein |  |  |  |  |
| Capri III | 1978 bis 1986 |  | nein | nein |  |  |  |  |
| Capri IV | ab 2024 |  | ja |  | nein | ja | ja | teils |
| Probe I | 1989 bis 1992 |  | nein | nein |  |  |  |  |
| Probe II | 1993 bis 1997 |  | nein | nein | nein |  | ja | nein |
| Cougar I | 1998 bis 2002 |  | ja | nein | nein |  | ja | nein |
| Galaxy I | 1995 bis 2006 |  | nein | nein | nein |  | ja | nein |
| Galaxy II | 2006 bis 2015 |  | ja | nein | nein | ja | ja | teils |
| Galaxy III | 2015 bis 2023 |  | ja | nein | nein | ja | ja | teils |
| S-Max I | 2006 bis 2015 |  | ja | nein | ja | ja | ja | teils |
| S-Max II | 2015 bis 2023 |  | ja | nein | ja | ja | ja | teils |
| Kuga I | 2008 bis 2012 |  | nein | nein | ja | ja | ja | ja |
| Kuga II | 2012 bis 2019 |  | nein | nein | ja | ja | ja | ja |
| Kuga III | ab 2019 |  | nein | nein | ja | ja | ja | ja |
| Edge II | 2016 bis 2020 |  | nein | nein | ja | ja | ja | ja |
| Explorer EV | ab 2024 |  | nein |  | ja | ja | ja | teils |
| Transit Mk2 | 1978 bis 1986 |  | nein | nein |  |  |  |  |
| Transit Mk3 | 1986 bis 2000 |  | nein | nein |  |  |  |  |
| Transit Mk6 | 2000 bis 2006 |  | nein | nein | ja |  | ja | nein |
| Transit Mk7 | 2006 bis 2014 |  | nein | nein | ja | ja | ja | ja |
| Transit Mk8 | ab 2013 |  | ja | nein | ja | ja | ja | ja |
| Transit Connect I | 2002 bis 2013 |  | teils | nein | ja | ja | ja | teils |
| Transit Connect II | 2013 bis 2022 |  | ja | nein | ja | ja | ja | teils |
| Transit Connect III | ab 2022 |  | nein | nein | ja | ja | ja | teils |
| Transit Custom I | 2012 bis 2023 |  | ja | nein | ja | ja | ja | teils |
| Transit Custom II | ab 2023 |  | ja | nein | ja | ja | ja | teils |
| Transit Courier I | 2014 bis 2023 |  | ja | nein | nein | ja | ja | teils |
| Transit Courier II | ab 2023 |  | ja | nein | nein | ja | ja | nein |
| Ranger T6 | 2011 bis 2022 |  | ja | nein | ja | ja | ja | teils |
| Ranger P703 | ab 2022 |  | ja | nein | ja | ja | ja | teils |
| Mustang Fox | 1979 bis 1993 |  | nein | nein |  |  |  |  |
| Mustang SN95 | 1994 bis 2004 |  | nein | nein | ja |  | ja | teils |
| Mustang S197 | 2005 bis 2014 |  | ja | nein | ja | ja | ja | teils |
| Mustang S550 | 2015 bis 2023 |  | ja | nein | ja | ja | ja | ja |
| Mustang S650 | ab 2024 |  | nein | nein | ja | ja | ja | teils |
| Mustang Mach-E I | ab 2020 |  | ja |  | teils | ja | ja | teils |
| F-150 VII | 1980 bis 1986 |  | nein | nein |  |  |  |  |
| F-150 VIII | 1987 bis 1991 |  | nein | nein |  |  |  |  |
| F-150 IX | 1992 bis 1996 |  | nein | nein |  |  |  |  |
| F-150 X | 1997 bis 2003 |  | nein | nein | ja |  | ja | teils |
| F-150 XI | 2004 bis 2008 |  | nein | nein | ja | ja | ja | teils |
| F-150 XII | 2009 bis 2014 |  | nein | nein | ja | ja | ja | teils |
| F-150 XIII | 2015 bis 2020 |  | nein | nein | ja | ja | ja | ja |
| F-150 XIV | ab 2021 |  | ja | nein | ja | ja | ja | teils |
| F-150 Lightning I | ab 2022 |  | ja |  | teils | ja | ja | teils |
| F-250 Super Duty I | 1999 bis 2007 |  | nein | nein | ja |  | ja | teils |
| F-250 Super Duty II | 2008 bis 2016 |  | nein | nein | ja | ja | ja | teils |
| F-250 Super Duty III | ab 2017 |  | nein | nein | ja | ja | ja | ja |
| Ranger I | 1983 bis 1992 |  | nein | nein |  |  |  |  |
| Ranger II | 1993 bis 1997 |  | nein | nein | ja |  | ja | nein |
| Ranger III | 1998 bis 2012 |  | nein | nein | ja | ja | ja | teils |
| Maverick I | ab 2022 |  | ja | nein | ja | ja | ja | teils |
| Explorer I | 1991 bis 1994 |  | nein | nein |  |  |  |  |
| Explorer II | 1995 bis 2001 |  | nein | nein | ja |  | ja | nein |
| Explorer III | 2002 bis 2005 |  | teils | nein | ja |  | ja | teils |
| Explorer IV | 2006 bis 2010 |  | nein | nein | ja | ja | ja | teils |
| Explorer V | 2011 bis 2019 |  | nein | nein | ja | ja | ja | teils |
| Explorer VI | ab 2020 |  | ja | nein | ja | ja | ja | teils |
| Expedition U43 | 1997 bis 2002 |  | nein | nein | ja |  | ja | teils |
| Expedition U222 | 2003 bis 2006 |  | nein | nein | ja |  | ja | teils |
| Expedition U324 | 2007 bis 2017 |  | nein | nein | ja | ja | ja | teils |
| Expedition U553 | ab 2018 |  | nein | nein | ja | ja | ja | teils |
| Excursion I | 2000 bis 2005 |  | teils | nein | nein |  | ja | teils |
| Escape I | 2001 bis 2007 |  | nein | nein | ja |  | ja | teils |
| Escape II | 2008 bis 2012 |  | nein | nein | ja | ja | ja | teils |
| Escape III | 2013 bis 2019 |  | nein | nein | ja | ja | ja | teils |
| Escape IV | ab 2020 |  | nein | nein | teils | ja | ja | teils |
| Bronco V | 1992 bis 1996 |  | nein | nein |  |  |  |  |
| Bronco VI | ab 2021 |  | nein | nein | ja | ja | ja | teils |
| Bronco Sport I | ab 2021 |  | ja | nein | ja | ja | ja | teils |
| Edge I | 2007 bis 2014 |  | nein | nein | ja | ja | ja | teils |
| Edge II (USA) | 2015 bis 2024 |  | nein | nein | ja | ja | ja | nein |
| Flex I | 2009 bis 2019 |  | ja | nein | ja | ja | ja | teils |
| Taurus I | 1986 bis 1991 |  | nein | nein |  |  |  |  |
| Taurus II | 1992 bis 1995 |  | nein | nein |  |  |  |  |
| Taurus III | 1996 bis 1999 |  | nein | nein | ja |  | ja | teils |
| Taurus IV | 2000 bis 2007 |  | nein | nein | ja |  | ja | teils |
| Taurus V | 2008 bis 2009 |  | nein | nein | ja | ja | ja | teils |
| Five Hundred I | 2005 bis 2007 |  | nein | nein | nein |  | ja | nein |
| Freestyle I | 2005 bis 2007 |  | nein | nein | nein |  | ja | nein |
| Contour I | 1995 bis 2000 |  | nein | nein | nein |  | ja | nein |
| Taurus VI | 2010 bis 2019 |  | nein | nein | ja | ja | ja | teils |
| Fusion I | 2006 bis 2012 |  | nein | nein | ja | ja | ja | teils |
| Fusion II | 2013 bis 2020 |  | nein | nein | ja | ja | ja | ja |
| Crown Victoria I | 1992 bis 1997 |  | nein | nein | ja |  | ja | nein |
| Crown Victoria II | 1998 bis 2012 |  | nein | nein | ja | ja | ja | teils |
| Tempo I | 1984 bis 1994 |  | teils | nein |  |  |  |  |
| Escort (USA) I | 1981 bis 1990 |  | nein | nein |  |  |  |  |
| Escort (USA) II | 1991 bis 1996 |  | nein | nein |  |  |  |  |
| Escort (USA) III | 1997 bis 2003 |  | nein | nein | nein |  | ja | teils |
| Thunderbird X | 1989 bis 1997 |  | nein | nein | nein |  | ja | nein |
| Thunderbird XI | 2002 bis 2005 |  | nein | nein | nein |  | ja | teils |
| Windstar I | 1995 bis 1998 |  | nein | nein | nein |  | ja | nein |
| Windstar II | 1999 bis 2003 |  | teils | nein | nein |  | ja | teils |
| Freestar I | 2004 bis 2007 |  | teils | nein | nein |  | ja | teils |
| E-Series IV | 1992 bis 2014 |  | nein | nein | ja | ja | ja | nein |
| GT I | 2005 bis 2006 |  | ja | nein | nein |  | ja | teils |
| GT II | 2017 bis 2022 |  | ja | nein | nein | ja | ja | teils |
| Explorer Sport Trac I | 2001 bis 2005 |  | nein | nein | nein |  | ja | nein |
| Explorer Sport Trac II | 2007 bis 2010 |  | nein | nein | ja | ja | ja | nein |
| Taurus X I | 2008 bis 2009 |  | ja | nein | ja | ja | ja | nein |
| Everest I | 2003 bis 2015 |  | nein | nein | ja | ja | ja | nein |
| Everest II | 2015 bis 2022 |  | nein | nein | ja | ja | ja | nein |
| Everest III | ab 2022 |  | nein | nein | ja | ja | ja | nein |
| Territory I | 2004 bis 2011 |  | nein | nein | ja | ja | ja | nein |
| Territory II | 2011 bis 2016 |  | nein | nein | ja | ja | ja | nein |
| Territory CX743 | ab 2018 |  | nein | nein | ja | ja | ja | nein |

</details>

<details><summary>GAC (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Aion V II | ab 2024 | nein | nein |  | ja | nein | nein | nein |

</details>

<details><summary>Geely (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Emgrand EC7 | 2009 bis 2016 |  | ja | nein | nein | nein | nein | teils |
| EX5 I | ab 2024 |  | ja |  | nein | nein | nein | teils |
| Starray EM-i I | ab 2026 |  | ja | nein | nein | nein | nein | nein |
| E2 I | ab 2026 |  | ja |  | nein | nein | nein | nein |
| Monjaro EM-i I | ab 2026 |  | ja | nein | nein | nein | nein | nein |

</details>

<details><summary>Genesis (8)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| G70 IK | ab 2017 |  | ja | nein | ja | ja | ja | teils |
| G80 DH | 2016 bis 2020 |  | nein | nein | ja | ja | ja | teils |
| G80 RG3 | ab 2020 |  | nein | nein | ja | ja | ja | teils |
| G90 HI | 2016 bis 2021 |  | nein | nein | nein | ja | ja | teils |
| G90 RS4 | ab 2021 |  | nein | nein | nein | ja | ja | teils |
| GV60 JW1 | ab 2021 |  | ja |  | teils | ja | ja | teils |
| GV70 JK1 | ab 2020 |  | ja | nein | nein | ja | ja | teils |
| GV80 JX1 | ab 2020 |  | teils | nein | ja | ja | ja | teils |

</details>

<details><summary>GMC (26)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Sierra GMT400 | 1988 bis 1998 |  | nein | nein | ja |  | ja | nein |
| Sierra GMT800 | 1999 bis 2006 |  | nein | nein | ja |  | ja | teils |
| Sierra GMT900 | 2007 bis 2013 |  | nein | nein | ja | ja | ja | teils |
| Sierra K2XX | 2014 bis 2018 |  | nein | nein | ja | ja | ja | teils |
| Sierra T1XX | ab 2019 |  | teils | nein | ja | ja | ja | teils |
| Yukon GMT400 | 1992 bis 1999 |  | nein | nein | ja |  | ja | nein |
| Yukon GMT800 | 2000 bis 2006 |  | nein | nein | ja |  | ja | teils |
| Yukon GMT900 | 2007 bis 2014 |  | nein | nein | ja | ja | ja | teils |
| Yukon K2XX | 2015 bis 2020 |  | nein | nein | ja | ja | ja | teils |
| Yukon T1XX | ab 2021 |  | nein | nein | ja | ja | ja | teils |
| Jimmy II | 1995 bis 2005 |  | teils | nein | nein |  | ja | teils |
| Envoy II | 2002 bis 2009 |  | teils | nein | nein | ja | ja | teils |
| Acadia I | 2007 bis 2016 |  | nein | nein | ja | ja | ja | teils |
| Acadia II | 2017 bis 2023 |  | nein | nein | ja | ja | ja | teils |
| Acadia III | ab 2024 |  | nein | nein | ja | ja | ja | nein |
| Terrain I | 2010 bis 2017 |  | nein | nein | ja | ja | ja | teils |
| Terrain II | 2018 bis 2024 |  | nein | nein | ja | ja | ja | teils |
| Terrain III | ab 2025 |  | nein | nein | ja | ja | ja | nein |
| Canyon I | 2004 bis 2012 |  | nein | nein | ja | ja | ja | teils |
| Canyon II | 2015 bis 2022 |  | nein | nein | ja | ja | ja | teils |
| Canyon III | ab 2023 |  | nein | nein | ja | ja | ja | nein |
| Savana I | ab 1996 |  | nein | nein | nein | ja | ja | teils |
| Hummer EV I | ab 2022 |  | nein |  | nein | ja | ja | teils |
| Sonoma II | 1994 bis 2004 |  | nein | nein | nein |  | ja | nein |
| Safari II | 1995 bis 2005 |  | nein | nein | nein |  | ja | nein |
| Suburban GMT400 | 1992 bis 1999 |  | nein | nein | nein |  | ja | nein |

</details>

<details><summary>Great Wall (9)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Haval H6 III | ab 2020 |  | teils | nein | teils | nein | nein | teils |
| Haval Jolion I | ab 2020 |  | nein | nein | teils | nein | nein | teils |
| WEY Coffee 01 I | ab 2021 |  | nein | nein | nein | nein | nein | teils |
| Tank 300 I | ab 2020 |  | nein | nein | nein | nein | nein | teils |
| Poer I | ab 2019 |  | nein | nein | nein | nein | nein | teils |
| Haval H2 I | 2014 bis 2021 |  | nein | nein | nein | nein | nein | nein |
| Haval H9 I | ab 2014 |  | nein | nein | nein | nein | nein | nein |
| Tank 500 I | ab 2021 |  | nein | nein | nein | nein | nein | nein |
| Cannon Alpha I | ab 2024 |  | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Holden (20)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Commodore VE | 2006 bis 2013 |  | nein | nein | ja | ja | ja | teils |
| Commodore VF | 2013 bis 2017 |  | ja | nein | ja | ja | ja | teils |
| Commodore ZB | 2018 bis 2020 |  | nein | nein | ja | ja | ja | teils |
| Colorado RG | 2012 bis 2020 |  | nein | nein | ja | ja | ja | teils |
| Cruze YG | 2002 bis 2006 |  | nein | nein | ja |  | ja | nein |
| Cruze JG | 2009 bis 2016 |  | nein | nein | ja | ja | ja | nein |
| Captiva CG | 2006 bis 2018 |  | nein | nein | nein | ja | ja | nein |
| Barina TK | 2005 bis 2012 |  | nein | nein | nein | ja | ja | nein |
| Barina TM | 2011 bis 2019 |  | nein | nein | nein | ja | ja | nein |
| Barina Spark MJ | 2010 bis 2016 |  | nein | nein | nein | ja | ja | nein |
| Spark MP | 2016 bis 2020 |  | nein | nein | nein | ja | ja | nein |
| Trax TJ | 2013 bis 2020 |  | nein | nein | nein | ja | ja | nein |
| Astra BL | 2017 bis 2019 |  | nein | nein | nein | ja | ja | nein |
| Malibu I | 2012 bis 2017 |  | nein | nein | nein | ja | ja | nein |
| Epica I | 2007 bis 2012 |  | nein | nein | nein | ja | ja | nein |
| Viva I | 2005 bis 2010 |  | nein | nein | nein | ja | ja | nein |
| Statesman WM | 2006 bis 2013 |  | nein | nein | nein | ja | ja | nein |
| Colorado RC | 2008 bis 2012 |  | nein | nein | ja | ja | ja | nein |
| Equinox I | 2017 bis 2021 |  | nein | nein | nein | ja | ja | nein |
| Acadia I | 2018 bis 2021 |  | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Honda (76)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Civic III | 1983 bis 1987 |  | ja | nein |  |  |  |  |
| Civic IV | 1987 bis 1991 |  | teils | nein |  |  |  |  |
| Civic V | 1991 bis 1995 |  | ja | nein |  |  |  |  |
| Civic VI | 1995 bis 2000 |  | ja | nein | ja |  | ja | nein |
| Civic VII | 2000 bis 2005 |  | teils | nein | ja |  | ja | ja |
| Civic VIII | 2005 bis 2011 |  | ja | nein | ja | ja | ja | ja |
| Civic IX | 2011 bis 2016 |  | teils | nein | ja | ja | ja | ja |
| Civic X | 2015 bis 2021 |  | ja | nein | ja | ja | ja | ja |
| Civic XI | ab 2021 |  | ja | nein | ja | ja | ja | ja |
| CRX I | 1983 bis 1987 |  | nein | nein |  |  |  |  |
| CRX II | 1987 bis 1992 |  | nein | nein |  |  |  |  |
| CRX III | 1992 bis 1998 |  | nein | nein | nein |  | ja | nein |
| Accord II | 1981 bis 1985 |  | nein | nein |  |  |  |  |
| Accord III | 1985 bis 1989 |  | ja | nein |  |  |  |  |
| Accord IV | 1989 bis 1993 |  | ja | nein |  |  |  |  |
| Accord V | 1993 bis 1998 |  | ja | nein | ja |  | ja | nein |
| Accord VI | 1997 bis 2002 |  | teils | nein | ja |  | ja | teils |
| Accord VII | 2002 bis 2008 |  | ja | nein | ja | ja | ja | teils |
| Accord VIII | 2008 bis 2015 |  | ja | nein | ja | ja | ja | teils |
| Accord IX | 2012 bis 2017 |  | ja | nein | ja | ja | ja | teils |
| Accord X | 2017 bis 2022 |  | teils | nein | ja | ja | ja | teils |
| Accord XI | ab 2022 |  | nein | nein | ja | ja | ja | teils |
| Odyssey RL1 | 1999 bis 2004 |  | nein | nein | ja |  | ja | teils |
| Odyssey RL3 | 2005 bis 2010 |  | nein | nein | ja | ja | ja | teils |
| Odyssey RL5 | 2011 bis 2017 |  | nein | nein | ja | ja | ja | teils |
| Odyssey RL6 | ab 2018 |  | nein | nein | ja | ja | ja | teils |
| Pilot I | 2003 bis 2008 |  | nein | nein | ja | ja | ja | teils |
| Pilot II | 2009 bis 2015 |  | nein | nein | ja | ja | ja | teils |
| Pilot III | 2016 bis 2022 |  | ja | nein | ja | ja | ja | teils |
| Pilot IV | ab 2023 |  | nein | nein | ja | ja | ja | teils |
| Ridgeline I | 2006 bis 2014 |  | nein | nein | ja | ja | ja | teils |
| Ridgeline II | ab 2017 |  | nein | nein | ja | ja | ja | teils |
| Element I | 2003 bis 2011 |  | teils | nein | teils | ja | ja | teils |
| Passport III | 2019 bis 2025 |  | nein | nein | ja | ja | ja | teils |
| Passport IV | ab 2026 |  | nein | nein | ja | ja | ja | nein |
| Prologue I | ab 2024 |  | ja |  | ja | ja | ja | nein |
| Clarity I | 2017 bis 2021 |  | ja | nein | ja | ja | ja | nein |
| Crosstour I | 2010 bis 2015 |  | ja | nein | ja | ja | ja | nein |
| Prelude II | 1982 bis 1987 |  | nein | nein |  |  |  |  |
| Prelude III | 1987 bis 1991 |  | nein | nein |  |  |  |  |
| Prelude IV | 1991 bis 1996 |  | nein | nein |  |  |  |  |
| Prelude V | 1996 bis 2001 |  | teils | nein | teils |  | ja | nein |
| Prelude VI | ab 2025 |  | ja | nein | ja | ja | ja | teils |
| Integra DC2 | 1993 bis 2001 |  | teils | nein | nein |  | ja | nein |
| S2000 AP1 | 1999 bis 2009 |  | ja | nein | ja | ja | ja | teils |
| NSX NA1 | 1990 bis 2005 |  | nein | nein | nein |  | ja | nein |
| NSX NC1 | 2016 bis 2022 |  | nein | nein | nein | ja | ja | teils |
| Legend KA9 | 1996 bis 2004 |  | nein | nein | nein |  | ja | nein |
| Legend KB1 | 2004 bis 2012 |  | teils | nein | nein | ja | ja | teils |
| Logo GA3 | 1996 bis 2001 |  | ja | nein | nein |  | ja | nein |
| Jazz GD | 2001 bis 2008 |  | teils | nein | ja | ja | ja | ja |
| Jazz GE | 2008 bis 2014 |  | ja | nein | ja | ja | ja | ja |
| Jazz GK | 2013 bis 2020 |  | ja | nein | ja | ja | ja | ja |
| Jazz GR | ab 2020 |  | ja | nein | ja | ja | ja | ja |
| CR-V I | 1995 bis 2001 |  | teils | nein | ja |  | ja | nein |
| CR-V II | 2001 bis 2006 |  | teils | nein | ja |  | ja | teils |
| CR-V III | 2006 bis 2012 |  | teils | nein | ja | ja | ja | ja |
| CR-V IV | 2011 bis 2017 |  | teils | nein | ja | ja | ja | ja |
| CR-V V | 2016 bis 2022 |  | ja | nein | ja | ja | ja | ja |
| CR-V VI | ab 2022 |  | ja | nein | ja | ja | ja | teils |
| HR-V I | 1998 bis 2006 |  | teils | nein | ja |  | ja | nein |
| HR-V II | 2015 bis 2022 |  | ja | nein | ja | ja | ja | teils |
| HR-V III | ab 2021 |  | ja | nein | ja | ja | ja | teils |
| ZR-V I | ab 2023 |  | ja | nein | ja | ja | ja | teils |
| Insight ZE1 | 1999 bis 2006 |  | nein | nein | ja |  | ja | teils |
| Insight ZE2 | 2009 bis 2014 |  | teils | nein | ja | ja | ja | teils |
| Stream RN | 2000 bis 2006 |  | teils | nein | nein |  | ja | nein |
| FR-V BE | 2004 bis 2009 |  | ja | nein | nein | ja | ja | teils |
| e ZC7 | 2020 bis 2024 |  | ja |  | nein | ja | ja | teils |
| e:Ny1 I | ab 2023 |  | ja |  | nein | ja | ja | teils |
| CR-Z I | 2010 bis 2016 |  | ja | nein | ja | ja | ja | nein |
| City GD | 2002 bis 2008 |  | nein | nein | ja | ja | ja | nein |
| City GM2 | 2008 bis 2013 |  | nein | nein | ja | ja | ja | nein |
| City GM6 | 2013 bis 2023 |  | nein | nein | ja | ja | ja | nein |
| City GN | ab 2019 |  | nein | nein | ja | ja | ja | nein |
| Shuttle GK8 | 2015 bis 2022 |  | nein | nein | ja | ja | ja | nein |

</details>

<details><summary>Hongqi (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| HS5 I | ab 2019 |  | nein | nein | nein | nein | nein | teils |
| H9 I | ab 2020 |  | nein | nein | nein | nein | nein | teils |
| E-HS9 I | ab 2020 |  | teils |  | nein | nein | nein | teils |
| EH7 I | ab 2024 |  | ja |  | nein | nein | nein | teils |

</details>

<details><summary>Hummer (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| H1 I | 1992 bis 2006 |  | ja | nein | nein |  | ja | nein |
| H2 I | 2003 bis 2009 |  | ja | nein | nein | ja | ja | teils |
| H3 I | 2006 bis 2010 |  | teils | nein | nein | ja | ja | teils |

</details>

<details><summary>Hyundai (81)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Pony X1 | 1975 bis 1990 |  | nein | nein |  |  |  |  |
| Excel X2 | 1985 bis 1994 |  | nein | nein |  |  |  |  |
| Accent X3 | 1994 bis 1999 |  | nein | nein | ja |  | ja | nein |
| Accent LC | 1999 bis 2005 |  | teils | nein | ja |  | ja | nein |
| Accent MC | 2005 bis 2011 |  | teils | nein | ja | ja | ja | teils |
| Getz TB | 2002 bis 2011 |  | teils | nein | nein | ja | ja | teils |
| Atos MX | 1997 bis 2008 |  | ja | nein | nein | ja | ja | nein |
| i10 PA | 2007 bis 2013 |  | nein | nein | ja | ja | ja | teils |
| i10 IA | 2013 bis 2019 |  | ja | nein | ja | ja | ja | teils |
| i10 AC3 | ab 2019 |  | ja | nein | ja | ja | ja | teils |
| i20 PB | 2008 bis 2014 |  | nein | nein | ja | ja | ja | ja |
| i20 GB | 2014 bis 2020 |  | ja | nein | ja | ja | ja | ja |
| i20 BC3 | ab 2020 |  | ja | nein | ja | ja | ja | teils |
| Bayon BC3 | ab 2021 |  | ja | nein | ja | ja | ja | teils |
| ix20 JC | 2010 bis 2019 |  | ja | nein | nein | ja | ja | teils |
| i30 FD | 2007 bis 2012 |  | ja | nein | ja | ja | ja | ja |
| i30 GD | 2012 bis 2017 |  | ja | nein | ja | ja | ja | ja |
| i30 PD | ab 2017 |  | ja | nein | ja | ja | ja | ja |
| Elantra J1 | 1990 bis 1995 |  | nein | nein |  |  |  |  |
| Elantra J2 | 1995 bis 2000 |  | teils | nein | ja |  | ja | nein |
| Elantra XD | 2000 bis 2006 |  | teils | nein | ja |  | ja | teils |
| Elantra HD | 2006 bis 2010 |  | nein | nein | ja | ja | ja | teils |
| Elantra MD | 2010 bis 2015 |  | nein | nein | ja | ja | ja | teils |
| Elantra AD | 2015 bis 2020 |  | nein | nein | ja | ja | ja | teils |
| Elantra CN7 | ab 2020 |  | nein | nein | ja | ja | ja | teils |
| Sonata Y2 | 1988 bis 1993 |  | nein | nein |  |  |  |  |
| Sonata Y3 | 1993 bis 1998 |  | nein | nein | ja |  | ja | nein |
| Sonata EF | 1998 bis 2004 |  | teils | nein | ja |  | ja | teils |
| Sonata NF | 2004 bis 2009 |  | teils | nein | ja | ja | ja | teils |
| Sonata YF | 2009 bis 2014 |  | nein | nein | ja | ja | ja | teils |
| Sonata LF | 2014 bis 2019 |  | nein | nein | ja | ja | ja | teils |
| Sonata DN8 | ab 2019 |  | nein | nein | ja | ja | ja | teils |
| XG XG | 1998 bis 2005 |  | teils | nein | nein |  | ja | teils |
| Grandeur TG | 2005 bis 2011 |  | nein | nein | teils | ja | ja | teils |
| i40 VF | 2011 bis 2019 |  | ja | nein | ja | ja | ja | teils |
| Coupé RD | 1996 bis 2002 |  | teils | nein | nein |  | ja | nein |
| Coupé GK | 2001 bis 2008 |  | ja | nein | nein | ja | ja | teils |
| Veloster FS | 2011 bis 2018 |  | ja | nein | ja | ja | ja | teils |
| Matrix FC | 2001 bis 2010 |  | ja | nein | nein | ja | ja | teils |
| Trajet FO | 2000 bis 2008 |  | ja | nein | nein | ja | ja | nein |
| H-1 A1 | 1997 bis 2007 |  | nein | nein | nein |  | ja | nein |
| H-1 TQ | 2007 bis 2021 |  | teils | nein | nein | ja | ja | teils |
| Staria US4 | ab 2021 |  | ja | nein | ja | ja | ja | teils |
| Galloper I | 1991 bis 2003 |  | teils | nein | nein |  | ja | nein |
| Terracan HP | 2001 bis 2007 |  | teils | nein | nein |  | ja | nein |
| Santa Fe SM | 2000 bis 2006 |  | teils | nein | ja |  | ja | teils |
| Santa Fe CM | 2006 bis 2012 |  | teils | nein | ja | ja | ja | teils |
| Santa Fe DM | 2012 bis 2018 |  | ja | nein | ja | ja | ja | teils |
| Santa Fe TM | 2018 bis 2023 |  | ja | nein | ja | ja | ja | teils |
| Santa Fe MX5 | ab 2023 |  | ja | nein | ja | ja | ja | teils |
| Tucson JM | 2004 bis 2010 |  | nein | nein | ja | ja | ja | ja |
| ix35 LM | 2009 bis 2015 |  | ja | nein | nein | ja | ja | ja |
| Tucson TL | 2015 bis 2020 |  | nein | nein | ja | ja | ja | ja |
| Tucson NX4 | ab 2020 |  | nein | nein | ja | ja | ja | ja |
| Kona OS | 2017 bis 2023 |  | ja | nein | ja | ja | ja | ja |
| Kona SX2 | ab 2023 |  | ja | nein | ja | ja | ja | teils |
| Ioniq AE | 2016 bis 2022 |  | ja | nein | ja | ja | ja | teils |
| Ioniq 5 NE | ab 2021 |  | ja |  | ja | ja | ja | teils |
| Ioniq 6 CE | ab 2022 |  | ja |  | ja | ja | ja | teils |
| Inster AX1 | ab 2024 |  | ja |  | nein | ja | ja | teils |
| Palisade LX2 | 2018 bis 2025 |  | teils | nein | ja | ja | ja | teils |
| Palisade II | ab 2026 |  | nein | nein | ja | ja | ja | nein |
| Santa Cruz NX4a | ab 2021 |  | teils | nein | ja | ja | ja | teils |
| Genesis Coupe BK | 2008 bis 2016 |  | nein | nein | nein | ja | ja | teils |
| Accent IV | 2012 bis 2017 |  | nein | nein | ja | ja | ja | nein |
| Accent V | 2018 bis 2022 |  | nein | nein | ja | ja | ja | nein |
| Venue I | ab 2020 |  | ja | nein | ja | ja | ja | nein |
| Genesis I | 2009 bis 2014 |  | nein | nein | ja | ja | ja | nein |
| Genesis II | 2015 bis 2016 |  | nein | nein | ja | ja | ja | nein |
| Genesis Coupe I | 2010 bis 2016 |  | nein | nein | nein | ja | ja | nein |
| Veracruz I | 2007 bis 2012 |  | teils | nein | ja | ja | ja | nein |
| Equus I | 2011 bis 2016 |  | nein | nein | nein | ja | ja | nein |
| Ioniq 9 I | ab 2025 |  | ja |  | ja | ja | ja | teils |
| Ioniq 3 I | ab 2026 |  | ja |  | nein | ja | ja | nein |
| Nexo I | ab 2018 |  | ja |  | nein | ja | ja | nein |
| HB20 I | 2012 bis 2019 |  | nein | nein | ja | ja | ja | nein |
| HB20 II | ab 2019 |  | nein | nein | ja | ja | ja | nein |
| Verna RB | 2010 bis 2019 |  | nein | nein | ja | ja | ja | nein |
| Verna HC | 2017 bis 2023 |  | nein | nein | ja | ja | ja | nein |
| Verna BN7 | ab 2023 |  | nein | nein | ja | ja | ja | nein |
| Entourage I | 2006 bis 2009 |  | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>INEOS (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Grenadier I | ab 2022 |  | ja | nein | nein | nein | nein | teils |
| Grenadier Quartermaster I | ab 2023 |  | nein | nein | nein | nein | nein | teils |

</details>

<details><summary>Infiniti (26)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Q45 G50 | 1990 bis 1996 |  | nein | nein |  |  |  |  |
| Q45 Y33 | 1997 bis 2001 |  | nein | nein | nein |  | ja | teils |
| Q45 F50 | 2002 bis 2006 |  | nein | nein | nein |  | ja | teils |
| G20 P10 | 1991 bis 1996 |  | nein | nein |  |  |  |  |
| I30 A32 | 1996 bis 1999 |  | teils | nein | nein |  | ja | teils |
| I30 A33 | 2000 bis 2001 |  | nein | nein | nein |  | ja | nein |
| I35 A33 | 2002 bis 2004 |  | nein | nein | nein |  | ja | nein |
| QX4 I | 1997 bis 2003 |  | nein | nein | nein |  | ja | nein |
| G35 V35 | 2003 bis 2007 |  | nein | nein | ja |  | ja | teils |
| G37 V36 | 2008 bis 2013 |  | teils | nein | ja | ja | ja | teils |
| M Y50 | 2003 bis 2010 |  | nein | nein | nein | ja | ja | teils |
| M Y51 | 2011 bis 2019 |  | teils | nein | nein | ja | ja | teils |
| Q50 V37 | 2014 bis 2024 |  | ja | nein | ja | ja | ja | teils |
| Q60 CV37 | 2016 bis 2022 |  | ja | nein | ja | ja | ja | teils |
| FX S50 | 2003 bis 2008 |  | nein | nein | ja | ja | ja | teils |
| FX S51 | 2009 bis 2017 |  | ja | nein | ja | ja | ja | teils |
| EX J50 | 2008 bis 2017 |  | teils | nein | nein | ja | ja | teils |
| QX50 J55 | 2018 bis 2025 |  | teils | nein | ja | ja | ja | teils |
| QX56 JA60 | 2004 bis 2010 |  | nein | nein | nein | ja | ja | teils |
| QX80 Z62 | 2011 bis 2024 |  | nein | nein | teils | ja | ja | teils |
| QX80 Z63 | ab 2025 |  | nein | nein | ja | ja | ja | teils |
| QX60 L50 | 2013 bis 2020 |  | nein | nein | ja | ja | ja | teils |
| QX60 L51 | ab 2021 |  | nein | nein | ja | ja | ja | teils |
| Q30 H15 | 2015 bis 2019 |  | ja | nein | nein | ja | ja | teils |
| QX55 I | 2022 bis 2025 |  | ja | nein | ja | ja | ja | nein |
| QX65 I | ab 2027 |  | ja | nein | nein | ja | ja | nein |

</details>

<details><summary>Isuzu (10)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Piazza JR | 1981 bis 1992 |  | teils | nein |  |  |  |  |
| Gemini JT | 1985 bis 1990 |  | ja | nein |  |  |  |  |
| Trooper UBS1 | 1981 bis 1991 |  | nein | nein |  |  |  |  |
| Trooper UBS2 | 1991 bis 2002 |  | nein | nein | nein |  | ja | nein |
| Pick-up TF | 1988 bis 2002 |  | nein | nein | nein |  | ja | nein |
| D-Max I | 2002 bis 2012 |  | nein | nein | nein | nein | ja | nein |
| D-Max II | 2012 bis 2020 |  | ja | nein | nein | nein | ja | teils |
| D-Max III | ab 2020 |  | ja | nein | nein | nein | ja | teils |
| Rodeo UE | 1998 bis 2004 |  | nein | nein | nein |  | ja | teils |
| Ascender I | 2003 bis 2008 |  | teils | nein | nein | nein | ja | teils |

</details>

<details><summary>JAC (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| E30X I | ab 2024 |  | nein |  | nein | nein | nein | nein |
| E-JS4 I | ab 2022 |  | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Jaecoo (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| J7 I | ab 2023 |  | ja | nein | nein | nein | nein | teils |
| J8 I | ab 2024 |  | ja | nein | nein | nein | nein | teils |
| J5 I | ab 2025 |  | ja | nein | nein | nein | nein | teils |

</details>

<details><summary>Jaguar (17)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| XJ XJ40 | 1986 bis 1994 |  | teils | nein |  |  |  |  |
| XJ X300 | 1994 bis 1997 |  | teils | nein | nein |  | ja | nein |
| XJ X308 | 1997 bis 2003 |  | teils | nein | nein |  | ja | nein |
| XJ X350 | 2003 bis 2009 |  | ja | nein | nein | ja | ja | nein |
| XJ X351 | 2009 bis 2019 |  | ja | nein | nein | ja | ja | nein |
| XJS I | 1975 bis 1996 |  | ja | nein |  |  |  |  |
| XK X100 | 1996 bis 2006 |  | teils | nein | nein |  | ja | nein |
| XK X150 | 2006 bis 2014 |  | teils | nein | teils | ja | ja | nein |
| S-Type I | 1999 bis 2008 |  | ja | nein | nein | ja | ja | nein |
| X-Type I | 2001 bis 2009 |  | teils | nein | nein | ja | ja | nein |
| XF X250 | 2007 bis 2015 |  | ja | nein | teils | ja | ja | nein |
| XF X260 | 2015 bis 2024 |  | ja | nein | ja | ja | ja | nein |
| XE X760 | 2015 bis 2024 |  | ja | nein | nein | ja | ja | nein |
| F-Type X152 | 2013 bis 2024 |  | ja | nein | ja | ja | ja | nein |
| F-Pace X761 | ab 2016 |  | ja | nein | teils | ja | ja | nein |
| E-Pace X540 | ab 2017 |  | ja | nein | ja | ja | ja | nein |
| I-Pace X590 | ab 2018 |  | ja |  | teils | ja | ja | nein |

</details>

<details><summary>Jeep (24)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Cherokee XJ | 1984 bis 2001 |  | ja | nein | ja |  | ja | nein |
| Wrangler YJ | 1987 bis 1995 |  | nein | nein |  |  |  |  |
| Wrangler TJ | 1996 bis 2006 |  | teils | nein | ja |  | ja | teils |
| Wrangler JK | 2007 bis 2018 |  | ja | nein | ja | ja | ja | teils |
| Wrangler JL | ab 2018 |  | ja | nein | ja | ja | ja | teils |
| Grand Cherokee ZJ | 1993 bis 1998 |  | teils | nein | ja |  | ja | nein |
| Grand Cherokee WJ | 1999 bis 2004 |  | nein | nein | ja |  | ja | teils |
| Grand Cherokee WK | 2005 bis 2010 |  | teils | nein | ja | ja | ja | teils |
| Grand Cherokee WK2 | 2011 bis 2021 |  | ja | nein | ja | ja | ja | teils |
| Grand Cherokee WL | ab 2021 |  | ja | nein | ja | ja | ja | teils |
| Cherokee KJ | 2002 bis 2007 |  | teils | nein | ja |  | ja | teils |
| Cherokee KK | 2008 bis 2012 |  | teils | nein | ja | ja | ja | teils |
| Cherokee KL | 2014 bis 2023 |  | ja | nein | ja | ja | ja | teils |
| Cherokee VI | ab 2026 |  | nein | nein | nein | ja | ja | nein |
| Commander XK | 2006 bis 2010 |  | ja | nein | nein | ja | ja | teils |
| Compass MK | 2007 bis 2016 |  | teils | nein | ja | ja | ja | teils |
| Compass MP | ab 2017 |  | ja | nein | ja | ja | ja | teils |
| Compass III | ab 2025 |  | nein | nein | ja | ja | ja | nein |
| Renegade BU | ab 2014 |  | ja | nein | ja | ja | ja | teils |
| Avenger I | ab 2023 |  | ja | nein | ja | ja | ja | teils |
| Gladiator JT | ab 2019 |  | teils | nein | ja | ja | ja | teils |
| Wagoneer WS | ab 2022 |  | teils | nein | ja | ja | ja | teils |
| Recon I | ab 2026 |  | nein |  | nein | ja | ja | nein |
| Wagoneer S I | ab 2024 |  | nein |  | nein | ja | ja | nein |

</details>

<details><summary>Kia (66)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Pride DA | 1987 bis 2000 |  | ja | nein | nein |  | ja | nein |
| Sephia FA | 1992 bis 1997 |  | teils | nein | nein |  | ja | nein |
| Shuma FB | 1997 bis 2001 |  | ja | nein | nein |  | ja | nein |
| Rio DC | 2000 bis 2005 |  | teils | nein | ja |  | ja | teils |
| Rio JB | 2005 bis 2011 |  | nein | nein | ja | ja | ja | teils |
| Rio UB | 2011 bis 2017 |  | nein | nein | ja | ja | ja | teils |
| Rio YB | 2017 bis 2023 |  | ja | nein | ja | ja | ja | teils |
| Picanto SA | 2004 bis 2011 |  | ja | nein | ja | ja | ja | teils |
| Picanto TA | 2011 bis 2017 |  | teils | nein | ja | ja | ja | ja |
| Picanto JA | ab 2017 |  | ja | nein | ja | ja | ja | ja |
| Cerato LD | 2003 bis 2008 |  | teils | nein | ja | ja | ja | teils |
| Cerato TD | 2008 bis 2013 |  | ja | nein | ja | ja | ja | teils |
| Cee'd ED | 2006 bis 2012 |  | teils | nein | nein | ja | ja | ja |
| Cee'd JD | 2012 bis 2018 |  | nein | nein | nein | ja | ja | ja |
| Ceed CD | ab 2018 |  | ja | nein | teils | ja | ja | ja |
| XCeed CD | ab 2019 |  | ja | nein | ja | ja | ja | teils |
| Carens FC | 1999 bis 2006 |  | teils | nein | ja |  | ja | nein |
| Carens UN | 2006 bis 2013 |  | teils | nein | ja | ja | ja | teils |
| Carens RP | 2013 bis 2019 |  | ja | nein | ja | ja | ja | teils |
| Venga YN | 2009 bis 2019 |  | ja | nein | nein | ja | ja | teils |
| Soul AM | 2008 bis 2014 |  | teils | nein | ja | ja | ja | teils |
| Soul PS | 2014 bis 2019 |  | ja | nein | ja | ja | ja | teils |
| Soul SK3 | ab 2019 |  | ja |  | ja | ja | ja | teils |
| Sportage NB-7 | 1993 bis 2004 |  | nein | nein | ja |  | ja | nein |
| Sportage KM | 2004 bis 2010 |  | teils | nein | ja | ja | ja | teils |
| Sportage SL | 2010 bis 2016 |  | ja | nein | ja | ja | ja | ja |
| Sportage QL | 2016 bis 2021 |  | ja | nein | ja | ja | ja | ja |
| Sportage NQ5 | ab 2021 |  | ja | nein | ja | ja | ja | ja |
| Sorento BL | 2002 bis 2009 |  | teils | nein | ja | ja | ja | teils |
| Sorento XM | 2009 bis 2014 |  | teils | nein | ja | ja | ja | teils |
| Sorento UM | 2014 bis 2020 |  | ja | nein | ja | ja | ja | teils |
| Sorento MQ4 | ab 2020 |  | ja | nein | ja | ja | ja | teils |
| Carnival UP | 1998 bis 2006 |  | teils | nein | ja |  | ja | nein |
| Carnival VQ | 2006 bis 2014 |  | teils | nein | ja | ja | ja | teils |
| Carnival YP | 2014 bis 2020 |  | nein | nein | ja | ja | ja | teils |
| Carnival KA4 | ab 2020 |  | nein | nein | ja | ja | ja | teils |
| Magentis MS | 2000 bis 2005 |  | teils | nein | nein |  | ja | teils |
| Magentis MG | 2005 bis 2010 |  | teils | nein | nein | ja | ja | teils |
| Optima TF | 2010 bis 2015 |  | nein | nein | ja | ja | ja | teils |
| Optima JF | 2015 bis 2020 |  | nein | nein | ja | ja | ja | teils |
| K5 DL3 | ab 2020 |  | teils | nein | ja | ja | ja | teils |
| Opirus GH | 2003 bis 2010 |  | ja | nein | nein | ja | ja | teils |
| Niro DE | 2016 bis 2022 |  | ja | nein | ja | ja | ja | ja |
| Niro SG2 | ab 2022 |  | ja | nein | ja | ja | ja | teils |
| Stonic YB | ab 2017 |  | ja | nein | ja | ja | ja | teils |
| Stinger CK | 2017 bis 2023 |  | ja | nein | teils | ja | ja | teils |
| EV6 CV | ab 2021 |  | ja |  | ja | ja | ja | teils |
| EV9 MV | ab 2023 |  | ja |  | ja | ja | ja | teils |
| EV3 SV1 | ab 2024 |  | ja |  | ja | ja | ja | teils |
| Telluride ON | 2019 bis 2026 |  | ja | nein | teils | ja | ja | teils |
| Telluride II | ab 2027 |  | nein | nein | ja | ja | ja | nein |
| Forte YD | 2013 bis 2018 |  | nein | nein | ja | ja | ja | teils |
| Forte BD | 2018 bis 2024 |  | nein | nein | ja | ja | ja | teils |
| Seltos I | 2021 bis 2026 |  | nein | nein | ja | ja | ja | nein |
| Seltos II | ab 2026 |  | nein | nein | ja | ja | ja | nein |
| Cadenza I | 2014 bis 2016 |  | nein | nein | ja | ja | ja | nein |
| Cadenza II | 2017 bis 2020 |  | nein | nein | ja | ja | ja | nein |
| EV4 I | ab 2025 |  | ja |  | nein | ja | ja | teils |
| EV5 I | ab 2025 |  | ja |  | nein | ja | ja | teils |
| EV2 I | ab 2026 |  | ja |  | nein | ja | ja | nein |
| K4 I | ab 2025 |  | ja | nein | ja | ja | ja | nein |
| PV5 I | ab 2025 |  | ja |  | nein | ja | ja | nein |
| Sonet QY | ab 2020 |  | nein | nein | ja | ja | ja | nein |
| Tasman TK | ab 2025 |  | nein | nein | ja | ja | ja | nein |
| Borrego I | 2008 bis 2011 |  | nein | nein | nein | ja | ja | nein |
| K900 I | 2014 bis 2018 |  | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Lada (9)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 2105 Klassik | 1980 bis 2012 |  | ja | nein | nein | nein | nein | nein |
| Niva 2121 | ab 1977 |  | ja | nein | nein | nein | nein | nein |
| Samara I | 1984 bis 2013 |  | teils | nein | nein | nein | nein | nein |
| 110 I | 1995 bis 2014 |  | nein | nein | nein | nein | nein | nein |
| Kalina I | 2004 bis 2018 |  | teils | nein | nein | nein | nein | nein |
| Priora I | 2007 bis 2018 |  | ja | nein | nein | nein | nein | nein |
| Granta I | ab 2011 |  | teils | nein | nein | nein | nein | nein |
| Vesta I | ab 2015 |  | ja | nein | nein | nein | nein | nein |
| Largus I | ab 2012 |  | ja | nein | nein | nein | nein | nein |

</details>

<details><summary>Lamborghini (9)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Countach I | 1974 bis 1990 |  | ja | nein |  |  |  |  |
| Diablo I | 1990 bis 2001 |  | ja | nein | nein |  | nein | nein |
| Murciélago I | 2001 bis 2010 |  | teils | nein | nein | nein | nein | nein |
| Gallardo I | 2003 bis 2013 |  | ja | nein | nein | nein | nein | nein |
| Aventador I | 2011 bis 2022 |  | ja | nein | nein | nein | nein | nein |
| Huracán I | 2014 bis 2024 |  | ja | nein | nein | nein | nein | nein |
| Urus I | ab 2018 |  | ja | nein | nein | nein | nein | nein |
| Revuelto I | ab 2023 |  | ja | nein | nein | nein | nein | nein |
| Temerario I | ab 2026 |  | ja | nein | nein | nein | nein | nein |

</details>

<details><summary>Lancia (19)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Delta I | 1979 bis 1994 |  | nein | nein |  |  |  |  |
| Prisma I | 1982 bis 1989 |  | ja | nein |  |  |  |  |
| Y10 I | 1985 bis 1995 |  | ja | nein |  |  |  |  |
| Thema I | 1984 bis 1994 |  | ja | nein |  |  |  |  |
| Dedra I | 1989 bis 1999 |  | teils | nein | nein |  | ja | nein |
| Delta II | 1993 bis 1999 |  | teils | nein | nein |  | ja | nein |
| Kappa I | 1994 bis 2001 |  | teils | nein | nein |  | ja | nein |
| Y I | 1995 bis 2003 |  | ja | nein | nein |  | ja | nein |
| Zeta I | 1994 bis 2002 |  | nein | nein | nein |  | ja | nein |
| Lybra I | 1999 bis 2005 |  | teils | nein | nein |  | ja | nein |
| Thesis I | 2001 bis 2009 |  | ja | nein | nein | ja | ja | nein |
| Phedra I | 2002 bis 2010 |  | teils | nein | nein | ja | ja | nein |
| Ypsilon II | 2003 bis 2011 |  | nein | nein | nein | ja | ja | nein |
| Musa I | 2004 bis 2012 |  | ja | nein | nein | ja | ja | nein |
| Delta III | 2008 bis 2014 |  | ja | nein | nein | ja | ja | nein |
| Ypsilon III | 2011 bis 2024 |  | nein | nein | nein | ja | ja | nein |
| Ypsilon IV | ab 2024 |  | nein | nein | nein | ja | ja | nein |
| Voyager I | 2011 bis 2015 |  | nein | nein | nein | ja | ja | nein |
| Thema II | 2011 bis 2014 |  | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Land Rover (21)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Range Rover Classic | 1970 bis 1996 |  | nein | nein |  |  |  |  |
| Range Rover P38A | 1994 bis 2002 |  | teils | nein | ja |  | ja | nein |
| Range Rover L322 | 2002 bis 2012 |  | ja | nein | ja | ja | ja | nein |
| Range Rover L405 | 2012 bis 2021 |  | ja | nein | ja | ja | ja | nein |
| Range Rover L460 | ab 2021 |  | ja | nein | ja | ja | ja | nein |
| Range Rover Sport L320 | 2005 bis 2013 |  | ja | nein | nein | ja | ja | nein |
| Range Rover Sport L494 | 2013 bis 2022 |  | ja | nein | nein | ja | ja | nein |
| Range Rover Sport L461 | ab 2022 |  | ja | nein | nein | ja | ja | nein |
| Range Rover Evoque L538 | 2011 bis 2018 |  | ja | nein | ja | ja | ja | nein |
| Range Rover Evoque L551 | ab 2018 |  | ja | nein | ja | ja | ja | nein |
| Range Rover Velar L560 | ab 2017 |  | ja | nein | ja | ja | ja | nein |
| Discovery I | 1989 bis 1998 |  | nein | nein | ja |  | ja | nein |
| Discovery II | 1998 bis 2004 |  | teils | nein | ja |  | ja | nein |
| Discovery 3 | 2004 bis 2009 |  | nein | nein | ja | ja | ja | nein |
| Discovery 4 | 2009 bis 2016 |  | ja | nein | ja | ja | ja | nein |
| Discovery 5 | ab 2017 |  | ja | nein | ja | ja | ja | nein |
| Discovery Sport L550 | ab 2014 |  | ja | nein | nein | ja | ja | nein |
| Freelander L314 | 1997 bis 2006 |  | teils | nein | nein |  | ja | nein |
| Freelander L359 | 2006 bis 2014 |  | nein | nein | nein | ja | ja | nein |
| Defender Classic | 1983 bis 2016 |  | nein | nein | ja | ja | ja | nein |
| Defender L663 | ab 2019 |  | ja | nein | ja | ja | ja | nein |

</details>

<details><summary>Leapmotor (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| T03 I | ab 2020 |  | ja |  | nein | nein | nein | teils |
| C10 I | ab 2023 |  | ja | nein | nein | nein | nein | teils |
| B10 I | ab 2025 |  | ja |  | nein | nein | nein | teils |
| C16 I | ab 2024 |  | nein | nein | nein | nein | nein | teils |
| B05 I | ab 2026 |  | ja |  | nein | nein | nein | nein |
| B03X I | ab 2026 |  | ja |  | nein | nein | nein | nein |

</details>

<details><summary>Lexus (43)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| LS XF10 | 1989 bis 1994 |  | nein | nein |  |  |  |  |
| LS XF20 | 1994 bis 2000 |  | nein | nein | ja |  | ja | nein |
| LS XF30 | 2000 bis 2006 |  | nein | nein | ja |  | ja | teils |
| LS XF40 | 2006 bis 2017 |  | ja | nein | ja | ja | ja | teils |
| LS XF50 | ab 2017 |  | ja | nein | ja | ja | ja | teils |
| GS S140 | 1991 bis 1997 |  | nein | nein | nein |  | ja | nein |
| GS S160 | 1997 bis 2005 |  | ja | nein | nein |  | ja | teils |
| GS S190 | 2005 bis 2011 |  | ja | nein | teils | ja | ja | teils |
| GS L10 | 2011 bis 2020 |  | ja | nein | ja | ja | ja | teils |
| IS XE10 | 1998 bis 2005 |  | teils | nein | ja |  | ja | teils |
| IS XE20 | 2005 bis 2013 |  | teils | nein | ja | ja | ja | teils |
| IS XE30 | ab 2013 |  | ja | nein | ja | ja | ja | teils |
| ES XV20 | 1996 bis 2001 |  | nein | nein | ja |  | ja | teils |
| ES XV30 | 2001 bis 2006 |  | nein | nein | ja |  | ja | teils |
| ES XV40 | 2006 bis 2012 |  | nein | nein | ja | ja | ja | teils |
| ES XV60 | 2012 bis 2018 |  | nein | nein | ja | ja | ja | teils |
| ES XZ10 | 2018 bis 2026 |  | ja | nein | ja | ja | ja | teils |
| ES VIII | ab 2026 |  | nein | nein | ja | ja | ja | nein |
| RX XU10 | 1998 bis 2003 |  | teils | nein | teils |  | ja | teils |
| RX XU30 | 2003 bis 2009 |  | ja | nein | ja | ja | ja | teils |
| RX AL10 | 2009 bis 2015 |  | ja | nein | ja | ja | ja | teils |
| RX AL20 | 2015 bis 2022 |  | ja | nein | ja | ja | ja | teils |
| RX ALA10 | ab 2022 |  | ja | nein | ja | ja | ja | teils |
| NX AZ10 | 2014 bis 2021 |  | ja | nein | ja | ja | ja | teils |
| NX AZ20 | ab 2021 |  | ja | nein | ja | ja | ja | teils |
| UX ZA10 | ab 2018 |  | ja | nein | teils | ja | ja | teils |
| CT A10 | 2011 bis 2022 |  | ja | nein | ja | ja | ja | teils |
| LC Z100 | ab 2017 |  | ja | nein | nein | ja | ja | teils |
| SC Z30 | 1991 bis 2000 |  | nein | nein | nein |  | ja | nein |
| SC Z40 | 2001 bis 2010 |  | ja | nein | nein | ja | ja | teils |
| GX J120 | 2002 bis 2009 |  | nein | nein | teils | ja | ja | teils |
| GX J150 | 2009 bis 2023 |  | nein | nein | ja | ja | ja | teils |
| GX J250 | ab 2024 |  | nein | nein | ja | ja | ja | teils |
| LX J100 | 1998 bis 2007 |  | nein | nein | nein |  | ja | teils |
| LX J200 | 2007 bis 2021 |  | nein | nein | nein | ja | ja | teils |
| LX J300 | ab 2021 |  | nein | nein | nein | ja | ja | teils |
| LBX I | ab 2023 |  | ja | nein | nein | ja | ja | teils |
| RZ I | ab 2023 |  | ja |  | ja | ja | ja | teils |
| LFA I | 2010 bis 2012 |  | ja | nein | nein | ja | ja | teils |
| RC I | 2014 bis 2025 |  | ja | nein | teils | ja | ja | nein |
| TX I | ab 2024 |  | ja | nein | nein | ja | ja | nein |
| TZ I | ab 2027 |  | ja |  | nein | ja | ja | nein |
| HS I | 2010 bis 2012 |  | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Li Auto (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| L9 I | ab 2022 |  | nein | nein | nein | nein | nein | teils |
| L8 I | ab 2022 |  | nein | nein | nein | nein | nein | teils |
| L7 I | ab 2023 |  | nein | nein | nein | nein | nein | teils |
| L6 I | ab 2024 |  | ja | nein | nein | nein | nein | teils |
| MEGA I | ab 2024 |  | ja |  | nein | nein | nein | teils |

</details>

<details><summary>Lincoln (19)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Town Car II | 1990 bis 1997 |  | nein | nein | ja |  | ja | nein |
| Town Car III | 1998 bis 2011 |  | nein | nein | ja | ja | ja | teils |
| Continental IX | 1995 bis 2002 |  | nein | nein | nein |  | ja | nein |
| Continental X | 2017 bis 2020 |  | nein | nein | ja | ja | ja | ja |
| LS I | 2000 bis 2006 |  | ja | nein | nein |  | ja | teils |
| Navigator I | 1998 bis 2002 |  | nein | nein | ja |  | ja | teils |
| Navigator II | 2003 bis 2006 |  | nein | nein | ja |  | ja | teils |
| Navigator III | 2007 bis 2017 |  | nein | nein | ja | ja | ja | teils |
| Navigator IV | ab 2018 |  | nein | nein | ja | ja | ja | teils |
| MKZ I | 2006 bis 2012 |  | nein | nein | ja | ja | ja | teils |
| MKZ II | 2013 bis 2020 |  | nein | nein | ja | ja | ja | ja |
| MKX I | 2007 bis 2015 |  | teils | nein | ja | ja | ja | teils |
| Nautilus I | 2016 bis 2023 |  | ja | nein | teils | ja | ja | ja |
| Nautilus II | ab 2024 |  | nein | nein | ja | ja | ja | nein |
| Aviator II | ab 2020 |  | ja | nein | nein | ja | ja | teils |
| Corsair I | ab 2020 |  | nein | nein | nein | ja | ja | teils |
| MKC I | 2015 bis 2019 |  | nein | nein | ja | ja | ja | nein |
| MKS I | 2009 bis 2016 |  | nein | nein | nein | ja | ja | nein |
| MKT I | 2010 bis 2019 |  | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Lotus (9)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Esprit I | 1976 bis 2004 |  | ja | nein | nein |  | nein | nein |
| Elan M100 | 1989 bis 1995 |  | teils | nein |  |  |  |  |
| Elise S1 | 1996 bis 2001 |  | ja | nein | nein |  | nein | nein |
| Elise S2 | 2001 bis 2011 |  | ja | nein | nein | nein | nein | nein |
| Elise S3 | 2010 bis 2021 |  | ja | nein | nein | nein | nein | nein |
| Evora I | 2009 bis 2021 |  | ja | nein | nein | nein | nein | nein |
| Emira I | ab 2021 |  | ja | nein | nein | nein | nein | nein |
| Eletre I | ab 2022 |  | ja |  | nein | nein | nein | nein |
| Emeya I | ab 2024 |  | ja |  | nein | nein | nein | nein |

</details>

<details><summary>Lucid (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Air I | ab 2021 |  | ja |  | nein | nein | nein | nein |
| Gravity I | ab 2024 |  | ja |  | nein | nein | nein | nein |

</details>

<details><summary>Lynk & Co (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 01 I | ab 2017 |  | ja | nein | nein | nein | nein | teils |
| 02 I | ab 2018 |  | ja | nein | nein | nein | nein | teils |
| 03 I | ab 2018 |  | teils | nein | nein | nein | nein | teils |
| 08 I | ab 2023 |  | ja | nein | nein | nein | nein | teils |

</details>

<details><summary>Mahindra (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Thar II | ab 2020 |  | teils | nein | nein | nein | nein | teils |
| XUV700 I | ab 2021 |  | teils | nein | nein | nein | nein | teils |
| Scorpio-N I | ab 2022 |  | teils | nein | nein | nein | nein | teils |
| XUV 3XO I | ab 2024 |  | nein | nein | nein | nein | nein | teils |
| BE 6 I | ab 2025 |  | ja |  | nein | nein | nein | teils |
| XEV 9e I | ab 2025 |  | nein |  | nein | nein | nein | teils |

</details>

<details><summary>Maserati (13)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Biturbo I | 1981 bis 1994 |  | teils | nein |  |  |  |  |
| Ghibli II | 1992 bis 1997 |  | ja | nein | nein |  | nein | nein |
| Quattroporte IV | 1994 bis 2001 |  | ja | nein | nein |  | nein | nein |
| 3200 GT I | 1998 bis 2002 |  | ja | nein | nein |  | nein | nein |
| Coupé I | 2001 bis 2007 |  | ja | nein | nein |  | nein | nein |
| Quattroporte V | 2003 bis 2012 |  | ja | nein | nein | nein | nein | nein |
| GranTurismo I | 2007 bis 2019 |  | ja | nein | nein | nein | nein | nein |
| Quattroporte VI | 2013 bis 2023 |  | ja | nein | nein | nein | nein | nein |
| Ghibli III | 2013 bis 2024 |  | ja | nein | teils | nein | nein | nein |
| Levante I | 2016 bis 2024 |  | ja | nein | nein | nein | nein | nein |
| MC20 I | ab 2020 |  | ja | nein | nein | nein | nein | nein |
| Grecale I | ab 2022 |  | ja | nein | nein | nein | nein | nein |
| GranTurismo II | ab 2023 |  | ja | nein | nein | nein | nein | nein |

</details>

<details><summary>Matra (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Murena I | 1980 bis 1984 |  | teils | nein |  |  |  |  |

</details>

<details><summary>Maxus (13)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Deliver 9 I | ab 2017 |  | ja | nein | nein | nein | nein | teils |
| eDeliver 3 I | ab 2020 |  | ja |  | nein | nein | nein | teils |
| eDeliver 9 I | ab 2021 |  | ja |  | nein | nein | nein | teils |
| Mifa 9 I | ab 2021 |  | nein |  | nein | nein | nein | teils |
| T60 I | ab 2017 |  | nein | nein | nein | nein | nein | teils |
| T90 EV I | ab 2022 |  | ja |  | nein | nein | nein | teils |
| Deliver 7 I | ab 2024 |  | nein | nein | nein | nein | nein | nein |
| EV80 I | 2017 bis 2020 |  | nein |  | nein | nein | nein | nein |
| V80 I | 2011 bis 2022 |  | nein | nein | nein | nein | nein | nein |
| D90 I | ab 2017 |  | nein | nein | nein | nein | nein | nein |
| Terron 9 I | ab 2025 |  | nein | nein | nein | nein | nein | nein |
| eUniq 5 I | 2020 bis 2023 |  | nein |  | nein | nein | nein | nein |
| eUniq 6 I | 2020 bis 2023 |  | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Maybach (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 57/62 W240 | 2002 bis 2012 | ja | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Mazda (64)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 323 BD | 1980 bis 1985 |  | nein | nein |  |  |  |  |
| 323 BF | 1985 bis 1989 |  | nein | nein |  |  |  |  |
| 323 BG | 1989 bis 1994 |  | nein | nein |  |  |  |  |
| 323 BA | 1994 bis 1998 |  | nein | nein | nein |  | ja | nein |
| 323 BJ | 1998 bis 2003 |  | teils | nein | nein |  | ja | nein |
| 3 BK | 2003 bis 2009 |  | nein | nein | teils | ja | ja | ja |
| 3 BL | 2009 bis 2013 |  | ja | nein | ja | ja | ja | ja |
| 3 BM | 2013 bis 2018 |  | ja | nein | ja | ja | ja | ja |
| 3 BP | ab 2019 |  | ja | nein | ja | ja | ja | ja |
| 626 GC | 1982 bis 1987 |  | nein | nein |  |  |  |  |
| 626 GD | 1987 bis 1992 |  | nein | nein |  |  |  |  |
| 626 GE | 1991 bis 1997 |  | nein | nein | nein |  | ja | nein |
| 626 GF | 1997 bis 2002 |  | teils | nein | nein |  | ja | nein |
| 6 GG | 2002 bis 2008 |  | teils | nein | teils | ja | ja | teils |
| 6 GH | 2007 bis 2013 |  | teils | nein | ja | ja | ja | teils |
| 6 GJ | 2012 bis 2024 |  | ja | nein | ja | ja | ja | teils |
| 6e I | ab 2025 |  | ja |  | nein | ja | ja | teils |
| 121 DB | 1991 bis 1996 |  | nein | nein |  |  |  |  |
| 121 DW | 1996 bis 2003 |  | teils | nein | nein |  | ja | nein |
| Demio DW | 1998 bis 2003 |  | ja | nein | nein |  | ja | nein |
| 2 DY | 2003 bis 2007 |  | nein | nein | ja |  | ja | teils |
| 2 DE | 2007 bis 2014 |  | ja | nein | ja | ja | ja | teils |
| 2 DJ | ab 2014 |  | ja | nein | ja | ja | ja | teils |
| 2 Hybrid XP210 | ab 2022 |  | ja | nein | nein | ja | ja | teils |
| MX-5 NA | 1989 bis 1998 |  | nein | nein | ja |  | ja | nein |
| MX-5 NB | 1998 bis 2005 |  | ja | nein | ja |  | ja | nein |
| MX-5 NC | 2005 bis 2015 |  | ja | nein | ja | ja | ja | teils |
| MX-5 ND | ab 2015 |  | ja | nein | ja | ja | ja | teils |
| RX-7 SA22C | 1978 bis 1985 |  | nein | nein |  |  |  |  |
| RX-7 FC | 1985 bis 1992 |  | nein | nein |  |  |  |  |
| RX-7 FD | 1992 bis 2002 |  | nein | nein | nein |  | ja | nein |
| RX-8 SE3P | 2003 bis 2012 |  | ja | nein | nein | ja | ja | teils |
| MX-3 EC | 1991 bis 1998 |  | ja | nein | nein |  | ja | nein |
| MX-6 GE | 1991 bis 1997 |  | teils | nein | nein |  | ja | nein |
| Xedos 6 CA | 1992 bis 1999 |  | teils | nein | nein |  | ja | nein |
| Xedos 9 TA | 1993 bis 2002 |  | ja | nein | nein |  | ja | nein |
| Premacy CP | 1999 bis 2005 |  | teils | nein | nein |  | ja | nein |
| 5 CR | 2005 bis 2010 |  | nein | nein | ja | ja | ja | teils |
| 5 CW | 2010 bis 2015 |  | ja | nein | ja | ja | ja | teils |
| CX-7 ER | 2006 bis 2012 |  | ja | nein | teils | ja | ja | teils |
| CX-5 KE | 2012 bis 2017 |  | ja | nein | teils | ja | ja | ja |
| CX-5 KF | 2017 bis 2026 |  | ja | nein | ja | ja | ja | ja |
| CX-5 III | ab 2026 |  | nein | nein | ja | ja | ja | nein |
| CX-3 DK | 2015 bis 2022 |  | ja | nein | ja | ja | ja | teils |
| CX-30 DM | ab 2019 |  | ja | nein | teils | ja | ja | teils |
| CX-60 KH | ab 2022 |  | ja | nein | ja | ja | ja | teils |
| CX-80 KL | ab 2024 |  | ja | nein | nein | ja | ja | teils |
| MX-30 DR | ab 2020 |  | ja | nein | ja | ja | ja | teils |
| BT-50 UN | 2006 bis 2011 |  | nein | nein | ja | ja | ja | nein |
| BT-50 UP | 2011 bis 2020 |  | nein | nein | ja | ja | ja | nein |
| BT-50 TF | ab 2020 |  | nein | nein | ja | ja | ja | nein |
| B-Serie UF | 1985 bis 1998 |  | nein | nein |  |  |  |  |
| CX-6e I | ab 2026 |  | ja |  | nein | ja | ja | nein |
| Tribute I | 2000 bis 2006 |  | teils | nein | ja |  | ja | teils |
| Tribute II | 2007 bis 2011 |  | nein | nein | ja | ja | ja | teils |
| CX-9 TB | 2006 bis 2015 |  | nein | nein | ja | ja | ja | teils |
| CX-9 TC | 2016 bis 2023 |  | nein | nein | ja | ja | ja | teils |
| CX-50 I | ab 2022 |  | ja | nein | teils | ja | ja | teils |
| CX-90 I | ab 2023 |  | nein | nein | ja | ja | ja | teils |
| Protegé BJ | 1999 bis 2003 |  | nein | nein | nein |  | ja | teils |
| Millenia TA | 1995 bis 2002 |  | ja | nein | nein |  | ja | teils |
| CX-70 I | ab 2025 |  | nein | nein | ja | ja | ja | nein |
| B-Serie UN | 1998 bis 2006 |  | nein | nein | ja |  | ja | nein |
| B-Serie USA | 1994 bis 2010 |  | nein | nein | ja | ja | ja | nein |

</details>

<details><summary>McLaren (9)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| F1 I | 1992 bis 1998 |  | ja | nein | nein |  | nein | nein |
| MP4-12C I | 2011 bis 2014 |  | ja | nein | nein | nein | nein | nein |
| P1 I | 2013 bis 2015 |  | ja | nein | nein | nein | nein | nein |
| 650S I | 2014 bis 2017 |  | ja | nein | nein | nein | nein | nein |
| 570S I | 2015 bis 2021 |  | ja | nein | nein | nein | nein | nein |
| 720S I | 2017 bis 2023 |  | teils | nein | nein | nein | nein | nein |
| GT I | ab 2019 |  | teils | nein | nein | nein | nein | nein |
| Artura I | ab 2021 |  | teils | nein | nein | nein | nein | nein |
| 750S I | ab 2023 |  | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Mercedes-Benz (86)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| W123 W123 | 1976 bis 1986 | ja | ja | nein |  |  |  |  |
| S-Klasse W126 | 1979 bis 1991 | ja | nein | nein |  |  |  |  |
| 190 W201 | 1982 bis 1993 | ja | teils | nein |  |  |  |  |
| E-Klasse W124 | 1984 bis 1997 | ja | teils | nein |  |  |  |  |
| SL R107 | 1971 bis 1989 | ja | teils | nein |  |  |  |  |
| SL R129 | 1989 bis 2001 | ja | ja | nein |  |  |  |  |
| G-Klasse W460 | 1979 bis 1991 | ja | nein | nein |  |  |  |  |
| G-Klasse W463 | 1990 bis 2018 | ja | ja | nein | ja | ja | ja | nein |
| G-Klasse W463 (2018) | ab 2018 | ja | ja | nein | ja | ja | ja | teils |
| C-Klasse W202 | 1993 bis 2000 | ja | teils | nein |  |  |  |  |
| C-Klasse W203 | 2000 bis 2007 | ja | ja | ja | ja |  | ja | ja |
| C-Klasse W204 | 2007 bis 2014 | ja | ja | ja | ja | ja | ja | ja |
| C-Klasse W205 | 2014 bis 2021 | ja | ja | ja | ja | ja | ja | ja |
| C-Klasse W206 | ab 2021 | ja | ja | nein | ja | ja | ja | ja |
| E-Klasse W210 | 1995 bis 2003 | ja | teils | nein | ja |  | ja | nein |
| E-Klasse W211 | 2002 bis 2009 | ja | teils | nein | ja | ja | ja | ja |
| E-Klasse W212 | 2009 bis 2016 | ja | ja | ja | ja | ja | ja | ja |
| E-Klasse W213 | 2016 bis 2023 | ja | ja | nein | ja | ja | ja | ja |
| E-Klasse W214 | ab 2023 | ja | ja | nein | teils | ja | ja | teils |
| S-Klasse W140 | 1991 bis 1998 | ja | teils | nein |  |  |  |  |
| S-Klasse W220 | 1998 bis 2005 | ja | teils | nein | ja |  | ja | nein |
| S-Klasse W221 | 2005 bis 2013 | ja | teils | nein | ja | ja | ja | teils |
| S-Klasse W222 | 2013 bis 2020 | ja | ja | nein | ja | ja | ja | teils |
| S-Klasse W223 | ab 2020 | ja | ja | nein | ja | ja | ja | teils |
| CL C215 | 1999 bis 2006 | ja | ja | nein | nein |  | ja | nein |
| CL C216 | 2006 bis 2014 | ja | ja | nein | teils | ja | ja | teils |
| CLK C208 | 1997 bis 2003 | ja | teils | nein | ja |  | ja | nein |
| CLK C209 | 2002 bis 2010 | ja | teils | nein | ja | ja | ja | teils |
| CLS C219 | 2004 bis 2010 | ja | ja | nein | nein | ja | ja | teils |
| CLS C218 | 2011 bis 2018 | ja | ja | nein | nein | ja | ja | teils |
| CLS C257 | 2018 bis 2023 | ja | ja | nein | nein | ja | ja | teils |
| A-Klasse W168 | 1997 bis 2004 | ja | teils | nein | ja |  | ja | nein |
| A-Klasse W169 | 2004 bis 2012 | ja | ja | nein | ja | ja | ja | ja |
| A-Klasse W176 | 2012 bis 2018 | ja | teils | ja | ja | ja | ja | ja |
| A-Klasse W177 | ab 2018 | ja | ja | nein | ja | ja | ja | ja |
| B-Klasse W245 | 2005 bis 2011 | ja | ja | nein | ja | ja | ja | ja |
| B-Klasse W246 | 2011 bis 2018 | ja | ja | nein | ja | ja | ja | ja |
| B-Klasse W247 | ab 2018 | ja | ja | nein | ja | ja | ja | ja |
| CLA C117 | 2013 bis 2019 | ja | ja | nein | ja | ja | ja | teils |
| CLA C118 | ab 2019 | ja | ja | nein | ja | ja | ja | teils |
| CLA C178 | ab 2025 | nein | nein | nein | ja | ja | ja | teils |
| GLA X156 | 2013 bis 2020 | ja | ja | nein | teils | ja | ja | teils |
| GLA H247 | ab 2020 | ja | ja | nein | ja | ja | ja | teils |
| GLB X247 | 2019 bis 2026 | ja | ja | nein | ja | ja | ja | teils |
| GLB II | ab 2026 | nein | nein | nein | ja | ja | ja | nein |
| M-Klasse W163 | 1997 bis 2005 | ja | teils | nein | ja |  | ja | nein |
| M-Klasse W164 | 2005 bis 2011 | ja | ja | nein | ja | ja | ja | teils |
| M-Klasse W166 | 2011 bis 2019 | ja | ja | nein | teils | ja | ja | teils |
| GLE V167 | ab 2019 | ja | ja | nein | ja | ja | ja | teils |
| GLE C292 | 2015 bis 2019 | ja | nein | nein | teils | ja | ja | teils |
| GL X164 | 2006 bis 2012 | ja | teils | nein | nein | ja | ja | teils |
| GL X166 | 2012 bis 2019 | ja | teils | nein | nein | ja | ja | teils |
| GLS X167 | ab 2019 | ja | ja | nein | nein | ja | ja | teils |
| GLK X204 | 2008 bis 2015 | ja | ja | nein | ja | ja | ja | teils |
| GLC X253 | 2015 bis 2022 | ja | ja | nein | ja | ja | ja | teils |
| GLC X254 | ab 2022 | ja | ja | nein | ja | ja | ja | teils |
| SLK R170 | 1996 bis 2004 | ja | ja | nein | ja |  | ja | nein |
| SLK R171 | 2004 bis 2011 | ja | teils | nein | ja | ja | ja | teils |
| SLK R172 | 2011 bis 2020 | ja | ja | nein | ja | ja | ja | teils |
| SL R230 | 2001 bis 2012 | ja | ja | nein | teils | ja | ja | nein |
| SL R231 | 2012 bis 2020 | ja | teils | nein | ja | ja | ja | teils |
| SL R232 | ab 2021 | ja | teils | nein | ja | ja | ja | teils |
| SLR C199 | 2003 bis 2009 | ja | ja | nein | nein | ja | ja | nein |
| SLS AMG C197 | 2010 bis 2014 | ja | ja | nein | nein | ja | ja | teils |
| AMG GT C190 | 2014 bis 2021 | ja | ja | nein | nein | ja | ja | teils |
| AMG GT X290 | ab 2018 | ja | nein | nein | nein | ja | ja | teils |
| AMG GT C192 | ab 2023 | ja | ja | nein | nein | ja | ja | teils |
| R-Klasse W251 | 2005 bis 2013 | ja | teils | nein | nein | ja | ja | teils |
| Vaneo W414 | 2002 bis 2005 | ja | ja | nein | nein |  | ja | nein |
| Vito W638 | 1996 bis 2003 | ja | ja | nein | teils |  | ja | nein |
| Vito W639 | 2003 bis 2014 | ja | teils | nein | ja | ja | ja | ja |
| V-Klasse W447 | ab 2014 | ja | teils | nein | teils | ja | ja | teils |
| Sprinter W901 | 1995 bis 2006 | ja | nein | nein | nein |  | ja | nein |
| Sprinter W906 | 2006 bis 2018 | ja | ja | nein | nein | ja | ja | ja |
| Sprinter W907 | ab 2018 | ja | ja | nein | nein | ja | ja | ja |
| Citan W415 | 2012 bis 2021 | ja | ja | nein | nein | ja | ja | teils |
| Citan W420 | ab 2021 | ja | ja | nein | nein | ja | ja | teils |
| X-Klasse 470 | 2017 bis 2020 | ja | ja | nein | nein | ja | ja | teils |
| EQC N293 | 2019 bis 2024 | ja | ja |  | nein | ja | ja | teils |
| EQA H243 | ab 2021 | ja | ja |  | ja | ja | ja | teils |
| EQB X243 | ab 2021 | ja | ja |  | teils | ja | ja | teils |
| EQE V295 | ab 2022 | ja | ja |  | nein | ja | ja | teils |
| EQS V297 | ab 2021 | ja | ja |  | nein | ja | ja | teils |
| CLE C236 | ab 2023 | nein | ja | nein | nein | ja | ja | nein |
| C-Klasse Electric I | ab 2026 | nein | nein |  | nein | ja | ja | nein |
| GLC Electric I | ab 2026 | nein | nein |  | nein | ja | ja | nein |

</details>

<details><summary>Mercury (12)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Grand Marquis III | 1992 bis 1997 |  | nein | nein | nein |  | ja | nein |
| Grand Marquis IV | 1998 bis 2011 |  | nein | nein | nein | ja | ja | teils |
| Sable III | 1996 bis 1999 |  | nein | nein | nein |  | ja | teils |
| Sable IV | 2000 bis 2005 |  | nein | nein | nein |  | ja | teils |
| Mountaineer I | 1997 bis 2001 |  | nein | nein | nein |  | ja | teils |
| Mountaineer II | 2002 bis 2010 |  | nein | nein | nein | ja | ja | teils |
| Montego I | 2005 bis 2007 |  | nein | nein | nein |  | ja | nein |
| Monterey I | 2004 bis 2007 |  | nein | nein | nein |  | ja | nein |
| Milan I | 2006 bis 2011 |  | teils | nein | nein | ja | ja | teils |
| Mariner I | 2005 bis 2011 |  | nein | nein | nein | ja | ja | teils |
| Villager I | 1993 bis 2002 |  | teils | nein | nein |  | ja | nein |
| Cougar VIII | 1999 bis 2002 |  | nein | nein | nein |  | ja | teils |

</details>

<details><summary>MG (30)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| MGF I | 1995 bis 2002 |  | teils | nein | nein |  | nein | nein |
| TF I | 2002 bis 2011 |  | teils | nein | nein | ja | nein | nein |
| ZR I | 2001 bis 2005 |  | ja | nein | nein |  | nein | nein |
| ZS I | 2001 bis 2005 |  | teils | nein | nein |  | nein | nein |
| ZT I | 2001 bis 2005 |  | ja | nein | nein |  | nein | nein |
| MG3 I | 2013 bis 2024 |  | nein | nein | ja | ja | nein | nein |
| MG3 II | ab 2024 |  | ja | nein | ja | ja | nein | nein |
| ZS II | 2017 bis 2024 |  | ja | nein | ja | ja | nein | nein |
| ZS III | ab 2024 |  | ja | nein | ja | ja | nein | nein |
| HS I | 2018 bis 2024 |  | ja | nein | ja | ja | nein | nein |
| HS II | ab 2024 |  | ja | nein | ja | ja | nein | nein |
| MG5 I | ab 2020 |  | ja |  | ja | ja | nein | nein |
| MG4 I | ab 2022 |  | ja |  | ja | ja | nein | nein |
| Marvel R I | 2021 bis 2024 |  | ja |  | nein | ja | nein | nein |
| Cyberster I | ab 2024 |  | ja |  | nein | ja | nein | nein |
| S5 I | ab 2025 |  | ja |  | nein | ja | nein | teils |
| MG4 EV Urban I | ab 2026 |  | ja |  | nein | ja | nein | nein |
| S6 I | ab 2026 |  | ja |  | nein | ja | nein | nein |
| S9 I | ab 2026 |  | ja | nein | nein | ja | nein | nein |
| GT I | 2015 bis 2019 |  | nein | nein | ja | ja | nein | nein |
| GT II | ab 2020 |  | nein | nein | ja | ja | nein | nein |
| MG7 I | 2007 bis 2013 |  | nein | nein | ja | ja | nein | nein |
| MG7 II | ab 2023 |  | nein | nein | ja | ja | nein | nein |
| One I | ab 2021 |  | nein | nein | ja | ja | nein | nein |
| RX9 I | ab 2023 |  | nein | nein | ja | ja | nein | nein |
| GS I | 2015 bis 2019 |  | nein | nein | nein | ja | nein | nein |
| QS I | ab 2025 |  | nein | nein | nein | ja | nein | nein |
| MG6 I | 2010 bis 2017 |  | nein | nein | nein | ja | nein | nein |
| IM6 I | ab 2025 |  | nein |  | nein | ja | nein | nein |
| U9 I | ab 2025 |  | nein | nein | nein | ja | nein | nein |

</details>

<details><summary>Mini (11)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Mini Classic | 1959 bis 2000 |  | nein | nein |  |  |  |  |
| Mini R50 | 2001 bis 2006 |  | teils | nein | ja |  | nein | nein |
| Mini R56 | 2006 bis 2014 |  | nein | nein | ja | ja | ja | ja |
| Mini F56 | 2014 bis 2024 |  | teils | nein | ja | ja | ja | ja |
| Clubman F54 | 2015 bis 2024 |  | teils | nein | ja | ja | ja | teils |
| Countryman R60 | 2010 bis 2016 |  | ja | nein | ja | ja | ja | teils |
| Countryman F60 | 2017 bis 2024 |  | ja | nein | ja | ja | ja | teils |
| Countryman U25 | ab 2023 |  | ja | nein | ja | ja | ja | teils |
| Cooper J01 | ab 2024 |  | nein |  | ja | ja | ja | teils |
| Cooper F66 | ab 2024 |  | nein | nein | ja | ja | ja | teils |
| Aceman J05 | ab 2024 |  | ja |  | nein | ja | ja | teils |

</details>

<details><summary>Mitsubishi (58)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Starion I | 1982 bis 1989 |  | teils | nein |  |  |  |  |
| Colt C10 | 1984 bis 1988 |  | nein | nein |  |  |  |  |
| Colt C50 | 1988 bis 1992 |  | nein | nein |  |  |  |  |
| Colt CA0 | 1992 bis 1996 |  | nein | nein |  |  |  |  |
| Colt CJ0 | 1996 bis 2003 |  | teils | nein | teils |  | ja | nein |
| Colt Z30 | 2004 bis 2012 |  | ja | nein | ja | ja | ja | teils |
| Colt VII | ab 2023 |  | ja | nein | ja | ja | ja | teils |
| Lancer CS | 2003 bis 2008 |  | nein | nein | ja | ja | ja | teils |
| Lancer CY | 2007 bis 2017 |  | ja | nein | ja | ja | ja | teils |
| Lancer Evolution I-III | 1992 bis 1996 |  | nein | nein |  |  |  |  |
| Lancer Evolution IV-VI | 1996 bis 2001 |  | nein | nein | nein |  | ja | nein |
| Lancer Evolution VII-IX | 2001 bis 2007 |  | teils | nein | nein |  | ja | nein |
| Lancer Evolution X | 2007 bis 2016 |  | ja | nein | nein | ja | ja | teils |
| Galant E30 | 1987 bis 1992 |  | nein | nein |  |  |  |  |
| Galant E50 | 1992 bis 1996 |  | nein | nein |  |  |  |  |
| Galant EA0 | 1996 bis 2003 |  | ja | nein | nein |  | ja | nein |
| Carisma DA0 | 1995 bis 2004 |  | ja | nein | nein |  | ja | nein |
| Space Star DG0 | 1998 bis 2005 |  | teils | nein | nein |  | ja | nein |
| Space Star A00 | ab 2012 |  | ja | nein | nein | ja | ja | teils |
| Space Wagon N30 | 1991 bis 1998 |  | nein | nein | nein |  | ja | nein |
| Space Wagon N80 | 1998 bis 2004 |  | teils | nein | nein |  | ja | nein |
| Space Runner N60 | 1999 bis 2002 |  | teils | nein | nein |  | ja | nein |
| Grandis NA0 | 2003 bis 2011 |  | ja | nein | nein | ja | ja | teils |
| Grandis II | ab 2025 |  | ja | nein | nein | ja | ja | nein |
| Sigma F16 | 1990 bis 1996 |  | ja | nein |  |  |  |  |
| 3000GT Z16 | 1990 bis 2000 |  | ja | nein | nein |  | ja | nein |
| Pajero L040 | 1982 bis 1991 |  | nein | nein |  |  |  |  |
| Pajero V20 | 1991 bis 1999 |  | nein | nein | nein |  | ja | nein |
| Pajero V60 | 1999 bis 2006 |  | nein | nein | nein |  | ja | nein |
| Pajero V80 | 2006 bis 2021 |  | ja | nein | nein | ja | ja | teils |
| Pajero Pinin H60 | 1998 bis 2007 |  | teils | nein | nein |  | ja | nein |
| L200 K74 | 1996 bis 2006 |  | nein | nein | ja |  | ja | nein |
| L200 KB | 2005 bis 2015 |  | teils | nein | ja | ja | ja | teils |
| L200 KL | ab 2015 |  | ja | nein | ja | ja | ja | teils |
| Outlander CU | 2001 bis 2006 |  | teils | nein | ja |  | ja | teils |
| Outlander CW | 2006 bis 2012 |  | teils | nein | ja | ja | ja | teils |
| Outlander GF | 2012 bis 2021 |  | ja | nein | ja | ja | ja | teils |
| Outlander GN | ab 2021 |  | ja | nein | ja | ja | ja | teils |
| ASX GA | 2010 bis 2022 |  | ja | nein | ja | ja | ja | teils |
| ASX II | ab 2023 |  | ja | nein | ja | ja | ja | teils |
| Eclipse Cross GK | ab 2017 |  | ja | nein | teils | ja | ja | teils |
| Eclipse Cross II | ab 2025 |  | nein |  | ja | ja | ja | nein |
| i-MiEV HA | 2009 bis 2021 |  | ja |  | nein | ja | ja | teils |
| Eclipse D20 | 1989 bis 1994 |  | nein | nein |  |  |  |  |
| Eclipse D30 | 1995 bis 1999 |  | nein | nein | nein |  | ja | nein |
| Eclipse D50 | 2000 bis 2005 |  | nein | nein | nein |  | ja | teils |
| Eclipse DK | 2006 bis 2012 |  | nein | nein | nein | ja | ja | teils |
| Galant DJ | 2004 bis 2012 |  | nein | nein | nein | ja | ja | teils |
| Endeavor I | 2004 bis 2011 |  | teils | nein | nein | ja | ja | teils |
| Eclipse Sportback I | ab 2027 |  | nein |  | nein | ja | ja | nein |
| Montero Sport I | 1997 bis 2004 |  | nein | nein | nein |  | ja | nein |
| L200 LC | ab 2023 |  | nein | nein | ja | ja | ja | nein |
| Pajero Sport II | 2008 bis 2015 |  | nein | nein | nein | ja | ja | nein |
| Pajero Sport III | ab 2015 |  | nein | nein | nein | ja | ja | nein |
| L300 P0 | 1986 bis 2015 |  | nein | nein | nein | ja | ja | nein |
| Express I | 2020 bis 2022 |  | nein | nein | nein | ja | ja | nein |
| Raider I | 2006 bis 2009 |  | nein | nein | nein | ja | ja | nein |
| Diamante II | 1997 bis 2004 |  | nein | nein | nein |  | ja | nein |

</details>

<details><summary>NIO (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| ES8 I | 2018 bis 2022 |  | nein |  | nein | nein | nein | teils |
| ES8 II | ab 2023 |  | nein |  | nein | nein | nein | teils |
| ES6 I | ab 2019 |  | ja |  | nein | nein | nein | teils |
| ES7 I | ab 2022 |  | ja |  | nein | nein | nein | teils |
| ET7 I | ab 2022 |  | ja |  | nein | nein | nein | teils |
| ET5 I | ab 2022 |  | ja |  | nein | nein | nein | teils |
| Firefly I | ab 2025 |  | ja |  | nein | nein | nein | nein |

</details>

<details><summary>Nissan (109)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Cherry N12 | 1982 bis 1986 |  | nein | nein |  |  |  |  |
| Sunny B11 | 1981 bis 1986 |  | nein | nein |  |  |  |  |
| Sunny N13 | 1986 bis 1991 |  | nein | nein |  |  |  |  |
| Sunny N14 | 1990 bis 1995 |  | nein | nein |  |  |  |  |
| Bluebird T12 | 1985 bis 1990 |  | nein | nein |  |  |  |  |
| Micra K10 | 1982 bis 1992 |  | teils | nein |  |  |  |  |
| Micra K11 | 1992 bis 2003 |  | teils | nein | ja |  | ja | nein |
| Micra K12 | 2002 bis 2010 |  | ja | nein | ja | ja | ja | ja |
| Micra K13 | 2010 bis 2017 |  | ja | nein | ja | ja | ja | ja |
| Micra K14 | 2016 bis 2023 |  | ja | nein | ja | ja | ja | ja |
| Micra K15 | ab 2025 |  | ja |  | nein | ja | ja | teils |
| Almera N15 | 1995 bis 2000 |  | teils | nein | nein |  | ja | nein |
| Almera N16 | 2000 bis 2006 |  | teils | nein | nein |  | ja | teils |
| Almera Tino V10 | 2000 bis 2006 |  | ja | nein | nein |  | ja | teils |
| Primera P10 | 1990 bis 1996 |  | teils | nein |  |  |  |  |
| Primera P11 | 1996 bis 2002 |  | teils | nein | nein |  | ja | nein |
| Primera P12 | 2002 bis 2008 |  | ja | nein | nein | ja | ja | teils |
| Tiida C11 | 2004 bis 2012 |  | ja | nein | nein | ja | ja | teils |
| Pulsar C13 | 2014 bis 2018 |  | ja | nein | ja | ja | ja | teils |
| Pulsar C12 | 2012 bis 2017 |  | nein | nein | ja | ja | ja | nein |
| 200SX S13 | 1988 bis 1994 |  | nein | nein |  |  |  |  |
| 200SX S14 | 1993 bis 2000 |  | nein | nein | nein |  | ja | nein |
| 100NX B13 | 1990 bis 1996 |  | nein | nein |  |  |  |  |
| Note E11 | 2005 bis 2013 |  | ja | nein | nein | ja | ja | teils |
| Note E12 | 2013 bis 2020 |  | ja | nein | nein | ja | ja | teils |
| Cube Z12 | 2009 bis 2014 |  | ja | nein | nein | ja | ja | teils |
| Pixo UA0 | 2009 bis 2013 |  | ja | nein | nein | ja | ja | teils |
| Juke F15 | 2010 bis 2019 |  | ja | nein | teils | ja | ja | ja |
| Juke F16 | ab 2019 |  | ja | nein | ja | ja | ja | ja |
| Qashqai J10 | 2006 bis 2013 |  | ja | nein | teils | ja | ja | ja |
| Qashqai J11 | 2013 bis 2021 |  | ja | nein | ja | ja | ja | ja |
| Qashqai J12 | ab 2021 |  | ja | nein | ja | ja | ja | ja |
| X-Trail T30 | 2001 bis 2007 |  | nein | nein | ja |  | ja | teils |
| X-Trail T31 | 2007 bis 2013 |  | nein | nein | ja | ja | ja | teils |
| X-Trail T32 | 2013 bis 2022 |  | nein | nein | ja | ja | ja | teils |
| X-Trail T33 | ab 2021 |  | nein | nein | ja | ja | ja | teils |
| Terrano WD21 | 1986 bis 1995 |  | nein | nein |  |  |  |  |
| Terrano R20 | 1993 bis 2006 |  | nein | nein | nein |  | ja | nein |
| Patrol Y60 | 1987 bis 1997 |  | nein | nein | ja |  | ja | nein |
| Patrol Y61 | 1997 bis 2010 |  | nein | nein | ja | ja | ja | nein |
| Patrol Y62 | 2010 bis 2024 |  | nein | nein | ja | ja | ja | teils |
| Navara D21 | 1985 bis 1997 |  | nein | nein |  |  |  |  |
| Navara D22 | 1997 bis 2005 |  | nein | nein | ja |  | ja | nein |
| Navara D40 | 2005 bis 2015 |  | nein | nein | ja | ja | ja | teils |
| Navara D23 | ab 2014 |  | ja | nein | ja | ja | ja | teils |
| Murano Z50 | 2002 bis 2008 |  | teils | nein | teils | ja | ja | teils |
| Murano Z51 | 2008 bis 2014 |  | teils | nein | ja | ja | ja | teils |
| Murano Z52 | 2014 bis 2024 |  | nein | nein | ja | ja | ja | teils |
| 300ZX Z31 | 1983 bis 1989 |  | nein | nein |  |  |  |  |
| 300ZX Z32 | 1989 bis 2000 |  | nein | nein | nein |  | ja | nein |
| 350Z Z33 | 2002 bis 2009 |  | ja | nein | teils | ja | ja | teils |
| 370Z Z34 | 2009 bis 2020 |  | ja | nein | ja | ja | ja | teils |
| Z RZ34 | ab 2022 |  | ja | nein | teils | ja | ja | teils |
| GT-R R35 | 2007 bis 2025 |  | ja | nein | nein | ja | ja | teils |
| Leaf ZE0 | 2010 bis 2017 |  | nein |  | ja | ja | ja | teils |
| Leaf ZE1 | 2017 bis 2025 |  | ja |  | ja | ja | ja | teils |
| Leaf ZE2 | ab 2025 |  | nein |  | ja | ja | ja | teils |
| Ariya FE0 | ab 2022 |  | ja |  | ja | ja | ja | teils |
| Serena C23 | 1991 bis 2001 |  | nein | nein | nein |  | ja | nein |
| Primastar I | 2002 bis 2016 |  | teils | nein | nein | ja | ja | nein |
| Primastar II | 2022 bis 2024 |  | ja | nein | nein | ja | ja | nein |
| Interstar I | 2002 bis 2010 |  | nein | nein | nein | ja | ja | nein |
| Interstar II | 2022 bis 2024 |  | ja | nein | nein | ja | ja | nein |
| Interstar III | ab 2025 |  | ja |  | nein | ja | ja | nein |
| NV200 M20 | ab 2009 |  | ja | nein | teils | ja | ja | teils |
| Townstar I | ab 2021 |  | ja | nein | nein | ja | ja | teils |
| NV300 I | 2016 bis 2021 |  | ja | nein | nein | ja | ja | nein |
| NV400 I | 2012 bis 2021 |  | ja | nein | nein | ja | ja | nein |
| Pathfinder R50 | 1995 bis 2004 |  | nein | nein | ja |  | ja | teils |
| Pathfinder R51 | 2004 bis 2014 |  | nein | nein | ja | ja | ja | teils |
| Pathfinder R52 | 2012 bis 2021 |  | nein | nein | ja | ja | ja | teils |
| Pathfinder R53 | ab 2021 |  | nein | nein | ja | ja | ja | teils |
| Altima L30 | 1998 bis 2001 |  | nein | nein | ja |  | ja | teils |
| Altima L31 | 2002 bis 2006 |  | nein | nein | ja |  | ja | teils |
| Altima L32 | 2007 bis 2012 |  | nein | nein | ja | ja | ja | teils |
| Altima L33 | 2013 bis 2018 |  | nein | nein | ja | ja | ja | teils |
| Altima L34 | ab 2019 |  | nein | nein | ja | ja | ja | teils |
| Maxima A32 | 1995 bis 1999 |  | teils | nein | ja |  | ja | teils |
| Maxima A33 | 2000 bis 2003 |  | teils | nein | ja |  | ja | teils |
| Maxima A34 | 2004 bis 2008 |  | nein | nein | ja | ja | ja | teils |
| Maxima A35 | 2009 bis 2015 |  | nein | nein | ja | ja | ja | teils |
| Maxima A36 | 2016 bis 2023 |  | nein | nein | ja | ja | ja | teils |
| Maxima J31 | 2003 bis 2008 |  | nein | nein | ja | ja | ja | nein |
| Maxima J32 | 2008 bis 2013 |  | nein | nein | ja | ja | ja | nein |
| Sentra B15 | 2000 bis 2006 |  | nein | nein | ja |  | ja | teils |
| Sentra B16 | 2007 bis 2012 |  | nein | nein | ja | ja | ja | teils |
| Sentra B17 | 2013 bis 2019 |  | nein | nein | ja | ja | ja | teils |
| Sentra B18 | ab 2020 |  | nein | nein | ja | ja | ja | teils |
| Versa C11 | 2007 bis 2012 |  | nein | nein | ja | ja | ja | teils |
| Versa Note E12 | 2014 bis 2019 |  | nein | nein | nein | ja | ja | nein |
| NV F80 | 2012 bis 2021 |  | nein | nein | ja | ja | ja | nein |
| Versa N17 | 2012 bis 2019 |  | nein | nein | ja | ja | ja | teils |
| Versa N18 | 2020 bis 2025 |  | nein | nein | ja | ja | ja | teils |
| Rogue S35 | 2008 bis 2013 |  | nein | nein | ja | ja | ja | teils |
| Rogue T32 | 2014 bis 2020 |  | nein | nein | ja | ja | ja | teils |
| Rogue T33 | ab 2021 |  | nein | nein | ja | ja | ja | teils |
| Titan A60 | 2004 bis 2015 |  | nein | nein | ja | ja | ja | teils |
| Titan A61 | 2016 bis 2024 |  | nein | nein | ja | ja | ja | teils |
| Frontier D40 | 2005 bis 2021 |  | nein | nein | ja | ja | ja | teils |
| Frontier D41 | ab 2022 |  | nein | nein | ja | ja | ja | teils |
| Armada TA60 | 2004 bis 2015 |  | nein | nein | ja | ja | ja | teils |
| Armada Y62 | 2017 bis 2024 |  | nein | nein | ja | ja | ja | teils |
| Xterra WD22 | 2000 bis 2004 |  | nein | nein | ja |  | ja | teils |
| Xterra N50 | 2005 bis 2015 |  | nein | nein | ja | ja | ja | teils |
| Quest V42 | 2004 bis 2009 |  | teils | nein | nein | ja | ja | teils |
| Kicks I | 2018 bis 2025 |  | nein | nein | ja | ja | ja | nein |
| Kicks II | ab 2025 |  | nein | nein | ja | ja | ja | nein |
| Murano IV | ab 2025 |  | nein | nein | ja | ja | ja | nein |
| Armada III | ab 2025 |  | nein | nein | ja | ja | ja | nein |

</details>

<details><summary>Oldsmobile (10)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Cutlass Ciera I | 1982 bis 1996 |  | ja | nein |  |  |  |  |
| Cutlass Supreme V | 1988 bis 1997 |  | nein | nein | nein |  | ja | nein |
| Eighty-Eight VIII | 1992 bis 1999 |  | teils | nein | nein |  | ja | nein |
| Aurora I | 1995 bis 1999 |  | nein | nein | nein |  | ja | nein |
| Aurora II | 2001 bis 2003 |  | nein | nein | nein |  | ja | teils |
| Alero I | 1999 bis 2004 |  | ja | nein | nein |  | ja | teils |
| Intrigue I | 1998 bis 2002 |  | ja | nein | nein |  | ja | teils |
| Silhouette II | 1997 bis 2004 |  | teils | nein | nein |  | ja | teils |
| Bravada III | 2002 bis 2004 |  | nein | nein | nein |  | ja | teils |
| Achieva I | 1992 bis 1998 |  | nein | nein | nein |  | ja | nein |

</details>

<details><summary>Omoda (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 5 I | ab 2022 |  | ja | nein | nein | nein | nein | teils |
| 9 I | ab 2025 |  | ja | nein | nein | nein | nein | nein |

</details>

<details><summary>Opel (63)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Rekord E | 1977 bis 1986 |  | teils | nein |  |  |  |  |
| Kadett D | 1979 bis 1984 |  | teils | nein |  |  |  |  |
| Kadett E | 1984 bis 1991 |  | teils | nein |  |  |  |  |
| Ascona C | 1981 bis 1988 |  | teils | nein |  |  |  |  |
| Senator B | 1987 bis 1993 |  | nein | nein |  |  |  |  |
| Omega A | 1986 bis 1994 |  | ja | nein |  |  |  |  |
| Omega B | 1994 bis 2003 |  | teils | nein | nein |  | nein | nein |
| Vectra A | 1988 bis 1995 |  | ja | nein |  |  |  |  |
| Vectra B | 1995 bis 2002 |  | ja | nein | nein |  | nein | nein |
| Vectra C | 2002 bis 2008 |  | teils | nein | nein | ja | nein | nein |
| Insignia A | 2008 bis 2017 |  | ja | nein | nein | ja | nein | ja |
| Insignia B | 2017 bis 2022 |  | ja | nein | nein | ja | nein | ja |
| Calibra A | 1989 bis 1997 |  | ja | nein | nein |  | nein | nein |
| Corsa A | 1982 bis 1993 |  | teils | nein |  |  |  |  |
| Corsa B | 1993 bis 2000 |  | ja | nein | nein |  | nein | nein |
| Corsa C | 2000 bis 2006 |  | ja | nein | nein |  | nein | ja |
| Corsa D | 2006 bis 2014 |  | ja | ja | nein | ja | nein | ja |
| Corsa E | 2014 bis 2019 |  | ja | nein | nein | ja | nein | ja |
| Corsa F | ab 2019 |  | ja | nein | teils | ja | nein | teils |
| Astra F | 1991 bis 1998 |  | ja | nein | nein |  | nein | nein |
| Astra G | 1998 bis 2005 |  | ja | nein | nein |  | nein | ja |
| Astra H | 2004 bis 2010 |  | ja | ja | nein | ja | nein | ja |
| Astra J | 2009 bis 2015 |  | ja | ja | nein | ja | nein | ja |
| Astra K | 2015 bis 2021 |  | ja | nein | nein | ja | nein | ja |
| Astra L | ab 2021 |  | ja | nein | nein | ja | nein | teils |
| Tigra A | 1994 bis 2001 |  | ja | nein | nein |  | nein | nein |
| Tigra TwinTop B | 2004 bis 2009 |  | ja | nein | nein | ja | nein | nein |
| Zafira A | 1999 bis 2005 |  | teils | nein | nein |  | nein | nein |
| Zafira B | 2005 bis 2014 |  | ja | nein | nein | ja | nein | ja |
| Zafira Tourer C | 2011 bis 2019 |  | ja | nein | nein | ja | nein | teils |
| Zafira Life I | ab 2019 |  | ja | nein | nein | ja | nein | teils |
| Meriva A | 2003 bis 2010 |  | ja | nein | nein | ja | nein | nein |
| Meriva B | 2010 bis 2017 |  | ja | nein | nein | ja | nein | teils |
| Agila A | 2000 bis 2007 |  | teils | nein | nein |  | nein | nein |
| Agila B | 2008 bis 2014 |  | ja | nein | nein | ja | nein | teils |
| Frontera A | 1991 bis 1998 |  | nein | nein | nein |  | nein | nein |
| Frontera B | 1998 bis 2004 |  | nein | nein | nein |  | nein | nein |
| Frontera I | ab 2024 |  | ja | nein | nein | ja | nein | teils |
| Monterey I | 1992 bis 1999 |  | nein | nein | nein |  | nein | nein |
| Sintra I | 1996 bis 1999 |  | ja | nein | nein |  | nein | nein |
| Speedster I | 2000 bis 2005 |  | ja | nein | nein |  | nein | nein |
| GT I | 2007 bis 2009 |  | ja | nein | nein | ja | nein | nein |
| Antara I | 2006 bis 2015 |  | teils | nein | nein | ja | nein | nein |
| Mokka A | 2012 bis 2019 |  | ja | nein | nein | ja | nein | teils |
| Mokka B | ab 2020 |  | ja | nein | ja | ja | nein | teils |
| Adam I | 2012 bis 2019 |  | ja | nein | nein | ja | nein | teils |
| Karl I | 2015 bis 2019 |  | ja | nein | nein | ja | nein | teils |
| Crossland I | ab 2017 |  | ja | nein | nein | ja | nein | teils |
| Grandland I | 2017 bis 2024 |  | ja | nein | nein | ja | nein | teils |
| Grandland II | ab 2024 |  | ja | nein | nein | ja | nein | teils |
| Ampera I | 2011 bis 2015 |  | ja | nein | nein | ja | nein | teils |
| Ampera-e I | 2017 bis 2019 |  | ja |  | nein | ja | nein | teils |
| Cascada I | 2013 bis 2019 |  | nein | nein | nein | ja | nein | nein |
| Combo B | 1994 bis 2001 |  | nein | nein | nein |  | nein | nein |
| Combo C | 2001 bis 2011 |  | ja | nein | nein | ja | nein | nein |
| Combo D | 2011 bis 2018 |  | ja | nein | nein | ja | nein | teils |
| Combo E | ab 2018 |  | ja | nein | nein | ja | nein | teils |
| Vivaro A | 2001 bis 2014 |  | teils | nein | nein | ja | nein | nein |
| Vivaro B | 2014 bis 2019 |  | ja | nein | nein | ja | nein | teils |
| Vivaro C | ab 2019 |  | ja | nein | nein | ja | nein | teils |
| Movano A | 1998 bis 2010 |  | nein | nein | nein | ja | nein | nein |
| Movano B | 2010 bis 2021 |  | ja | nein | nein | ja | nein | teils |
| Movano C | ab 2021 |  | ja | nein | nein | ja | nein | teils |

</details>

<details><summary>ORA (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 03 I | ab 2021 |  | teils |  | nein | nein | nein | teils |
| 07 I | ab 2022 |  | nein |  | nein | nein | nein | teils |

</details>

<details><summary>Peugeot (50)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 104 I | 1972 bis 1988 |  | teils | nein |  |  |  |  |
| 205 I | 1983 bis 1998 |  | ja | nein |  |  |  |  |
| 305 I | 1977 bis 1989 |  | ja | nein |  |  |  |  |
| 309 I | 1985 bis 1993 |  | ja | nein |  |  |  |  |
| 405 I | 1987 bis 1997 |  | ja | nein | nein |  | nein | nein |
| 505 I | 1979 bis 1992 |  | teils | nein |  |  |  |  |
| 605 I | 1989 bis 1999 |  | teils | nein | nein |  | nein | nein |
| 106 I | 1991 bis 2003 |  | teils | nein | nein |  | nein | nein |
| 306 I | 1993 bis 2002 |  | teils | nein | nein |  | nein | nein |
| 406 I | 1995 bis 2004 |  | teils | nein | nein |  | nein | teils |
| 806 I | 1994 bis 2002 |  | teils | nein | nein |  | nein | nein |
| 206 I | 1998 bis 2012 |  | teils | nein | nein | ja | nein | ja |
| 307 I | 2001 bis 2008 |  | teils | nein | nein | ja | nein | teils |
| 407 I | 2004 bis 2011 |  | teils | nein | nein | ja | nein | teils |
| 607 I | 1999 bis 2010 |  | ja | nein | nein | ja | nein | teils |
| 807 I | 2002 bis 2014 |  | teils | nein | nein | ja | nein | teils |
| 1007 I | 2005 bis 2009 |  | ja | nein | nein | ja | nein | nein |
| 107 I | 2005 bis 2014 |  | ja | nein | ja | ja | nein | nein |
| 207 I | 2006 bis 2014 |  | ja | nein | ja | ja | nein | ja |
| 301 I | 2012 bis 2022 |  | nein | nein | nein | ja | nein | nein |
| 4008 I | 2012 bis 2017 |  | nein | nein | nein | ja | nein | nein |
| 308 I | 2007 bis 2013 |  | nein | nein | ja | ja | nein | ja |
| 308 II | 2013 bis 2021 |  | ja | nein | ja | ja | nein | ja |
| 308 III | ab 2021 |  | ja | nein | ja | ja | nein | nein |
| 408 I | ab 2022 |  | ja | nein | ja | ja | nein | nein |
| 508 I | 2010 bis 2018 |  | teils | nein | ja | ja | nein | nein |
| 508 II | ab 2018 |  | ja | nein | ja | ja | nein | nein |
| 108 I | 2014 bis 2021 |  | ja | nein | nein | ja | nein | nein |
| 208 I | 2012 bis 2019 |  | ja | nein | ja | ja | nein | ja |
| 208 II | ab 2019 |  | ja | nein | ja | ja | nein | nein |
| 2008 I | 2013 bis 2019 |  | ja | nein | ja | ja | nein | nein |
| 2008 II | ab 2019 |  | ja | nein | ja | ja | nein | nein |
| 3008 I | 2009 bis 2016 |  | ja | nein | ja | ja | nein | ja |
| 3008 II | 2016 bis 2023 |  | ja | nein | ja | ja | nein | ja |
| 3008 III | ab 2023 |  | ja | nein | ja | ja | nein | nein |
| 5008 I | 2009 bis 2017 |  | ja | nein | ja | ja | nein | nein |
| 5008 II | 2017 bis 2023 |  | ja | nein | ja | ja | nein | nein |
| 5008 III | ab 2024 |  | ja | nein | ja | ja | nein | nein |
| 4007 I | 2007 bis 2012 |  | teils | nein | nein | ja | nein | nein |
| iOn I | 2010 bis 2020 |  | ja |  | nein | ja | nein | nein |
| RCZ I | 2010 bis 2015 |  | ja | nein | ja | ja | nein | nein |
| Partner I | 1996 bis 2008 |  | teils | nein | teils | ja | nein | nein |
| Partner II | 2008 bis 2018 |  | ja | nein | ja | ja | nein | nein |
| Partner III | ab 2018 |  | ja | nein | ja | ja | nein | nein |
| Expert I | 1995 bis 2007 |  | teils | nein | nein |  | nein | nein |
| Expert II | 2007 bis 2016 |  | ja | nein | nein | ja | nein | nein |
| Expert III | ab 2016 |  | ja | nein | nein | ja | nein | nein |
| Boxer I | 1994 bis 2006 |  | nein | nein | nein |  | nein | nein |
| Boxer II | ab 2006 |  | nein | nein | nein | ja | nein | nein |
| Bipper I | 2008 bis 2018 |  | ja | nein | nein | ja | nein | nein |

</details>

<details><summary>Plymouth (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Reliant K | 1981 bis 1989 |  | teils | nein |  |  |  |  |
| Horizon I | 1978 bis 1990 |  | ja | nein |  |  |  |  |
| Acclaim I | 1989 bis 1995 |  | teils | nein |  |  |  |  |
| Voyager III | 1996 bis 2000 |  | nein | nein | nein |  | nein | teils |
| Neon I | 1995 bis 2001 |  | nein | nein | nein |  | nein | teils |
| Breeze I | 1996 bis 2000 |  | ja | nein | nein |  | nein | teils |
| Prowler I | 1997 bis 2002 |  | ja | nein | nein |  | nein | teils |

</details>

<details><summary>Polestar (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Polestar 1 I | 2019 bis 2021 |  | ja | nein | nein | nein | nein | nein |
| Polestar 2 I | ab 2020 |  | ja |  | ja | nein | nein | nein |
| Polestar 3 I | ab 2024 |  | ja |  | nein | nein | nein | nein |
| Polestar 4 I | ab 2024 |  | ja |  | ja | nein | nein | nein |
| Polestar 5 I | ab 2026 |  | ja |  | nein | nein | nein | nein |

</details>

<details><summary>Pontiac (23)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Firebird III | 1982 bis 1992 |  | nein | nein |  |  |  |  |
| Firebird IV | 1993 bis 2002 |  | nein | nein | nein |  | ja | nein |
| Fiero I | 1984 bis 1988 |  | ja | nein |  |  |  |  |
| Grand Am IV | 1992 bis 1998 |  | nein | nein | nein |  | ja | nein |
| Grand Am V | 1999 bis 2005 |  | nein | nein | nein |  | ja | teils |
| Grand Prix V | 1988 bis 1996 |  | nein | nein |  |  |  |  |
| Grand Prix VI | 1997 bis 2003 |  | nein | nein | nein |  | ja | teils |
| Grand Prix VII | 2004 bis 2008 |  | nein | nein | nein | ja | ja | teils |
| Bonneville IX | 2000 bis 2005 |  | nein | nein | nein |  | ja | teils |
| Sunfire I | 1995 bis 2005 |  | teils | nein | nein |  | ja | teils |
| Trans Sport II | 1997 bis 2005 |  | teils | nein | nein |  | ja | teils |
| Aztek I | 2001 bis 2005 |  | ja | nein | nein |  | ja | teils |
| Vibe I | 2003 bis 2008 |  | nein | nein | nein | ja | ja | teils |
| Vibe II | 2009 bis 2010 |  | nein | nein | nein | ja | ja | teils |
| G6 I | 2005 bis 2010 |  | ja | nein | nein | ja | ja | teils |
| Solstice I | 2006 bis 2010 |  | ja | nein | nein | ja | ja | teils |
| GTO V | 2004 bis 2006 |  | ja | nein | nein |  | ja | teils |
| G8 I | 2008 bis 2009 |  | ja | nein | nein | ja | ja | teils |
| Torrent I | 2006 bis 2009 |  | nein | nein | nein | ja | ja | nein |
| G3 I | 2009 bis 2009 |  | nein | nein | nein | ja | ja | nein |
| G5 I | 2007 bis 2009 |  | nein | nein | nein | ja | ja | nein |
| Montana I | 1999 bis 2005 |  | nein | nein | nein |  | ja | nein |
| Montana SV6 I | 2005 bis 2009 |  | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Porsche (30)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 911 G-Modell | 1973 bis 1989 | nein | nein | nein |  |  |  |  |
| 911 964 | 1989 bis 1994 | ja | ja | nein |  |  |  |  |
| 911 993 | 1993 bis 1998 | ja | ja | nein | ja |  | ja | nein |
| 911 996 | 1997 bis 2006 | ja | ja | nein | ja |  | ja | nein |
| 911 997 | 2004 bis 2012 | ja | teils | nein | ja | ja | ja | teils |
| 911 991 | 2011 bis 2019 | ja | ja | nein | ja | ja | ja | teils |
| 911 992 | ab 2019 | ja | ja | nein | ja | ja | ja | teils |
| 924 I | 1976 bis 1988 | nein | teils | nein |  |  |  |  |
| 944 I | 1982 bis 1991 | nein | ja | nein |  |  |  |  |
| 928 I | 1977 bis 1995 | nein | ja | nein |  |  |  |  |
| 968 I | 1991 bis 1995 | nein | teils | nein |  |  |  |  |
| Boxster 986 | 1996 bis 2004 | ja | teils | nein | nein |  | ja | nein |
| Boxster 987 | 2004 bis 2012 | ja | teils | nein | nein | ja | ja | teils |
| Boxster 981 | 2012 bis 2016 | ja | nein | nein | nein | ja | ja | teils |
| 718 Boxster 982 | ab 2016 | ja | ja | nein | ja | ja | ja | teils |
| Cayman 987c | 2005 bis 2012 | ja | nein | nein | teils | ja | ja | teils |
| Cayman 981c | 2013 bis 2016 | ja | nein | nein | ja | ja | ja | teils |
| 718 Cayman 982c | ab 2016 | ja | ja | nein | ja | ja | ja | teils |
| Cayenne 9PA | 2002 bis 2010 | ja | nein | nein | teils | ja | ja | nein |
| Cayenne 92A | 2010 bis 2017 | ja | nein | nein | ja | ja | ja | teils |
| Cayenne 9Y0 | ab 2017 | ja | nein | nein | ja | ja | ja | teils |
| Panamera 970 | 2009 bis 2016 | ja | ja | nein | ja | ja | ja | teils |
| Panamera 971 | 2016 bis 2024 | ja | ja | nein | ja | ja | ja | teils |
| Panamera 972 | ab 2024 | ja | nein | nein | ja | ja | ja | teils |
| Macan 95B | 2014 bis 2024 | ja | ja | nein | ja | ja | ja | teils |
| Macan Electric XAB | ab 2024 | ja | ja |  | ja | ja | ja | teils |
| Taycan J1 | ab 2019 | ja | ja |  | teils | ja | ja | teils |
| Carrera GT 980 | 2003 bis 2006 | nein | ja | nein | nein |  | ja | nein |
| 918 Spyder 918 | 2013 bis 2015 | nein | ja | nein | nein | ja | ja | nein |
| Cayenne Electric I | ab 2026 | ja | nein |  | nein | ja | ja | nein |

</details>

<details><summary>Proton (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Saga III | ab 2016 |  | teils | nein | nein | nein | nein | teils |
| X70 I | ab 2018 |  | ja | nein | nein | nein | nein | teils |
| X50 I | ab 2020 |  | ja | nein | nein | nein | nein | teils |
| X90 I | ab 2023 |  | nein | nein | nein | nein | nein | teils |
| e.MAS 7 I | ab 2024 |  | ja |  | nein | nein | nein | teils |

</details>

<details><summary>Ram (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 1500 IV | 2009 bis 2018 |  | ja | nein | ja | ja | ja | teils |
| 1500 V | ab 2019 |  | ja | nein | ja | ja | ja | teils |
| 2500 IV | 2010 bis 2018 |  | nein | nein | ja | ja | ja | teils |
| 2500 V | ab 2019 |  | nein | nein | ja | ja | ja | teils |
| ProMaster I | ab 2014 |  | nein | nein | ja | ja | ja | teils |
| ProMaster City I | 2015 bis 2022 |  | nein | nein | nein | ja | ja | nein |
| Cargo Van I | 2012 bis 2015 |  | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Renault (70)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 4 R4 | 1961 bis 1992 |  | teils | nein |  |  |  |  |
| 5 I | 1972 bis 1985 |  | teils | nein |  |  |  |  |
| 5 II | 1984 bis 1996 |  | nein | nein |  |  |  |  |
| 9 I | 1981 bis 1989 |  | teils | nein |  |  |  |  |
| 18 I | 1978 bis 1986 |  | ja | nein |  |  |  |  |
| 19 I | 1988 bis 1996 |  | ja | nein |  |  |  |  |
| 21 I | 1986 bis 1995 |  | teils | nein |  |  |  |  |
| 25 I | 1984 bis 1992 |  | teils | nein |  |  |  |  |
| Fuego I | 1980 bis 1986 |  | ja | nein |  |  |  |  |
| Espace I | 1984 bis 1991 |  | ja | nein |  |  |  |  |
| Espace II | 1991 bis 1996 |  | ja | nein |  |  |  |  |
| Espace III | 1996 bis 2002 |  | teils | nein | nein |  | nein | nein |
| Espace IV | 2002 bis 2015 |  | ja | nein | nein | ja | nein | nein |
| Espace V | 2015 bis 2023 |  | ja | nein | nein | ja | nein | nein |
| Espace VI | ab 2023 |  | ja | nein | nein | ja | nein | nein |
| Clio I | 1990 bis 1998 |  | teils | nein | ja |  | nein | nein |
| Clio II | 1998 bis 2012 |  | teils | nein | ja | ja | nein | ja |
| Clio III | 2005 bis 2014 |  | teils | ja | ja | ja | nein | ja |
| Clio IV | 2012 bis 2019 |  | ja | ja | ja | ja | nein | nein |
| Clio V | 2019 bis 2025 |  | ja | nein | ja | ja | nein | nein |
| Clio VI | ab 2025 |  | ja | nein | ja | ja | nein | nein |
| Twingo I | 1993 bis 2007 |  | ja | nein | ja |  | nein | nein |
| Twingo II | 2007 bis 2014 |  | ja | nein | ja | ja | nein | nein |
| Twingo III | 2014 bis 2024 |  | ja | nein | ja | ja | nein | nein |
| Twingo IV | ab 2026 |  | ja |  | nein | ja | nein | nein |
| Mégane I | 1995 bis 2003 |  | teils | nein | ja |  | nein | nein |
| Scénic I | 1996 bis 2003 |  | nein | nein | ja |  | nein | nein |
| Mégane II | 2002 bis 2009 |  | teils | nein | ja | ja | nein | nein |
| Scénic II | 2003 bis 2009 |  | nein | nein | ja | ja | nein | nein |
| Mégane III | 2008 bis 2016 |  | ja | nein | ja | ja | nein | nein |
| Scénic III | 2009 bis 2016 |  | nein | nein | ja | ja | nein | nein |
| Mégane IV | 2016 bis 2023 |  | ja | nein | ja | ja | nein | nein |
| Scénic IV | 2016 bis 2022 |  | nein | nein | ja | ja | nein | nein |
| Mégane E-Tech I | ab 2022 |  | ja |  | ja | ja | nein | nein |
| Scenic E-Tech V | ab 2024 |  | ja |  | nein | ja | nein | nein |
| Laguna I | 1993 bis 2001 |  | teils | nein | nein |  | nein | nein |
| Laguna II | 2001 bis 2007 |  | teils | nein | teils |  | nein | nein |
| Laguna III | 2007 bis 2015 |  | teils | nein | ja | ja | nein | nein |
| Safrane I | 1992 bis 2000 |  | teils | nein | nein |  | nein | nein |
| Vel Satis I | 2001 bis 2009 |  | ja | nein | nein | ja | nein | nein |
| Avantime I | 2001 bis 2003 |  | ja | nein | nein |  | nein | nein |
| Modus I | 2004 bis 2012 |  | ja | nein | nein | ja | nein | nein |
| Kangoo I | 1997 bis 2008 |  | teils | nein | nein | ja | nein | nein |
| Kangoo II | 2008 bis 2021 |  | ja | nein | nein | ja | nein | nein |
| Kangoo III | ab 2021 |  | ja | nein | nein | ja | nein | nein |
| Trafic I | 1980 bis 2001 |  | nein | nein |  |  |  |  |
| Trafic II | 2001 bis 2014 |  | teils | nein | ja | ja | nein | nein |
| Trafic III | ab 2014 |  | ja | nein | ja | ja | nein | nein |
| Master I | 1980 bis 1997 |  | nein | nein |  |  |  |  |
| Master II | 1997 bis 2010 |  | nein | nein | nein | ja | nein | nein |
| Master III | 2010 bis 2024 |  | ja | nein | nein | ja | nein | nein |
| Master IV | ab 2024 |  | ja | nein | nein | ja | nein | nein |
| Koleos I | 2008 bis 2015 |  | teils | nein | nein | ja | nein | nein |
| Koleos II | 2016 bis 2023 |  | ja | nein | nein | ja | nein | nein |
| Captur I | 2013 bis 2019 |  | ja | nein | ja | ja | nein | nein |
| Captur II | ab 2019 |  | ja | nein | ja | ja | nein | nein |
| Kadjar I | 2015 bis 2022 |  | ja | nein | ja | ja | nein | nein |
| Austral I | ab 2022 |  | ja | nein | nein | ja | nein | nein |
| Arkana I | ab 2019 |  | ja | nein | nein | ja | nein | nein |
| Rafale I | ab 2024 |  | ja | nein | nein | ja | nein | nein |
| Symbioz I | ab 2024 |  | ja | nein | ja | ja | nein | nein |
| Zoe I | 2012 bis 2024 |  | ja |  | ja | ja | nein | nein |
| 5 E-Tech I | ab 2024 |  | ja |  | ja | ja | nein | nein |
| 4 E-Tech I | ab 2025 |  | ja |  | nein | ja | nein | nein |
| Fluence I | 2009 bis 2016 |  | teils | nein | nein | ja | nein | nein |
| Wind I | 2010 bis 2013 |  | ja | nein | nein | ja | nein | nein |
| Express II | 2021 bis 2024 |  | ja | nein | nein | ja | nein | nein |
| Talisman I | 2015 bis 2022 |  | ja | nein | nein | ja | nein | nein |
| Duster I | 2010 bis 2017 |  | nein | nein | ja | ja | nein | nein |
| Duster II | 2018 bis 2024 |  | nein | nein | ja | ja | nein | nein |

</details>

<details><summary>Rivian (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| R1T I | ab 2021 |  | teils |  | nein | nein | nein | nein |
| R1S I | ab 2021 |  | nein |  | nein | nein | nein | nein |
| R2 I | ab 2027 |  | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Rolls-Royce (9)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Silver Spirit I | 1980 bis 1998 |  | ja | nein |  |  |  |  |
| Silver Seraph I | 1998 bis 2002 |  | ja | nein | nein |  | nein | nein |
| Phantom VII | 2003 bis 2017 |  | teils | nein | nein | ja | ja | nein |
| Ghost I | 2009 bis 2020 |  | ja | nein | nein | ja | ja | nein |
| Wraith I | 2013 bis 2023 |  | ja | nein | nein | ja | ja | nein |
| Phantom VIII | ab 2017 |  | teils | nein | nein | ja | ja | nein |
| Cullinan I | ab 2018 |  | ja | nein | nein | ja | ja | nein |
| Ghost II | ab 2020 |  | ja | nein | nein | ja | ja | nein |
| Spectre I | ab 2023 |  | ja |  | nein | ja | ja | nein |

</details>

<details><summary>Rover (12)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| SD1 I | 1976 bis 1986 |  | ja | nein |  |  |  |  |
| 200 I | 1984 bis 1989 |  | nein | nein |  |  |  |  |
| 800 I | 1986 bis 1999 |  | ja | nein |  |  |  |  |
| 200 II | 1989 bis 1995 |  | nein | nein |  |  |  |  |
| 100 I | 1990 bis 1998 |  | teils | nein | nein |  | nein | nein |
| 400 I | 1990 bis 1995 |  | nein | nein |  |  |  |  |
| 600 I | 1993 bis 1999 |  | ja | nein | nein |  | nein | nein |
| 200 III | 1995 bis 1999 |  | teils | nein | nein |  | nein | nein |
| 400 II | 1995 bis 1999 |  | teils | nein | nein |  | nein | nein |
| 75 I | 1999 bis 2005 |  | ja | nein | nein |  | nein | nein |
| 25 I | 1999 bis 2005 |  | ja | nein | nein |  | nein | nein |
| 45 I | 1999 bis 2005 |  | teils | nein | nein |  | nein | nein |

</details>

<details><summary>Saab (10)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 900 I | 1978 bis 1993 |  | nein | nein |  |  |  |  |
| 99 I | 1968 bis 1984 |  | teils | nein |  |  |  |  |
| 9000 I | 1984 bis 1998 |  | teils | nein |  |  |  |  |
| 900 II | 1993 bis 1998 |  | teils | nein | nein |  | ja | nein |
| 9-3 I | 1998 bis 2002 |  | ja | nein | nein |  | ja | nein |
| 9-5 I | 1997 bis 2010 |  | teils | nein | nein | nein | ja | nein |
| 9-3 II | 2002 bis 2014 |  | ja | nein | nein | nein | ja | nein |
| 9-7X I | 2005 bis 2009 |  | ja | nein | nein | nein | ja | nein |
| 9-5 II | 2010 bis 2012 |  | teils | nein | nein | nein | ja | nein |
| 9-4X I | 2011 bis 2012 |  | ja | nein | nein | nein | ja | nein |

</details>

<details><summary>Saturn (10)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| S-Series I | 1991 bis 2002 |  | nein | nein | nein |  | ja | nein |
| L-Series I | 2000 bis 2005 |  | teils | nein | nein |  | ja | teils |
| Ion I | 2003 bis 2007 |  | nein | nein | nein |  | ja | teils |
| Vue I | 2002 bis 2007 |  | nein | nein | nein |  | ja | teils |
| Vue II | 2008 bis 2010 |  | nein | nein | nein | ja | ja | teils |
| Aura I | 2007 bis 2009 |  | nein | nein | nein | ja | ja | teils |
| Sky I | 2007 bis 2010 |  | ja | nein | nein | ja | ja | teils |
| Outlook I | 2007 bis 2010 |  | teils | nein | nein | ja | ja | teils |
| Astra I | 2008 bis 2009 |  | ja | nein | nein | ja | ja | teils |
| Relay I | 2005 bis 2007 |  | nein | nein | nein |  | ja | nein |

</details>

<details><summary>Scion (10)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| xA XP60 | 2003 bis 2006 |  | nein | nein | nein |  | ja | teils |
| xB XP30 | 2003 bis 2006 |  | nein | nein | teils |  | ja | teils |
| xB E150 | 2007 bis 2015 |  | nein | nein | ja | ja | ja | teils |
| tC AT10 | 2004 bis 2010 |  | nein | nein | teils | ja | ja | teils |
| tC AGT20 | 2010 bis 2016 |  | nein | nein | ja | ja | ja | teils |
| xD XP110 | 2007 bis 2014 |  | ja | nein | nein | ja | ja | teils |
| iQ AJ10 | 2011 bis 2015 |  | ja | nein | teils | ja | ja | teils |
| FR-S ZN6 | 2012 bis 2016 |  | ja | nein | teils | ja | ja | teils |
| iA I | 2015 bis 2016 |  | nein | nein | nein | ja | ja | teils |
| iM E180 | 2015 bis 2016 |  | nein | nein | nein | ja | ja | teils |

</details>

<details><summary>SEAT (28)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Ronda I | 1982 bis 1986 | nein | ja | nein |  |  |  |  |
| Ibiza I | 1984 bis 1993 | nein | nein | nein |  |  |  |  |
| Malaga I | 1985 bis 1993 | nein | ja | nein |  |  |  |  |
| Marbella I | 1986 bis 1998 | nein | ja | nein |  |  |  |  |
| Toledo I | 1991 bis 1999 | ja | ja | nein | nein |  | ja | nein |
| Ibiza II | 1993 bis 2002 | ja | teils | nein | ja |  | ja | nein |
| Cordoba I | 1993 bis 2002 | ja | teils | nein | nein |  | ja | nein |
| Inca I | 1995 bis 2003 | ja | ja | nein | nein |  | ja | nein |
| Alhambra I | 1996 bis 2010 | ja | teils | nein | ja | ja | ja | nein |
| Arosa I | 1997 bis 2004 | ja | ja | nein | nein |  | ja | nein |
| Toledo II | 1998 bis 2005 | ja | ja | nein | nein |  | ja | nein |
| Leon I | 1999 bis 2006 | ja | ja | nein | ja |  | ja | nein |
| Ibiza III | 2002 bis 2008 | ja | ja | nein | ja | ja | ja | nein |
| Cordoba II | 2002 bis 2009 | ja | teils | nein | nein | ja | ja | nein |
| Altea I | 2004 bis 2015 | ja | ja | nein | nein | ja | ja | teils |
| Toledo III | 2004 bis 2009 | ja | ja | nein | nein | ja | ja | teils |
| Leon II | 2005 bis 2012 | ja | ja | nein | ja | ja | ja | ja |
| Ibiza IV | 2008 bis 2017 | ja | nein | nein | ja | ja | ja | ja |
| Exeo I | 2008 bis 2013 | ja | teils | nein | nein | ja | ja | nein |
| Alhambra II | 2010 bis 2020 | ja | ja | nein | ja | ja | ja | teils |
| Mii I | 2011 bis 2021 | ja | ja | nein | ja | ja | ja | teils |
| Toledo IV | 2012 bis 2019 | ja | ja | nein | nein | ja | ja | teils |
| Leon III | 2012 bis 2020 | ja | teils | ja | ja | ja | ja | ja |
| Ateca I | ab 2016 | ja | ja | nein | ja | ja | ja | ja |
| Ibiza V | ab 2017 | ja | ja | nein | ja | ja | ja | ja |
| Arona I | ab 2017 | ja | ja | nein | ja | ja | ja | ja |
| Tarraco I | 2018 bis 2024 | ja | ja | nein | ja | ja | ja | teils |
| Leon IV | ab 2020 | ja | ja | nein | ja | ja | ja | ja |

</details>

<details><summary>Škoda (28)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 105/120/130 Estelle | 1976 bis 1990 | nein | ja | nein |  |  |  |  |
| Favorit 781 | 1987 bis 1995 | nein | ja | nein |  |  |  |  |
| Felicia 6U | 1994 bis 2001 | ja | ja | nein | nein |  | ja | nein |
| Octavia I | 1996 bis 2010 | ja | teils | nein | ja | ja | ja | nein |
| Octavia II | 2004 bis 2013 | ja | ja | ja | ja | ja | ja | ja |
| Octavia III | 2012 bis 2020 | ja | ja | ja | ja | ja | ja | ja |
| Octavia IV | ab 2019 | ja | ja | nein | ja | ja | ja | ja |
| Fabia I | 1999 bis 2007 | ja | teils | nein | nein |  | ja | nein |
| Fabia II | 2007 bis 2014 | ja | ja | ja | nein | ja | ja | ja |
| Fabia III | 2014 bis 2021 | ja | ja | nein | nein | ja | ja | ja |
| Fabia IV | ab 2021 | ja | ja | nein | nein | ja | ja | ja |
| Roomster I | 2006 bis 2015 | ja | teils | nein | nein | ja | ja | teils |
| Superb I | 2001 bis 2008 | ja | ja | nein | nein | ja | ja | nein |
| Superb II | 2008 bis 2015 | ja | teils | nein | nein | ja | ja | ja |
| Superb III | 2015 bis 2023 | ja | ja | nein | nein | ja | ja | ja |
| Superb IV | ab 2023 | ja | ja | nein | nein | ja | ja | ja |
| Yeti I | 2009 bis 2017 | ja | ja | nein | nein | ja | ja | teils |
| Rapid NH | 2012 bis 2019 | ja | ja | nein | nein | ja | ja | teils |
| Citigo I | 2011 bis 2020 | ja | ja | nein | teils | ja | ja | teils |
| Kodiaq I | 2016 bis 2024 | ja | ja | nein | nein | ja | ja | ja |
| Kodiaq II | ab 2024 | ja | ja | nein | nein | ja | ja | teils |
| Karoq I | ab 2017 | ja | ja | nein | ja | ja | ja | ja |
| Kamiq I | ab 2019 | ja | ja | nein | nein | ja | ja | ja |
| Scala I | ab 2019 | ja | ja | nein | nein | ja | ja | ja |
| Enyaq I | ab 2020 | ja | ja |  | ja | ja | ja | teils |
| Elroq I | ab 2024 | ja | ja |  | nein | ja | ja | teils |
| Epiq I | ab 2026 | ja | ja |  | nein | ja | ja | nein |
| Peaq I | ab 2026 | ja | ja |  | nein | ja | ja | nein |

</details>

<details><summary>Smart (9)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Fortwo 450 | 1998 bis 2007 | ja | teils | nein | ja |  | ja | nein |
| Roadster 452 | 2003 bis 2005 | ja | ja | nein | nein |  | ja | nein |
| Forfour 454 | 2004 bis 2006 | ja | nein | nein | nein |  | ja | nein |
| Fortwo 451 | 2007 bis 2014 | ja | ja | nein | ja | ja | ja | teils |
| Fortwo 453 | 2014 bis 2024 | ja | ja | nein | ja | ja | ja | teils |
| Forfour 453 | 2014 bis 2021 | ja | ja | nein | nein | ja | ja | teils |
| #1 HX11 | ab 2022 | nein | ja |  | nein | ja | ja | teils |
| #3 HC11 | ab 2023 | nein | ja |  | nein | ja | ja | teils |
| #5 I | ab 2025 | nein | ja | nein | nein | ja | ja | teils |

</details>

<details><summary>SsangYong (13)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Musso FJ | 1993 bis 2005 |  | teils | nein | nein |  | nein | nein |
| Musso EV I | ab 2025 |  | ja |  | nein | nein | nein | nein |
| Korando KJ | 1996 bis 2006 |  | nein | nein | nein |  | nein | nein |
| Rexton Y200 | 2001 bis 2017 |  | teils | nein | nein | nein | nein | nein |
| Kyron D100 | 2005 bis 2014 |  | ja | nein | nein | nein | nein | teils |
| Actyon C100 | 2005 bis 2018 |  | teils | nein | nein | nein | nein | teils |
| Rodius A100 | 2004 bis 2019 |  | teils | nein | nein | nein | nein | teils |
| Korando C200 | 2010 bis 2019 |  | ja | nein | nein | nein | nein | teils |
| Tivoli X100 | ab 2015 |  | teils | nein | nein | nein | nein | teils |
| Rexton Y400 | ab 2017 |  | ja | nein | nein | nein | nein | teils |
| Korando C300 | ab 2019 |  | ja | nein | nein | nein | nein | teils |
| Torres J100 | ab 2022 |  | nein | nein | nein | nein | nein | teils |
| Torres I | ab 2022 |  | nein | nein | nein | nein | nein | teils |

</details>

<details><summary>Subaru (45)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Leone III | 1984 bis 1994 |  | ja | nein |  |  |  |  |
| Justy KAD | 1984 bis 1994 |  | teils | nein |  |  |  |  |
| SVX CXW | 1991 bis 1997 |  | ja | nein | nein |  | ja | nein |
| Legacy BC | 1989 bis 1994 |  | nein | nein |  |  |  |  |
| Legacy BD | 1994 bis 1999 |  | nein | nein | ja |  | ja | nein |
| Legacy BE | 1998 bis 2003 |  | teils | nein | ja |  | ja | teils |
| Legacy BL | 2003 bis 2009 |  | teils | nein | ja | ja | ja | teils |
| Legacy BM | 2009 bis 2014 |  | teils | nein | ja | ja | ja | teils |
| Legacy BN | 2014 bis 2019 |  | ja | nein | ja | ja | ja | teils |
| Legacy BW | ab 2019 |  | nein | nein | teils | ja | ja | teils |
| Outback BG | 1994 bis 1999 |  | nein | nein | ja |  | ja | nein |
| Outback BH | 1998 bis 2003 |  | nein | nein | ja |  | ja | teils |
| Outback BP | 2003 bis 2009 |  | nein | nein | ja | ja | ja | teils |
| Outback BR | 2009 bis 2014 |  | nein | nein | ja | ja | ja | teils |
| Outback BS | 2014 bis 2020 |  | ja | nein | ja | ja | ja | teils |
| Outback BT | ab 2019 |  | ja | nein | ja | ja | ja | teils |
| Impreza GC | 1992 bis 2000 |  | teils | nein | ja |  | ja | nein |
| Impreza GD | 2000 bis 2007 |  | teils | nein | ja |  | ja | teils |
| Impreza GE | 2007 bis 2011 |  | ja | nein | ja | ja | ja | teils |
| Impreza GJ | 2011 bis 2016 |  | nein | nein | ja | ja | ja | teils |
| Impreza GK | 2016 bis 2023 |  | ja | nein | ja | ja | ja | teils |
| Impreza GU | ab 2023 |  | nein | nein | ja | ja | ja | teils |
| WRX VA | 2014 bis 2021 |  | nein | nein | ja | ja | ja | teils |
| WRX VB | ab 2021 |  | nein | nein | ja | ja | ja | teils |
| Forester SF | 1997 bis 2002 |  | nein | nein | ja |  | ja | teils |
| Forester SG | 2002 bis 2008 |  | ja | nein | ja | ja | ja | teils |
| Forester SH | 2008 bis 2013 |  | ja | nein | ja | ja | ja | teils |
| Forester SJ | 2012 bis 2018 |  | ja | nein | ja | ja | ja | teils |
| Forester SK | 2018 bis 2024 |  | ja | nein | ja | ja | ja | teils |
| Forester SL | ab 2024 |  | nein | nein | ja | ja | ja | teils |
| XV GP | 2012 bis 2017 |  | nein | nein | teils | ja | ja | teils |
| XV GT | 2017 bis 2023 |  | nein | nein | ja | ja | ja | teils |
| Crosstrek GU | ab 2023 |  | ja | nein | ja | ja | ja | teils |
| BRZ ZC6 | 2012 bis 2020 |  | ja | nein | ja | ja | ja | teils |
| BRZ ZD8 | ab 2021 |  | ja | nein | ja | ja | ja | teils |
| Levorg VM | 2014 bis 2020 |  | ja | nein | nein | ja | ja | teils |
| Levorg VN | ab 2020 |  | nein | nein | nein | ja | ja | teils |
| Trezia P120 | 2010 bis 2016 |  | ja | nein | nein | ja | ja | teils |
| Solterra I | ab 2022 |  | ja |  | teils | ja | ja | teils |
| E-Outback I | ab 2026 |  | ja |  | nein | ja | ja | nein |
| Uncharted I | ab 2026 |  | ja |  | nein | ja | ja | nein |
| Tribeca WX | 2005 bis 2014 |  | teils | nein | teils | ja | ja | teils |
| Ascent WM | ab 2018 |  | teils | nein | teils | ja | ja | teils |
| Baja I | 2003 bis 2006 |  | nein | nein | nein |  | ja | nein |
| Outback BU | ab 2026 |  | nein | nein | ja | ja | ja | nein |

</details>

<details><summary>Suzuki (43)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| SJ SJ410 | 1981 bis 1998 |  | teils | nein |  |  |  |  |
| Alto SS80 | 1984 bis 1994 |  | nein | nein |  |  |  |  |
| Alto HA11 | 1994 bis 2002 |  | teils | nein | nein |  | ja | nein |
| Alto RF410 | 2002 bis 2008 |  | nein | nein | nein | nein | ja | nein |
| Alto GF | 2009 bis 2014 |  | ja | nein | nein | nein | ja | teils |
| Swift SA | 1983 bis 1989 |  | nein | nein |  |  |  |  |
| Swift AA | 1989 bis 2003 |  | teils | nein | ja |  | ja | nein |
| Swift RS | 2004 bis 2010 |  | ja | nein | ja | nein | ja | teils |
| Swift FZ | 2010 bis 2017 |  | ja | nein | ja | nein | ja | teils |
| Swift AZ | 2017 bis 2024 |  | ja | nein | ja | nein | ja | teils |
| Swift AZH | ab 2024 |  | ja | nein | ja | nein | ja | teils |
| Vitara ET | 1988 bis 1998 |  | nein | nein | ja |  | ja | nein |
| Grand Vitara FT | 1998 bis 2005 |  | nein | nein | nein |  | ja | nein |
| Grand Vitara JT | 2005 bis 2015 |  | nein | nein | teils | nein | ja | teils |
| Vitara LY | ab 2015 |  | ja | nein | ja | nein | ja | teils |
| e Vitara I | ab 2025 |  | ja |  | nein | nein | ja | teils |
| X-90 LB | 1995 bis 1998 |  | ja | nein | nein |  | ja | nein |
| Jimny JB43 | 1998 bis 2018 |  | ja | nein | ja | nein | ja | nein |
| Jimny JB74 | ab 2018 |  | ja | nein | ja | nein | ja | teils |
| Baleno EG | 1995 bis 2002 |  | teils | nein | nein |  | ja | nein |
| Baleno EW | 2016 bis 2019 |  | ja | nein | ja | nein | ja | teils |
| Liana ER | 2001 bis 2007 |  | teils | nein | nein |  | ja | nein |
| Ignis FH | 2000 bis 2008 |  | nein | nein | nein | nein | ja | nein |
| Ignis MF | ab 2016 |  | ja | nein | nein | nein | ja | teils |
| Wagon R+ MM | 1997 bis 2008 |  | teils | nein | nein | nein | ja | nein |
| Splash EX | 2008 bis 2014 |  | ja | nein | ja | nein | ja | teils |
| SX4 EY | 2006 bis 2014 |  | ja | nein | ja | nein | ja | teils |
| SX4 S-Cross JY | 2013 bis 2021 |  | nein | nein | nein | nein | ja | teils |
| S-Cross JY2 | ab 2021 |  | nein | nein | nein | nein | ja | teils |
| Celerio LF | 2014 bis 2020 |  | ja | nein | nein | nein | ja | teils |
| Kizashi RE | 2009 bis 2016 |  | ja | nein | nein | nein | ja | teils |
| Cappuccino EA11R | 1991 bis 1998 |  | ja | nein | nein |  | ja | nein |
| Across AXAP54 | 2020 bis 2026 |  | ja | nein | nein | nein | ja | teils |
| Across II | ab 2026 |  | nein | nein | nein | nein | ja | nein |
| Swace ZWE211 | ab 2020 |  | ja | nein | nein | nein | ja | teils |
| Fronx I | ab 2023 |  | nein | nein | nein | nein | ja | nein |
| APV I | 2004 bis 2015 |  | nein | nein | nein | nein | ja | nein |
| Carry FD | 1999 bis 2006 |  | nein | nein | nein |  | ja | nein |
| Forenza I | 2004 bis 2008 |  | nein | nein | nein | nein | ja | nein |
| Reno I | 2005 bis 2008 |  | nein | nein | nein | nein | ja | nein |
| Verona I | 2004 bis 2006 |  | nein | nein | nein |  | ja | nein |
| XL7 II | 2007 bis 2009 |  | nein | nein | nein | nein | ja | nein |
| Equator I | 2009 bis 2012 |  | nein | nein | nein | nein | ja | nein |

</details>

<details><summary>Talbot (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Horizon I | 1977 bis 1987 |  | ja | nein |  |  |  |  |
| Samba I | 1981 bis 1986 |  | teils | nein |  |  |  |  |
| Solara I | 1980 bis 1986 |  | teils | nein |  |  |  |  |

</details>

<details><summary>Tata (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Tiago I | ab 2016 |  | ja | nein | nein | nein | nein | teils |
| Nexon I | ab 2017 |  | ja | nein | nein | nein | nein | teils |
| Harrier I | ab 2019 |  | nein | nein | nein | nein | nein | teils |
| Safari II | ab 2021 |  | ja | nein | nein | nein | nein | teils |
| Punch I | ab 2021 |  | ja | nein | nein | nein | nein | teils |
| Curvv I | ab 2024 |  | nein | nein | nein | nein | nein | teils |

</details>

<details><summary>Tesla (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Roadster I | 2008 bis 2012 |  | ja |  |  |  |  |  |
| Model S I | ab 2012 |  | ja |  |  |  |  |  |
| Model X I | ab 2015 |  | ja |  |  |  |  |  |
| Model 3 I | ab 2017 |  | ja |  |  |  |  |  |
| Model Y I | ab 2020 |  | ja |  |  |  |  |  |
| Cybertruck I | ab 2023 |  | ja |  |  |  |  |  |
| Cybercab I | ab 2026 |  | nein |  |  |  |  |  |

</details>

<details><summary>Toyota (145)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Corolla E70 | 1979 bis 1983 |  | nein | nein |  |  |  |  |
| Corolla E80 | 1983 bis 1987 |  | nein | nein |  |  |  |  |
| Corolla E90 | 1987 bis 1992 |  | nein | nein |  |  |  |  |
| Corolla E100 | 1991 bis 1997 |  | nein | nein | ja |  | ja | nein |
| Corolla E110 | 1995 bis 2002 |  | teils | nein | ja |  | ja | teils |
| Corolla E120 | 2000 bis 2007 |  | ja | ja | ja |  | ja | ja |
| Corolla E140 | 2006 bis 2013 |  | teils | nein | ja | ja | ja | ja |
| Corolla E170 | 2013 bis 2019 |  | ja | nein | ja | ja | ja | ja |
| Corolla E210 | ab 2018 |  | nein | nein | ja | ja | ja | ja |
| Corolla Verso AR10 | 2001 bis 2009 |  | teils | nein | nein | ja | ja | teils |
| Verso AR20 | 2009 bis 2018 |  | ja | nein | nein | ja | ja | teils |
| Verso-S I | 2011 bis 2016 |  | ja | nein | nein | ja | ja | nein |
| Auris E150 | 2006 bis 2012 |  | ja | ja | ja | ja | ja | ja |
| Auris E180 | 2012 bis 2018 |  | ja | nein | ja | ja | ja | ja |
| Starlet P80 | 1989 bis 1996 |  | nein | nein |  |  |  |  |
| Starlet P90 | 1996 bis 1999 |  | teils | nein | nein |  | ja | nein |
| Yaris XP10 | 1999 bis 2005 |  | teils | nein | ja |  | ja | ja |
| Yaris XP90 | 2005 bis 2011 |  | nein | ja | ja | ja | ja | ja |
| Yaris XP130 | 2011 bis 2020 |  | ja | nein | ja | ja | ja | ja |
| Yaris XP210 | ab 2020 |  | ja | nein | ja | ja | ja | ja |
| Yaris Cross XP210 | ab 2021 |  | ja | nein | ja | ja | ja | teils |
| Aygo AB10 | 2005 bis 2014 |  | ja | nein | ja | ja | ja | ja |
| Aygo AB40 | 2014 bis 2022 |  | ja | nein | ja | ja | ja | ja |
| Aygo X AB70 | ab 2022 |  | ja | nein | nein | ja | ja | teils |
| iQ AJ10 | 2008 bis 2015 |  | ja | nein | nein | ja | ja | teils |
| Urban Cruiser XP110 | 2008 bis 2014 |  | ja | nein | nein | ja | ja | teils |
| Urban Cruiser II | ab 2026 |  | ja |  | nein | ja | ja | nein |
| Carina E | 1992 bis 1997 |  | teils | nein | nein |  | ja | nein |
| Avensis T220 | 1997 bis 2003 |  | teils | nein | nein |  | ja | teils |
| Avensis T250 | 2003 bis 2009 |  | nein | nein | nein | ja | ja | teils |
| Avensis T270 | 2009 bis 2018 |  | ja | nein | nein | ja | ja | teils |
| Camry XV10 | 1991 bis 1996 |  | nein | nein |  |  |  |  |
| Camry XV20 | 1996 bis 2001 |  | teils | nein | ja |  | ja | teils |
| Camry XV30 | 2001 bis 2006 |  | nein | nein | ja |  | ja | teils |
| Camry XV40 | 2006 bis 2011 |  | nein | nein | ja | ja | ja | teils |
| Camry XV50 | 2011 bis 2017 |  | nein | nein | ja | ja | ja | teils |
| Camry XV70 | 2017 bis 2024 |  | ja | nein | ja | ja | ja | teils |
| Camry XV80 | ab 2024 |  | nein | nein | ja | ja | ja | teils |
| Celica T160 | 1985 bis 1989 |  | nein | nein |  |  |  |  |
| Celica T180 | 1989 bis 1993 |  | nein | nein |  |  |  |  |
| Celica T200 | 1993 bis 1999 |  | nein | nein | nein |  | ja | nein |
| Celica T230 | 1999 bis 2006 |  | teils | nein | nein |  | ja | teils |
| Supra A70 | 1986 bis 1993 |  | ja | nein |  |  |  |  |
| Supra A80 | 1993 bis 2002 |  | ja | nein | ja |  | ja | nein |
| Supra A90 | ab 2019 |  | ja | nein | ja | ja | ja | teils |
| MR2 W10 | 1984 bis 1989 |  | nein | nein |  |  |  |  |
| MR2 W20 | 1989 bis 1999 |  | teils | nein | nein |  | ja | nein |
| MR2 W30 | 1999 bis 2007 |  | teils | nein | nein |  | ja | teils |
| GT86 ZN6 | 2012 bis 2021 |  | ja | nein | ja | ja | ja | teils |
| GR86 ZN8 | ab 2021 |  | ja | nein | ja | ja | ja | teils |
| RAV4 XA10 | 1994 bis 2000 |  | teils | nein | ja |  | ja | nein |
| RAV4 XA20 | 2000 bis 2005 |  | nein | nein | ja |  | ja | ja |
| RAV4 XA30 | 2005 bis 2012 |  | ja | nein | ja | ja | ja | ja |
| RAV4 XA40 | 2012 bis 2018 |  | ja | nein | ja | ja | ja | ja |
| RAV4 XA50 | 2018 bis 2025 |  | ja | nein | ja | ja | ja | ja |
| RAV4 XA60 | ab 2025 |  | nein | nein | ja | ja | ja | teils |
| C-HR AX10 | 2016 bis 2023 |  | ja | nein | ja | ja | ja | ja |
| C-HR AX20 | ab 2023 |  | ja | nein | ja | ja | ja | teils |
| Prius XW10 | 1997 bis 2003 |  | teils | nein | ja |  | ja | teils |
| Prius XW20 | 2003 bis 2009 |  | ja | nein | ja | ja | ja | teils |
| Prius XW30 | 2009 bis 2015 |  | ja | nein | ja | ja | ja | ja |
| Prius XW50 | 2015 bis 2022 |  | ja | nein | ja | ja | ja | ja |
| Prius XW60 | ab 2022 |  | ja | nein | ja | ja | ja | teils |
| Prius+ ZVW40 | 2011 bis 2021 |  | ja | nein | teils | ja | ja | teils |
| Previa XR10 | 1990 bis 2000 |  | nein | nein | nein |  | ja | nein |
| Previa XR30 | 2000 bis 2006 |  | nein | nein | nein |  | ja | teils |
| Picnic XM10 | 1996 bis 2001 |  | ja | nein | nein |  | ja | nein |
| Land Cruiser J70 | ab 1984 |  | nein | nein | ja | ja | ja | nein |
| Land Cruiser J80 | 1990 bis 1997 |  | teils | nein | ja |  | ja | nein |
| Land Cruiser J100 | 1998 bis 2007 |  | teils | nein | ja |  | ja | teils |
| Land Cruiser J200 | 2007 bis 2021 |  | teils | nein | ja | ja | ja | teils |
| Land Cruiser J300 | ab 2021 |  | teils | nein | ja | ja | ja | teils |
| Land Cruiser Prado J90 | 1996 bis 2002 |  | nein | nein | nein |  | ja | nein |
| Land Cruiser Prado J120 | 2002 bis 2009 |  | nein | nein | nein | ja | ja | teils |
| Land Cruiser Prado J150 | 2009 bis 2023 |  | nein | nein | nein | ja | ja | teils |
| Land Cruiser J250 | ab 2023 |  | nein | nein | ja | ja | ja | teils |
| Hilux N80 | 1988 bis 1997 |  | nein | nein | ja |  | ja | nein |
| Hilux N140 | 1997 bis 2005 |  | nein | nein | ja |  | ja | nein |
| Hilux AN10 | 2004 bis 2015 |  | ja | nein | ja | ja | ja | teils |
| Hilux AN120 | 2015 bis 2026 |  | ja | nein | ja | ja | ja | teils |
| Hilux IX | ab 2026 |  | nein | nein | ja | ja | ja | nein |
| Proace I | 2013 bis 2016 |  | ja | nein | nein | ja | ja | nein |
| Proace II | ab 2016 |  | ja | nein | nein | ja | ja | nein |
| Mirai JPD10 | 2014 bis 2020 |  | ja |  | ja | ja | ja | teils |
| Mirai JPD20 | ab 2020 |  | ja |  | ja | ja | ja | teils |
| bZ4X EA10 | ab 2022 |  | ja |  | ja | ja | ja | teils |
| C-HR+ I | ab 2026 |  | ja |  | nein | ja | ja | nein |
| bZ4X Touring I | ab 2026 |  | ja |  | nein | ja | ja | nein |
| Tacoma N140 | 1995 bis 2004 |  | nein | nein | ja |  | ja | nein |
| Tacoma N220 | 2004 bis 2015 |  | nein | nein | ja | ja | ja | teils |
| Tacoma N300 | 2015 bis 2023 |  | nein | nein | ja | ja | ja | teils |
| Tacoma N400 | ab 2023 |  | nein | nein | ja | ja | ja | teils |
| Tundra XK30 | 1999 bis 2006 |  | nein | nein | ja |  | ja | teils |
| Tundra XK50 | 2007 bis 2021 |  | nein | nein | ja | ja | ja | teils |
| Tundra XK70 | ab 2021 |  | nein | nein | ja | ja | ja | teils |
| Sienna XL10 | 1997 bis 2003 |  | nein | nein | teils |  | ja | teils |
| Sienna XL20 | 2003 bis 2010 |  | nein | nein | ja | ja | ja | teils |
| Sienna XL30 | 2010 bis 2020 |  | nein | nein | ja | ja | ja | teils |
| Sienna XL40 | ab 2020 |  | nein | nein | ja | ja | ja | teils |
| 4Runner N180 | 1995 bis 2002 |  | nein | nein | ja |  | ja | teils |
| 4Runner N210 | 2002 bis 2009 |  | nein | nein | ja | ja | ja | teils |
| 4Runner N280 | 2009 bis 2024 |  | nein | nein | ja | ja | ja | teils |
| 4Runner N500 | ab 2024 |  | nein | nein | ja | ja | ja | teils |
| Sequoia XK30 | 2000 bis 2007 |  | nein | nein | ja |  | ja | teils |
| Sequoia XK60 | 2007 bis 2022 |  | nein | nein | ja | ja | ja | teils |
| Sequoia XK80 | ab 2022 |  | nein | nein | ja | ja | ja | teils |
| Highlander XU20 | 2000 bis 2007 |  | nein | nein | teils |  | ja | teils |
| Highlander XU40 | 2007 bis 2013 |  | ja | nein | ja | ja | ja | teils |
| Highlander XU50 | 2013 bis 2019 |  | nein | nein | ja | ja | ja | teils |
| Highlander XU70 | ab 2019 |  | ja | nein | ja | ja | ja | teils |
| FJ Cruiser XJ10 | 2006 bis 2014 |  | ja | nein | ja | ja | ja | teils |
| Venza AV10 | 2008 bis 2015 |  | nein | nein | teils | ja | ja | teils |
| Matrix E130 | 2002 bis 2008 |  | nein | nein | teils | ja | ja | teils |
| Matrix E140 | 2008 bis 2013 |  | nein | nein | ja | ja | ja | teils |
| Avalon XX20 | 1999 bis 2004 |  | nein | nein | ja |  | ja | teils |
| Avalon XX30 | 2004 bis 2012 |  | nein | nein | ja | ja | ja | teils |
| Avalon XX50 | 2018 bis 2022 |  | nein | nein | ja | ja | ja | teils |
| Venza II | 2021 bis 2024 |  | nein | nein | ja | ja | ja | nein |
| Corolla Cross I | ab 2022 |  | ja | nein | ja | ja | ja | nein |
| Crown XVI | ab 2023 |  | nein | nein | ja | ja | ja | nein |
| Crown Signia I | ab 2025 |  | ja | nein | nein | ja | ja | nein |
| Grand Highlander I | ab 2024 |  | ja | nein | ja | ja | ja | nein |
| Yaris iA I | 2017 bis 2018 |  | nein | nein | ja | ja | ja | nein |
| Fortuner AN50 | 2005 bis 2015 |  | nein | nein | ja | ja | ja | nein |
| Fortuner AN150 | ab 2015 |  | nein | nein | ja | ja | ja | nein |
| Hiace H200 | 2004 bis 2019 |  | nein | nein | ja | ja | ja | nein |
| Hiace H300 | ab 2019 |  | nein | nein | ja | ja | ja | nein |
| Vios XP90 | 2007 bis 2013 |  | nein | nein | ja | ja | ja | nein |
| Vios XP150 | 2013 bis 2023 |  | nein | nein | ja | ja | ja | nein |
| Veloz W100 | ab 2021 |  | nein | nein | ja | ja | ja | nein |
| Allion T240 | 2001 bis 2007 |  | nein | nein | ja |  | ja | nein |
| Allion T260 | 2007 bis 2021 |  | nein | nein | ja | ja | ja | nein |
| Aqua P10 | 2011 bis 2021 |  | nein | nein | ja | ja | ja | nein |
| Aqua XP210 | ab 2021 |  | nein | nein | ja | ja | ja | nein |
| Hiace H100 | 1989 bis 2004 |  | nein | nein | teils |  | ja | nein |
| Hiace XH10 | 1995 bis 2012 |  | nein | nein | teils | ja | ja | nein |
| Previa XR50 | 2006 bis 2019 |  | nein | nein | nein | ja | ja | nein |
| Avensis Verso M20 | 2001 bis 2009 |  | nein | nein | nein | ja | ja | nein |
| Aurion XV40 | 2006 bis 2012 |  | nein | nein | nein | ja | ja | nein |
| Prius c NHP10 | 2011 bis 2021 |  | nein | nein | nein | ja | ja | nein |
| T100 I | 1993 bis 1998 |  | nein | nein | nein |  | ja | nein |
| Avalon XX10 | 1995 bis 1999 |  | nein | nein | ja |  | ja | nein |
| Avalon XX40 | 2013 bis 2018 |  | nein | nein | ja | ja | ja | nein |
| Camry Solara I | 1999 bis 2003 |  | nein | nein | nein |  | ja | nein |
| Camry Solara II | 2004 bis 2008 |  | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Trabant (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 601 P601 | 1964 bis 1990 |  | ja | nein |  |  |  |  |
| 1.1 P1.1 | 1989 bis 1991 |  | teils | nein |  |  |  |  |

</details>

<details><summary>VinFast (9)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Fadil I | 2019 bis 2022 |  | nein | nein | nein | nein | nein | teils |
| Lux A2.0 I | 2019 bis 2022 |  | teils | nein | nein | nein | nein | teils |
| Lux SA2.0 I | 2019 bis 2022 |  | teils | nein | nein | nein | nein | teils |
| VF e34 I | 2021 bis 2023 |  | nein |  | nein | nein | nein | teils |
| VF 8 I | ab 2022 |  | ja |  | nein | nein | nein | teils |
| VF 9 I | ab 2023 |  | nein |  | nein | nein | nein | teils |
| VF 6 I | ab 2023 |  | ja |  | nein | nein | nein | teils |
| VF 3 I | ab 2024 |  | nein |  | nein | nein | nein | teils |
| VF 7 I | ab 2025 |  | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Volkswagen (97)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Käfer Typ 1 | 1938 bis 2003 | nein | teils | nein |  |  |  |  |
| Golf I | 1974 bis 1983 | ja | ja | nein |  |  |  |  |
| Golf Cabriolet I | 1979 bis 1993 | ja | nein | nein |  |  |  |  |
| Golf II | 1983 bis 1992 | ja | ja | nein |  |  |  |  |
| Golf III | 1991 bis 1998 | ja | ja | nein | ja |  | ja | nein |
| Golf Variant III | 1993 bis 1999 | ja | nein | nein | nein |  | ja | nein |
| Golf Cabriolet III | 1993 bis 2002 | ja | nein | nein | nein |  | ja | nein |
| Golf IV | 1997 bis 2006 | ja | ja | ja | ja |  | ja | ja |
| Golf V | 2003 bis 2009 | ja | ja | ja | ja | ja | ja | ja |
| Golf Plus I | 2005 bis 2014 | ja | ja | nein | nein | ja | ja | ja |
| Golf VI | 2008 bis 2013 | ja | ja | ja | ja | ja | ja | ja |
| Golf Variant VI | 2009 bis 2013 | ja | nein | nein | nein | ja | ja | teils |
| Golf Cabriolet VI | 2011 bis 2016 | nein | nein | nein | nein | ja | ja | teils |
| Golf VII | 2012 bis 2020 | ja | ja | ja | ja | ja | ja | ja |
| Golf Sportsvan I | 2014 bis 2020 | ja | ja | nein | nein | ja | ja | teils |
| Golf VIII | ab 2019 | ja | ja | ja | ja | ja | ja | ja |
| Jetta I | 1979 bis 1984 | ja | ja | nein |  |  |  |  |
| Jetta II | 1984 bis 1992 | ja | teils | nein |  |  |  |  |
| Vento III | 1991 bis 1998 | ja | teils | nein | nein |  | ja | nein |
| Bora IV | 1998 bis 2005 | ja | teils | nein | nein |  | ja | teils |
| Jetta V | 2005 bis 2010 | ja | ja | nein | ja | ja | ja | teils |
| Jetta VI | 2010 bis 2018 | ja | teils | nein | ja | ja | ja | teils |
| Jetta VII | ab 2018 | ja | teils | nein | ja | ja | ja | teils |
| Polo I | 1975 bis 1981 | ja | ja | nein |  |  |  |  |
| Polo II | 1981 bis 1994 | ja | teils | nein |  |  |  |  |
| Polo III | 1994 bis 2001 | ja | ja | nein | ja |  | ja | nein |
| Polo Classic III | 1995 bis 2001 | ja | teils | nein | nein |  | ja | nein |
| Polo IV | 2001 bis 2009 | ja | ja | ja | ja | ja | ja | nein |
| Polo V | 2009 bis 2017 | ja | ja | ja | ja | ja | ja | ja |
| Polo VI | ab 2017 | ja | ja | ja | ja | ja | ja | ja |
| Passat B2 | 1980 bis 1988 | ja | ja | nein |  |  |  |  |
| Passat B3 | 1988 bis 1993 | ja | teils | nein |  |  |  |  |
| Passat B4 | 1993 bis 1997 | ja | teils | nein | ja |  | ja | nein |
| Passat B5 | 1996 bis 2005 | ja | nein | ja | ja |  | ja | nein |
| Passat B6 | 2005 bis 2010 | ja | teils | ja | ja | ja | ja | ja |
| Passat B7 | 2010 bis 2015 | ja | teils | ja | ja | ja | ja | ja |
| Passat B8 | 2014 bis 2023 | ja | ja | ja | ja | ja | ja | ja |
| Passat B9 | ab 2023 | ja | ja | nein | ja | ja | ja | ja |
| Passat NMS I | 2011 bis 2022 | ja | teils | nein | nein | ja | ja | teils |
| Atlas I | ab 2017 | ja | ja | nein | ja | ja | ja | teils |
| Atlas Cross Sport I | ab 2019 | ja | nein | nein | nein | ja | ja | teils |
| Routan I | 2008 bis 2014 | nein | ja | nein | nein | ja | ja | nein |
| Taos I | ab 2022 | ja | teils | nein | ja | ja | ja | nein |
| Passat CC I | 2008 bis 2016 | ja | teils | nein | ja | ja | ja | teils |
| Arteon I | ab 2017 | ja | ja | nein | teils | ja | ja | ja |
| Phaeton I | 2002 bis 2016 | ja | teils | nein | nein | ja | ja | nein |
| Corrado I | 1988 bis 1995 | ja | ja | nein |  |  |  |  |
| Scirocco I | 1974 bis 1981 | ja | ja | nein |  |  |  |  |
| Scirocco II | 1981 bis 1992 | ja | ja | nein |  |  |  |  |
| Scirocco III | 2008 bis 2017 | ja | ja | nein | ja | ja | ja | teils |
| Lupo I | 1998 bis 2005 | ja | ja | nein | nein |  | ja | nein |
| Fox I | 2005 bis 2011 | ja | ja | nein | nein | ja | ja | nein |
| up! I | 2011 bis 2023 | ja | ja | nein | ja | ja | ja | ja |
| New Beetle I | 1997 bis 2010 | ja | ja | nein | nein | ja | ja | nein |
| New Beetle Cabriolet I | 2002 bis 2010 | ja | ja | nein | nein | ja | ja | nein |
| Beetle II | 2011 bis 2019 | ja | teils | nein | ja | ja | ja | teils |
| Eos I | 2006 bis 2015 | ja | ja | nein | nein | ja | ja | teils |
| Touran I | 2003 bis 2015 | ja | ja | ja | ja | ja | ja | ja |
| Touran II | ab 2015 | ja | ja | nein | ja | ja | ja | ja |
| Sharan I | 1995 bis 2010 | ja | nein | nein | ja | ja | ja | nein |
| Sharan II | 2010 bis 2022 | ja | ja | nein | ja | ja | ja | ja |
| Touareg I | 2002 bis 2010 | ja | ja | nein | ja | ja | ja | nein |
| Touareg II | 2010 bis 2018 | ja | ja | nein | ja | ja | ja | teils |
| Touareg III | ab 2018 | ja | ja | nein | ja | ja | ja | teils |
| Tiguan I | 2007 bis 2016 | ja | ja | ja | ja | ja | ja | ja |
| Tiguan II | 2016 bis 2024 | ja | ja | ja | ja | ja | ja | ja |
| Tiguan III | ab 2024 | ja | ja | nein | ja | ja | ja | ja |
| Tayron I | ab 2024 | ja | ja | nein | ja | ja | ja | teils |
| T-Roc I | 2017 bis 2025 | ja | ja | nein | ja | ja | ja | ja |
| T-Roc II | ab 2025 | ja | nein | nein | ja | ja | ja | nein |
| T-Cross I | ab 2018 | ja | ja | nein | ja | ja | ja | ja |
| Taigo I | ab 2021 | ja | ja | nein | ja | ja | ja | teils |
| ID.3 I | ab 2019 | ja | ja |  | teils | ja | ja | teils |
| ID.4 I | ab 2020 | ja | ja |  | ja | ja | ja | teils |
| ID.5 I | ab 2021 | ja | ja |  | teils | ja | ja | teils |
| ID.7 I | ab 2023 | ja | ja |  | teils | ja | ja | teils |
| ID. Buzz I | ab 2022 | ja | ja |  | ja | ja | ja | teils |
| Caddy I | 1979 bis 1992 | ja | nein | nein |  |  |  |  |
| Caddy II | 1995 bis 2004 | ja | nein | nein | teils |  | ja | nein |
| Caddy III | 2003 bis 2020 | ja | ja | ja | ja | ja | ja | ja |
| Caddy V | ab 2020 | ja | ja | nein | ja | ja | ja | ja |
| Transporter T3 | 1979 bis 1992 | ja | teils | nein |  |  |  |  |
| Transporter T4 | 1990 bis 2003 | ja | teils | nein | ja |  | ja | nein |
| Transporter T5 | 2003 bis 2015 | ja | ja | ja | ja | ja | ja | ja |
| Transporter T6 | 2015 bis 2019 | ja | ja | nein | ja | ja | ja | ja |
| Transporter T6.1 | 2019 bis 2024 | ja | ja | nein | ja | ja | ja | ja |
| Transporter VII | ab 2024 | ja | ja | nein | ja | ja | ja | nein |
| Multivan T7 | ab 2021 | ja | ja | nein | ja | ja | ja | teils |
| LT I | 1975 bis 1996 | nein | nein | nein |  |  |  |  |
| LT II | 1996 bis 2006 | ja | nein | nein | nein |  | ja | nein |
| Crafter I | 2006 bis 2016 | ja | ja | nein | ja | ja | ja | teils |
| Crafter II | ab 2016 | ja | ja | nein | ja | ja | ja | teils |
| Amarok I | 2010 bis 2020 | ja | ja | nein | ja | ja | ja | teils |
| Amarok II | ab 2022 | nein | ja | nein | ja | ja | ja | teils |
| ID. Polo I | ab 2026 | ja | ja |  | nein | ja | ja | nein |
| ID. Cross I | ab 2026 | ja | ja |  | nein | ja | ja | nein |
| Virtus I | ab 2018 | nein | nein | nein | ja | ja | ja | nein |

</details>

<details><summary>Volvo (31)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 240 I | 1974 bis 1993 |  | teils | nein |  |  |  |  |
| 340 I | 1976 bis 1991 |  | teils | nein |  |  |  |  |
| 740 I | 1982 bis 1992 |  | teils | nein |  |  |  |  |
| 760 I | 1982 bis 1990 |  | teils | nein |  |  |  |  |
| 940 I | 1990 bis 1998 |  | nein | nein | nein |  | ja | nein |
| 480 I | 1986 bis 1995 |  | ja | nein |  |  |  |  |
| 440 I | 1987 bis 1996 |  | ja | nein |  |  |  |  |
| 850 I | 1991 bis 1997 |  | teils | nein | nein |  | ja | nein |
| S40 I | 1995 bis 2004 |  | teils | nein | ja |  | ja | nein |
| S70 I | 1996 bis 2000 |  | ja | nein | nein |  | ja | nein |
| S80 I | 1998 bis 2006 |  | ja | nein | nein |  | ja | nein |
| V70 II | 2000 bis 2007 |  | ja | nein | nein |  | ja | nein |
| S60 I | 2000 bis 2009 |  | nein | nein | ja | ja | ja | nein |
| C70 II | 2006 bis 2013 |  | ja | nein | nein | ja | ja | nein |
| S40 II | 2004 bis 2012 |  | teils | nein | ja | ja | ja | nein |
| C30 I | 2006 bis 2013 |  | ja | nein | nein | ja | ja | nein |
| XC90 I | 2002 bis 2014 |  | ja | nein | ja | ja | ja | nein |
| XC90 II | ab 2015 |  | ja | nein | teils | ja | ja | nein |
| XC60 I | 2008 bis 2017 |  | ja | nein | ja | ja | ja | ja |
| XC60 II | ab 2017 |  | ja | nein | ja | ja | ja | ja |
| S80 II | 2006 bis 2016 |  | ja | nein | teils | ja | ja | nein |
| V70 III | 2007 bis 2016 |  | ja | nein | nein | ja | ja | ja |
| S60 II | 2010 bis 2018 |  | ja | nein | ja | ja | ja | ja |
| V40 II | 2012 bis 2019 |  | ja | nein | ja | ja | ja | ja |
| S90 II | ab 2016 |  | ja | nein | teils | ja | ja | nein |
| S60 III | ab 2018 |  | ja | nein | ja | ja | ja | nein |
| XC40 I | ab 2017 |  | ja | nein | ja | ja | ja | nein |
| EX30 I | ab 2023 |  | ja |  | nein | ja | ja | nein |
| EX90 I | ab 2024 |  | ja |  | nein | ja | ja | nein |
| ES90 I | ab 2025 |  | ja |  | nein | ja | ja | teils |
| EX60 I | ab 2026 |  | ja |  | nein | ja | ja | nein |

</details>

<details><summary>Voyah (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Free I | ab 2021 |  | ja | nein | nein | nein | nein | teils |
| Dreamer I | ab 2022 |  | teils | nein | nein | nein | nein | teils |
| Courage I | ab 2024 |  | ja |  | nein | nein | nein | teils |

</details>

<details><summary>Wartburg (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 353 353 | 1966 bis 1988 |  | teils | nein |  |  |  |  |
| 1.3 1.3 | 1988 bis 1991 |  | ja | nein |  |  |  |  |

</details>

<details><summary>Wuling (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Hongguang Mini EV I | ab 2020 |  | ja |  | nein | nein | nein | teils |
| Air EV I | ab 2022 |  | ja |  | nein | nein | nein | teils |
| Bingo I | ab 2023 |  | nein |  | nein | nein | nein | teils |

</details>

<details><summary>Xiaomi (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| SU7 I | ab 2024 |  | ja |  | nein | nein | nein | teils |
| YU7 I | ab 2025 |  | ja |  | nein | nein | nein | teils |

</details>

<details><summary>Xpeng (10)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| G3 I | 2018 bis 2023 |  | teils |  | nein | nein | nein | teils |
| P7 I | ab 2020 |  | ja |  | nein | nein | nein | teils |
| P5 I | ab 2021 |  | ja |  | nein | nein | nein | teils |
| G9 I | ab 2022 |  | ja |  | nein | nein | nein | teils |
| G6 I | ab 2023 |  | ja |  | nein | nein | nein | teils |
| X9 I | ab 2023 |  | ja |  | nein | nein | nein | teils |
| Mona M03 I | ab 2024 |  | ja |  | nein | nein | nein | teils |
| P7+ I | ab 2024 |  | ja |  | nein | nein | nein | teils |
| G7 I | ab 2025 |  | nein |  | nein | nein | nein | teils |
| L03 I | ab 2026 |  | ja |  | nein | nein | nein | nein |

</details>

<details><summary>Zeekr (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 001 I | ab 2021 |  | ja |  | nein | nein | nein | teils |
| 009 I | ab 2022 |  | teils |  | nein | nein | nein | teils |
| X I | ab 2023 |  | ja |  | nein | nein | nein | teils |
| 7X I | ab 2024 |  | ja |  | nein | nein | nein | teils |
| 7GT I | ab 2026 |  | ja |  | nein | nein | nein | nein |

</details>
