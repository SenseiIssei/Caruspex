# Abdeckung: was Caruspex über welches Auto weiß

Geschrieben von `tools/coverage.py` aus den Dateien im Repo, nicht von Hand ändern. Nach neuen Daten: `py -I tools/coverage.py`.

| Stand | Anzahl |
|---|---:|
| Marken im Katalog (Pkw und Transporter) | 552 |
| Modelle | 5.593 |
| Baureihen | 8.328 |
| Baureihen, die 2024 oder später gebaut werden | 2.069 |
| Modelljahre (Baureihe mal Baujahr, bis 2027) | 64.149 |
| OBDb: Autos mit Werten | 643 |
| OBDb: Werte | 185.812 |

## Übersicht

Anteil der Baureihen, für die etwas da ist. "Gewichtet" zählt jede Baureihe so oft, wie sie auf der Straße ist: Europa steht für die Niederlande und das Vereinigte Königreich, USA für die Unfallstichprobe der NHTSA. Baureihen, bei denen die Frage nicht passt (ein E-Auto hat keinen Motorcode), zählen nicht mit.

| Was | alle Baureihen | gebaut ab 2024 | gewichtet Europa | gewichtet USA | zählt für |
|---|---:|---:|---:|---:|---:|
| Baureihe aus der VIN | 43 % | 40 % | 99 % | 100 % | 6699 |
| Maße | 19 % | 28 % | 90 % | 44 % | 8328 |
| Motorcodes | 1 % | 0 % | 17 % | 3 % | 7728 |
| OBDb-Werte | 23 % | 22 % | 75 % | 93 % | 5221 |
| Steuergeräte | 53 % | 46 % | 97 % | 100 % | 4365 |
| Herstellercodes | 53 % | 42 % | 76 % | 100 % | 5221 |
| OBD-Buchse | 15 % | 13 % | 65 % | 57 % | 5221 |

Der Katalog selbst kennt 99,2 % der gezählten Autos in Europa und 99,2 % in den USA (Baujahre ab 1990).

## Lückenliste

### Fehlende Baureihen und Modelljahre

Autos aus den Zähldaten, zu denen der Katalog nichts hat. "Name" heißt: kein Modell passt. "Jahr" heißt: das Modell ist da, aber keine Baureihe für dieses Baujahr. Anteile je 1.000 Autos.

Neu zugelassen oder angeboten ab 2024 (23, die häufigsten 60):

| Marke | Name | Fehlt | Europa | USA | zuletzt NL | zuletzt EPA |
|---|---|---|---:|---:|---:|---:|
| Volkswagen | BUSINESS VAN | Name | 0,04 | 0,00 | 2026 |  |
| Ford | BUSINESS VAN | Name | 0,02 | 0,00 | 2025 |  |
| Fiat | 500 | Jahr | 0,02 | 0,00 | 2026 |  |
| Volkswagen | VENTJE | Name | 0,01 | 0,00 | 2024 |  |
| Maxus | EDELIVER 7 | Name | 0,01 | 0,00 | 2026 |  |
| Porsche | 718 | Name | 0,01 | 0,00 |  | 2025 |
| Seres | 3 | Name | 0,01 | 0,00 | 2025 |  |
| FAW | E-HS9 | Name | 0,01 | 0,00 | 2025 |  |
| DFSK | E5 | Name | 0,01 | 0,00 | 2026 |  |
| Maxus | EDELIVER 5 | Name | 0,00 | 0,00 | 2025 |  |
| Farizon | V7E | Name | 0,00 | 0,00 | 2026 |  |
| Porsche | 718 SPYDER RS | Name | 0,00 | 0,00 | 2024 |  |
| Volkswagen | E-VENTJE | Name | 0,00 | 0,00 | 2026 |  |
| Iveco | IGLOOCAR | Name | 0,00 | 0,00 | 2024 |  |
| Volkswagen | up! | Jahr | 0,00 | 0,00 | 2025 |  |
| BMW | 4er Gran Coupé | Jahr | 0,00 | 0,00 |  | 2027 |
| Bentley | SUPERSPORTS | Name | 0,00 | 0,00 |  | 2027 |
| BMW | 8 SERIES | Name | 0,00 | 0,00 |  | 2025 |
| BMW | X7 | Name | 0,00 | 0,00 |  | 2026 |
| Bugatti | NEVERA | Name | 0,00 | 0,00 |  | 2026 |
| Maserati | GT2 STRADALE | Name | 0,00 | 0,00 |  | 2027 |
| Mercedes-Benz | S-CLASS | Name | 0,00 | 0,00 |  | 2027 |
| Volkswagen | GOLF/GTI | Name | 0,00 | 0,00 |  | 2026 |

Ältere (23, die häufigsten 25):

| Marke | Name | Fehlt | Europa | USA | zuletzt NL | zuletzt EPA |
|---|---|---|---:|---:|---:|---:|
| BMW | ALPINA | Name | 0,01 | 0,00 |  |  |
| Peugeot | E-TRAVELLER ACTIVE | Name | 0,01 | 0,00 |  |  |
| Shineray | EX5 | Name | 0,01 | 0,00 |  |  |
| Volkswagen | GRAND CALIFORNIA | Name | 0,00 | 0,00 |  |  |
| MG | IM6 LAUNCH EDITION AWD | Name | 0,00 | 0,00 |  |  |
| Changan | DEEPAL S07 EV | Name | 0,00 | 0,00 |  |  |
| Mercedes-Benz | HYMER | Name | 0,00 | 0,00 |  |  |
| Land Rover | DISCOVRY 35TH ANNIV ED DMHEV A | Name | 0,00 | 0,00 |  |  |
| Citroën | ALLIED HORIZON | Name | 0,00 | 0,00 |  |  |
| Morgan | Plus 4 | Jahr | 0,00 | 0,00 |  |  |
| Volkswagen | T-SPORTR T32 COMM PRO TDI 4M A | Name | 0,00 | 0,00 |  |  |
| DFSK | EC35 | Name | 0,00 | 0,00 |  |  |
| Mercedes-Benz | COLEMAN MILNE | Name | 0,00 | 0,00 |  |  |
| Jaguar | FPC RDC S 90ANY ED D MHEV AWDA | Name | 0,00 | 0,00 |  |  |
| Maxus | E TERRON 9 LUX AWD | Name | 0,00 | 0,00 |  |  |
| Citroën | ALLIED LUNAR | Name | 0,00 | 0,00 |  |  |
| Ford | WESTFALIA | Name | 0,00 | 0,00 |  |  |
| NIO | EL8 | Name | 0,00 | 0,00 |  |  |
| Paxster | EDV 2001 | Name | 0,00 | 0,00 |  |  |
| Citroën | PILOTE | Name | 0,00 | 0,00 |  |  |
| Peugeot | 406 | Jahr | 0,00 | 0,00 |  |  |
| Renault | ADRIA | Name | 0,00 | 0,00 |  |  |
| Volkswagen | CADY MXI C20 CM PRO TSI PHV SA | Name | 0,00 | 0,00 |  |  |

Marken ohne Katalogeintrag (viele sind Wohnmobil-Ausbauten): Kawasaki, Toth Es Fiai, Automobili Lamborghini S., Hvm, Can-Am, Stx, Gwm, Tourne Mobil, Cargolev, Kubota, Jcb, Westfalen Mobil, Lvtong, General Motors-Gmc.

Namen, die kein einzelnes Modell sind, mit Grund (`data/popularity_names.csv`):

| Grund | Autos | Namen im Register |
|---|---:|---|
| Ausbauer von Wohnmobilen, das Register nennt den Grundwagen nicht | 98.012 | Adria, Burstner Gmbh, Capron, Carthago, Chausson, Dethleffs, Fiat ADRIA, Fiat AUTO SLEEPERS, Fiat AUTO TRAIL, Fiat AUTO-TRAIL, Fiat BENIMAR, Fiat BURSTNER, Fiat CARADO, Fiat CHAUSSON, Fiat DETHLEFFS, Fiat ELDDIS, Fiat ELISEO, Fiat ETRUSCO, Fiat HYMER, Fiat PILOTE, Fiat RAPIDO, Fiat RIMOR, Fiat ROLLER TEAM, Fiat SUNLIGHT, Fiat SWIFT, Ford AUTO TRAIL, Ford AUTO-TRAIL, Ford BAILEY, Ford BENIMAR, Ford CHAUSSON, Ford RIMOR, Ford ROLLER TEAM, Ford SWIFT, Frankia, Hymer, Knaus, Peugeot CHAUSSON, Peugeot ELDDIS, Poessl, Possl, Sun Living, Weinsberg, Westfalia, Wildax |
| Sammelname im niederländischen Register für X1 bis X6 | 12.082 | BMW X REIHE |
| Umbau eines Ausbauers, das Register nennt den Grundwagen nicht | 8.974 | Ford ALLIED, Peugeot ALLIED, Peugeot HORIZON |
| Sammelname im niederländischen Register für Z3 und Z4 | 7.104 | BMW Z REIHE |
| Elektrisches Kleinfahrzeug eines Umbauers, keine freie Quelle zur Diagnose | 1.794 | Van Blitterswijk |

### Lücken bei bekannten Baureihen

Nutzen = Anteil auf der Straße (Europa plus USA, je 1.000) mal Gewicht der fehlenden Angaben (OBDb-Werte und Steuergeräte 3, VIN und Herstellercodes 2, Maße, Motorcodes und Buchse 1), für Baureihen ab 2024 mal 1,5.

| Nr. | Baureihe | Baujahre | Europa | USA | Fehlt (teils = nur für einen Teil) | Nutzen |
|---:|---|---|---:|---:|---|---:|
| 1 | Opel Corsa D | 2006 bis 2014 | 7,7 | 0,0 | OBDb-Werte, Herstellercodes | 38,5 |
| 2 | Toyota Corolla E210 | ab 2018 | 3,2 | 8,2 | Maße, Motorcodes | 34,1 |
| 3 | Opel Corsa E | 2014 bis 2019 | 5,6 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes | 33,5 |
| 4 | Citroën C1 I | 2005 bis 2014 | 4,6 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse | 32,1 |
| 5 | Opel Corsa F | ab 2019 | 5,4 | 0,0 | Motorcodes, OBDb-Werte teils, Herstellercodes, OBD-Buchse teils | 30,8 |
| 6 | Mercedes-Benz Sprinter W907 | ab 2018 | 4,4 | 0,6 | Motorcodes, OBDb-Werte | 30,1 |
| 7 | Nissan Altima L33 | 2013 bis 2018 | 0,0 | 10,8 | Maße, Motorcodes, OBD-Buchse teils | 27,1 |
| 8 | Chevrolet Equinox III | 2018 bis 2024 | 0,0 | 7,2 | Maße, Motorcodes, OBD-Buchse teils | 27,0 |
| 9 | Chevrolet Malibu IX | 2016 bis 2025 | 0,0 | 6,4 | Maße, Motorcodes, OBDb-Werte teils, OBD-Buchse teils | 26,8 |
| 10 | Renault Master III | 2010 bis 2024 | 2,4 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse | 25,4 |
| 11 | Toyota Camry XV50 | 2011 bis 2017 | 0,0 | 10,1 | Maße, Motorcodes, OBD-Buchse teils | 25,2 |
| 12 | Opel Mokka A | 2012 bis 2019 | 3,8 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse teils | 25,0 |
| 13 | Peugeot 108 I | 2014 bis 2021 | 3,5 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse | 24,2 |
| 14 | Opel Astra K | 2015 bis 2021 | 4,0 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes | 24,0 |
| 15 | Dodge Ram III | 2002 bis 2008 | 0,1 | 4,2 | Maße, Motorcodes, OBDb-Werte, OBD-Buchse teils | 23,7 |
| 16 | Opel Vivaro C | ab 2019 | 2,4 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse teils | 23,4 |
| 17 | Peugeot 208 II | ab 2019 | 3,9 | 0,0 | Motorcodes, Herstellercodes, OBD-Buchse | 23,4 |
| 18 | Opel Crossland I | ab 2017 | 2,4 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse teils | 23,3 |
| 19 | Renault Trafic III | ab 2014 | 3,8 | 0,0 | Motorcodes, Herstellercodes, OBD-Buchse | 23,1 |
| 20 | Lynk & Co 01 I | ab 2017 | 1,6 | 0,0 | Motorcodes, OBDb-Werte, Steuergeräte, Herstellercodes, OBD-Buchse teils | 22,9 |
| 21 | Toyota Camry XV70 | 2017 bis 2024 | 0,0 | 10,1 | Motorcodes, OBD-Buchse teils | 22,8 |
| 22 | Peugeot 107 I | 2005 bis 2014 | 5,7 | 0,0 | Motorcodes, Herstellercodes, OBD-Buchse | 22,8 |
| 23 | Citroën C3 III | 2016 bis 2024 | 2,5 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes | 22,5 |
| 24 | Chevrolet Silverado K2XX | 2014 bis 2018 | 0,0 | 8,7 | Maße, Motorcodes, OBD-Buchse teils | 21,9 |
| 25 | Peugeot Boxer II | ab 2006 | 1,8 | 0,0 | Maße, Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse | 21,7 |
| 26 | Opel Astra J | 2009 bis 2018 | 4,3 | 0,0 | OBDb-Werte, Herstellercodes | 21,7 |
| 27 | Nissan Rogue T32 | 2014 bis 2020 | 0,0 | 8,5 | Maße, Motorcodes, OBD-Buchse teils | 21,4 |
| 28 | Peugeot 2008 II | ab 2019 | 3,5 | 0,0 | Motorcodes, Herstellercodes, OBD-Buchse | 20,8 |
| 29 | Opel Grandland I | 2017 bis 2024 | 2,1 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse teils | 20,5 |
| 30 | Peugeot Expert III | ab 2016 | 1,9 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse | 20,4 |
| 31 | Mini Mini F56 | 2014 bis 2024 | 7,1 | 0,5 | Maße teils, Motorcodes | 19,8 |
| 32 | Renault Captur II | ab 2019 | 3,2 | 0,0 | Motorcodes, Herstellercodes, OBD-Buchse | 19,1 |
| 33 | Ford F-150 XIII | 2015 bis 2020 | 0,0 | 9,3 | Maße, Motorcodes | 18,7 |
| 34 | Mercedes-Benz V-Klasse W447 | ab 2014 | 3,9 | 0,4 | Motorcodes, OBDb-Werte teils, OBD-Buchse teils | 18,2 |
| 35 | Volvo XC40 I | ab 2017 | 5,8 | 0,3 | Motorcodes, OBD-Buchse | 18,2 |
| 36 | Ram 1500 IV | 2009 bis 2024 | 0,2 | 7,8 | Motorcodes, OBD-Buchse teils | 18,1 |
| 37 | Chevrolet Silverado T1XX | ab 2019 | 0,0 | 8,0 | Motorcodes, OBD-Buchse teils | 18,1 |
| 38 | Nissan Altima L34 | ab 2019 | 0,0 | 4,8 | Maße, Motorcodes, OBD-Buchse teils | 18,0 |
| 39 | Renault Captur I | 2013 bis 2019 | 4,4 | 0,0 | Motorcodes, Herstellercodes, OBD-Buchse | 17,7 |
| 40 | Ford F-150 XII | 2009 bis 2014 | 0,0 | 7,0 | Maße, Motorcodes, OBD-Buchse teils | 17,6 |
| 41 | Ford Explorer V | 2011 bis 2019 | 0,0 | 6,9 | Maße, Motorcodes, OBD-Buchse teils | 17,3 |
| 42 | Toyota Camry XV40 | 2006 bis 2011 | 0,0 | 6,9 | Maße, Motorcodes, OBD-Buchse teils | 17,2 |
| 43 | Toyota 4Runner N280 | 2009 bis 2024 | 0,0 | 4,4 | Maße, Motorcodes, OBD-Buchse teils | 16,6 |
| 44 | Ford Escape III | 2013 bis 2019 | 0,0 | 6,6 | Maße, Motorcodes, OBD-Buchse teils | 16,6 |
| 45 | Kia Forte BD | 2018 bis 2024 | 0,0 | 4,4 | Maße, Motorcodes, OBD-Buchse teils | 16,5 |
| 46 | Citroën C1 II | 2014 bis 2022 | 2,3 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse | 16,4 |
| 47 | Toyota Aygo X AB70 | ab 2022 | 2,4 | 0,0 | Motorcodes, OBDb-Werte, OBD-Buchse teils | 16,4 |
| 48 | Chevrolet Silverado GMT900 | 2007 bis 2013 | 0,0 | 6,5 | Maße, Motorcodes, OBD-Buchse teils | 16,4 |
| 49 | Suzuki Alto GF | 2009 bis 2014 | 2,2 | 0,0 | Motorcodes, OBDb-Werte, Steuergeräte, OBD-Buchse teils | 16,3 |
| 50 | Citroën Jumper II | ab 2006 | 1,3 | 0,0 | Maße, Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse | 16,0 |
| 51 | Opel Combo E | ab 2018 | 1,6 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse teils | 16,0 |
| 52 | Dodge Charger VII | 2011 bis 2023 | 0,0 | 6,4 | Maße, Motorcodes, OBD-Buchse teils | 15,9 |
| 53 | Suzuki Vitara LY | ab 2015 | 2,4 | 0,0 | Motorcodes, Steuergeräte, OBD-Buchse teils | 15,9 |
| 54 | Fiat 500 I | 2007 bis 2024 | 10,2 | 0,3 | Motorcodes | 15,7 |
| 55 | Chevrolet Equinox II | 2010 bis 2017 | 0,0 | 6,2 | Maße, Motorcodes, OBD-Buchse teils | 15,6 |
| 56 | Chevrolet Silverado GMT800 | 1999 bis 2006 | 0,0 | 6,2 | Maße, Motorcodes, OBD-Buchse teils | 15,5 |
| 57 | Suzuki Ignis MF | ab 2016 | 1,4 | 0,0 | Motorcodes, OBDb-Werte, Steuergeräte, OBD-Buchse teils | 15,4 |
| 58 | Renault Clio V | 2019 bis 2025 | 2,6 | 0,0 | Motorcodes, Herstellercodes, OBD-Buchse | 15,4 |
| 59 | Citroën C3 II | 2009 bis 2016 | 2,5 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes | 15,3 |
| 60 | Ford Fusion II | 2013 bis 2020 | 0,0 | 7,6 | Maße, Motorcodes | 15,2 |
| 61 | Chevrolet Express II | ab 1996 | 0,0 | 4,0 | Maße, Motorcodes, OBD-Buchse teils | 15,2 |
| 62 | Toyota RAV4 XA50 | 2018 bis 2025 | 1,7 | 8,3 | Motorcodes | 15,1 |
| 63 | Citroën Berlingo III | ab 2018 | 1,7 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes | 14,9 |
| 64 | Nissan Sentra B17 | 2013 bis 2019 | 0,0 | 5,9 | Maße, Motorcodes, OBD-Buchse teils | 14,7 |
| 65 | Ford Edge II (USA) | 2015 bis 2024 | 0,0 | 3,2 | Maße, Motorcodes, OBD-Buchse | 14,6 |
| 66 | Ram 1500 V | ab 2019 | 0,3 | 6,2 | Motorcodes, OBD-Buchse teils | 14,6 |
| 67 | Opel Insignia A | 2008 bis 2017 | 2,4 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes | 14,2 |
| 68 | Mitsubishi Space Star A00 | ab 2012 | 1,4 | 0,7 | Motorcodes, OBDb-Werte, OBD-Buchse teils | 14,2 |
| 69 | Peugeot 206 I | 1998 bis 2012 | 2,2 | 0,0 | Maße teils, Motorcodes, OBDb-Werte, Herstellercodes | 14,2 |
| 70 | Mercedes-Benz Sprinter W906 | 2006 bis 2018 | 3,2 | 0,3 | Motorcodes, OBDb-Werte | 14,0 |
| 71 | Opel Karl I | 2015 bis 2019 | 2,1 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse teils | 14,0 |
| 72 | Iveco Daily VII | ab 2019 | 0,8 | 0,0 | Maße, Motorcodes, OBDb-Werte, Steuergeräte, Herstellercodes, OBD-Buchse | 13,9 |
| 73 | Ford Focus Mk3 | 2010 bis 2018 | 8,6 | 5,2 | Motorcodes | 13,8 |
| 74 | Renault Clio IV | 2012 bis 2019 | 4,5 | 0,0 | Herstellercodes, OBD-Buchse | 13,5 |
| 75 | Honda Accord IX | 2012 bis 2017 | 0,0 | 8,9 | Motorcodes, OBD-Buchse teils | 13,4 |
| 76 | Toyota Tacoma N300 | 2015 bis 2023 | 0,0 | 5,3 | Maße, Motorcodes, OBD-Buchse teils | 13,3 |
| 77 | Peugeot 208 I | 2012 bis 2019 | 4,4 | 0,0 | Motorcodes, Herstellercodes | 13,3 |
| 78 | Ford Transit Mk8 | ab 2013 | 5,1 | 3,8 | Motorcodes | 13,3 |
| 79 | Citroën Jumpy III | ab 2016 | 1,3 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes, OBD-Buchse | 13,2 |
| 80 | Citroën Berlingo II | 2008 bis 2018 | 2,2 | 0,0 | Motorcodes, OBDb-Werte, Herstellercodes | 13,1 |

### Lücken je Markenfamilie

Steuergeräte-Adressen und Herstellercodes gelten für eine ganze Familie. Marken ohne Liste, nach Anteil auf der Straße:

| Marke | Familie | Steuergeräte | Herstellercodes | Anteil je 1.000 |
|---|---|---:|---:|---:|
| Opel | OPEL | 10 | fehlt | 70,3 |
| Peugeot | PSA | 20 | fehlt | 52,3 |
| Renault | RENAULT | 18 | fehlt | 49,3 |
| Citroën | PSA | 20 | fehlt | 30,4 |
| Suzuki | SUZUKI | fehlt | 8 | 19,5 |
| Tesla | TESLA | fehlt | fehlt | 17,1 |
| Dacia | RENAULT | 18 | fehlt | 7,9 |
| MG | MG | 21 | fehlt | 6,0 |
| DS | PSA | 20 | fehlt | 2,6 |
| Daihatsu | DAIHATSU | fehlt | fehlt | 1,8 |
| Saab | SAAB | fehlt | 101 | 1,8 |
| Iveco | keine | fehlt | fehlt | 1,7 |
| Lynk & Co | keine | fehlt | fehlt | 1,7 |
| BYD | BYD | fehlt | fehlt | 1,6 |
| Isuzu | ISUZU | fehlt | 10 | 1,3 |
| MAN | keine | fehlt | fehlt | 0,7 |
| Jaecoo | CHERY | fehlt | fehlt | 0,5 |
| SsangYong | keine | fehlt | fehlt | 0,5 |
| Maserati | MASERATI | fehlt | 56 | 0,5 |
| Bentley | keine | fehlt | fehlt | 0,4 |
| Maxus | MAXUS | fehlt | fehlt | 0,4 |
| Omoda | CHERY | fehlt | fehlt | 0,4 |
| Aston Martin | keine | fehlt | fehlt | 0,3 |
| Leapmotor | keine | fehlt | fehlt | 0,3 |
| Ferrari | keine | fehlt | fehlt | 0,3 |
| Rover | keine | fehlt | fehlt | 0,2 |
| Xpeng | keine | fehlt | fehlt | 0,2 |
| Zeekr | keine | fehlt | fehlt | 0,2 |
| Lotus | keine | fehlt | fehlt | 0,2 |
| Rivian | RIVIAN | fehlt | fehlt | 0,2 |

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
- "Baureihe aus der VIN: ja" heißt, dass mindestens ein Muster zu ihr führt, aus dem Katalog (VW-Konzern, Mercedes, Porsche) oder aus `data/vin/models.csv`. Nicht jedes Auto der Baureihe trägt ein bekanntes Muster, und manche Muster stehen für mehrere Modelle; dann werden alle angeboten. Sonst liefert die VIN Marke und Modelljahr. Baureihen, die vor 1981 endeten, zählen nicht: ihre Nummern haben noch keine 17 Stellen.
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
| Abarth | 4 | 2008 bis heute | 75 % | 50 % | 0 % | 0 % | 100 % | 100 % | 0 % | 0,4 |
| Acadian | 1 | 1962 bis 1971 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Acura | 39 | 1986 bis heute | 79 % | 7 % | 0 % | 56 % | 100 % | 100 % | 34 % | 11,1 |
| Adam | 1 | 2005 bis 2006 | 0 % | 0 % | 0 % | 0 % |  | 0 % | 0 % | 0,0 |
| Adamo | 1 | 1970 bis 1990 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Addax | 1 | 2021 bis 2025 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Agrale | 1 | 2005 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| AIL | 2 | 1991 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Aishang | 1 | 2025 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Aistaland | 2 | 2026 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Aito | 7 | 2022 bis heute | 29 % | 14 % | 0 % | 0 % | 0 % | 0 % | 21 % | 0,0 |
| Aiways | 2 | 2019 bis heute | 0 % | 100 % |  | 28 % | 0 % | 0 % | 50 % | 0,0 |
| Aixam | 11 | 1992 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Alfa Romeo | 40 | 1950 bis heute | 53 % | 49 % | 0 % | 11 % | 100 % | 100 % | 0 % | 3,0 |
| Alkè | 1 | 2014 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Alpina | 45 | 1978 bis 2025 | 0 % | 2 % | 0 % | 4 % | 0 % | 0 % | 8 % | 0,0 |
| Alpine | 4 | 1991 bis heute | 25 % | 100 % | 0 % | 0 % | 100 % | 0 % | 0 % | 0,1 |
| AMC | 11 | 1965 bis 1987 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Amphicar | 1 | 1961 bis 1968 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Anadol | 6 | 1966 bis 1984 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Apollo | 1 | 2019 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Arcimoto | 1 | 2017 bis 2023 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| ARO | 5 | 1957 bis 2006 | 0 % | 0 % | 0 % | 0 % |  | 0 % | 0 % | 0,0 |
| Arola | 1 | 1975 bis 1983 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Artega | 1 | 2009 bis 2012 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Asia Motors | 3 | 1983 bis 2002 | 33 % | 0 % | 0 % | 0 % |  | 0 % | 0 % | 0,0 |
| Aspark | 1 | 2020 bis 2024 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Aston Martin | 34 | 1948 bis heute | 56 % | 38 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,3 |
| Asüna | 3 | 1992 bis 1993 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Audi | 77 | 1933 bis heute | 84 % | 58 % | 6 % | 72 % | 100 % | 100 % | 43 % | 52,2 |
| Austin | 45 | 1930 bis 1997 | 22 % | 7 % | 0 % |  |  |  |  | 0,0 |
| Austin-Healey | 4 | 1953 bis 1971 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Auto Union | 2 | 1958 bis 1965 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Autobianchi | 6 | 1957 bis 1995 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Autozam | 9 | 1989 bis 1999 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Auverland | 2 | 1984 bis 2005 | 0 % | 0 % | 0 % | 0 % |  | 0 % | 0 % | 0,0 |
| Avanti | 3 | 1965 bis 2006 | 0 % | 0 % | 0 % | 0 % |  | 0 % | 0 % | 0,0 |
| Avatr | 5 | 2022 bis heute | 60 % | 40 % | 0 % | 0 % | 0 % | 0 % | 30 % | 0,0 |
| Avia | 1 | 1994 bis 1996 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Azure Dynamics | 1 | 2010 bis 2012 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| BAIC | 53 | 2011 bis heute | 21 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Baojun | 21 | 2011 bis heute | 10 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Baolong | 1 | 2001 bis 2005 | 0 % | 0 % | 0 % | 0 % |  | 0 % | 0 % | 0,0 |
| Barkas | 2 | 1954 bis 1991 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| BAW | 9 | 1960 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Beaumont | 1 | 1966 bis 1969 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Bedford | 9 | 1952 bis 1994 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Bellier | 7 | 2003 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Bentley | 28 | 1930 bis heute | 67 % | 36 % | 0 % | 6 % | 0 % | 0 % | 0 % | 0,4 |
| Bertone | 3 | 1982 bis 1992 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Binz | 1 | 2010 bis 2017 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Birba | 1 | 2025 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Birkin | 1 | 1983 bis 2013 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Bisu | 2 | 2016 bis 2020 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Bitter | 3 | 1973 bis 2009 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Bizzarrini | 2 | 1964 bis 1968 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| BMW | 126 | 1930 bis heute | 80 % | 53 % | 5 % | 70 % | 100 % | 93 % | 44 % | 62,5 |
| Bolloré | 1 | 2011 bis 2016 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Bolwell | 2 | 1970 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Borgward | 7 | 1952 bis 2021 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Brabham | 1 | 2018 bis 2024 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Brabus | 2 | 2006 bis 2018 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Brasinca | 1 | 1964 bis 1966 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Bricklin | 1 | 1974 bis 1976 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Brilliance | 22 | 2002 bis heute | 9 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Buddy | 1 | 2005 bis 2013 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Bufori | 6 | 1986 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Bugatti | 12 | 1930 bis heute | 0 % | 25 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Buick | 27 | 1991 bis heute | 100 % | 28 % | 0 % | 37 % | 100 % | 100 % | 33 % | 14,1 |
| Burton | 1 | 2000 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| BYD | 76 | 2001 bis heute | 30 % | 17 % | 0 % | 3 % | 0 % | 0 % | 7 % | 1,6 |
| Cadillac | 34 | 1992 bis heute | 97 % | 45 % | 0 % | 53 % | 100 % | 100 % | 40 % | 9,9 |
| Callaway | 1 | 1998 bis 2001 | 0 % | 0 % | 0 % | 0 % |  | 0 % | 0 % | 0,0 |
| Campagna | 2 | 1994 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Canoo | 1 | 2023 bis 2025 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Carice | 1 | 2022 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Carlsson | 1 | 2010 bis 2015 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Carver | 3 | 2007 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Casalini | 5 | 2005 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Caterham | 2 | 1973 bis heute | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| CBT | 1 | 1988 bis 1995 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Champion | 1 | 1950 bis 1954 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Changan | 67 | 2003 bis heute | 19 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Changhe | 7 | 2003 bis 2022 | 14 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Chatenet | 7 | 1996 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Checker | 3 | 1959 bis 1982 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Chery | 65 | 1999 bis heute | 35 % | 6 % | 0 % | 0 % | 0 % | 0 % | 3 % | 0,1 |
| Chevrolet | 317 | 1930 bis heute | 42 % | 11 % | 0 % | 39 % | 100 % | 100 % | 21 % | 131,0 |
| Chrysler | 97 | 1931 bis heute | 69 % | 7 % | 0 % | 21 % | 100 % | 100 % | 30 % | 15,2 |
| Chrysler Australia | 21 | 1957 bis 1984 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Ciimo | 3 | 2012 bis 2024 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Citroën | 103 | 1930 bis heute | 59 % | 37 % | 0 % | 1 % | 100 % | 0 % | 10 % | 30,4 |
| CityEL | 1 | 1987 bis 2018 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Cizeta | 1 | 1991 bis 2003 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Clenet | 2 | 1975 bis 1982 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| CMC | 2 | 2000 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Coda | 1 | 2012 bis 2013 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Commuter Vehicles | 1 | 1979 bis 1982 | 0 % | 0 % |  |  |  |  |  | 0,0 |
| Consulier | 1 | 1988 bis 1993 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Cony | 1 | 1961 bis 1961 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Corbin | 1 | 1999 bis 2003 | 0 % | 0 % |  |  |  |  |  | 0,0 |
| Covini | 1 | 2004 bis 2016 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Cowin | 2 | 2014 bis 2022 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Cupra | 7 | 2018 bis heute | 100 % | 86 % | 0 % | 71 % | 100 % | 100 % | 43 % | 3,1 |
| Czinger | 1 | 2021 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Dacia | 15 | 1969 bis heute | 80 % | 97 % | 7 % | 57 % | 100 % | 0 % | 0 % | 7,9 |
| Dacon | 1 | 1983 bis 1994 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Dadi | 2 | 2005 bis 2012 | 100 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Daewoo | 25 | 1972 bis 2021 | 67 % | 43 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,2 |
| DAF | 7 | 1959 bis 1976 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Daihatsu | 104 | 1957 bis heute | 0 % | 12 % | 0 % | 5 % | 0 % | 0 % | 4 % | 1,8 |
| Dallara | 1 | 2017 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Dangel | 7 | 2012 bis 2024 | 0 % | 29 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Datsun | 49 | 1932 bis 2022 | 0 % | 0 % | 0 % | 0 % | 100 % | 100 % | 0 % | 0,0 |
| Dayun | 2 | 2021 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| De La Chapelle | 1 | 1985 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| De Tomaso | 7 | 1964 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Dearcc | 1 | 2017 bis 2018 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Deepal | 6 | 2022 bis heute | 17 % | 33 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| DeLorean | 1 | 1981 bis 1983 | 0 % | 100 % | 0 % |  |  |  |  | 0,0 |
| Denza | 14 | 2014 bis heute | 21 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| DeSoto | 10 | 1934 bis 1963 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Devaux | 1 | 2006 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Devrim | 1 | 1961 bis 1961 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| DFSK | 8 | 2009 bis heute | 25 % | 12 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| DKW | 11 | 1939 bis 1968 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Dodge | 145 | 1937 bis heute | 72 % | 4 % | 0 % | 31 % | 100 % | 100 % | 28 % | 36,4 |
| Dongfeng | 49 | 2001 bis heute | 10 % | 2 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Donkervoort | 9 | 1978 bis heute | 0 % | 22 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Dorcen | 3 | 2018 bis 2021 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| DR | 17 | 2007 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Drako | 1 | 2019 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| DS | 12 | 2009 bis heute | 75 % | 73 % | 0 % | 0 % | 100 % | 0 % | 0 % | 2,6 |
| Due | 1 | 2011 bis 2016 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| e.GO | 1 | 2019 bis 2024 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Eagle | 9 | 1987 bis 1998 | 78 % | 0 % | 0 % | 0 % |  | 100 % | 0 % | 0,0 |
| Ebro | 4 | 2024 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Edsel | 7 | 1957 bis 1960 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Effa | 1 | 2007 bis 2010 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Efini | 5 | 1991 bis 1997 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Elcat | 1 | 1990 bis 2002 | 0 % | 0 % |  |  |  |  |  | 0,0 |
| Electra Meccanica | 1 | 2018 bis 2023 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Elfin | 1 | 2006 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Eli | 1 | 2022 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Enovate | 2 | 2019 bis 2024 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Enranger | 2 | 2014 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Epicland | 1 | 2026 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Erad | 1 | 1993 bis 2005 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Esagono | 1 | 2023 bis 2024 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Esemka | 1 | 2019 bis 2021 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Estrima | 3 | 2009 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Eunos | 8 | 1988 bis 2002 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Everus | 3 | 2011 bis 2024 | 33 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| EVO | 11 | 2020 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Evum | 1 | 2022 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Excalibur | 7 | 1965 bis 1997 | 0 % | 0 % | 0 % | 0 % |  | 0 % | 0 % | 0,0 |
| Exeed | 6 | 2019 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Facel Vega | 7 | 1955 bis 1964 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Fang Cheng Bao | 6 | 2023 bis heute | 50 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Faraday Future | 1 | 2023 bis 2026 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Farizon | 3 | 2022 bis heute | 67 % | 33 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Farus | 3 | 1978 bis 1991 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| FAW | 35 | 1999 bis heute | 20 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Ferrari | 52 | 1948 bis heute | 72 % | 52 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,3 |
| Fiat | 115 | 1932 bis heute | 44 % | 31 % | 0 % | 19 % | 100 % | 100 % | 5 % | 24,7 |
| Fiberfab | 1 | 1966 bis 1978 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Fisker | 2 | 2011 bis 2024 | 0 % | 100 % | 0 % | 0 % | 0 % | 0 % | 25 % | 0,0 |
| FNM | 2 | 1960 bis 1974 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Foday | 2 | 2002 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Force | 3 | 1987 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Ford | 415 | 1932 bis heute | 71 % | 12 % | 0 % | 60 % | 100 % | 100 % | 32 % | 222,9 |
| Foton | 14 | 2003 bis heute | 29 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Foxtron | 1 | 2025 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| FPV | 4 | 2003 bis 2014 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Framo | 1 | 1951 bis 1954 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Freight Rover | 2 | 1982 bis 1989 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Freightliner | 3 | 2001 bis 2021 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,1 |
| Frisian Motors | 4 | 2011 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Frontenac | 1 | 1960 bis 1960 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| FSM | 1 | 1973 bis 2000 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| FSO | 4 | 1951 bis 2008 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Fuldamobil | 1 | 1951 bis 1969 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Fuso | 5 | 1960 bis heute | 25 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| GAC | 47 | 2010 bis heute | 28 % | 0 % | 0 % | 3 % | 0 % | 0 % | 0 % | 0,0 |
| Garia | 1 | 2015 bis 2018 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Geely | 60 | 1998 bis heute | 35 % | 8 % | 0 % | 0 % | 0 % | 0 % | 2 % | 0,1 |
| GEM | 1 | 1998 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Genesis | 8 | 2016 bis heute | 100 % | 47 % | 0 % | 61 % | 100 % | 100 % | 50 % | 1,1 |
| Geo | 7 | 1989 bis 1997 | 0 % | 0 % | 0 % | 0 % |  | 0 % | 0 % | 0,0 |
| Ginetta | 8 | 1959 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Giocattolo | 1 | 1986 bis 1989 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Glas | 6 | 1955 bis 1969 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Glickenhaus | 2 | 2014 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| GLM | 1 | 2014 bis 2021 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| GMC | 37 | 1971 bis heute | 72 % | 3 % | 0 % | 61 % | 100 % | 100 % | 29 % | 30,8 |
| Goggomobil | 2 | 1955 bis 1969 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Goliath | 5 | 1949 bis 1961 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Gonow | 5 | 2010 bis 2016 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Goupil | 5 | 2007 bis heute | 0 % | 40 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Great Wall | 67 | 1996 bis heute | 36 % | 0 % | 0 % | 4 % | 0 % | 0 % | 4 % | 0,0 |
| Grecav | 3 | 2002 bis 2015 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| GSM | 2 | 1958 bis 1966 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| GTA Spano | 1 | 2012 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Gumpert | 1 | 2005 bis 2012 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Gurgel | 6 | 1974 bis 1995 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Gutbrod | 1 | 1950 bis 1954 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Hafei | 7 | 1997 bis 2018 | 29 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Haima | 14 | 2007 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Hanomag | 1 | 1967 bis 1974 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Hanteng | 4 | 2016 bis 2021 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Hawtai | 4 | 2009 bis 2023 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Heinkel | 1 | 1956 bis 1958 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Hengchi | 1 | 2022 bis 2023 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Hennessey | 2 | 2010 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Higer | 4 | 2004 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Hillman | 11 | 1931 bis 1977 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Hindustan | 8 | 1954 bis 2014 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Hino | 4 | 1961 bis 1969 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| HiPhi | 1 | 2020 bis 2024 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Hispano Suiza | 2 | 1931 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Hofstetter | 1 | 1986 bis 1993 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Holden | 125 | 1948 bis 2021 | 47 % | 1 % | 0 % | 21 % | 100 % | 100 % | 5 % | 0,0 |
| Hommell | 2 | 1994 bis 2003 | 0 % | 0 % | 0 % | 0 % |  | 0 % | 0 % | 0,0 |
| Honda | 226 | 1963 bis heute | 44 % | 18 % | 0 % | 38 % | 100 % | 100 % | 18 % | 114,9 |
| Hongqi | 32 | 1958 bis heute | 3 % | 5 % | 0 % | 0 % | 0 % | 0 % | 7 % | 0,0 |
| Hotchkiss | 4 | 1948 bis 1966 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| HSV | 27 | 1988 bis 2020 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Huajing | 1 | 2026 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Huali | 1 | 2003 bis 2013 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Huanghai | 11 | 2004 bis heute | 9 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Hudson | 6 | 1941 bis 1957 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Humber | 10 | 1930 bis 1976 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Hummer | 3 | 1992 bis 2010 | 67 % | 75 % | 0 % | 0 % | 100 % | 100 % | 33 % | 0,4 |
| Hurtan | 2 | 1997 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Hyundai | 123 | 1975 bis heute | 71 % | 36 % | 0 % | 56 % | 100 % | 100 % | 27 % | 77,4 |
| ICH-X | 2 | 2023 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| IES | 1 | 1983 bis 1989 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| IFA | 3 | 1949 bis 1959 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| IKA | 3 | 1957 bis 1981 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| IM | 6 | 2022 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Imperial | 7 | 1955 bis 1983 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| IMV | 4 | 1969 bis 1992 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| INEOS | 2 | 2022 bis heute | 100 % | 50 % | 0 % | 0 % | 0 % | 0 % | 50 % | 0,1 |
| Infiniti | 31 | 1990 bis heute | 77 % | 25 % | 0 % | 42 % | 100 % | 100 % | 34 % | 9,0 |
| Innocenti | 3 | 1960 bis 1993 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Inokom | 7 | 1998 bis 2018 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Intermeccanica | 2 | 1968 bis 1975 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Isdera | 2 | 1983 bis 2001 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Iso | 5 | 1953 bis 1974 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Isuzu | 50 | 1953 bis heute | 31 % | 7 % | 0 % | 0 % | 0 % | 100 % | 8 % | 1,3 |
| Italdesign | 2 | 1988 bis 2019 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Iveco | 10 | 1978 bis heute | 80 % | 30 % | 0 % | 0 % | 0 % | 0 % | 0 % | 1,7 |
| JAC | 38 | 2002 bis heute | 47 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Jaecoo | 3 | 2023 bis heute | 100 % | 100 % | 0 % | 0 % | 0 % | 0 % | 50 % | 0,5 |
| Jaguar | 17 | 1975 bis heute | 100 % | 88 % | 0 % | 42 % | 100 % | 100 % | 0 % | 6,0 |
| JDM | 6 | 2000 bis 2022 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Jeep | 42 | 1955 bis heute | 76 % | 34 % | 0 % | 75 % | 100 % | 100 % | 34 % | 41,3 |
| Jetour | 13 | 2018 bis heute | 31 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Jetta | 6 | 2019 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Ji Yue | 2 | 2023 bis 2024 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| JMC | 8 | 2010 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| JMEV | 3 | 2019 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Joylong | 2 | 2009 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| JPX | 1 | 1994 bis 2001 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Kaipan | 2 | 1997 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Kaiser | 6 | 1946 bis 1969 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Kaiyi | 4 | 2020 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Kama | 1 | 2019 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Kandi | 4 | 2015 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Karma | 3 | 2016 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Karsan | 3 | 2010 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Kawei | 1 | 2014 bis 2017 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Kewet | 1 | 1991 bis 1998 | 0 % | 0 % |  |  |  |  |  | 0,0 |
| Keyton | 2 | 2014 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Kia | 94 | 1980 bis heute | 84 % | 46 % | 0 % | 62 % | 100 % | 100 % | 32 % | 79,9 |
| King Long | 2 | 2014 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Kleinschnittger | 1 | 1950 bis 1957 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Koenigsegg | 9 | 2002 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| KTM | 1 | 2008 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Kyburz | 1 | 2018 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| L'Automobile | 1 | 1978 bis 1983 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Lada | 9 | 1977 bis heute | 0 % | 75 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Laforza | 1 | 1989 bis 2003 | 0 % | 0 % | 0 % | 0 % |  | 0 % | 0 % | 0,0 |
| Lamborghini | 25 | 1964 bis heute | 12 % | 35 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,1 |
| Lancia | 42 | 1931 bis heute | 74 % | 33 % | 0 % | 0 % | 100 % | 100 % | 0 % | 0,3 |
| Land Rover | 21 | 1970 bis heute | 100 % | 70 % | 0 % | 70 % | 100 % | 100 % | 0 % | 18,2 |
| Landwind | 9 | 2001 bis heute | 11 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| LDV | 3 | 1984 bis 2009 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Leapmotor | 13 | 2019 bis heute | 38 % | 38 % | 0 % | 0 % | 0 % | 0 % | 15 % | 0,3 |
| Leopaard | 6 | 2007 bis 2020 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Lepas | 1 | 2026 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Letin | 1 | 2020 bis 2023 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| LEVC | 2 | 2020 bis heute | 0 % | 50 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Lexus | 48 | 1989 bis heute | 83 % | 51 % | 0 % | 63 % | 100 % | 100 % | 38 % | 21,9 |
| Leyland Australia | 1 | 1973 bis 1976 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Li Auto | 12 | 2019 bis heute | 67 % | 25 % | 0 % | 0 % | 0 % | 0 % | 21 % | 0,0 |
| Lifan | 15 | 2006 bis 2022 | 33 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Lightyear | 1 | 2022 bis 2023 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Ligier | 21 | 1971 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Lincoln | 54 | 1931 bis heute | 88 % | 6 % | 0 % | 54 % | 100 % | 100 % | 30 % | 5,1 |
| Lingxi | 1 | 2024 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Livan | 1 | 2023 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Lloyd | 6 | 1950 bis 1963 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Lobini | 1 | 2005 bis 2013 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Local Motors | 1 | 2010 bis 2016 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Lordstown | 1 | 2022 bis 2023 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Lotus | 29 | 1952 bis heute | 67 % | 34 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,2 |
| Lublin | 1 | 1993 bis 2007 | 0 % | 0 % | 0 % | 0 % |  | 0 % | 0 % | 0,0 |
| Lucid | 2 | 2021 bis heute | 50 % | 100 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Luxeed | 4 | 2023 bis heute | 25 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Luxgen | 8 | 2009 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Lynk & Co | 12 | 2017 bis heute | 17 % | 31 % | 0 % | 0 % | 0 % | 0 % | 17 % | 1,7 |
| M-Hero | 3 | 2023 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Maextro | 2 | 2025 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Mahindra | 37 | 1949 bis heute | 17 % | 3 % | 0 % | 0 % | 0 % | 0 % | 9 % | 0,0 |
| Maico | 1 | 1955 bis 1958 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| MAN | 1 | 2017 bis heute | 0 % | 100 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,7 |
| Marcos | 10 | 1964 bis 2007 | 0 % | 0 % | 0 % | 0 % |  | 0 % | 0 % | 0,0 |
| Maserati | 31 | 1947 bis heute | 70 % | 41 % | 0 % | 7 % | 0 % | 100 % | 0 % | 0,5 |
| Mastretta | 1 | 2011 bis 2014 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Matra | 5 | 1962 bis 1984 | 0 % | 15 % | 0 % |  |  |  |  | 0,0 |
| Maxus | 22 | 2011 bis heute | 73 % | 18 % | 0 % | 0 % | 0 % | 0 % | 14 % | 0,4 |
| Maybach | 8 | 1930 bis 2012 | 100 % | 0 % | 0 % | 0 % | 100 % | 100 % | 0 % | 0,0 |
| Mazda | 174 | 1959 bis heute | 55 % | 19 % | 0 % | 34 % | 100 % | 100 % | 20 % | 32,9 |
| McLaren | 13 | 1992 bis heute | 62 % | 52 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Mega | 9 | 1992 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Mekong | 1 | 1992 bis 1997 | 0 % | 0 % | 0 % | 0 % |  | 0 % | 0 % | 0,0 |
| Melex | 2 | 2016 bis heute | 0 % | 50 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Melkus | 2 | 1969 bis 2012 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Mercedes-Benz | 159 | 1930 bis heute | 75 % | 44 % | 4 % | 50 % | 100 % | 100 % | 38 % | 69,4 |
| Mercury | 82 | 1939 bis 2011 | 70 % | 1 % | 0 % | 0 % | 100 % | 100 % | 24 % | 2,5 |
| Merkur | 2 | 1984 bis 1989 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Messerschmitt | 3 | 1953 bis 1964 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| MG | 88 | 1930 bis heute | 44 % | 19 % | 0 % | 27 % | 100 % | 0 % | 1 % | 6,0 |
| Mia | 1 | 2011 bis 2013 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Micro | 1 | 2003 bis 2010 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Microcar | 11 | 1994 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Microlino | 2 | 2023 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Mikrus | 1 | 1957 bis 1960 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Miles Electric | 1 | 2005 bis 2013 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Minauto | 1 | 2013 bis 2018 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Mini | 12 | 1959 bis heute | 92 % | 46 % | 0 % | 82 % | 100 % | 91 % | 50 % | 20,3 |
| Mitsubishi | 169 | 1953 bis heute | 39 % | 16 % | 0 % | 19 % | 100 % | 100 % | 10 % | 16,8 |
| Mitsuoka | 11 | 1993 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Miura | 10 | 1977 bis 1992 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Mobius | 2 | 2014 bis 2024 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Moke | 1 | 2013 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Monteverdi | 7 | 1967 bis 1983 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Moretti | 2 | 1961 bis 1971 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Morgan | 22 | 1936 bis heute | 0 % | 14 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Mosler | 2 | 1993 bis 2011 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| MP Lafer | 1 | 1974 bis 1990 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Myers | 1 | 2005 bis 2012 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Namco | 1 | 1974 bis 1983 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Nash | 6 | 1932 bis 1961 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Nasr | 1 | 1991 bis 2009 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Naza | 8 | 2003 bis 2013 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Neckar | 4 | 1953 bis 1969 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Neta | 6 | 2018 bis 2026 | 33 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| NIO | 15 | 2016 bis heute | 7 % | 33 % |  | 0 % | 0 % | 0 % | 20 % | 0,0 |
| Nissan | 361 | 1951 bis heute | 38 % | 11 % | 0 % | 35 % | 100 % | 100 % | 17 % | 116,7 |
| Niutron | 1 | 2022 bis 2022 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Noble | 6 | 1999 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| NSU | 7 | 1958 bis 1977 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Nysa | 1 | 1959 bis 1994 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Oldsmobile | 69 | 1930 bis 2004 | 42 % | 5 % | 0 % | 0 % |  | 100 % | 18 % | 0,4 |
| Omoda | 4 | 2022 bis heute | 25 % | 50 % | 0 % | 0 % | 0 % | 0 % | 12 % | 0,4 |
| Onvo | 2 | 2024 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Opel | 120 | 1931 bis heute | 84 % | 44 % | 3 % | 3 % | 100 % | 0 % | 33 % | 70,3 |
| ORA | 8 | 2018 bis heute | 12 % | 9 % | 0 % | 0 % | 0 % | 0 % | 12 % | 0,0 |
| OSCA | 1 | 1960 bis 1963 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Otosan | 1 | 1971 bis 1991 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Oullim | 1 | 2008 bis 2017 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Packard | 11 | 1933 bis 1958 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Pagani | 3 | 1999 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Panhard | 6 | 1945 bis 1967 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Panoz | 4 | 1992 bis 2015 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Panther | 6 | 1972 bis 1990 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Passport | 1 | 1988 bis 1991 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Paxster | 1 | 2020 bis 2025 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Pegaso | 1 | 1951 bis 1958 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Perodua | 19 | 1994 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Peugeot | 103 | 1930 bis heute | 60 % | 37 % | 0 % | 32 % | 100 % | 0 % | 14 % | 52,3 |
| PGO | 4 | 1998 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Piaggio | 9 | 1965 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Pilgrim | 4 | 1985 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Pininfarina | 3 | 1981 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Pinzgauer | 1 | 1971 bis 1985 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Plymouth | 70 | 1933 bis 2002 | 62 % | 6 % | 0 % | 0 % |  | 100 % | 50 % | 0,1 |
| Polaris | 1 | 2014 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Polarsun | 1 | 2005 bis 2009 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Polestar | 5 | 2019 bis heute | 100 % | 100 % | 0 % | 40 % | 100 % | 100 % | 0 % | 1,4 |
| Polonez | 1 | 1991 bis 2002 | 0 % | 0 % | 0 % | 0 % |  | 0 % | 0 % | 0,0 |
| Polski Fiat | 2 | 1967 bis 2000 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Pontiac | 96 | 1933 bis 2010 | 44 % | 7 % | 0 % | 0 % | 100 % | 100 % | 27 % | 3,6 |
| Porsche | 42 | 1948 bis heute | 97 % | 61 % | 0 % | 74 % | 100 % | 100 % | 35 % | 6,5 |
| Portaro | 1 | 1975 bis 1995 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Praga | 2 | 2012 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Prince | 6 | 1952 bis 1968 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Protea | 1 | 1957 bis 1958 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Proton | 31 | 1985 bis heute | 13 % | 10 % | 0 % | 0 % | 0 % | 0 % | 8 % | 0,0 |
| Puma | 3 | 1967 bis 1987 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Purvis | 1 | 1974 bis 1991 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Qiantu | 1 | 2018 bis 2020 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Qingling | 1 | 2017 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Qoros | 3 | 2013 bis 2022 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Qvale | 1 | 1999 bis 2002 | 0 % | 0 % | 0 % | 0 % |  | 0 % | 0 % | 0,0 |
| Radar | 1 | 2022 bis heute | 100 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Ram | 16 | 2009 bis heute | 44 % | 12 % | 0 % | 31 % | 100 % | 100 % | 16 % | 19,9 |
| Rambler | 5 | 1956 bis 1969 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Rastrojero | 2 | 1952 bis 1979 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Ravon | 3 | 2016 bis 2020 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Rayton Fissore | 1 | 1985 bis 1998 | 0 % | 0 % | 0 % | 0 % |  | 0 % | 0 % | 0,0 |
| Renault | 72 | 1961 bis heute | 57 % | 77 % | 3 % | 49 % | 100 % | 0 % | 3 % | 49,3 |
| Reva | 1 | 2001 bis 2012 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Rimac | 2 | 2013 bis 2026 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Rising | 2 | 2022 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Rivian | 5 | 2021 bis heute | 40 % | 15 % |  | 0 % | 0 % | 0 % | 0 % | 0,2 |
| Roding | 1 | 2012 bis 2013 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Roewe | 22 | 2006 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Rolls-Royce | 26 | 1930 bis heute | 86 % | 29 % | 0 % | 0 % | 100 % | 80 % | 0 % | 0,1 |
| Rossion | 1 | 2008 bis 2018 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Rover | 24 | 1930 bis 2005 | 62 % | 29 % | 0 % | 0 % |  | 0 % | 0 % | 0,2 |
| Rox | 1 | 2023 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Ruf | 17 | 1978 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Ruichi | 1 | 2024 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Ruixiang | 1 | 2023 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Saab | 17 | 1949 bis 2014 | 85 % | 43 % | 0 % | 0 % | 0 % | 100 % | 0 % | 1,8 |
| Sabra | 1 | 1961 bis 1968 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Saipa | 1 | 2023 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Saleen | 3 | 1996 bis 2010 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Santa Matilde | 2 | 1978 bis 1995 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Santana | 4 | 1958 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Sao Penza | 1 | 1991 bis 1993 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Saturn | 10 | 1991 bis 2010 | 100 % | 32 % | 0 % | 0 % | 100 % | 100 % | 40 % | 2,2 |
| Scion | 10 | 2003 bis 2016 | 100 % | 30 % | 0 % | 52 % | 100 % | 100 % | 50 % | 3,0 |
| SEAT | 44 | 1953 bis heute | 67 % | 49 % | 2 % | 58 % | 100 % | 100 % | 42 % | 18,4 |
| Sebring-Vanguard | 1 | 1974 bis 1977 |  | 0 % |  |  |  |  |  | 0,0 |
| Secma | 4 | 1997 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Seres | 2 | 2019 bis heute | 50 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Shanghai | 1 | 1964 bis 1991 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Share NGO | 1 | 2019 bis 2022 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Shelby | 3 | 1962 bis 2005 | 0 % | 0 % | 0 % | 0 % |  | 0 % | 0 % | 0,0 |
| Shineray | 3 | 2021 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Shuanghuan | 4 | 1998 bis 2016 | 25 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Siam Di Tella | 4 | 1959 bis 1966 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Siata | 3 | 1950 bis 1970 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Silence | 1 | 2023 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Simca | 12 | 1936 bis 1985 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Simca do Brasil | 2 | 1958 bis 1969 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Singer | 5 | 1956 bis 1970 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Sinogold | 1 | 2018 bis 2023 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Sinotruk | 3 | 2019 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| SiTech | 1 | 2018 bis 2026 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Škoda | 59 | 1931 bis heute | 62 % | 44 % | 5 % | 17 % | 100 % | 100 % | 45 % | 26,8 |
| Skywell | 2 | 2015 bis heute | 50 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Smart | 11 | 1998 bis heute | 82 % | 68 % | 0 % | 27 % | 100 % | 100 % | 27 % | 2,1 |
| Solectria | 1 | 1991 bis 2004 | 0 % | 0 % |  |  |  |  |  | 0,0 |
| Soueast | 6 | 2003 bis heute | 17 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Sportequipe | 7 | 2023 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Spyker | 1 | 2000 bis 2014 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| SsangYong | 22 | 1983 bis heute | 64 % | 41 % | 0 % | 0 % | 0 % | 0 % | 20 % | 0,5 |
| SSC | 2 | 2004 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Steyr-Puch | 3 | 1957 bis 2000 | 0 % | 0 % | 0 % | 0 % |  | 0 % | 0 % | 0,0 |
| Stint | 2 | 2020 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| StreetScooter | 2 | 2014 bis 2022 | 0 % | 50 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Studebaker | 13 | 1946 bis 1966 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Stutz | 1 | 1971 bis 1987 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Subaru | 97 | 1958 bis heute | 64 % | 26 % | 0 % | 49 % | 100 % | 100 % | 24 % | 20,6 |
| Sunbeam | 8 | 1948 bis 1976 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Superformance | 1 | 1996 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Sussita | 4 | 1960 bis 1975 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Suzuki | 168 | 1955 bis heute | 28 % | 14 % | 0 % | 12 % | 0 % | 100 % | 8 % | 19,5 |
| SWM | 5 | 2016 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| TAC | 1 | 2009 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Talbot | 10 | 1977 bis 1993 | 0 % | 22 % | 0 % |  |  |  |  | 0,0 |
| Tarpan | 2 | 1973 bis 2016 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Tata | 29 | 1988 bis heute | 0 % | 14 % | 0 % | 0 % | 0 % | 0 % | 11 % | 0,0 |
| Tatra | 8 | 1931 bis 1999 | 0 % | 0 % | 0 % | 0 % |  | 0 % | 0 % | 0,0 |
| Tazzari | 2 | 2010 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| TD Cars | 1 | 2000 bis 2019 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Teilhol | 1 | 1987 bis 1990 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Tempo | 2 | 1949 bis 1967 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Tesla | 12 | 2008 bis heute | 100 % | 75 % |  |  |  |  |  | 17,1 |
| Thai Rung | 3 | 1997 bis 2012 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Think | 2 | 2000 bis 2012 | 0 % | 25 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Tiger | 3 | 2024 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Timor | 1 | 1996 bis 2000 | 0 % | 0 % | 0 % | 0 % |  | 0 % | 0 % | 0,0 |
| Tofaş | 6 | 1971 bis 2010 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Togg | 2 | 2022 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Tommykaira | 1 | 1996 bis 2000 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Toyota | 376 | 1955 bis heute | 37 % | 15 % | 1 % | 42 % | 100 % | 100 % | 21 % | 195,1 |
| Trabant | 2 | 1964 bis 1991 | 0 % | 62 % | 0 % |  |  |  |  | 0,0 |
| Tramontana | 1 | 2007 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Trekka | 1 | 1966 bis 1972 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Triumph | 27 | 1930 bis 1984 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Troller | 4 | 1996 bis 2021 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Tucker | 1 | 1947 bis 1948 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| TVR | 19 | 1958 bis 2006 | 33 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Twike | 1 | 1995 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| UMM | 3 | 1977 bis 2004 | 0 % | 0 % | 0 % | 0 % |  | 0 % | 0 % | 0,0 |
| Unilli | 1 | 2002 bis 2015 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| VAM | 3 | 1972 bis 1983 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Vanderhall | 3 | 2016 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Vauxhall | 35 | 1930 bis 2017 | 0 % | 0 % | 0 % | 0 % | 100 % | 0 % | 0 % | 0,0 |
| Vector | 2 | 1989 bis 1999 | 0 % | 0 % | 0 % | 0 % |  | 0 % | 0 % | 0,0 |
| Vemag | 3 | 1958 bis 1967 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Vencer | 1 | 2015 bis 2015 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Venturi | 4 | 1987 bis 2015 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Venucia | 13 | 2012 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Vespa | 1 | 1957 bis 1961 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| VinFast | 13 | 2019 bis heute | 0 % | 23 % | 0 % | 0 % | 0 % | 0 % | 31 % | 0,0 |
| Volga | 5 | 1956 bis 2010 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Volkswagen | 204 | 1938 bis heute | 49 % | 36 % | 9 % | 41 % | 100 % | 100 % | 28 % | 127,5 |
| Volvo | 66 | 1930 bis heute | 90 % | 55 % | 0 % | 39 % | 100 % | 100 % | 14 % | 32,5 |
| Voyah | 7 | 2021 bis heute | 29 % | 36 % | 0 % | 0 % | 0 % | 0 % | 21 % | 0,0 |
| VPG | 1 | 2011 bis 2016 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| VUHL | 1 | 2015 bis 2020 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| W Motors | 2 | 2013 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Wallyscar | 4 | 2008 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Wartburg | 2 | 1966 bis 1991 | 0 % | 88 % | 0 % |  |  |  |  | 0,0 |
| Weltmeister | 5 | 2018 bis 2022 | 60 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Wheego | 2 | 2011 bis 2013 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Wiesmann | 5 | 1993 bis 2013 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Willys | 10 | 1941 bis 1977 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| Wuling | 40 | 2002 bis heute | 2 % | 5 % | 0 % | 0 % | 0 % | 0 % | 4 % | 0,0 |
| XEV | 1 | 2022 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Xiaomi | 4 | 2024 bis heute | 50 % | 50 % | 0 % | 0 % | 0 % | 0 % | 25 % | 0,0 |
| Xpeng | 14 | 2018 bis heute | 43 % | 75 % | 0 % | 0 % | 0 % | 0 % | 32 % | 0,2 |
| Yangwang | 3 | 2023 bis heute | 67 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Yema | 3 | 2015 bis 2023 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| YES! | 2 | 2001 bis 2009 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Youngman | 1 | 2010 bis 2015 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Yuanhang | 4 | 2023 bis 2024 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Yudo | 3 | 2018 bis heute | 33 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Yugo | 1 | 1980 bis 2008 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Yulon | 1 | 1986 bis 1995 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Yutong | 1 | 2024 bis heute | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Zacua | 1 | 2018 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Zap | 1 | 2006 bis 2009 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Zastava | 5 | 1955 bis 2008 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Zedriv | 3 | 2020 bis 2022 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Zeekr | 8 | 2021 bis heute | 88 % | 59 % | 0 % | 0 % | 0 % | 0 % | 25 % | 0,2 |
| ZENN | 1 | 2006 bis 2010 | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Zenvo | 2 | 2009 bis 2025 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Zhidou | 2 | 2014 bis heute | 0 % | 0 % |  | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Zimmer | 2 | 1980 bis 1988 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Zinoro | 1 | 2017 bis 2020 | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Zotye | 17 | 2005 bis heute | 6 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |
| Żuk | 1 | 1959 bis 1998 | 0 % | 0 % | 0 % |  |  |  |  | 0,0 |
| Zündapp | 1 | 1957 bis 1958 |  | 0 % | 0 % |  |  |  |  | 0,0 |
| ZX Auto | 5 | 2000 bis heute | 40 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0 % | 0,0 |

## Je Baureihe

<details><summary>Abarth (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 500 I | 2008 bis 2024 | ja | ja | nein | nein | ja | ja | nein |
| 500e II | ab 2023 | ja | nein |  | nein | ja | ja | nein |
| 124 Spider II | 2016 bis 2019 | ja | nein | nein | nein | ja | ja | nein |
| 600e I | ab 2025 | nein | ja |  | nein | ja | ja | nein |

</details>

<details><summary>Acadian (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Invader / Canso I | 1962 bis 1971 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Acura (39)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Legend I | 1986 bis 1990 | ja | nein | nein |  |  |  |  |
| Legend II | 1991 bis 1995 | ja | nein | nein |  |  |  |  |
| Integra II | 1990 bis 1993 | ja | nein | nein |  |  |  |  |
| Integra III | 1994 bis 2001 | ja | nein | nein | ja |  | ja | teils |
| Integra V | ab 2023 | ja | nein | nein | ja | ja | ja | teils |
| RSX I | 2002 bis 2006 | ja | teils | nein | nein |  | ja | teils |
| TL I | 1996 bis 1998 | ja | nein | nein | ja |  | ja | teils |
| TL II | 1999 bis 2003 | ja | nein | nein | ja |  | ja | teils |
| TL III | 2004 bis 2008 | ja | nein | nein | ja | ja | ja | teils |
| TL IV | 2009 bis 2014 | ja | nein | nein | ja | ja | ja | teils |
| TSX I | 2004 bis 2008 | ja | nein | nein | ja | ja | ja | teils |
| TSX II | 2009 bis 2014 | ja | nein | nein | ja | ja | ja | teils |
| RL I | 1996 bis 2004 | ja | nein | nein | nein |  | ja | teils |
| RL II | 2005 bis 2012 | ja | nein | nein | nein | ja | ja | teils |
| MDX I | 2001 bis 2006 | ja | nein | nein | ja |  | ja | teils |
| MDX II | 2007 bis 2013 | ja | nein | nein | ja | ja | ja | teils |
| MDX III | 2014 bis 2020 | ja | nein | nein | ja | ja | ja | teils |
| MDX IV | ab 2022 | ja | nein | nein | ja | ja | ja | teils |
| RDX I | 2007 bis 2012 | ja | nein | nein | ja | ja | ja | teils |
| RDX II | 2013 bis 2018 | ja | nein | nein | ja | ja | ja | teils |
| RDX III | ab 2019 | ja | nein | nein | ja | ja | ja | teils |
| ILX I | 2013 bis 2022 | ja | ja | nein | ja | ja | ja | teils |
| TLX I | 2015 bis 2020 | ja | nein | nein | ja | ja | ja | teils |
| TLX II | ab 2021 | ja | nein | nein | teils | ja | ja | teils |
| ZDX I | 2010 bis 2013 | ja | ja | nein | nein | ja | ja | teils |
| ZDX II | ab 2024 | ja | nein |  | teils | ja | ja | teils |
| ADX I | ab 2025 | ja | nein | nein | nein | ja | ja | nein |
| CSX I | 2006 bis 2011 | nein | nein | nein | ja | ja | ja | nein |
| CDX I | 2016 bis 2022 | nein | nein | nein | nein | ja | ja | nein |
| CL I | 1997 bis 1999 | ja | nein | nein | nein |  | ja | nein |
| CL II | 2001 bis 2003 | ja | nein | nein | nein |  | ja | nein |
| EL I | 1997 bis 2000 | nein | nein | nein | nein |  | ja | nein |
| EL II | 2001 bis 2005 | nein | nein | nein | nein |  | ja | nein |
| Integra I | 1986 bis 1989 | nein | nein | nein |  |  |  |  |
| NSX NA1 | 1991 bis 2005 | nein | nein | nein | nein |  | ja | nein |
| NSX NC1 | 2017 bis 2022 | ja | nein | nein | nein | ja | ja | nein |
| RLX I | 2014 bis 2020 | ja | nein | nein | nein | ja | ja | nein |
| SLX I | 1996 bis 1999 | nein | nein | nein | nein |  | ja | nein |
| Vigor I | 1991 bis 1994 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Adam (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Revo I | 2005 bis 2006 | nein | nein | nein | nein |  | nein | nein |

</details>

<details><summary>Adamo (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| GT I | 1970 bis 1990 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Addax (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| MT I | 2021 bis 2025 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Agrale (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Marruá I | ab 2005 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>AIL (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Storm I | 1991 bis 1996 | nein | nein | nein |  |  |  |  |
| Storm II | ab 2006 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Aishang (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| A100C I | ab 2025 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Aistaland (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| GT7 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| GX7 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Aito (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| M5 I | ab 2022 | nein | nein | nein | nein | nein | nein | teils |
| M7 I | ab 2022 | nein | ja | nein | nein | nein | nein | teils |
| M9 I | ab 2023 | ja | nein | nein | nein | nein | nein | teils |
| M6 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| M7 II | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| M8 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| M9 II | ab 2026 | ja | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Aiways (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| U5 I | ab 2019 | nein | ja |  | teils | nein | nein | teils |
| U6 I | ab 2022 | nein | ja |  | nein | nein | nein | teils |

</details>

<details><summary>Aixam (11)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 300 I | 1998 bis 2006 | nein | nein | nein |  |  |  |  |
| 400 and 500 I | 1996 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| A.721 and A.741 I | 2005 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| A540 I | 1992 bis 2005 | nein | nein | nein |  |  |  |  |
| City I | ab 2010 | nein | nein | nein | nein | nein | nein | nein |
| Pro I | ab 2014 | nein | nein | nein | nein | nein | nein | nein |
| Scouty I | 2005 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Typ C3 I | 2000 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Typ E2 I | 2003 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Typ E6 I | 2002 bis 2005 | nein | nein | nein |  |  |  |  |
| Typ K I | 2007 bis 2019 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Alfa Romeo (40)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Alfasud I | 1971 bis 1989 | nein | ja | nein |  |  |  |  |
| Giulietta 116 | 1977 bis 1985 | nein | ja | nein |  |  |  |  |
| Alfetta I | 1972 bis 1984 | nein | teils | nein |  |  |  |  |
| 33 I | 1983 bis 1995 | nein | teils | nein |  |  |  |  |
| 75 I | 1985 bis 1992 | nein | ja | nein |  |  |  |  |
| 164 I | 1987 bis 1998 | ja | ja | nein | nein |  | ja | nein |
| 155 I | 1992 bis 1998 | ja | ja | nein | nein |  | ja | nein |
| 145 I | 1994 bis 2001 | ja | ja | nein | nein |  | ja | nein |
| GTV 916 | 1995 bis 2005 | ja | ja | nein | nein |  | ja | nein |
| 156 I | 1997 bis 2006 | ja | ja | nein | nein |  | ja | nein |
| 166 I | 1998 bis 2007 | ja | ja | nein | nein |  | ja | nein |
| 147 I | 2000 bis 2010 | ja | ja | nein | nein | ja | ja | nein |
| GT I | 2003 bis 2010 | ja | ja | nein | nein | ja | ja | nein |
| 159 I | 2005 bis 2011 | ja | ja | nein | nein | ja | ja | nein |
| Brera I | 2005 bis 2010 | ja | ja | nein | nein | ja | ja | nein |
| MiTo I | 2008 bis 2018 | ja | ja | nein | ja | ja | ja | nein |
| Giulietta 940 | 2010 bis 2020 | ja | nein | nein | nein | ja | ja | nein |
| 4C I | 2013 bis 2020 | ja | ja | nein | nein | ja | ja | nein |
| Giulia 952 | ab 2016 | ja | ja | nein | ja | ja | ja | nein |
| Stelvio 949 | ab 2017 | ja | ja | nein | nein | ja | ja | nein |
| Tonale I | ab 2022 | ja | ja | nein | nein | ja | ja | nein |
| Junior I | ab 2024 | ja | ja | nein | nein | ja | ja | nein |
| 1900 I | 1950 bis 1959 |  | nein | nein |  |  |  |  |
| Giulietta 750/101 | 1954 bis 1965 |  | nein | nein |  |  |  |  |
| Romeo I | 1954 bis 1983 | nein | nein | nein |  |  |  |  |
| 2000 I | 1958 bis 1962 |  | nein | nein |  |  |  |  |
| 2600 I | 1962 bis 1968 |  | nein | nein |  |  |  |  |
| Giulia 105 | 1962 bis 1978 |  | nein | nein |  |  |  |  |
| GT 105 I | 1963 bis 1977 |  | nein | nein |  |  |  |  |
| Spider 105/115 | 1966 bis 1993 | nein | nein | nein |  |  |  |  |
| 1750 Berlina | 1968 bis 1977 |  | nein | nein |  |  |  |  |
| Montreal I | 1970 bis 1977 |  | nein | nein |  |  |  |  |
| 2300 I | 1974 bis 1986 | nein | nein | nein |  |  |  |  |
| Alfa 6 I | 1979 bis 1986 | nein | nein | nein |  |  |  |  |
| Arna I | 1983 bis 1987 | nein | nein | nein |  |  |  |  |
| 90 I | 1984 bis 1987 | nein | nein | nein |  |  |  |  |
| SZ I | 1989 bis 1994 | nein | nein | nein |  |  |  |  |
| 8C Competizione I | 2007 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| 33 Stradale II | ab 2024 | nein | nein | nein | nein | ja | ja | nein |
| 2300 (Brazil) I | 1974 bis 1986 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Alkè (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| ATX I | ab 2014 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Alpina (45)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| B3 F30 | 2013 bis 2019 | nein | nein | nein | nein | nein | nein | teils |
| B3 G20 | 2019 bis 2025 | nein | nein | nein | nein | nein | nein | teils |
| B5 G30 | 2017 bis 2024 | nein | nein | nein | nein | nein | nein | teils |
| XB7 G07 | 2020 bis 2025 | nein | ja | nein | ja | nein | nein | teils |
| B6 E21 | 1978 bis 1983 | nein | nein | nein |  |  |  |  |
| B7 Turbo E12 | 1978 bis 1982 | nein | nein | nein |  |  |  |  |
| B7 Turbo Coupé E24 | 1978 bis 1988 | nein | nein | nein |  |  |  |  |
| C1 E21 | 1980 bis 1983 | nein | nein | nein |  |  |  |  |
| B9 E28 | 1981 bis 1985 | nein | nein | nein |  |  |  |  |
| B9 Coupé E24 | 1982 bis 1985 | nein | nein | nein |  |  |  |  |
| C1 E30 | 1983 bis 1987 | nein | nein | nein |  |  |  |  |
| B6 E30 | 1984 bis 1990 | nein | nein | nein |  |  |  |  |
| B7 Turbo E28 | 1984 bis 1987 | nein | nein | nein |  |  |  |  |
| B10 E28 | 1985 bis 1987 | nein | nein | nein |  |  |  |  |
| C2 E30 | 1985 bis 1987 | nein | nein | nein |  |  |  |  |
| B11 E32 | 1987 bis 1994 | nein | nein | nein |  |  |  |  |
| B3 E30 | 1987 bis 1992 | nein | nein | nein |  |  |  |  |
| B10 E34 | 1988 bis 1996 | nein | nein | nein |  |  |  |  |
| B12 E32 | 1988 bis 1994 | nein | nein | nein |  |  |  |  |
| Roadster Limited Edition Z1 | 1990 bis 1991 | nein | nein | nein |  |  |  |  |
| B12 Coupé E31 | 1990 bis 1996 | nein | nein | nein |  |  |  |  |
| B6 E36 | 1992 bis 1993 | nein | nein | nein |  |  |  |  |
| B3 E36 | 1993 bis 1999 | nein | nein | nein |  |  |  |  |
| B8 E36 | 1995 bis 1998 | nein | nein | nein |  |  |  |  |
| B12 E38 | 1995 bis 2001 | nein | nein | nein | nein |  | nein | nein |
| B10 E39 | 1997 bis 2004 | nein | nein | nein | nein |  | nein | nein |
| B3 E46 | 1999 bis 2006 | nein | nein | nein | nein |  | nein | nein |
| D10 E39 | 2000 bis 2003 | nein | nein | nein | nein |  | nein | nein |
| Roadster V8 E52 | 2002 bis 2003 | nein | nein | nein | nein |  | nein | nein |
| Roadster S E85 | 2003 bis 2005 | nein | nein | nein | nein |  | nein | nein |
| B7 E65 | 2003 bis 2008 | nein | nein | nein | nein | nein | nein | nein |
| B5 E60 | 2005 bis 2010 | nein | nein | nein | nein | nein | nein | nein |
| D3 E90 | 2005 bis 2013 | nein | nein | nein | nein | nein | nein | nein |
| B6 E63 | 2006 bis 2008 | nein | nein | nein | nein | nein | nein | nein |
| B3 E90 | 2007 bis 2013 | nein | nein | nein | nein | nein | nein | nein |
| B5 F10 | 2011 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| B6 F12 | 2011 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| XD3 F25 | 2013 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| B4 F32 | 2014 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| XD3 G01 | 2018 bis 2024 | nein | nein | nein | nein | nein | nein | nein |
| XD4 G02 | 2018 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| B7 F01 | 2009 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| B7 G12 | 2016 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| B8 Gran Coupé G16 | 2021 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| B4 Gran Coupé G26 | 2022 bis 2025 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Alpine (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| A610 I | 1991 bis 1995 | nein | ja | nein |  |  |  |  |
| A110 II | ab 2017 | ja | ja | nein | nein | ja | nein | nein |
| A290 I | ab 2024 | nein | ja |  | nein | ja | nein | nein |
| A390 I | ab 2026 | nein | ja |  | nein | ja | nein | nein |

</details>

<details><summary>AMC (11)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| AMX I | 1968 bis 1970 |  | nein | nein |  |  |  |  |
| Ambassador V to VIII | 1965 bis 1974 |  | nein | nein |  |  |  |  |
| Concord I | 1977 bis 1983 | nein | nein | nein |  |  |  |  |
| Eagle I | 1979 bis 1987 | nein | nein | nein |  |  |  |  |
| Gremlin I | 1970 bis 1978 |  | nein | nein |  |  |  |  |
| Hornet I | 1969 bis 1977 |  | nein | nein |  |  |  |  |
| Javelin I and II | 1967 bis 1974 |  | nein | nein |  |  |  |  |
| Matador I and II | 1970 bis 1978 |  | nein | nein |  |  |  |  |
| Pacer I | 1975 bis 1979 |  | nein | nein |  |  |  |  |
| Rebel I | 1967 bis 1970 |  | nein | nein |  |  |  |  |
| Spirit I | 1978 bis 1983 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Amphicar (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 770 I | 1961 bis 1968 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Anadol (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| A1 I | 1966 bis 1975 |  | nein | nein |  |  |  |  |
| A2 I | 1970 bis 1981 | nein | nein | nein |  |  |  |  |
| A8-16 I | 1981 bis 1984 | nein | nein | nein |  |  |  |  |
| Böcek I | 1975 bis 1977 |  | nein | nein |  |  |  |  |
| STC-16 I | 1973 bis 1975 |  | nein | nein |  |  |  |  |
| SV-1600 I | 1973 bis 1982 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Apollo (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Intensa Emozione I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Arcimoto (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| FUV I | 2017 bis 2023 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>ARO (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 10 I | 1980 bis 2006 | nein | nein | nein | nein |  | nein | nein |
| 24 I | 1969 bis 2006 | nein | nein | nein | nein |  | nein | nein |
| IMS 57 I | 1957 bis 1959 |  | nein | nein |  |  |  |  |
| M461 I | 1964 bis 1975 |  | nein | nein |  |  |  |  |
| M59 I | 1959 bis 1964 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Arola (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Arola I | 1975 bis 1983 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Artega (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| GT I | 2009 bis 2012 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Asia Motors (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Rocsta I | 1990 bis 1997 | ja | nein | nein |  |  |  |  |
| Towner I | 1992 bis 2002 | nein | nein | nein | nein |  | nein | nein |
| Combi I | 1983 bis 2002 | nein | nein | nein | nein |  | nein | nein |

</details>

<details><summary>Aspark (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Owl I | 2020 bis 2024 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Aston Martin (34)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| V8 I | 1972 bis 1990 | nein | ja | nein |  |  |  |  |
| Virage I | 1988 bis 2000 | ja | ja | nein | nein |  | nein | nein |
| DB7 I | 1994 bis 2004 | ja | ja | nein | nein |  | nein | nein |
| Vanquish I | 2001 bis 2007 | ja | teils | nein | nein |  | nein | nein |
| DB9 I | 2004 bis 2016 | ja | ja | nein | nein | nein | nein | nein |
| V8 Vantage I | 2005 bis 2017 | ja | ja | nein | nein | nein | nein | nein |
| Rapide I | 2010 bis 2020 | ja | ja | nein | nein | nein | nein | nein |
| Vanquish II | 2012 bis 2018 | ja | ja | nein | nein | nein | nein | nein |
| DB11 I | 2016 bis 2023 | ja | ja | nein | nein | nein | nein | nein |
| Vantage II | ab 2018 | ja | ja | nein | nein | nein | nein | nein |
| DBX I | ab 2020 | ja | ja | nein | nein | nein | nein | nein |
| DB12 I | ab 2023 | ja | ja | nein | nein | nein | nein | nein |
| Valhalla I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| DB1 I | 1948 bis 1950 |  | nein | nein |  |  |  |  |
| DB2 I | 1950 bis 1953 |  | nein | nein |  |  |  |  |
| DB2/4 I | 1953 bis 1957 |  | nein | nein |  |  |  |  |
| DB Mark III I | 1957 bis 1959 |  | nein | nein |  |  |  |  |
| DB4 I | 1958 bis 1963 |  | nein | nein |  |  |  |  |
| DB5 I | 1963 bis 1965 |  | nein | nein |  |  |  |  |
| DB6 I | 1965 bis 1971 |  | nein | nein |  |  |  |  |
| DBS I | 1967 bis 1972 |  | nein | nein |  |  |  |  |
| Vantage I | 1972 bis 1973 |  | nein | nein |  |  |  |  |
| Lagonda I | 1974 bis 1990 | nein | nein | nein |  |  |  |  |
| V8 Zagato I | 1986 bis 1990 | nein | nein | nein |  |  |  |  |
| DBS II | 2007 bis 2012 | ja | teils | nein | nein | nein | nein | nein |
| One-77 I | 2009 bis 2012 | nein | nein | nein | nein | nein | nein | nein |
| Cygnet I | 2011 bis 2013 | nein | nein | nein | nein | nein | nein | nein |
| Virage II | 2011 bis 2012 | ja | nein | nein | nein | nein | nein | nein |
| Vulcan I | 2015 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Lagonda Taraf I | 2015 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| DBS Superleggera I | 2018 bis 2024 | ja | nein | nein | nein | nein | nein | nein |
| Valkyrie I | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| Valour I | 2023 bis 2024 | nein | nein | nein | nein | nein | nein | nein |
| Vanquish III | ab 2024 | nein | ja | nein | nein | nein | nein | nein |

</details>

<details><summary>Asüna (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| SE / GT I | 1993 bis 1993 | nein | nein | nein |  |  |  |  |
| Sunfire I | 1993 bis 1993 | nein | nein | nein |  |  |  |  |
| Sunrunner I | 1992 bis 1993 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Audi (77)</summary>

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
| Front UW 220 and UW 225 | 1933 bis 1938 |  | nein | nein |  |  |  |  |
| 920 I | 1938 bis 1940 |  | nein | nein |  |  |  |  |
| 60/72/75/80/Super 90 F103 | 1965 bis 1972 |  | nein | nein |  |  |  |  |
| 100 C1 | 1968 bis 1976 |  | nein | nein |  |  |  |  |
| 100 Coupé S C1 | 1970 bis 1976 |  | nein | nein |  |  |  |  |
| 100 C2 | 1976 bis 1982 | nein | nein | nein |  |  |  |  |
| 50 I | 1974 bis 1978 |  | nein | nein |  |  |  |  |
| 80 B1 | 1972 bis 1978 |  | nein | nein |  |  |  |  |
| Coupé B2 | 1980 bis 1988 | nein | nein | nein |  |  |  |  |
| RS 2 Avant B4 | 1994 bis 1995 | ja | nein | nein |  |  |  |  |
| A4 Cabriolet B6 and B7 | 2002 bis 2009 | nein | nein | nein | nein | ja | ja | nein |
| Q7 G8 | ab 2026 | nein | nein | nein | ja | ja | ja | nein |
| 100 (China) C3 | 1988 bis 1999 | nein | nein | nein |  |  |  |  |
| A7L (China) 4K | ab 2021 | nein | nein | nein | nein | ja | ja | nein |
| Q5 e-tron I | ab 2022 | nein | nein |  | nein | ja | ja | nein |
| Q6 (China) I | ab 2022 | nein | nein | nein | nein | ja | ja | nein |
| E5 Sportback I | ab 2025 | nein | nein |  | nein | ja | ja | nein |
| E7X I | ab 2026 | nein | nein |  | nein | ja | ja | nein |

</details>

<details><summary>Austin (45)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Metro I | 1980 bis 1990 | ja | ja | nein |  |  |  |  |
| Maestro I | 1983 bis 1994 | nein | ja | nein |  |  |  |  |
| Montego I | 1984 bis 1994 | ja | ja | nein |  |  |  |  |
| 7 I | 1930 bis 1939 |  | nein | nein |  |  |  |  |
| 10 I | 1932 bis 1947 |  | nein | nein |  |  |  |  |
| 12 I | 1930 bis 1939 |  | nein | nein |  |  |  |  |
| 16 I | 1930 bis 1937 |  | nein | nein |  |  |  |  |
| 8 I | 1939 bis 1948 |  | nein | nein |  |  |  |  |
| A30 I | 1951 bis 1956 |  | nein | nein |  |  |  |  |
| A35 I | 1956 bis 1968 |  | nein | nein |  |  |  |  |
| A40 Devon | 1947 bis 1952 |  | nein | nein |  |  |  |  |
| A40 Sports | 1950 bis 1953 |  | nein | nein |  |  |  |  |
| A40 Somerset | 1952 bis 1954 |  | nein | nein |  |  |  |  |
| A40 Farina | 1958 bis 1967 |  | nein | nein |  |  |  |  |
| A70 Hampshire | 1948 bis 1950 |  | nein | nein |  |  |  |  |
| A70 Hereford | 1950 bis 1954 |  | nein | nein |  |  |  |  |
| A90 Atlantic I | 1949 bis 1952 |  | nein | nein |  |  |  |  |
| Cambridge A40 | 1954 bis 1956 |  | nein | nein |  |  |  |  |
| Cambridge A50 | 1954 bis 1957 |  | nein | nein |  |  |  |  |
| Cambridge A55 | 1957 bis 1961 |  | nein | nein |  |  |  |  |
| Cambridge A60 | 1961 bis 1969 |  | nein | nein |  |  |  |  |
| Westminster A90 | 1954 bis 1956 |  | nein | nein |  |  |  |  |
| Westminster A95/A105 | 1956 bis 1959 |  | nein | nein |  |  |  |  |
| Westminster A99 | 1959 bis 1961 |  | nein | nein |  |  |  |  |
| Westminster A110 | 1961 bis 1968 |  | nein | nein |  |  |  |  |
| Sheerline I | 1947 bis 1954 |  | nein | nein |  |  |  |  |
| Princess A135 | 1947 bis 1968 |  | nein | nein |  |  |  |  |
| Champ I | 1951 bis 1956 |  | nein | nein |  |  |  |  |
| Gipsy I | 1958 bis 1968 |  | nein | nein |  |  |  |  |
| FX3 I | 1948 bis 1958 |  | nein | nein |  |  |  |  |
| FX4 I | 1958 bis 1997 | nein | nein | nein |  |  |  |  |
| 1100/1300 I | 1963 bis 1974 |  | nein | nein |  |  |  |  |
| 1800/2200 I | 1964 bis 1975 |  | nein | nein |  |  |  |  |
| 3-Litre I | 1967 bis 1971 |  | nein | nein |  |  |  |  |
| Freeway I | 1962 bis 1965 |  | nein | nein |  |  |  |  |
| Lancer I | 1958 bis 1964 |  | nein | nein |  |  |  |  |
| Maxi I | 1969 bis 1981 | nein | nein | nein |  |  |  |  |
| Kimberley I | 1970 bis 1972 |  | nein | nein |  |  |  |  |
| Apache I | 1971 bis 1978 |  | nein | nein |  |  |  |  |
| Marina I | 1971 bis 1980 |  | nein | nein |  |  |  |  |
| Allegro I | 1973 bis 1982 | nein | nein | nein |  |  |  |  |
| Princess 18-22 | 1975 bis 1981 | nein | nein | nein |  |  |  |  |
| Ambassador I | 1982 bis 1984 | nein | nein | nein |  |  |  |  |
| Metropolitan I | 1953 bis 1961 |  | nein | nein |  |  |  |  |
| Mini Moke I | 1964 bis 1993 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Austin-Healey (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 100 I | 1953 bis 1956 |  | nein | nein |  |  |  |  |
| 100-6 I | 1956 bis 1959 |  | nein | nein |  |  |  |  |
| 3000 I | 1959 bis 1967 |  | nein | nein |  |  |  |  |
| Sprite I | 1958 bis 1971 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Auto Union (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 1000 I | 1958 bis 1963 |  | nein | nein |  |  |  |  |
| 1000 Sp I | 1958 bis 1965 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Autobianchi (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| A111 I | 1969 bis 1972 |  | nein | nein |  |  |  |  |
| A112 I to VII | 1969 bis 1986 | nein | nein | nein |  |  |  |  |
| Bianchina I | 1957 bis 1969 |  | nein | nein |  |  |  |  |
| Primula I | 1964 bis 1970 |  | nein | nein |  |  |  |  |
| Stellina I | 1964 bis 1965 |  | nein | nein |  |  |  |  |
| Y10 I | 1985 bis 1995 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Autozam (9)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Carol AC6 | 1995 bis 1998 | nein | nein | nein |  |  |  |  |
| Scrum DG41 | 1989 bis 1991 | nein | nein | nein |  |  |  |  |
| Scrum DK51/DM51 | 1991 bis 1999 | nein | nein | nein |  |  |  |  |
| AZ-Wagon I | 1994 bis 1998 | nein | nein | nein |  |  |  |  |
| AZ-3 EC | 1991 bis 1998 | nein | nein | nein |  |  |  |  |
| AZ-1 PG6SA | 1992 bis 1994 | nein | nein | nein |  |  |  |  |
| Carol AA5/AA6 | 1989 bis 1995 | nein | nein | nein |  |  |  |  |
| Clef I | 1992 bis 1994 | nein | nein | nein |  |  |  |  |
| Revue I | 1990 bis 1998 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Auverland (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| A2 I | 1984 bis 1987 | nein | nein | nein |  |  |  |  |
| A3 I | 1987 bis 2005 | nein | nein | nein | nein |  | nein | nein |

</details>

<details><summary>Avanti (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Avanti II | 1987 bis 1991 | nein | nein | nein |  |  |  |  |
| Avanti III | 2000 bis 2006 | nein | nein | nein | nein |  | nein | nein |
| Avanti II I | 1965 bis 1986 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Avatr (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 11 I | ab 2022 | ja | ja | nein | nein | nein | nein | teils |
| 12 I | ab 2023 | ja | nein | nein | nein | nein | nein | teils |
| 07 I | ab 2024 | ja | ja | nein | nein | nein | nein | teils |
| 06 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| T09 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Avia (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| A11 Trend I | 1994 bis 1996 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Azure Dynamics (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Transit Connect Electric I | 2010 bis 2012 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>BAIC (53)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Arcfox Alpha S5 I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| Arcfox Alpha T5 I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| Arcfox Alpha T7 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Arcfox Alpha-S6 I | ab 2021 | nein | nein |  | nein | nein | nein | nein |
| Arcfox Alpha-T6 I | ab 2020 | nein | nein |  | nein | nein | nein | nein |
| Arcfox Beta S3 I | ab 2026 | nein | nein |  | nein | nein | nein | nein |
| Arcfox Beta T1 I | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| Arcfox GT I | 2020 bis 2020 | nein | nein |  | nein | nein | nein | nein |
| Arcfox Kaola I | ab 2023 | nein | nein |  | nein | nein | nein | nein |
| Arcfox Lite I | 2017 bis 2020 | nein | nein |  | nein | nein | nein | nein |
| Arcfox Wendao V9 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| BJ30 I | 2015 bis 2020 | ja | nein | nein | nein | nein | nein | nein |
| BJ30 II | 2020 bis 2023 | ja | nein | nein | nein | nein | nein | nein |
| BJ30 III | ab 2024 | ja | nein | nein | nein | nein | nein | nein |
| BJ40 I | ab 2013 | nein | nein | nein | nein | nein | nein | nein |
| BJ40 II | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| BJ60 I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| BJ80 I | 2016 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| BJ90 I | 2016 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| BJEV EC3 I | 2016 bis 2020 | ja | nein |  | nein | nein | nein | nein |
| EX3 I | 2018 bis 2022 | ja | nein |  | nein | nein | nein | nein |
| Huansu H2 I | ab 2015 | nein | nein | nein | nein | nein | nein | nein |
| Huansu H3 I | 2015 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Huansu H5 I | 2017 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Huansu H6 I | ab 2016 | nein | nein | nein | nein | nein | nein | nein |
| Huansu S2 I | 2014 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Huansu S3 I | 2014 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Huansu S5 I | 2016 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Huansu S6 I | 2015 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Huansu S7 I | 2016 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Mofang I | ab 2022 | ja | nein | nein | nein | nein | nein | nein |
| Senova D20 I | 2012 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Senova D60 I | 2014 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Senova X25 I | 2015 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Senova X65 I | 2014 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Stelato G9 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Stelato S9 I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| Stelato V8 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| U5 I | 2013 bis 2017 | ja | nein | nein | nein | nein | nein | nein |
| U5 II | ab 2017 | ja | nein | nein | nein | nein | nein | nein |
| U7 I | 2013 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| U7 II | 2018 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| Weiwang 205 I | 2012 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Weiwang 306 I | 2011 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Weiwang 407 EV I | ab 2018 | ja | nein |  | nein | nein | nein | nein |
| Weiwang M20 I | 2013 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Weiwang M50F I | 2016 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| X3 I | 2016 bis 2018 | ja | nein | nein | nein | nein | nein | nein |
| X3 II | ab 2019 | ja | nein | nein | nein | nein | nein | nein |
| X5 I | 2015 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| X5 II | 2017 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| X7 I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| Xingtan 5X I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Baojun (21)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 310 I | 2016 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| 360 I | 2018 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| 510 I | 2017 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| 530 I | ab 2018 | nein | nein | nein | nein | nein | nein | nein |
| 560 I | 2015 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| 630 I | 2011 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| 730 I | 2014 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| 730 II | ab 2017 | nein | nein | nein | nein | nein | nein | nein |
| E100 I | 2017 bis 2021 | ja | nein |  | nein | nein | nein | nein |
| E200 I | 2018 bis 2025 | nein | nein |  | nein | nein | nein | nein |
| KiWi EV I | 2020 bis 2025 | nein | nein |  | nein | nein | nein | nein |
| RC-5 I | 2020 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| RC-6 I | 2019 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| RM-5 I | 2019 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| RS-3 I | 2019 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| RS-5 I | 2018 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| RS-7 I | 2020 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Xiangjing I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| Yep I | ab 2023 | ja | nein |  | nein | nein | nein | nein |
| Yunduo I | ab 2023 | nein | nein |  | nein | nein | nein | nein |
| Yunhai I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Baolong (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Pegasus I | 2001 bis 2005 | nein | nein | nein | nein |  | nein | nein |

</details>

<details><summary>Barkas (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| B 1000 I | 1961 bis 1991 | nein | nein | nein |  |  |  |  |
| V 901/2 I | 1954 bis 1961 |  | nein | nein |  |  |  |  |

</details>

<details><summary>BAW (9)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 212 T01 I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| 212 X03 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| BJ212 I | ab 1965 | nein | nein | nein | nein | nein | nein | nein |
| Dongfanghong BJ760 I | 1960 bis 1969 |  | nein | nein |  |  |  |  |
| Luba I | 2001 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Ruisheng M8 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Ruisheng Wangpai M7 I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| Yuanbao I | ab 2021 | nein | nein |  | nein | nein | nein | nein |
| Yusheng I | 2010 bis 2017 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Beaumont (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Beaumont I | 1966 bis 1969 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Bedford (9)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| HA I | 1964 bis 1983 | nein | nein | nein |  |  |  |  |
| Beagle I | 1964 bis 1973 |  | nein | nein |  |  |  |  |
| CA I | 1952 bis 1969 |  | nein | nein |  |  |  |  |
| CF I | 1969 bis 1986 | nein | nein | nein |  |  |  |  |
| Chevanne I | 1976 bis 1982 | nein | nein | nein |  |  |  |  |
| KB I | 1976 bis 1980 |  | nein | nein |  |  |  |  |
| KB II | 1980 bis 1988 | nein | nein | nein |  |  |  |  |
| Midi I | 1985 bis 1994 | nein | nein | nein |  |  |  |  |
| Rascal I | 1986 bis 1993 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Bellier (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 503 I | 2005 bis 2009 | nein | nein | nein | nein | nein | nein | nein |
| B8 I | ab 2015 | nein | nein | nein | nein | nein | nein | nein |
| BLX I | 2003 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Docker I | 2015 bis 2024 | nein | nein | nein | nein | nein | nein | nein |
| Jade I | 2011 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Opale I | 2005 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| Wendy I | 2009 bis 2017 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Bentley (28)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Mulsanne I | 1980 bis 1992 | nein | nein | nein |  |  |  |  |
| Arnage I | 1998 bis 2009 | ja | ja | nein | nein | nein | nein | nein |
| Continental GT I | 2003 bis 2011 | ja | ja | nein | nein | nein | nein | nein |
| Continental GT II | 2011 bis 2018 | ja | ja | nein | nein | nein | nein | nein |
| Continental GT III | 2018 bis 2024 | ja | ja | nein | nein | nein | nein | nein |
| Flying Spur III | ab 2019 | ja | ja | nein | nein | nein | nein | nein |
| Mulsanne II | 2010 bis 2020 | nein | ja | nein | nein | nein | nein | nein |
| Bentayga I | ab 2015 | nein | ja | nein | ja | nein | nein | nein |
| 8 Litre I | 1930 bis 1932 |  | nein | nein |  |  |  |  |
| 4 Litre I | 1931 bis 1931 |  | nein | nein |  |  |  |  |
| 3½ Litre/4¼ Litre Derby | 1933 bis 1939 |  | nein | nein |  |  |  |  |
| Mark V I | 1939 bis 1941 |  | nein | nein |  |  |  |  |
| Mark VI I | 1946 bis 1952 |  | nein | nein |  |  |  |  |
| R Type I | 1952 bis 1955 |  | nein | nein |  |  |  |  |
| S1 I | 1955 bis 1959 |  | nein | nein |  |  |  |  |
| S2 I | 1959 bis 1962 |  | nein | nein |  |  |  |  |
| S3 I | 1962 bis 1965 |  | nein | nein |  |  |  |  |
| T-Serie T1 and T2 | 1965 bis 1980 |  | nein | nein |  |  |  |  |
| Eight I | 1984 bis 1992 | nein | nein | nein |  |  |  |  |
| Turbo R I | 1985 bis 1999 | ja | nein | nein | nein |  | nein | nein |
| Continental R I | 1991 bis 2003 | ja | nein | nein | nein |  | nein | nein |
| Brooklands I | 1992 bis 1998 | nein | nein | nein | nein |  | nein | nein |
| Azure I | 1995 bis 2003 | ja | nein | nein | nein |  | nein | nein |
| Azure II | 2006 bis 2010 | ja | nein | nein | nein | nein | nein | nein |
| Brooklands Coupé II | 2008 bis 2011 | ja | nein | nein | nein | nein | nein | nein |
| Continental Flying Spur I | 2005 bis 2013 | nein | ja | nein | nein | nein | nein | nein |
| Flying Spur II | 2013 bis 2019 | ja | ja | nein | nein | nein | nein | nein |
| Continental GT IV | ab 2024 | ja | ja | nein | nein | nein | nein | nein |

</details>

<details><summary>Bertone (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Freeclimber I | 1989 bis 1992 | nein | nein | nein |  |  |  |  |
| Ritmo Cabrio I | 1982 bis 1987 | nein | nein | nein |  |  |  |  |
| X1/9 I | 1982 bis 1989 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Binz (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| hearse based on E-Klasse 212 | 2010 bis 2017 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Birba (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Birba I | ab 2025 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Birkin (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| S3 I | 1983 bis 2013 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Bisu (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| M3 I | 2016 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| T5 I | 2016 bis 2020 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Bitter (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| CD I | 1973 bis 1979 |  | nein | nein |  |  |  |  |
| SC I | 1981 bis 1989 | nein | nein | nein |  |  |  |  |
| Vero I | 2008 bis 2009 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Bizzarrini (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 5300 GT I | 1964 bis 1968 |  | nein | nein |  |  |  |  |
| P 538 I | 1965 bis 1968 |  | nein | nein |  |  |  |  |

</details>

<details><summary>BMW (126)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 3er E21 | 1975 bis 1983 | ja | ja | nein |  |  |  |  |
| 3er E30 | 1982 bis 1994 | ja | nein | nein |  |  |  |  |
| 3er E36 | 1990 bis 2000 | ja | nein | nein |  |  |  |  |
| 3er E46 | 1998 bis 2006 | ja | ja | ja | ja |  | nein | ja |
| 3er E90 | 2005 bis 2013 | ja | ja | ja | ja | ja | ja | ja |
| 3er F30 | 2012 bis 2019 | ja | ja | ja | ja | ja | ja | ja |
| 3er G20 | ab 2019 | ja | ja | nein | ja | ja | ja | ja |
| 1er E87 | 2004 bis 2013 | ja | ja | ja | ja | ja | ja | ja |
| 1er F20 | 2011 bis 2019 | ja | ja | ja | ja | ja | ja | ja |
| 1er F40 | 2019 bis 2024 | ja | ja | nein | ja | ja | ja | ja |
| 1er F70 | ab 2024 | ja | ja | nein | ja | ja | ja | teils |
| 2er Coupé F22 | 2014 bis 2021 | ja | ja | nein | ja | ja | ja | teils |
| 2er Coupé G42 | ab 2021 | ja | ja | nein | ja | ja | ja | teils |
| 2er Active Tourer F45 | 2014 bis 2021 | ja | ja | nein | ja | ja | ja | teils |
| 2er Gran Tourer F46 | 2015 bis 2022 | ja | ja | nein | ja | ja | ja | teils |
| 2er Active Tourer U06 | ab 2021 | ja | ja | nein | ja | ja | ja | teils |
| 2er Gran Coupé F44 | ab 2019 | ja | nein | nein | ja | ja | ja | teils |
| 4er F32 | 2013 bis 2020 | ja | ja | nein | teils | ja | ja | teils |
| 4er Gran Coupé F36 | 2014 bis 2021 | ja | ja | nein | nein | ja | ja | teils |
| 4er G22 | ab 2020 | ja | ja | nein | ja | ja | ja | teils |
| i4 G26 | ab 2021 | ja | ja |  | ja | ja | ja | teils |
| 5er E28 | 1981 bis 1988 | ja | ja | nein |  |  |  |  |
| 5er E34 | 1988 bis 1996 | ja | teils | nein |  |  |  |  |
| 5er E39 | 1995 bis 2004 | ja | ja | nein | ja |  | nein | nein |
| 5er E60 | 2003 bis 2010 | ja | ja | nein | ja | ja | ja | ja |
| 5er F10 | 2010 bis 2017 | ja | ja | ja | ja | ja | ja | ja |
| 5er G30 | 2017 bis 2023 | ja | ja | nein | ja | ja | ja | ja |
| 5er G60 | ab 2023 | ja | ja | nein | ja | ja | ja | teils |
| 6er E24 | 1976 bis 1989 | ja | teils | nein |  |  |  |  |
| 6er E63 | 2003 bis 2010 | ja | ja | nein | teils | ja | ja | teils |
| 6er F12 | 2011 bis 2018 | ja | ja | nein | ja | ja | ja | teils |
| 6er Gran Turismo G32 | 2017 bis 2023 | ja | ja | nein | ja | ja | ja | teils |
| 7er E23 | 1977 bis 1986 | ja | ja | nein |  |  |  |  |
| 7er E32 | 1986 bis 1994 | ja | teils | nein |  |  |  |  |
| 7er E38 | 1994 bis 2001 | ja | teils | nein | ja |  | nein | nein |
| 7er E65 | 2001 bis 2008 | ja | ja | nein | ja | ja | ja | teils |
| 7er F01 | 2008 bis 2015 | ja | ja | nein | ja | ja | ja | teils |
| 7er G11 | 2015 bis 2022 | ja | ja | nein | ja | ja | ja | teils |
| 7er G70 | ab 2022 | ja | ja | nein | ja | ja | ja | teils |
| 8er E31 | 1989 bis 1999 | ja | ja | nein |  |  |  |  |
| 8er G15 | ab 2018 | ja | ja | nein | nein | ja | ja | teils |
| X1 E84 | 2009 bis 2015 | ja | ja | nein | ja | ja | ja | ja |
| X1 F48 | 2015 bis 2022 | ja | ja | nein | ja | ja | ja | ja |
| X1 U11 | ab 2022 | ja | ja | nein | ja | ja | ja | ja |
| X2 F39 | 2017 bis 2023 | ja | ja | nein | teils | ja | ja | teils |
| X2 U10 | ab 2023 | ja | ja | nein | ja | ja | ja | teils |
| X3 E83 | 2003 bis 2010 | ja | ja | nein | ja | ja | ja | ja |
| X3 F25 | 2010 bis 2017 | ja | ja | nein | ja | ja | ja | ja |
| X3 G01 | 2017 bis 2024 | ja | ja | nein | ja | ja | ja | ja |
| X3 G45 | ab 2024 | ja | ja | nein | ja | ja | ja | teils |
| X4 F26 | 2014 bis 2018 | ja | ja | nein | ja | ja | ja | teils |
| X4 G02 | ab 2018 | ja | ja | nein | teils | ja | ja | teils |
| X5 E53 | 1999 bis 2006 | ja | teils | nein | ja |  | nein | nein |
| X5 E70 | 2006 bis 2013 | ja | ja | nein | ja | ja | ja | teils |
| X5 F15 | 2013 bis 2018 | ja | ja | nein | ja | ja | ja | teils |
| X5 G05 | 2018 bis 2026 | ja | ja | nein | ja | ja | ja | teils |
| X5 V | ab 2026 | ja | nein | nein | ja | ja | ja | nein |
| X6 E71 | 2008 bis 2014 | ja | ja | nein | ja | ja | ja | teils |
| X6 F16 | 2014 bis 2019 | ja | ja | nein | ja | ja | ja | teils |
| X6 G06 | ab 2019 | ja | ja | nein | ja | ja | ja | teils |
| X7 G07 | ab 2018 | ja | ja | nein | ja | ja | ja | teils |
| XM G09 | ab 2022 | ja | ja | nein | teils | ja | ja | teils |
| iX I20 | ab 2021 | ja | ja |  | ja | ja | ja | teils |
| iX3 NA5 | ab 2025 | ja | ja |  | teils | ja | ja | teils |
| Z1 E30/Z | 1989 bis 1991 | ja | ja | nein |  |  |  |  |
| Z3 E36/7 | 1995 bis 2002 | ja | teils | nein | nein |  | nein | nein |
| Z4 E85 | 2002 bis 2008 | ja | ja | nein | ja | ja | ja | teils |
| Z4 E89 | 2009 bis 2016 | ja | ja | nein | ja | ja | ja | teils |
| Z4 G29 | ab 2018 | ja | ja | nein | ja | ja | ja | teils |
| Z8 E52 | 2000 bis 2003 | ja | ja | nein | nein |  | nein | nein |
| i3 I01 | 2013 bis 2022 | ja | ja | nein | ja | ja | ja | teils |
| i3 II | ab 2026 | ja | ja |  | nein | ja | ja | nein |
| i8 I12 | 2014 bis 2020 | ja | ja | nein | ja | ja | ja | teils |
| iX5 I | ab 2027 | nein | nein |  | nein | ja | ja | nein |
| iX4 I | ab 2027 | nein | nein |  | nein | ja | ja | nein |
| iX3 G08 | 2020 bis 2025 | ja | nein |  | ja | ja | ja | teils |
| 2er Gran Coupé F74 | ab 2024 | ja | nein | nein | ja | ja | ja | nein |
| 5er Gran Turismo F07 | 2009 bis 2017 | ja | nein | nein | nein | ja | ja | teils |
| 3/15 DA 2 to DA 4 | 1930 bis 1932 |  | nein | nein |  |  |  |  |
| 3/20 AM | 1932 bis 1934 |  | nein | nein |  |  |  |  |
| 303 I | 1933 bis 1934 |  | nein | nein |  |  |  |  |
| 309 I | 1934 bis 1936 |  | nein | nein |  |  |  |  |
| 315 I | 1934 bis 1937 |  | nein | nein |  |  |  |  |
| 319 I | 1935 bis 1937 |  | nein | nein |  |  |  |  |
| 329 I | 1937 bis 1937 |  | nein | nein |  |  |  |  |
| 320 1937 | 1937 bis 1938 |  | nein | nein |  |  |  |  |
| 321 I | 1938 bis 1950 |  | nein | nein |  |  |  |  |
| 325 1937 | 1937 bis 1940 |  | nein | nein |  |  |  |  |
| 326 I | 1936 bis 1946 |  | nein | nein |  |  |  |  |
| 327 I | 1937 bis 1955 |  | nein | nein |  |  |  |  |
| 328 I | 1936 bis 1940 |  | nein | nein |  |  |  |  |
| 335 I | 1939 bis 1941 |  | nein | nein |  |  |  |  |
| 340 I | 1949 bis 1955 |  | nein | nein |  |  |  |  |
| 501 I | 1952 bis 1962 |  | nein | nein |  |  |  |  |
| 502 I | 1954 bis 1963 |  | nein | nein |  |  |  |  |
| 503 I | 1956 bis 1959 |  | nein | nein |  |  |  |  |
| 507 I | 1956 bis 1959 |  | nein | nein |  |  |  |  |
| 3200 CS I | 1962 bis 1965 |  | nein | nein |  |  |  |  |
| Isetta I | 1955 bis 1962 |  | nein | nein |  |  |  |  |
| 600 I | 1957 bis 1959 |  | nein | nein |  |  |  |  |
| 700 E107 | 1959 bis 1965 |  | nein | nein |  |  |  |  |
| Neue Klasse 1962 | 1962 bis 1972 |  | nein | nein |  |  |  |  |
| 2000 C and CS 1965 | 1965 bis 1969 |  | nein | nein |  |  |  |  |
| 1600 GT I | 1967 bis 1968 |  | nein | nein |  |  |  |  |
| 02 I | 1966 bis 1977 |  | nein | nein |  |  |  |  |
| E3 E3 | 1968 bis 1977 |  | nein | nein |  |  |  |  |
| E9 E9 | 1968 bis 1975 |  | nein | nein |  |  |  |  |
| 5er E12 | 1972 bis 1981 | ja | nein | nein |  |  |  |  |
| M1 E26 | 1978 bis 1981 | nein | nein | nein |  |  |  |  |
| Skytop I | 2025 bis 2025 | nein | nein | nein | nein | ja | ja | nein |
| 1800 and 2000 SA (South Africa) I | 1968 bis 1973 |  | nein | nein |  |  |  |  |
| 3er (China) F35 | 2012 bis 2019 | nein | nein | nein | nein | ja | ja | nein |
| 3er (China) G28 | 2019 bis 2026 | nein | nein | nein | nein | ja | ja | nein |
| i3 (China) G28 BEV | 2022 bis 2026 | nein | nein |  | nein | ja | ja | nein |
| i3 (China) NA8 | ab 2026 | nein | nein |  | nein | ja | ja | nein |
| 1er Sedan (China) F52 | 2017 bis 2023 | nein | nein | nein | nein | ja | ja | nein |
| 2er Gran Coupé (China) F78 | ab 2024 | nein | nein | nein | nein | ja | ja | nein |
| 5er (China) F18 | 2011 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| 5er (China) G38 | 2017 bis 2023 | nein | nein | nein | nein | ja | ja | nein |
| 5er (China) G68 | ab 2023 | nein | nein | nein | nein | ja | ja | nein |
| X1 (China) F49 | 2016 bis 2022 | nein | nein | nein | nein | ja | ja | nein |
| X1 (China) U12 | ab 2023 | nein | nein | nein | nein | ja | ja | nein |
| X3 (China) G48 | ab 2025 | nein | nein | nein | nein | ja | ja | nein |
| X5 (China) G18 | 2022 bis 2026 | nein | nein | nein | nein | ja | ja | nein |
| X5 (China) G78 | ab 2026 | nein | nein | nein | nein | ja | ja | nein |
| iX3 (China) NA6 | ab 2026 | nein | nein |  | nein | ja | ja | nein |

</details>

<details><summary>Bolloré (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Bluecar I | 2011 bis 2016 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Bolwell (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Nagari Mk VIII | 1970 bis 1974 |  | nein | nein |  |  |  |  |
| Nagari Mk X | ab 2009 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Borgward (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| B 611 I | 1957 bis 1961 |  | nein | nein |  |  |  |  |
| BX3 I | 2019 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| BX5 I | 2017 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| BX7 I | 2016 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Hansa 2400 I | 1952 bis 1959 |  | nein | nein |  |  |  |  |
| Isabella I | 1954 bis 1962 |  | nein | nein |  |  |  |  |
| P100 I | 1959 bis 1961 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Brabham (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| BT62 I | 2018 bis 2024 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Brabus (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Bullit I | 2007 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Rocket I | 2006 bis 2018 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Brasinca (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 4200 GT I | 1964 bis 1966 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Bricklin (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| SV-1 I | 1974 bis 1976 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Brilliance (22)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| BC3 I | 2007 bis 2011 | nein | nein | nein | nein | nein | nein | nein |
| BS2 I | 2008 bis 2013 | nein | nein | nein | nein | nein | nein | nein |
| BS4 I | 2006 bis 2014 | ja | nein | nein | nein | nein | nein | nein |
| BS6 I | 2002 bis 2016 | ja | nein | nein | nein | nein | nein | nein |
| H230 I | 2012 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| H3 I | 2016 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| H330 I | 2013 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| H530 I | 2011 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Huasong 7 I | 2014 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Jinbei 750 I | 2015 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Jinbei F50 I | 2017 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Jinbei Grand Haise I | ab 2010 | nein | nein | nein | nein | nein | nein | nein |
| Jinbei Haise X30L I | ab 2014 | nein | nein | nein | nein | nein | nein | nein |
| Jinbei Haishiwang I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| Jinbei Haixing A7 I | 2011 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Jinbei Haixing X30 I | ab 2013 | nein | nein | nein | nein | nein | nein | nein |
| Jinbei Konect I | 2018 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Jinbei S30 I | 2012 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| V3 I | 2014 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| V5 I | 2011 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| V6 I | 2017 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| V7 I | 2017 bis 2020 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Buddy (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Buddy I | 2005 bis 2013 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Bufori (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Geneva I | ab 2010 | nein | nein | nein | nein | nein | nein | nein |
| La Joya MKIII | 2004 bis 2024 | nein | nein | nein | nein | nein | nein | nein |
| MKI I | 1988 bis 1992 | nein | nein | nein |  |  |  |  |
| MKII II | 1992 bis 2003 | nein | nein | nein | nein |  | nein | nein |
| Madison I | 1986 bis 1988 | nein | nein | nein |  |  |  |  |
| V6i I | 1992 bis 1994 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Bugatti (12)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| EB110 I | 1991 bis 1995 | nein | ja | nein |  |  |  |  |
| Veyron I | 2005 bis 2015 | nein | ja | nein | nein | nein | nein | nein |
| Chiron I | 2016 bis 2024 | nein | ja | nein | nein | nein | nein | nein |
| Type 49 I | 1930 bis 1934 |  | nein | nein |  |  |  |  |
| Type 51 I | 1931 bis 1935 |  | nein | nein |  |  |  |  |
| Type 55 I | 1931 bis 1935 |  | nein | nein |  |  |  |  |
| Type 57 I | 1934 bis 1940 |  | nein | nein |  |  |  |  |
| Type 101 I | 1951 bis 1952 |  | nein | nein |  |  |  |  |
| Divo I | 2019 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Centodieci I | 2022 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Mistral I | 2024 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| Tourbillon I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Buick (27)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| LeSabre VII | 1992 bis 1999 | ja | nein | nein | nein |  | ja | nein |
| LeSabre VIII | 2000 bis 2005 | ja | nein | nein | nein |  | ja | teils |
| Park Avenue II | 1997 bis 2005 | ja | nein | nein | nein |  | ja | teils |
| Century VI | 1997 bis 2005 | ja | nein | nein | nein |  | ja | teils |
| Regal IV | 1997 bis 2004 | ja | nein | nein | nein |  | ja | teils |
| Regal V | 2011 bis 2017 | ja | nein | nein | nein | ja | ja | teils |
| Regal VI | 2018 bis 2020 | ja | nein | nein | nein | ja | ja | teils |
| LaCrosse I | 2005 bis 2009 | ja | nein | nein | ja | ja | ja | teils |
| LaCrosse II | 2010 bis 2016 | ja | nein | nein | ja | ja | ja | teils |
| LaCrosse III | 2017 bis 2019 | ja | nein | nein | ja | ja | ja | teils |
| Lucerne I | 2006 bis 2011 | ja | ja | nein | ja | ja | ja | teils |
| Rendezvous I | 2002 bis 2007 | ja | ja | nein | nein |  | ja | teils |
| Rainier I | 2004 bis 2007 | ja | ja | nein | nein |  | ja | teils |
| Enclave I | 2008 bis 2017 | ja | teils | nein | ja | ja | ja | teils |
| Enclave II | 2018 bis 2024 | ja | ja | nein | ja | ja | ja | teils |
| Enclave III | ab 2025 | ja | nein | nein | ja | ja | ja | nein |
| Encore I | 2013 bis 2022 | ja | ja | nein | ja | ja | ja | teils |
| Encore GX I | ab 2020 | ja | teils | nein | nein | ja | ja | teils |
| Envision I | 2016 bis 2020 | ja | teils | nein | ja | ja | ja | teils |
| Envision II | ab 2021 | ja | nein | nein | ja | ja | ja | nein |
| Verano I | 2012 bis 2017 | ja | teils | nein | nein | ja | ja | teils |
| Envista I | ab 2024 | ja | nein | nein | nein | ja | ja | nein |
| Terraza I | 2005 bis 2007 | ja | nein | nein | nein |  | ja | nein |
| Riviera VIII | 1995 bis 1999 | ja | nein | nein | nein |  | ja | nein |
| Cascada I | 2016 bis 2019 | ja | nein | nein | nein | ja | ja | nein |
| Roadmaster VIII | 1991 bis 1996 | ja | nein | nein | nein |  | ja | nein |
| Skylark VII | 1992 bis 1998 | ja | nein | nein | nein |  | ja | nein |

</details>

<details><summary>Burton (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Burton I | ab 2000 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>BYD (76)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Han I | ab 2020 | ja | ja | nein | nein | nein | nein | teils |
| Tang II | ab 2021 | nein | ja | nein | nein | nein | nein | teils |
| Atto 3 I | ab 2022 | ja | ja |  | ja | nein | nein | teils |
| Dolphin I | ab 2021 | ja | ja |  | nein | nein | nein | teils |
| Dolphin Surf I | ab 2025 | ja | ja |  | nein | nein | nein | teils |
| Seal I | ab 2022 | ja | ja |  | nein | nein | nein | teils |
| Seal U I | ab 2023 | ja | ja | nein | ja | nein | nein | teils |
| Seal 6 I | ab 2024 | ja | nein | nein | nein | nein | nein | teils |
| Sealion 7 I | ab 2024 | ja | ja |  | nein | nein | nein | teils |
| Atto 2 I | ab 2024 | ja | ja | nein | nein | nein | nein | teils |
| Dolphin G I | ab 2026 | nein | ja | nein | nein | nein | nein | nein |
| ETP3 I | ab 2022 | nein | ja |  | nein | nein | nein | nein |
| Shark 6 I | ab 2024 | ja | nein | nein | nein | nein | nein | nein |
| Sealion 5 I | ab 2025 | ja | nein | nein | nein | nein | nein | nein |
| Sealion 8 I | ab 2025 | ja | nein | nein | nein | nein | nein | nein |
| D1 I | 2020 bis 2023 | nein | nein |  | nein | nein | nein | nein |
| Dahan I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Datang I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Destroyer 05 I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| E-Vali I | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| e2 I | ab 2019 | nein | nein |  | nein | nein | nein | nein |
| e5 I | 2015 bis 2020 | ja | nein |  | nein | nein | nein | nein |
| e6 I | 2009 bis 2021 | nein | ja |  | nein | nein | nein | nein |
| e6 II | ab 2021 | nein | nein |  | nein | nein | nein | nein |
| e7 I | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| F0 I | 2008 bis 2020 | ja | nein | nein | nein | nein | nein | nein |
| F3 I | 2005 bis 2021 | ja | nein | nein | nein | nein | nein | nein |
| F3 II | 2012 bis 2020 | ja | nein | nein | nein | nein | nein | nein |
| F3DM I | 2008 bis 2013 | nein | nein | nein | nein | nein | nein | nein |
| F6 I | 2008 bis 2012 | ja | nein | nein | nein | nein | nein | nein |
| Flyer I | 2001 bis 2008 | ja | nein | nein | nein | nein | nein | nein |
| Frigate 07 I | 2022 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| G3 I | 2009 bis 2014 | ja | nein | nein | nein | nein | nein | nein |
| G5 I | 2014 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| G6 I | 2011 bis 2018 | ja | nein | nein | nein | nein | nein | nein |
| Han II | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Han L I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| L3 I | 2010 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| M6 I | 2010 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Mako I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Qin I | 2012 bis 2024 | ja | nein | nein | nein | nein | nein | nein |
| Qin II | 2018 bis 2021 | ja | nein | nein | nein | nein | nein | nein |
| Qin L DM-i I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| Qin L EV I | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| Qin Max I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Qin Plus I | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| Qin Plus II | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Racco I | ab 2026 | nein | nein |  | nein | nein | nein | nein |
| S6 I | 2011 bis 2018 | ja | nein | nein | nein | nein | nein | nein |
| S8 I | 2009 bis 2010 | nein | nein | nein | nein | nein | nein | nein |
| Seal 05 DM-i I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Seal 06 I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| Seal 06 II | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| Seal 06 GT I | ab 2024 | nein | nein |  | nein | nein | nein | nein |
| Seal 07 I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Seal 07 II | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Seal 08 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Seal 6 DM-i I | ab 2024 | nein | ja | nein | nein | nein | nein | nein |
| Sealion 05 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Sealion 05 DM-i I | 2024 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| Sealion 06 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Sealion 07 DM I | 2025 bis 2026 | nein | nein | nein | nein | nein | nein | nein |
| Sealion 08 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Song I | 2015 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Song L DM-i I | 2024 bis 2026 | nein | nein | nein | nein | nein | nein | nein |
| Song L EV I | 2023 bis 2026 | nein | nein |  | nein | nein | nein | nein |
| Song Max I | ab 2017 | nein | nein | nein | nein | nein | nein | nein |
| Song Pro I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| Song Ultra I | ab 2026 | nein | nein |  | nein | nein | nein | nein |
| Tang I | 2015 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| Tang III | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Tang L I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Ti 7 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Whale I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Xia I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Yuan I | ab 2016 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Cadillac (34)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| DeVille VII | 1994 bis 1999 | ja | nein | nein | nein |  | ja | nein |
| DeVille VIII | 2000 bis 2005 | ja | nein | nein | nein |  | ja | teils |
| DTS I | 2006 bis 2011 | ja | ja | nein | ja | ja | ja | teils |
| Seville V | 1998 bis 2004 | ja | ja | nein | nein |  | ja | teils |
| STS I | 2005 bis 2011 | ja | nein | nein | nein | ja | ja | teils |
| Eldorado XII | 1992 bis 2002 | ja | ja | nein | nein |  | ja | nein |
| Catera I | 1997 bis 2001 | ja | teils | nein | nein |  | ja | teils |
| CTS I | 2003 bis 2007 | ja | teils | nein | ja |  | ja | teils |
| CTS II | 2008 bis 2014 | ja | teils | nein | ja | ja | ja | teils |
| CTS III | 2014 bis 2019 | ja | nein | nein | ja | ja | ja | teils |
| ATS I | 2013 bis 2019 | ja | teils | nein | ja | ja | ja | teils |
| BLS I | 2006 bis 2010 | ja | teils | nein | nein | ja | ja | teils |
| XTS I | 2013 bis 2019 | ja | ja | nein | nein | ja | ja | teils |
| CT4 I | ab 2020 | ja | nein | nein | teils | ja | ja | teils |
| CT5 I | ab 2020 | ja | ja | nein | ja | ja | ja | teils |
| CT6 I | 2016 bis 2020 | ja | ja | nein | ja | ja | ja | teils |
| Escalade I | 1999 bis 2000 | ja | nein | nein | ja |  | ja | teils |
| Escalade II | 2002 bis 2006 | ja | nein | nein | ja |  | ja | teils |
| Escalade III | 2007 bis 2014 | ja | nein | nein | ja | ja | ja | teils |
| Escalade IV | 2015 bis 2020 | ja | nein | nein | ja | ja | ja | teils |
| Escalade V | ab 2021 | ja | nein | nein | ja | ja | ja | teils |
| SRX I | 2004 bis 2009 | ja | teils | nein | ja | ja | ja | teils |
| SRX II | 2010 bis 2016 | ja | nein | nein | ja | ja | ja | teils |
| XT5 I | ab 2017 | ja | ja | nein | ja | ja | ja | teils |
| XT4 I | 2019 bis 2025 | ja | ja | nein | nein | ja | ja | teils |
| XT6 I | 2020 bis 2025 | ja | teils | nein | nein | ja | ja | teils |
| XLR I | 2004 bis 2009 | ja | ja | nein | nein | ja | ja | teils |
| Lyriq I | ab 2023 | ja | ja |  | ja | ja | ja | teils |
| Escalade IQ I | ab 2025 | ja | nein |  | nein | ja | ja | teils |
| Optiq I | ab 2026 | ja | nein |  | nein | ja | ja | nein |
| Vistiq I | ab 2026 | ja | nein |  | nein | ja | ja | nein |
| Celestiq I | ab 2025 | nein | teils |  | nein | ja | ja | nein |
| ELR I | 2014 bis 2016 | ja | ja | nein | ja | ja | ja | nein |
| Fleetwood II | 1993 bis 1996 | ja | nein | nein | nein |  | ja | nein |

</details>

<details><summary>Callaway (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| C12 I | 1998 bis 2001 | nein | nein | nein | nein |  | nein | nein |

</details>

<details><summary>Campagna (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| T-Rex I | ab 1994 | nein | nein | nein | nein | nein | nein | nein |
| V13R I | ab 2008 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Canoo (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| LDV I | 2023 bis 2025 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Carice (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| MK1 I | ab 2022 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Carlsson (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| C25 I | 2010 bis 2015 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Carver (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Base I | ab 2019 | nein | nein |  | nein | nein | nein | nein |
| One I | 2007 bis 2011 | nein | nein | nein | nein | nein | nein | nein |
| S+ I | ab 2021 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Casalini (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| M14 I | 2014 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| M20 I | ab 2018 | nein | nein | nein | nein | nein | nein | nein |
| Sulky I | 2005 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| Sulkycar I | 2005 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| Typ 11 I | 2005 bis 2010 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Caterham (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Seven I | ab 1973 | nein | nein | nein |  |  |  |  |
| 21 I | 1994 bis 1999 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>CBT (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Javali I | 1988 bis 1995 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Champion (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 400 I | 1950 bis 1954 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Changan (67)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Alsvin I | 2009 bis 2013 | nein | nein | nein | nein | nein | nein | nein |
| Alsvin II | 2012 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Alsvin III | ab 2017 | nein | nein | nein | nein | nein | nein | nein |
| BenBen I | 2006 bis 2013 | ja | nein | nein | nein | nein | nein | nein |
| BenBen II | 2010 bis 2013 | ja | nein | nein | nein | nein | nein | nein |
| BenBen III | 2014 bis 2023 | ja | nein | nein | nein | nein | nein | nein |
| CM7 I | 2003 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| CM8 I | 2004 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| CS15 I | 2015 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| CS35 I | 2012 bis 2022 | ja | nein | nein | nein | nein | nein | nein |
| CS35 Plus I | ab 2018 | ja | nein | nein | nein | nein | nein | nein |
| CS55 I | 2017 bis 2024 | ja | nein | nein | nein | nein | nein | nein |
| CS55 II | ab 2021 | ja | nein | nein | nein | nein | nein | nein |
| CS75 I | 2013 bis 2024 | nein | nein | nein | nein | nein | nein | nein |
| CS75 II | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| CS75 III | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| CS75 Pro I | ab 2019 | ja | nein | nein | nein | nein | nein | nein |
| CS85 I | 2019 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| CS95 I | 2017 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| CX20 I | 2010 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| CX30 I | 2008 bis 2012 | nein | nein | nein | nein | nein | nein | nein |
| CX70 I | 2016 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| Eado I | 2012 bis 2018 | ja | nein | nein | nein | nein | nein | nein |
| Eado II | ab 2018 | ja | nein | nein | nein | nein | nein | nein |
| Eado III | ab 2023 | ja | nein | nein | nein | nein | nein | nein |
| Eado DT I | 2014 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Eado DT II | ab 2018 | nein | nein | nein | nein | nein | nein | nein |
| Eulove I | 2013 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| F70 I | ab 2019 | ja | nein | nein | nein | nein | nein | nein |
| Joice I | 2007 bis 2009 | nein | nein | nein | nein | nein | nein | nein |
| Kaicene F300 I | 2016 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| Kaicene Honor S I | ab 2011 | nein | nein | nein | nein | nein | nein | nein |
| Kaicene Raesor S50T I | 2018 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Kaicene V919 I | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| Kuayue Chana V5 I | ab 2013 | nein | nein | nein | nein | nein | nein | nein |
| Kuayue Kuayuexing I | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| Kuayue Xingguang I | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| Kuayue Xingta I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Lamore I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Linmax I | 2017 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Lumin I | ab 2022 | nein | nein |  | nein | nein | nein | nein |
| Nevo A06 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Nevo A07 I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Nevo E07 I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| Nevo Q05 I | 2023 bis 2026 | nein | nein | nein | nein | nein | nein | nein |
| Nevo Q05 II | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| Nevo Q06 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Nevo Q07 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Oshan Changxing I | 2015 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Oshan COS1 I | 2018 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Oshan Cosmos I | 2018 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Oshan X70A I | 2017 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Raeton I | 2012 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Raeton Plus I | 2017 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Raeton Plus II | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| Ruixing M80 I | ab 2013 | nein | nein | nein | nein | nein | nein | nein |
| Ruixing M90 I | ab 2016 | nein | nein | nein | nein | nein | nein | nein |
| Ruixing S50 I | 2016 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Star III | ab 2015 | nein | nein | nein | nein | nein | nein | nein |
| Star 9 I | ab 2012 | nein | nein | nein | nein | nein | nein | nein |
| Star S460 I | 2008 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| Taurustar I | 2010 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| UNI-K I | ab 2020 | ja | nein | nein | nein | nein | nein | nein |
| UNI-T I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| UNI-V I | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| UNI-Z I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| X5 I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Changhe (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| A6 I | 2018 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Beidouxing I | 2004 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Beidouxing II | 2019 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Freedom I | 2007 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Ideal I | 2003 bis 2016 | ja | nein | nein | nein | nein | nein | nein |
| M70 I | 2016 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Q7 I | 2017 bis 2020 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Chatenet (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| CH16 I | 1996 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| CH22 I | 2004 bis 2010 | nein | nein | nein | nein | nein | nein | nein |
| CH26 I | 2009 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| CH32 I | 2012 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| CH40 I | ab 2018 | nein | nein | nein | nein | nein | nein | nein |
| CH46 I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| Stella I | 1996 bis 2005 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Checker (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Aerobus I | 1962 bis 1977 |  | nein | nein |  |  |  |  |
| Marathon I | 1960 bis 1982 | nein | nein | nein |  |  |  |  |
| Superba I | 1959 bis 1963 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Chery (65)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Tiggo 4 I | ab 2017 | ja | ja | nein | nein | nein | nein | teils |
| Tiggo 7 I | ab 2016 | ja | ja | nein | nein | nein | nein | teils |
| Tiggo 8 I | ab 2018 | ja | ja | nein | nein | nein | nein | teils |
| Arrizo 5 I | ab 2016 | nein | ja | nein | nein | nein | nein | teils |
| A1 I | 2007 bis 2015 | ja | nein | nein | nein | nein | nein | nein |
| A3 I | 2008 bis 2015 | ja | nein | nein | nein | nein | nein | nein |
| A5 I | 2006 bis 2010 | ja | nein | nein | nein | nein | nein | nein |
| Arrizo 3 I | 2014 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Arrizo 5 Plus I | ab 2018 | nein | nein | nein | nein | nein | nein | nein |
| Arrizo 7 I | 2013 bis 2018 | ja | nein | nein | nein | nein | nein | nein |
| Arrizo 8 I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| Cowin I | 2003 bis 2016 | ja | nein | nein | nein | nein | nein | nein |
| E3 I | 2013 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| E5 I | 2011 bis 2016 | ja | nein | nein | nein | nein | nein | nein |
| Eastar I | 2004 bis 2011 | ja | nein | nein | nein | nein | nein | nein |
| Eastar Cross I | 2006 bis 2015 | ja | nein | nein | nein | nein | nein | nein |
| eQ1 I | ab 2017 | ja | nein |  | nein | nein | nein | nein |
| eQ5 I | 2020 bis 2023 | ja | nein |  | nein | nein | nein | nein |
| eQ7 I | ab 2023 | ja | nein |  | nein | nein | nein | nein |
| Fulwin I | 1999 bis 2008 | nein | nein | nein | nein | nein | nein | nein |
| Fulwin 2 I | 2009 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Fulwin A8 I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Fulwin A9 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Fulwin A9L I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Fulwin T11 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Fulwin T7 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Fulwin T9L I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Himla I | ab 2025 | ja | nein | nein | nein | nein | nein | nein |
| ICar 03 I | ab 2023 | ja | nein | nein | nein | nein | nein | nein |
| ICar V23 I | ab 2024 | nein | nein |  | nein | nein | nein | nein |
| ICar V25 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| ICar V27 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Karry Aika I | 2012 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Karry Dolphin I | ab 2019 | nein | nein |  | nein | nein | nein | nein |
| Karry K50 I | 2015 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Karry K60 I | 2016 bis 2025 | ja | nein | nein | nein | nein | nein | nein |
| Karry Porpoise I | ab 2022 | nein | nein |  | nein | nein | nein | nein |
| Karry Youya I | 2007 bis 2012 | nein | nein | nein | nein | nein | nein | nein |
| Q I | ab 2026 | nein | nein |  | nein | nein | nein | nein |
| Q21 I | 2009 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| Q22 I | 2009 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| QQ Ice Cream I | ab 2021 | nein | nein |  | nein | nein | nein | nein |
| QQ3 I | 2003 bis 2023 | ja | nein | nein | nein | nein | nein | nein |
| QQ3 II | 2013 bis 2022 | ja | nein | nein | nein | nein | nein | nein |
| QQ3 III | ab 2026 | ja | nein |  | nein | nein | nein | nein |
| QQ6 I | 2006 bis 2010 | ja | nein | nein | nein | nein | nein | nein |
| QQme I | 2009 bis 2011 | nein | nein | nein | nein | nein | nein | nein |
| Rely H-series I | 2010 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Rely R08 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Rely X5 I | 2009 bis 2012 | nein | nein | nein | nein | nein | nein | nein |
| Riich G5 I | 2009 bis 2013 | nein | nein | nein | nein | nein | nein | nein |
| Riich G6 I | 2010 bis 2013 | nein | nein | nein | nein | nein | nein | nein |
| Riich M1 I | 2009 bis 2023 | ja | nein | nein | nein | nein | nein | nein |
| Tansuo 06 I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Tiggo 3 I | 2005 bis 2023 | ja | nein | nein | nein | nein | nein | nein |
| Tiggo 3x I | ab 2016 | nein | nein | nein | nein | nein | nein | nein |
| Tiggo 5 I | 2013 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Tiggo 7 II | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| Tiggo 8 II | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| Tiggo 8 III | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Tiggo 8 Plus I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| Tiggo 9 I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Tiggo 9X I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Tiggo V I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Wujie Pro I | ab 2022 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Chevrolet (317)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Matiz M200 | 2005 bis 2010 | ja | teils | nein | nein | ja | ja | teils |
| Spark M300 | 2010 bis 2015 | ja | ja | nein | ja | ja | ja | teils |
| Kalos T200 | 2004 bis 2008 | ja | ja | nein | nein | ja | ja | teils |
| Aveo T250 | 2006 bis 2011 | ja | ja | nein | ja | ja | ja | teils |
| Aveo T300 | 2011 bis 2015 | ja | ja | nein | ja | ja | ja | teils |
| Lacetti J200 | 2004 bis 2009 | ja | ja | nein | nein | ja | ja | teils |
| Cruze J300 | 2009 bis 2015 | ja | teils | nein | ja | ja | ja | teils |
| Epica V250 | 2006 bis 2011 | ja | ja | nein | nein | ja | ja | teils |
| Captiva C100 | 2006 bis 2018 | ja | teils | nein | nein | ja | ja | teils |
| Orlando J309 | 2011 bis 2018 | ja | ja | nein | ja | ja | ja | teils |
| Trax U200 | 2013 bis 2022 | ja | ja | nein | ja | ja | ja | teils |
| Rezzo U100 | 2004 bis 2008 | ja | ja | nein | nein | ja | ja | teils |
| Camaro III | 1982 bis 1992 | nein | teils | nein |  |  |  |  |
| Camaro IV | 1993 bis 2002 | ja | teils | nein | ja |  | ja | nein |
| Camaro V | 2010 bis 2015 | ja | ja | nein | ja | ja | ja | teils |
| Camaro VI | 2016 bis 2024 | ja | ja | nein | ja | ja | ja | teils |
| Corvette C4 | 1984 bis 1996 | ja | teils | nein |  |  |  |  |
| Corvette C5 | 1997 bis 2004 | ja | ja | nein | ja |  | ja | teils |
| Corvette C6 | 2005 bis 2013 | ja | teils | nein | ja | ja | ja | teils |
| Corvette C7 | 2014 bis 2019 | ja | teils | nein | ja | ja | ja | teils |
| Corvette C8 | ab 2020 | ja | ja | nein | ja | ja | ja | teils |
| Silverado GMT400 | 1988 bis 2000 | ja | nein | nein | teils |  | ja | nein |
| Silverado GMT800 | 1999 bis 2006 | ja | nein | nein | ja |  | ja | teils |
| Silverado GMT900 | 2007 bis 2013 | ja | nein | nein | ja | ja | ja | teils |
| Silverado K2XX | 2014 bis 2018 | ja | nein | nein | ja | ja | ja | teils |
| Silverado T1XX | ab 2019 | ja | ja | nein | ja | ja | ja | teils |
| Silverado EV I | ab 2024 | nein | nein |  | nein | ja | ja | teils |
| Tahoe GMT400 | 1995 bis 1999 | ja | nein | nein | ja |  | ja | nein |
| Tahoe GMT800 | 2000 bis 2006 | ja | teils | nein | ja |  | ja | teils |
| Tahoe GMT900 | 2007 bis 2014 | ja | nein | nein | ja | ja | ja | teils |
| Tahoe K2XX | 2015 bis 2020 | ja | nein | nein | ja | ja | ja | teils |
| Tahoe T1XX | ab 2021 | ja | nein | nein | ja | ja | ja | teils |
| Suburban GMT400 | 1992 bis 1999 | ja | nein | nein | nein |  | ja | nein |
| Suburban GMT800 | 2000 bis 2006 | ja | nein | nein | nein |  | ja | teils |
| Suburban GMT900 | 2007 bis 2014 | ja | nein | nein | nein | ja | ja | teils |
| Suburban K2XX | 2015 bis 2020 | ja | nein | nein | nein | ja | ja | teils |
| Suburban T1XX | ab 2021 | ja | nein | nein | nein | ja | ja | teils |
| Blazer S-10 | 1983 bis 1994 | ja | nein | nein |  |  |  |  |
| Blazer II | 1995 bis 2005 | ja | teils | nein | ja |  | ja | teils |
| Blazer III | ab 2019 | ja | teils | nein | ja | ja | ja | teils |
| S-10 I | 1982 bis 1993 | nein | nein | nein |  |  |  |  |
| S-10 II | 1994 bis 2004 | ja | nein | nein | ja |  | ja | teils |
| Colorado I | 2004 bis 2012 | ja | nein | nein | ja | ja | ja | teils |
| Colorado II | 2015 bis 2022 | ja | nein | nein | ja | ja | ja | teils |
| Colorado III | ab 2023 | ja | nein | nein | ja | ja | ja | teils |
| TrailBlazer GMT360 | 2002 bis 2009 | ja | teils | nein | ja | ja | ja | teils |
| Equinox I | 2005 bis 2009 | ja | nein | nein | ja | ja | ja | teils |
| Equinox II | 2010 bis 2017 | ja | nein | nein | ja | ja | ja | teils |
| Equinox III | 2018 bis 2024 | ja | nein | nein | ja | ja | ja | teils |
| Equinox IV | ab 2025 | ja | nein | nein | ja | ja | ja | teils |
| Equinox EV I | ab 2024 | nein | ja |  | ja | ja | ja | teils |
| Traverse I | 2009 bis 2017 | ja | nein | nein | ja | ja | ja | teils |
| Traverse II | 2018 bis 2023 | ja | nein | nein | ja | ja | ja | teils |
| Traverse III | ab 2024 | ja | nein | nein | ja | ja | ja | teils |
| Avalanche I | 2002 bis 2006 | ja | nein | nein | ja |  | ja | teils |
| Avalanche II | 2007 bis 2013 | ja | nein | nein | ja | ja | ja | teils |
| Malibu V | 1997 bis 2003 | ja | nein | nein | ja |  | ja | teils |
| Malibu VI | 2004 bis 2007 | ja | nein | nein | ja |  | ja | teils |
| Malibu VII | 2008 bis 2012 | ja | nein | nein | ja | ja | ja | teils |
| Malibu VIII | 2013 bis 2015 | ja | nein | nein | ja | ja | ja | teils |
| Malibu IX | 2016 bis 2025 | ja | nein | nein | teils | ja | ja | teils |
| Impala VIII | 2000 bis 2005 | ja | nein | nein | ja |  | ja | teils |
| Impala IX | 2006 bis 2013 | ja | nein | nein | ja | ja | ja | teils |
| Impala X | 2014 bis 2020 | ja | nein | nein | ja | ja | ja | teils |
| Caprice IV | 1991 bis 1996 | ja | nein | nein |  |  |  |  |
| Lumina I | 1990 bis 2001 | ja | nein | nein | nein |  | ja | nein |
| Monte Carlo V | 1995 bis 1999 | ja | nein | nein | nein |  | ja | teils |
| Monte Carlo VI | 2000 bis 2007 | ja | ja | nein | nein |  | ja | teils |
| Cavalier I | 1982 bis 1994 | nein | nein | nein |  |  |  |  |
| Cavalier II | 1995 bis 2005 | ja | nein | nein | nein |  | ja | teils |
| Cobalt I | 2005 bis 2010 | ja | nein | nein | ja | ja | ja | teils |
| Cruze J400 | 2016 bis 2019 | ja | teils | nein | ja | ja | ja | teils |
| Sonic T300 | 2012 bis 2020 | ja | teils | nein | ja | ja | ja | teils |
| Spark M400 | 2016 bis 2022 | ja | teils | nein | ja | ja | ja | teils |
| Volt I | 2011 bis 2015 | ja | teils | nein | ja | ja | ja | teils |
| Volt II | 2016 bis 2019 | ja | nein | nein | ja | ja | ja | teils |
| Bolt EV I | 2017 bis 2023 | ja | ja |  | ja | ja | ja | teils |
| HHR I | 2006 bis 2011 | ja | ja | nein | ja | ja | ja | teils |
| SSR I | 2003 bis 2006 | ja | teils | nein | nein |  | ja | teils |
| Astro II | 1995 bis 2005 | ja | ja | nein | nein |  | ja | nein |
| Express II | ab 1996 | ja | nein | nein | ja | ja | ja | teils |
| Venture I | 1997 bis 2005 | ja | teils | nein | nein |  | ja | teils |
| Uplander I | 2005 bis 2009 | ja | teils | nein | nein | ja | ja | teils |
| Trax II | ab 2023 | ja | nein | nein | ja | ja | ja | teils |
| Trailblazer II | ab 2021 | ja | nein | nein | ja | ja | ja | teils |
| Citation I | 1980 bis 1985 | nein | ja | nein |  |  |  |  |
| Chevette I | 1976 bis 1987 | nein | teils | nein |  |  |  |  |
| Celebrity I | 1982 bis 1990 | nein | ja | nein |  |  |  |  |
| Beretta I | 1987 bis 1996 | ja | ja | nein |  |  |  |  |
| Bolt II | ab 2027 | ja | nein |  | nein | ja | ja | nein |
| Onix I | 2012 bis 2019 | nein | nein | nein | ja | ja | ja | nein |
| Onix II | ab 2019 | nein | nein | nein | ja | ja | ja | nein |
| Sail II | 2010 bis 2015 | nein | nein | nein | ja | ja | ja | nein |
| Sail III | ab 2015 | nein | nein | nein | ja | ja | ja | nein |
| Spin I | ab 2012 | nein | nein | nein | ja | ja | ja | nein |
| Prizm I | 1998 bis 2002 | ja | nein | nein | nein |  | ja | nein |
| SS VF | 2014 bis 2017 | ja | nein | nein | nein | ja | ja | nein |
| Caprice PPV VI | 2011 bis 2017 | ja | nein | nein | nein | ja | ja | nein |
| City Express I | 2015 bis 2018 | ja | nein | nein | nein | ja | ja | nein |
| Independence AE | 1931 bis 1931 |  | nein | nein |  |  |  |  |
| Universal AD | 1930 bis 1930 |  | nein | nein |  |  |  |  |
| Confederate BA | 1932 bis 1932 |  | nein | nein |  |  |  |  |
| Master I | 1933 bis 1942 |  | nein | nein |  |  |  |  |
| Standard I | 1933 bis 1936 |  | nein | nein |  |  |  |  |
| Deluxe I | 1941 bis 1952 |  | nein | nein |  |  |  |  |
| Fleetline I | 1941 bis 1952 |  | nein | nein |  |  |  |  |
| Fleetmaster I | 1946 bis 1948 |  | nein | nein |  |  |  |  |
| Stylemaster I | 1946 bis 1948 |  | nein | nein |  |  |  |  |
| 150 I | 1953 bis 1957 |  | nein | nein |  |  |  |  |
| 210 I | 1953 bis 1957 |  | nein | nein |  |  |  |  |
| Delray I | 1958 bis 1958 |  | nein | nein |  |  |  |  |
| Bel Air I | 1950 bis 1954 |  | nein | nein |  |  |  |  |
| Bel Air II | 1955 bis 1957 |  | nein | nein |  |  |  |  |
| Bel Air III | 1958 bis 1958 |  | nein | nein |  |  |  |  |
| Bel Air IV | 1959 bis 1960 |  | nein | nein |  |  |  |  |
| Bel Air V | 1961 bis 1964 |  | nein | nein |  |  |  |  |
| Bel Air VI | 1965 bis 1970 |  | nein | nein |  |  |  |  |
| Bel Air VII | 1971 bis 1975 |  | nein | nein |  |  |  |  |
| Bel Air VIII | 1977 bis 1981 | nein | nein | nein |  |  |  |  |
| Nomad I | 1955 bis 1957 |  | nein | nein |  |  |  |  |
| Biscayne I | 1958 bis 1958 |  | nein | nein |  |  |  |  |
| Biscayne II | 1959 bis 1960 |  | nein | nein |  |  |  |  |
| Biscayne III | 1961 bis 1964 |  | nein | nein |  |  |  |  |
| Biscayne IV | 1965 bis 1970 |  | nein | nein |  |  |  |  |
| Biscayne V | 1971 bis 1975 |  | nein | nein |  |  |  |  |
| Brookwood I | 1958 bis 1961 |  | nein | nein |  |  |  |  |
| Brookwood II | 1969 bis 1972 |  | nein | nein |  |  |  |  |
| Parkwood I | 1959 bis 1961 |  | nein | nein |  |  |  |  |
| Kingswood I | 1959 bis 1960 |  | nein | nein |  |  |  |  |
| Kingswood II | 1969 bis 1972 |  | nein | nein |  |  |  |  |
| Townsman I | 1953 bis 1957 |  | nein | nein |  |  |  |  |
| Townsman II | 1969 bis 1972 |  | nein | nein |  |  |  |  |
| Yeoman I | 1958 bis 1958 |  | nein | nein |  |  |  |  |
| Impala I | 1958 bis 1958 |  | nein | nein |  |  |  |  |
| Impala II | 1959 bis 1960 |  | nein | nein |  |  |  |  |
| Impala III | 1961 bis 1964 |  | nein | nein |  |  |  |  |
| Impala IV | 1965 bis 1970 |  | nein | nein |  |  |  |  |
| Impala V | 1971 bis 1976 |  | nein | nein |  |  |  |  |
| Impala VI | 1977 bis 1985 | nein | nein | nein |  |  |  |  |
| Impala VII | 1994 bis 1996 | nein | nein | nein | ja |  | ja | nein |
| Caprice I | 1966 bis 1970 |  | nein | nein |  |  |  |  |
| Caprice II | 1971 bis 1976 |  | nein | nein |  |  |  |  |
| Caprice III | 1977 bis 1990 | nein | nein | nein |  |  |  |  |
| Chevelle I | 1964 bis 1967 |  | nein | nein |  |  |  |  |
| Chevelle II | 1968 bis 1972 |  | nein | nein |  |  |  |  |
| Chevelle III | 1973 bis 1977 |  | nein | nein |  |  |  |  |
| Malibu IV | 1978 bis 1983 | nein | nein | nein |  |  |  |  |
| Classic (USA) I | 2004 bis 2005 | nein | nein | nein | nein |  | ja | nein |
| Nova I | 1962 bis 1965 |  | nein | nein |  |  |  |  |
| Nova II | 1966 bis 1967 |  | nein | nein |  |  |  |  |
| Nova III | 1968 bis 1974 |  | nein | nein |  |  |  |  |
| Nova IV | 1975 bis 1979 |  | nein | nein |  |  |  |  |
| Nova V | 1985 bis 1988 | nein | nein | nein |  |  |  |  |
| Camaro I | 1967 bis 1969 |  | nein | nein |  |  |  |  |
| Camaro II | 1970 bis 1981 | nein | nein | nein |  |  |  |  |
| Corvette C1 | 1953 bis 1962 |  | nein | nein |  |  |  |  |
| Corvette C2 | 1963 bis 1967 |  | nein | nein |  |  |  |  |
| Corvette C3 | 1968 bis 1982 | ja | nein | nein |  |  |  |  |
| Corvair I | 1960 bis 1964 |  | nein | nein |  |  |  |  |
| Corvair II | 1965 bis 1969 |  | nein | nein |  |  |  |  |
| Corvair 95 I | 1961 bis 1965 |  | nein | nein |  |  |  |  |
| El Camino I | 1959 bis 1960 |  | nein | nein |  |  |  |  |
| El Camino II | 1964 bis 1967 |  | nein | nein |  |  |  |  |
| El Camino III | 1968 bis 1972 |  | nein | nein |  |  |  |  |
| El Camino IV | 1973 bis 1977 |  | nein | nein |  |  |  |  |
| El Camino V | 1978 bis 1987 | nein | nein | nein |  |  |  |  |
| Monte Carlo I | 1970 bis 1972 |  | nein | nein |  |  |  |  |
| Monte Carlo II | 1973 bis 1977 |  | nein | nein |  |  |  |  |
| Monte Carlo III | 1978 bis 1980 |  | nein | nein |  |  |  |  |
| Monte Carlo IV | 1981 bis 1988 | nein | nein | nein |  |  |  |  |
| Vega I | 1971 bis 1977 |  | nein | nein |  |  |  |  |
| Monza (USA) I | 1975 bis 1980 |  | nein | nein |  |  |  |  |
| Metro I | 1998 bis 2001 | ja | nein | nein | nein |  | ja | nein |
| Sprint I | 1985 bis 1988 | nein | nein | nein |  |  |  |  |
| Tracker (USA) I | 1989 bis 1998 | nein | nein | nein | nein |  | ja | nein |
| Tracker (USA) II | 1999 bis 2004 | nein | nein | nein | nein |  | ja | nein |
| Lumina APV I | 1990 bis 1996 | nein | nein | nein | nein |  | ja | nein |
| Captiva Sport I | 2007 bis 2014 | nein | nein | nein | nein | ja | ja | nein |
| Spark EV M300 | 2014 bis 2016 | nein | nein |  | nein | ja | ja | nein |
| BrightDrop I | 2022 bis 2025 | nein | nein |  | nein | ja | ja | nein |
| S-10 EV I | 1997 bis 1998 | nein | nein |  | nein |  | ja | nein |
| AK I | 1941 bis 1947 |  | nein | nein |  |  |  |  |
| Advance Design I | 1947 bis 1955 |  | nein | nein |  |  |  |  |
| Task Force I | 1955 bis 1959 |  | nein | nein |  |  |  |  |
| C/K I | 1960 bis 1966 |  | nein | nein |  |  |  |  |
| C/K II | 1967 bis 1972 |  | nein | nein |  |  |  |  |
| C/K III | 1973 bis 1991 | nein | nein | nein |  |  |  |  |
| K5 Blazer I | 1969 bis 1972 |  | nein | nein |  |  |  |  |
| K5 Blazer II | 1973 bis 1991 | nein | nein | nein |  |  |  |  |
| K5 Blazer III | 1992 bis 1994 | nein | nein | nein |  |  |  |  |
| Suburban I | 1935 bis 1940 |  | nein | nein |  |  |  |  |
| Suburban II | 1941 bis 1946 |  | nein | nein |  |  |  |  |
| Suburban III | 1947 bis 1955 |  | nein | nein |  |  |  |  |
| Suburban IV | 1955 bis 1959 |  | nein | nein |  |  |  |  |
| Suburban V | 1960 bis 1966 |  | nein | nein |  |  |  |  |
| Suburban VI | 1967 bis 1972 |  | nein | nein |  |  |  |  |
| Suburban VII | 1973 bis 1991 | nein | nein | nein |  |  |  |  |
| Van I | 1964 bis 1966 |  | nein | nein |  |  |  |  |
| Van II | 1967 bis 1970 |  | nein | nein |  |  |  |  |
| Van III | 1971 bis 1996 | ja | nein | nein | nein |  | ja | nein |
| Astro I | 1985 bis 1994 | nein | nein | nein |  |  |  |  |
| LUV I | 1972 bis 1980 |  | nein | nein |  |  |  |  |
| LUV II | 1981 bis 1982 | nein | nein | nein |  |  |  |  |
| Corsa B | 1994 bis 2002 | nein | nein | nein |  |  |  |  |
| Corsa C | 2002 bis 2012 | nein | nein | nein | nein | ja | ja | nein |
| Corsa Pickup I | 1995 bis 2003 | nein | nein | nein |  |  |  |  |
| Chevy (Mexico) I | 1994 bis 2011 | nein | nein | nein | nein | ja | ja | nein |
| Classic (South America) I | 2002 bis 2016 | nein | nein | nein | nein | ja | ja | nein |
| Celta I | 2000 bis 2015 | nein | nein | nein | nein | ja | ja | nein |
| Prisma I | 2006 bis 2012 | nein | nein | nein | nein | ja | ja | nein |
| Prisma II | 2012 bis 2019 | nein | nein | nein | nein | ja | ja | nein |
| Agile I | 2009 bis 2016 | nein | nein | nein | nein | ja | ja | nein |
| Cobalt II | 2011 bis 2024 | ja | nein | nein | teils | ja | ja | nein |
| Montana I | 2003 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| Montana II | 2010 bis 2021 | nein | nein | nein | nein | ja | ja | nein |
| Montana III | ab 2023 | nein | nein | nein | nein | ja | ja | nein |
| S10 (Brazil) I | 1995 bis 2012 | nein | nein | nein | nein | ja | ja | nein |
| S10 (Brazil) II | ab 2012 | nein | nein | nein | nein | ja | ja | nein |
| S10 Max I | ab 2021 | nein | nein | nein | nein | ja | ja | nein |
| Trailblazer RG | ab 2011 | nein | nein | nein | ja | ja | ja | nein |
| Blazer (Brazil) I | 1995 bis 2011 | nein | nein | nein | nein | ja | ja | nein |
| Grand Blazer I | 1997 bis 2001 | nein | nein | nein |  |  |  |  |
| Silverado (Brazil) I | 1997 bis 2002 | nein | nein | nein |  |  |  |  |
| Opala I | 1968 bis 1992 | nein | nein | nein |  |  |  |  |
| Chevette (Brazil) I | 1973 bis 1993 | nein | nein | nein |  |  |  |  |
| Marajó I | 1980 bis 1989 | nein | nein | nein |  |  |  |  |
| Chevy 500 I | 1983 bis 1995 | nein | nein | nein |  |  |  |  |
| Monza (Brazil) I | 1982 bis 1996 | nein | nein | nein |  |  |  |  |
| Kadett (Brazil) I | 1989 bis 1998 | nein | nein | nein |  |  |  |  |
| Ipanema I | 1989 bis 1997 | nein | nein | nein |  |  |  |  |
| Omega A | 1992 bis 1998 | nein | nein | nein |  |  |  |  |
| Omega B | 1998 bis 2006 | nein | nein | nein |  |  |  |  |
| Omega C | 2007 bis 2011 | nein | nein | nein | nein | ja | ja | nein |
| Vectra A and B | 1993 bis 2005 | nein | nein | nein |  |  |  |  |
| Vectra III | 2005 bis 2011 | nein | nein | nein | nein | ja | ja | nein |
| Astra (Brazil) I | 1998 bis 2011 | nein | nein | nein | nein | ja | ja | nein |
| Zafira A | 2001 bis 2012 | nein | nein | nein | nein | ja | ja | nein |
| Meriva A | 2003 bis 2012 | nein | nein | nein | nein | ja | ja | nein |
| Combo B | 1998 bis 2012 | nein | nein | nein | nein | ja | ja | nein |
| Tracker (South America) I | 1999 bis 2008 | nein | nein | nein | nein | ja | ja | nein |
| Tracker (South America) II | 2013 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| Tracker 2019 | ab 2019 | ja | nein | nein | nein | ja | ja | nein |
| Veraneio I | 1964 bis 1994 | nein | nein | nein |  |  |  |  |
| Bonanza I | 1989 bis 1994 | nein | nein | nein |  |  |  |  |
| 3100 (Brazil) I | 1958 bis 1964 |  | nein | nein |  |  |  |  |
| C-10 (Brazil) I | 1964 bis 1984 | nein | nein | nein |  |  |  |  |
| D-20 I | 1985 bis 1996 | nein | nein | nein |  |  |  |  |
| Trafic (Brazil) I | 1980 bis 2002 | nein | nein | nein |  |  |  |  |
| 400 I | 1962 bis 1974 |  | nein | nein |  |  |  |  |
| Chevy (Argentina) I | 1968 bis 1982 | nein | nein | nein |  |  |  |  |
| Sail I | 2000 bis 2009 | nein | nein | nein | nein | ja | ja | nein |
| Aveo 310C | ab 2023 | nein | nein | nein | ja | ja | ja | nein |
| Cavalier IV | 2016 bis 2021 | nein | nein | nein | nein | ja | ja | nein |
| Monza (China) I | 2019 bis 2026 | nein | nein | nein | nein | ja | ja | nein |
| Lova T250 | 2006 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| Lova RV I | 2016 bis 2019 | nein | nein | nein | nein | ja | ja | nein |
| Menlo I | 2020 bis 2026 | ja | nein |  | nein | ja | ja | nein |
| Captiva CN202S | ab 2019 | nein | nein | nein | nein | ja | ja | nein |
| Captiva EV I | ab 2025 | nein | nein | nein | nein | ja | ja | nein |
| Groove I | ab 2020 | nein | nein | nein | nein | ja | ja | nein |
| Groove 310S | ab 2025 | nein | nein | nein | nein | ja | ja | nein |
| Spark EUV I | ab 2025 | nein | nein |  | nein | ja | ja | nein |
| N200 I | 2007 bis 2012 | nein | nein | nein | nein | ja | ja | nein |
| N300 I | ab 2008 | nein | nein | nein | nein | ja | ja | nein |
| N400 I | ab 2019 | nein | nein | nein | nein | ja | ja | nein |
| Optra (Egypt) I | 2014 bis 2023 | nein | nein | nein | nein | ja | ja | nein |
| Enjoy I | 2013 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| Tavera I | 2001 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| Optra J200 | 2003 bis 2013 | nein | nein | nein | nein | ja | ja | nein |
| Lacetti (Uzbekistan) I | 2008 bis 2024 | ja | nein | nein | nein | ja | ja | nein |
| Nexia I | 1996 bis 2016 | nein | nein | nein | nein | ja | ja | nein |
| Nexia T250 | 2015 bis 2023 | ja | nein | nein | nein | ja | ja | nein |
| Damas I | 2008 bis 2019 | nein | nein | nein | nein | ja | ja | nein |
| Lanos T150 | 1997 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| Niva I | 2003 bis 2020 | ja | nein | nein | nein | ja | ja | nein |
| Evanda I | 2000 bis 2006 | ja | teils | nein | nein |  | ja | nein |
| Alero I | 1999 bis 2004 | nein | teils | nein | nein |  | ja | nein |
| Spark M100 | 1998 bis 2005 | nein | nein | nein | nein |  | ja | nein |
| Spark M200 Export | 2005 bis 2017 | nein | nein | nein | teils | ja | ja | nein |
| Beat M300 | 2009 bis 2023 | ja | nein | nein | nein | ja | ja | nein |
| Vivant U100 | 2005 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| Lumina III | 1998 bis 2006 | nein | nein | nein | nein |  | ja | nein |
| Lumina IV | 2006 bis 2013 | nein | nein | nein | nein | ja | ja | nein |
| Lumina (Philippines) I | 2005 bis 2006 | nein | nein | nein | nein |  | ja | nein |
| Caprice V | 1999 bis 2006 | nein | nein | nein | nein |  | ja | nein |
| Caprice VI | 2006 bis 2017 | nein | nein | nein | teils | ja | ja | nein |
| LUV (South America) II | 1980 bis 1994 | nein | nein | nein |  |  |  |  |
| LUV TF | 1988 bis 2002 | nein | nein | nein | nein |  | ja | nein |
| D-Max I | 2002 bis 2012 | nein | nein | nein | nein | ja | ja | nein |
| D-Max II | ab 2011 | nein | nein | nein | nein | ja | ja | nein |
| Trooper I | 1981 bis 1991 | nein | nein | nein |  |  |  |  |
| Rodeo I | 1989 bis 1998 | nein | nein | nein | nein |  | ja | nein |
| Frontera I | 1998 bis 2003 | nein | nein | nein | nein |  | ja | nein |
| Vitara I | 1988 bis 1998 | nein | nein | nein | nein |  | ja | nein |
| Grand Vitara I | 1999 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| Grand Vitara SZ I | 2005 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| SX4 S-Cross I | 2013 bis 2021 | nein | nein | nein | nein | ja | ja | nein |
| Samurai I | 1981 bis 1998 | nein | nein | nein |  |  |  |  |
| Sprint (Colombia) I | 1986 bis 2004 | nein | nein | nein |  |  |  |  |
| Alto I | 2000 bis 2003 | nein | nein | nein | nein |  | ja | nein |
| Wagon R I | 1999 bis 2001 | nein | nein | nein | nein |  | ja | nein |
| MW I | 2000 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| Cruze HR | 2001 bis 2008 | nein | nein | nein | teils | ja | ja | nein |
| Esteem I | 1995 bis 2002 | nein | nein | nein | nein |  | ja | nein |
| Forester SG | 2002 bis 2008 | nein | nein | nein | nein | ja | ja | nein |
| WFR I | 1980 bis 1995 | nein | nein | nein |  |  |  |  |
| Aska I | 1983 bis 1989 | nein | nein | nein |  |  |  |  |
| 1700 LJ | 1972 bis 1976 |  | nein | nein |  |  |  |  |
| Constantia I | 1969 bis 1978 |  | nein | nein |  |  |  |  |
| Kommando I | 1968 bis 1974 |  | nein | nein |  |  |  |  |
| 3800 I | 1972 bis 1977 |  | nein | nein |  |  |  |  |
| Rekord E | 1977 bis 1982 | nein | nein | nein |  |  |  |  |
| Commodore C | 1978 bis 1986 | nein | nein | nein |  |  |  |  |
| Chevair I | 1975 bis 1981 | nein | nein | nein |  |  |  |  |
| Firenza I | 1970 bis 1975 |  | nein | nein |  |  |  |  |
| Nomad (South Africa) I | 1976 bis 1980 |  | nein | nein |  |  |  |  |
| Iran D | 1974 bis 1977 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Chrysler (97)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| LeBaron III | 1987 bis 1995 | ja | nein | nein |  |  |  |  |
| Voyager II | 1991 bis 1995 | ja | nein | nein |  |  |  |  |
| Voyager III | 1996 bis 2000 | ja | teils | nein | nein |  | ja | teils |
| Voyager IV | 2001 bis 2007 | ja | teils | nein | nein |  | ja | teils |
| Voyager V | 2008 bis 2016 | ja | ja | nein | nein | ja | ja | teils |
| Pacifica II | ab 2017 | ja | nein | nein | ja | ja | ja | teils |
| Neon II | 2000 bis 2005 | ja | teils | nein | nein |  | ja | teils |
| PT Cruiser I | 2000 bis 2010 | ja | teils | nein | nein | ja | ja | teils |
| Sebring I | 1995 bis 2000 | ja | nein | nein | nein |  | ja | teils |
| Sebring II | 2001 bis 2006 | ja | teils | nein | nein |  | ja | teils |
| Sebring III | 2007 bis 2010 | ja | teils | nein | nein | ja | ja | teils |
| 200 I | 2011 bis 2014 | ja | nein | nein | ja | ja | ja | teils |
| 200 II | 2015 bis 2017 | ja | nein | nein | ja | ja | ja | teils |
| 300M I | 1999 bis 2004 | ja | ja | nein | nein |  | ja | teils |
| 300C I | 2005 bis 2010 | ja | teils | nein | ja | ja | ja | teils |
| 300C II | 2011 bis 2023 | ja | nein | nein | ja | ja | ja | teils |
| Concorde II | 1998 bis 2004 | ja | nein | nein | nein |  | ja | teils |
| Crossfire I | 2003 bis 2008 | ja | ja | nein | nein | ja | ja | teils |
| Pacifica I | 2004 bis 2008 | ja | nein | nein | ja | ja | ja | teils |
| Aspen I | 2007 bis 2009 | ja | nein | nein | nein | ja | ja | nein |
| Cirrus I | 1995 bis 2000 | ja | nein | nein | nein |  | ja | nein |
| LHS I | 1994 bis 1997 | ja | nein | nein | nein |  | ja | nein |
| LHS II | 1999 bis 2001 | ja | nein | nein | nein |  | ja | nein |
| Stratus I | 1995 bis 2000 | ja | nein | nein | nein |  | ja | nein |
| Neon I | 1995 bis 1999 | ja | nein | nein | nein |  | ja | nein |
| Voyager I | 1988 bis 1990 | ja | nein | nein |  |  |  |  |
| Saratoga (Europe) VI | 1989 bis 1995 | ja | nein | nein |  |  |  |  |
| ES I | 1988 bis 1991 | nein | nein | nein |  |  |  |  |
| Vision I | 1993 bis 1997 | ja | nein | nein | nein |  | ja | nein |
| Ypsilon I | 2011 bis 2015 | nein | nein | nein | nein | ja | ja | nein |
| Delta I | 2011 bis 2014 | nein | nein | nein | nein | ja | ja | nein |
| Avenger I | 1976 bis 1979 |  | nein | nein |  |  |  |  |
| Sunbeam I | 1977 bis 1979 |  | nein | nein |  |  |  |  |
| Hunter I | 1977 bis 1979 |  | nein | nein |  |  |  |  |
| Alpine C6 | 1975 bis 1979 |  | nein | nein |  |  |  |  |
| 180 and 2 Litre I | 1970 bis 1980 |  | nein | nein |  |  |  |  |
| Horizon I | 1977 bis 1986 | nein | nein | nein |  |  |  |  |
| Airflow I | 1934 bis 1937 |  | nein | nein |  |  |  |  |
| Airstream I | 1935 bis 1936 |  | nein | nein |  |  |  |  |
| Royal I | 1937 bis 1942 |  | nein | nein |  |  |  |  |
| Royal II | 1946 bis 1950 |  | nein | nein |  |  |  |  |
| Windsor I | 1939 bis 1942 |  | nein | nein |  |  |  |  |
| Windsor II | 1946 bis 1948 |  | nein | nein |  |  |  |  |
| Windsor III | 1949 bis 1952 |  | nein | nein |  |  |  |  |
| Windsor IV | 1953 bis 1954 |  | nein | nein |  |  |  |  |
| Windsor V | 1955 bis 1956 |  | nein | nein |  |  |  |  |
| Windsor VI | 1957 bis 1958 |  | nein | nein |  |  |  |  |
| Windsor VII | 1959 bis 1961 |  | nein | nein |  |  |  |  |
| Saratoga I | 1939 bis 1942 |  | nein | nein |  |  |  |  |
| Saratoga II | 1946 bis 1948 |  | nein | nein |  |  |  |  |
| Saratoga III | 1949 bis 1952 |  | nein | nein |  |  |  |  |
| Saratoga IV | 1957 bis 1960 |  | nein | nein |  |  |  |  |
| New Yorker I | 1940 bis 1942 |  | nein | nein |  |  |  |  |
| New Yorker II | 1946 bis 1948 |  | nein | nein |  |  |  |  |
| New Yorker III | 1949 bis 1954 |  | nein | nein |  |  |  |  |
| New Yorker IV | 1955 bis 1956 |  | nein | nein |  |  |  |  |
| New Yorker V | 1957 bis 1959 |  | nein | nein |  |  |  |  |
| New Yorker VI | 1960 bis 1964 |  | nein | nein |  |  |  |  |
| New Yorker VII | 1965 bis 1968 |  | nein | nein |  |  |  |  |
| New Yorker VIII | 1969 bis 1973 |  | nein | nein |  |  |  |  |
| New Yorker IX | 1974 bis 1978 |  | nein | nein |  |  |  |  |
| New Yorker X | 1979 bis 1981 | nein | nein | nein |  |  |  |  |
| New Yorker XII | 1983 bis 1988 | ja | nein | nein |  |  |  |  |
| New Yorker XIII | 1988 bis 1993 | ja | nein | nein |  |  |  |  |
| New Yorker XIV | 1994 bis 1996 | ja | nein | nein | nein |  | ja | nein |
| New Yorker XI | 1982 bis 1982 | nein | nein | nein |  |  |  |  |
| Newport I | 1961 bis 1964 |  | nein | nein |  |  |  |  |
| Newport II | 1965 bis 1968 |  | nein | nein |  |  |  |  |
| Newport III | 1969 bis 1973 |  | nein | nein |  |  |  |  |
| Newport IV | 1974 bis 1978 |  | nein | nein |  |  |  |  |
| Newport V | 1979 bis 1981 | nein | nein | nein |  |  |  |  |
| 300 Letter Series C-300 to L | 1955 bis 1965 |  | nein | nein |  |  |  |  |
| 300 (1962 to 1971) Sport | 1962 bis 1971 |  | nein | nein |  |  |  |  |
| Imperial II | 1931 bis 1933 |  | nein | nein |  |  |  |  |
| Imperial III | 1934 bis 1936 |  | nein | nein |  |  |  |  |
| Imperial IV | 1937 bis 1939 |  | nein | nein |  |  |  |  |
| Imperial V | 1940 bis 1948 |  | nein | nein |  |  |  |  |
| Imperial VI | 1949 bis 1954 |  | nein | nein |  |  |  |  |
| Imperial VII | 1990 bis 1993 | ja | nein | nein |  |  |  |  |
| Cordoba I | 1975 bis 1979 |  | nein | nein |  |  |  |  |
| Cordoba II | 1980 bis 1983 | nein | nein | nein |  |  |  |  |
| LeBaron I | 1977 bis 1981 | nein | nein | nein |  |  |  |  |
| LeBaron II | 1982 bis 1988 | ja | nein | nein |  |  |  |  |
| LeBaron GTS I | 1985 bis 1989 | nein | nein | nein |  |  |  |  |
| LeBaron Sedan III (Sedan) | 1990 bis 1994 | nein | nein | nein |  |  |  |  |
| Fifth Avenue II | 1982 bis 1989 | ja | nein | nein |  |  |  |  |
| Fifth Avenue III | 1990 bis 1993 | nein | nein | nein |  |  |  |  |
| E-Class I | 1983 bis 1984 | nein | nein | nein |  |  |  |  |
| Executive I | 1983 bis 1986 | nein | nein | nein |  |  |  |  |
| Laser I | 1984 bis 1986 | nein | nein | nein |  |  |  |  |
| TC by Maserati I | 1989 bis 1991 | ja | nein | nein |  |  |  |  |
| Concorde I | 1993 bis 1997 | ja | nein | nein | nein |  | ja | nein |
| Town & Country (1941 to 1988) I to XI | 1941 bis 1988 | nein | nein | nein |  |  |  |  |
| Conquest I | 1987 bis 1989 | ja | nein | nein |  |  |  |  |
| TEVan I | 1993 bis 1995 | nein | nein |  |  |  |  |  |
| Windsor (Canada) VIII | 1961 bis 1966 |  | nein | nein |  |  |  |  |
| Saratoga (Canada) V | 1961 bis 1965 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Chrysler Australia (21)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Valiant R (RV1) | 1962 bis 1962 |  | nein | nein |  |  |  |  |
| Valiant S (SV1) | 1962 bis 1963 |  | nein | nein |  |  |  |  |
| Valiant AP5 | 1963 bis 1965 |  | nein | nein |  |  |  |  |
| Valiant AP6 | 1965 bis 1966 |  | nein | nein |  |  |  |  |
| Valiant VC | 1966 bis 1967 |  | nein | nein |  |  |  |  |
| Valiant VE | 1967 bis 1969 |  | nein | nein |  |  |  |  |
| Valiant VF | 1969 bis 1970 |  | nein | nein |  |  |  |  |
| Valiant VG | 1970 bis 1971 |  | nein | nein |  |  |  |  |
| Valiant VH | 1971 bis 1973 |  | nein | nein |  |  |  |  |
| Valiant VJ | 1973 bis 1975 |  | nein | nein |  |  |  |  |
| Valiant VK | 1975 bis 1976 |  | nein | nein |  |  |  |  |
| Valiant CL | 1976 bis 1978 |  | nein | nein |  |  |  |  |
| Valiant CM | 1978 bis 1981 | nein | nein | nein |  |  |  |  |
| Chrysler by Chrysler CH, CJ and CK | 1971 bis 1976 |  | nein | nein |  |  |  |  |
| Sigma GE | 1977 bis 1980 |  | nein | nein |  |  |  |  |
| Royal AP1 to AP3 | 1957 bis 1963 |  | nein | nein |  |  |  |  |
| Valiant Galant GA to GD | 1971 bis 1977 |  | nein | nein |  |  |  |  |
| Lancer LA to LC | 1977 bis 1981 | nein | nein | nein |  |  |  |  |
| Scorpion GE to GH | 1976 bis 1984 | nein | nein | nein |  |  |  |  |
| Centura I | 1975 bis 1978 |  | nein | nein |  |  |  |  |
| Valiant Charger VH-CL | 1971 bis 1978 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Ciimo (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 1.8 I | 2012 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| M-NV I | 2021 bis 2024 | nein | nein |  | nein | nein | nein | nein |
| X-NV I | 2019 bis 2024 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Citroën (103)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 2CV I | 1948 bis 1990 | ja | ja | nein |  |  |  |  |
| Visa I | 1978 bis 1988 | nein | ja | nein |  |  |  |  |
| GSA I | 1979 bis 1986 | nein | nein | nein |  |  |  |  |
| CX I | 1974 bis 1991 | ja | teils | nein |  |  |  |  |
| BX I | 1982 bis 1994 | ja | ja | nein |  |  |  |  |
| AX I | 1986 bis 1998 | ja | ja | nein |  |  |  |  |
| XM I | 1989 bis 2000 | ja | ja | nein | nein |  | nein | nein |
| ZX I | 1991 bis 1998 | ja | teils | nein | nein |  | nein | nein |
| Xantia I | 1993 bis 2001 | ja | ja | nein | nein |  | nein | nein |
| Saxo I | 1996 bis 2003 | ja | teils | nein | nein |  | nein | nein |
| Xsara I | 1997 bis 2006 | ja | ja | nein | nein |  | nein | nein |
| Xsara Picasso I | 1999 bis 2012 | ja | ja | nein | nein | ja | nein | nein |
| Evasion I | 1994 bis 2002 | ja | teils | nein | nein |  | nein | nein |
| C5 I | 2001 bis 2008 | ja | teils | nein | nein | ja | nein | nein |
| C5 II | 2008 bis 2017 | ja | ja | nein | nein | ja | nein | nein |
| C5 X I | ab 2021 | ja | ja | nein | nein | ja | nein | nein |
| C3 I | 2002 bis 2009 | ja | teils | nein | nein | ja | nein | ja |
| C3 II | 2009 bis 2016 | ja | ja | nein | nein | ja | nein | ja |
| C3 III | 2016 bis 2024 | ja | ja | nein | nein | ja | nein | ja |
| C3 IV | ab 2024 | ja | ja | nein | nein | ja | nein | nein |
| C2 I | 2003 bis 2009 | ja | teils | nein | nein | ja | nein | nein |
| C1 I | 2005 bis 2014 | ja | ja | nein | nein | ja | nein | nein |
| C1 II | 2014 bis 2022 | ja | ja | nein | nein | ja | nein | nein |
| C4 I | 2004 bis 2010 | ja | teils | nein | nein | ja | nein | ja |
| C4 II | 2010 bis 2018 | ja | ja | nein | nein | ja | nein | ja |
| C4 III | ab 2020 | ja | ja | nein | nein | ja | nein | nein |
| C4 X I | ab 2022 | ja | ja | nein | ja | ja | nein | nein |
| C4 Picasso I | 2006 bis 2013 | ja | teils | nein | nein | ja | nein | nein |
| C4 Picasso II | 2013 bis 2022 | ja | nein | nein | nein | ja | nein | nein |
| C4 Cactus I | 2014 bis 2020 | ja | ja | nein | nein | ja | nein | nein |
| C6 I | 2005 bis 2012 | ja | ja | nein | nein | ja | nein | nein |
| C8 I | 2002 bis 2014 | ja | teils | nein | nein | ja | nein | nein |
| C-Crosser I | 2007 bis 2012 | ja | teils | nein | nein | ja | nein | nein |
| C-Zero I | 2010 bis 2020 | ja | ja |  | nein | ja | nein | nein |
| C3 Aircross I | 2017 bis 2024 | ja | ja | nein | nein | ja | nein | nein |
| C3 Aircross II | ab 2025 | ja | ja | nein | nein | ja | nein | nein |
| C5 Aircross I | 2018 bis 2025 | ja | ja | nein | nein | ja | nein | nein |
| C5 Aircross II | ab 2025 | ja | nein | nein | nein | ja | nein | nein |
| Berlingo I | 1996 bis 2008 | ja | ja | nein | nein | ja | nein | nein |
| Berlingo II | 2008 bis 2018 | ja | ja | nein | nein | ja | nein | ja |
| Berlingo III | ab 2018 | ja | ja | nein | nein | ja | nein | ja |
| Jumpy I | 1995 bis 2007 | ja | nein | nein | nein |  | nein | nein |
| Jumpy II | 2007 bis 2016 | ja | ja | nein | nein | ja | nein | nein |
| Jumpy III | ab 2016 | ja | ja | nein | nein | ja | nein | nein |
| Jumper I | 1994 bis 2006 | ja | nein | nein | nein |  | nein | nein |
| Jumper II | ab 2006 | ja | nein | nein | nein | ja | nein | nein |
| Ami I | ab 2020 | ja | teils |  |  |  |  |  |
| Nemo I | 2008 bis 2018 | ja | ja | nein | nein | ja | nein | nein |
| C3 Pluriel I | 2003 bis 2010 | ja | nein | nein | nein | ja | nein | nein |
| C3 Picasso I | 2009 bis 2017 | ja | nein | nein | nein | ja | nein | nein |
| C4 Aircross I | 2012 bis 2017 | ja | nein | nein | nein | ja | nein | nein |
| C-Elysée I | 2012 bis 2022 | ja | nein | nein | nein | ja | nein | nein |
| Basalt I | ab 2024 | nein | nein | nein | nein | ja | nein | nein |
| C4 Lounge I | 2012 bis 2021 | nein | nein | nein | nein | ja | nein | nein |
| 3CV (Argentina) I | 1969 bis 1980 |  | nein | nein |  |  |  |  |
| C3 (Latin America) III | ab 2022 | nein | nein | nein | nein | ja | nein | nein |
| C3 Aircross (Latin America) I | 2010 bis 2021 | nein | nein | nein | nein | ja | nein | nein |
| C3 Aircross (Latin America) II | ab 2023 | nein | nein | nein | nein | ja | nein | nein |
| DS I | 1955 bis 1975 |  | nein | nein |  |  |  |  |
| Traction Avant I | 1934 bis 1957 |  | nein | nein |  |  |  |  |
| Dyane I | 1967 bis 1983 | nein | nein | nein |  |  |  |  |
| Méhari I | 1968 bis 1987 | nein | nein | nein |  |  |  |  |
| C25 I | 1981 bis 1993 | ja | nein | nein |  |  |  |  |
| C15 I | 1984 bis 2006 | nein | nein | nein | nein |  | nein | nein |
| Acadiane I | 1977 bis 1987 | nein | nein | nein |  |  |  |  |
| H I | 1947 bis 1981 | nein | nein | nein |  |  |  |  |
| Ami 6 I | 1961 bis 1969 |  | nein | nein |  |  |  |  |
| Ami 8 I | 1969 bis 1978 |  | nein | nein |  |  |  |  |
| GS I | 1970 bis 1979 |  | nein | nein |  |  |  |  |
| GS Birotor I | 1973 bis 1975 |  | nein | nein |  |  |  |  |
| SM I | 1970 bis 1975 |  | nein | nein |  |  |  |  |
| 2CV Fourgonnette I | 1951 bis 1981 | nein | nein | nein |  |  |  |  |
| C35 I | 1974 bis 1992 | nein | nein | nein |  |  |  |  |
| LNA I | 1976 bis 1986 | nein | nein | nein |  |  |  |  |
| Axel I | 1984 bis 1990 | nein | nein | nein |  |  |  |  |
| Rosalie I | 1932 bis 1938 |  | nein | nein |  |  |  |  |
| C4 1928 | 1930 bis 1932 |  | nein | nein |  |  |  |  |
| C6 1928 | 1930 bis 1932 |  | nein | nein |  |  |  |  |
| M35 I | 1969 bis 1971 |  | nein | nein |  |  |  |  |
| Bijou I | 1959 bis 1964 |  | nein | nein |  |  |  |  |
| TUB I | 1939 bis 1941 |  | nein | nein |  |  |  |  |
| E-Méhari I | 2016 bis 2019 | ja | teils |  | nein | ja | nein | nein |
| FAF I | 1973 bis 1981 | nein | nein | nein |  |  |  |  |
| 3CV (Chile) Citroneta | 1953 bis 1979 |  | nein | nein |  |  |  |  |
| C3 (Brazil) I | 2003 bis 2012 | nein | nein | nein | nein | ja | nein | nein |
| C3 (Brazil) II | 2012 bis 2020 | nein | nein | nein | nein | ja | nein | nein |
| C4 (Argentina) I | 2007 bis 2015 | nein | nein | nein | nein | ja | nein | nein |
| C4 Sedan (Russia) I | 2014 bis 2022 | nein | nein | nein | nein | ja | nein | nein |
| Berlingo (Argentina) I | 1998 bis 2026 | nein | nein | nein | nein | ja | nein | nein |
| Jumper (Brazil) I | 2000 bis 2016 | nein | nein | nein | nein | ja | nein | nein |
| Fukang I | 1992 bis 2009 | nein | nein | nein | nein | ja | nein | nein |
| Elysée I | 2002 bis 2013 | nein | nein | nein | nein | ja | nein | nein |
| C2 (China) I | 2006 bis 2013 | nein | nein | nein | nein | ja | nein | nein |
| C-Triomphe I | 2006 bis 2016 | nein | nein | nein | nein | ja | nein | nein |
| C-Quatre I | 2009 bis 2015 | nein | nein | nein | nein | ja | nein | nein |
| C4 (China) Sedan | 2015 bis 2019 | nein | nein | nein | nein | ja | nein | nein |
| C4L I | 2012 bis 2020 | nein | nein | nein | nein | ja | nein | nein |
| C5 (China) II | 2008 bis 2021 | nein | nein | nein | nein | ja | nein | nein |
| C6 (China) II | 2016 bis 2023 | nein | nein | nein | nein | ja | nein | nein |
| C3-XR I | ab 2014 | nein | nein | nein | nein | ja | nein | nein |
| C3L I | 2020 bis 2021 | nein | nein | nein | nein | ja | nein | nein |
| C4 Aircross (China) I | 2018 bis 2020 | nein | nein | nein | nein | ja | nein | nein |
| C4 Cactus (Brazil) I | 2018 bis 2024 | nein | nein | nein | nein | ja | nein | nein |

</details>

<details><summary>CityEL (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| CityEL I | 1987 bis 2018 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Cizeta (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| V16T I | 1991 bis 2003 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Clenet (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Series I I | 1975 bis 1979 |  | nein | nein |  |  |  |  |
| Series II II | 1979 bis 1982 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>CMC (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Veryca I | ab 2000 | nein | nein | nein | nein | nein | nein | nein |
| Zinger I | ab 2005 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Coda (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Coda I | 2012 bis 2013 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Commuter Vehicles (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Comuta-Car I | 1979 bis 1982 | nein | nein |  |  |  |  |  |

</details>

<details><summary>Consulier (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| GTP I | 1988 bis 1993 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Cony (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Guppy I | 1961 bis 1961 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Corbin (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Sparrow I | 1999 bis 2003 | nein | nein |  |  |  |  |  |

</details>

<details><summary>Covini (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| C6W I | 2004 bis 2016 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Cowin (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| C3 I | 2014 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| X3 I | 2016 bis 2022 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Cupra (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Ateca I | 2018 bis 2024 | ja | ja | nein | nein | ja | ja | teils |
| Leon IV | ab 2020 | ja | nein | nein | ja | ja | ja | teils |
| Formentor I | ab 2020 | ja | ja | nein | ja | ja | ja | teils |
| Born I | ab 2021 | ja | ja |  | ja | ja | ja | teils |
| Tavascan I | ab 2024 | ja | ja |  | ja | ja | ja | teils |
| Terramar I | ab 2024 | ja | ja | nein | ja | ja | ja | teils |
| Raval I | ab 2026 | ja | ja |  | nein | ja | ja | nein |

</details>

<details><summary>Czinger (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 21C I | ab 2021 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Dacia (15)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 1300 I | 1969 bis 2004 | nein | ja | nein |  |  |  |  |
| Logan I | 2004 bis 2012 | ja | teils | nein | nein | ja | nein | nein |
| Logan II | 2012 bis 2020 | ja | ja | nein | nein | ja | nein | nein |
| Logan III | ab 2020 | nein | ja | nein | nein | ja | nein | nein |
| Sandero I | 2008 bis 2012 | ja | ja | nein | ja | ja | nein | nein |
| Sandero II | 2012 bis 2020 | ja | ja | ja | ja | ja | nein | nein |
| Sandero III | ab 2020 | ja | ja | nein | ja | ja | nein | nein |
| Duster I | 2010 bis 2017 | ja | ja | nein | ja | ja | nein | nein |
| Duster II | 2017 bis 2024 | ja | ja | nein | ja | ja | nein | nein |
| Duster III | ab 2024 | ja | ja | nein | ja | ja | nein | nein |
| Lodgy I | 2012 bis 2022 | ja | ja | nein | nein | ja | nein | nein |
| Dokker I | 2012 bis 2021 | nein | ja | nein | ja | ja | nein | nein |
| Jogger I | ab 2021 | ja | ja | nein | nein | ja | nein | nein |
| Spring I | ab 2021 | ja | ja |  | ja | ja | nein | nein |
| Bigster I | ab 2025 | ja | ja | nein | nein | ja | nein | nein |

</details>

<details><summary>Dacon (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 828 I | 1983 bis 1994 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Dadi (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Shuttle I | 2005 bis 2012 | ja | nein | nein | nein | nein | nein | nein |
| Smoothing I | 2006 bis 2012 | ja | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Daewoo (25)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Espero I | 1990 bis 1999 | ja | ja | nein | nein |  | nein | nein |
| Tico I | 1991 bis 2001 | ja | ja | nein | nein |  | nein | nein |
| Lanos T100 | 1997 bis 2020 | ja | ja | nein | nein | nein | nein | nein |
| Nubira J100 | 1997 bis 2003 | ja | ja | nein | nein |  | nein | nein |
| Leganza V100 | 1997 bis 2002 | ja | ja | nein | nein |  | nein | nein |
| Matiz M100 | 1998 bis 2005 | ja | ja | nein | nein |  | nein | nein |
| Tacuma U100 | 2000 bis 2004 | ja | ja | nein | nein |  | nein | nein |
| Kalos T200 | 2002 bis 2004 | ja | ja | nein | nein |  | nein | nein |
| Evanda V200 | 2000 bis 2004 | ja | ja | nein | nein |  | nein | nein |
| Lacetti J200 | 2003 bis 2004 | ja | ja | nein | nein |  | nein | nein |
| Royale I | 1972 bis 1978 |  | nein | nein |  |  |  |  |
| Royale II | 1978 bis 1993 | nein | nein | nein |  |  |  |  |
| Maepsy I | 1977 bis 1989 | nein | nein | nein |  |  |  |  |
| LeMans I | 1986 bis 1997 | nein | nein | nein |  |  |  |  |
| Prince I | 1991 bis 1999 | ja | nein | nein |  |  |  |  |
| Arcadia I | 1994 bis 1999 | nein | nein | nein |  |  |  |  |
| Damas I | 1991 bis 2021 | ja | nein | nein | nein | nein | nein | nein |
| Matiz M200 | 2005 bis 2009 | nein | nein | nein | nein | nein | nein | nein |
| Matiz (Uzbekistan) M150 | 2000 bis 2016 | ja | nein | nein | nein | nein | nein | nein |
| Tosca V250 | 2006 bis 2011 | nein | nein | nein | nein | nein | nein | nein |
| Winstorm C100 | 2006 bis 2011 | ja | nein | nein | nein | nein | nein | nein |
| Lacetti Premiere J300 | 2008 bis 2011 | nein | nein | nein | nein | nein | nein | nein |
| Gentra T250 | 2005 bis 2011 | nein | nein | nein | nein | nein | nein | nein |
| Gentra J200 | 2013 bis 2015 | ja | nein | nein | nein | nein | nein | nein |
| Nexia I | 1994 bis 2016 | ja | teils | nein | nein | nein | nein | nein |

</details>

<details><summary>DAF (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 600 I | 1959 bis 1963 |  | nein | nein |  |  |  |  |
| Daffodil I | 1961 bis 1967 |  | nein | nein |  |  |  |  |
| 33 I | 1967 bis 1974 |  | nein | nein |  |  |  |  |
| 44 I | 1966 bis 1974 |  | nein | nein |  |  |  |  |
| 46 I | 1974 bis 1976 |  | nein | nein |  |  |  |  |
| 55 I | 1967 bis 1972 |  | nein | nein |  |  |  |  |
| 66 I | 1972 bis 1975 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Daihatsu (104)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Charade G11 | 1983 bis 1987 | nein | nein | nein |  |  |  |  |
| Charade G100 | 1987 bis 1993 | nein | nein | nein |  |  |  |  |
| Charade G200 | 1993 bis 2000 | nein | teils | nein | nein |  | nein | nein |
| Cuore L200 | 1990 bis 1995 | nein | nein | nein |  |  |  |  |
| Cuore L500 | 1995 bis 1998 | nein | nein | nein | nein |  | nein | nein |
| Cuore L700 | 1998 bis 2003 | nein | teils | nein | nein |  | nein | nein |
| Cuore L250 | 2003 bis 2007 | nein | ja | nein | nein |  | nein | teils |
| Cuore L276 | 2007 bis 2012 | nein | nein | nein | nein | nein | nein | teils |
| Sirion M1 | 1998 bis 2004 | nein | teils | nein | nein |  | nein | nein |
| Sirion M3 | 2005 bis 2013 | nein | ja | nein | nein | nein | nein | teils |
| Terios J1 | 1997 bis 2005 | nein | teils | nein | nein |  | nein | nein |
| Terios J2 | 2006 bis 2017 | nein | teils | nein | teils | nein | nein | teils |
| YRV M2 | 2000 bis 2005 | nein | ja | nein | nein |  | nein | nein |
| Materia M4 | 2006 bis 2011 | nein | ja | nein | nein | nein | nein | teils |
| Copen L880 | 2002 bis 2012 | nein | ja | nein | nein | nein | nein | nein |
| Feroza F300 | 1988 bis 1999 | nein | ja | nein | nein |  | nein | nein |
| Applause A101 | 1989 bis 2000 | nein | ja | nein | nein |  | nein | nein |
| Gran Move G300 | 1996 bis 2002 | nein | ja | nein | nein |  | nein | nein |
| Trevis L650 | 2006 bis 2011 | nein | ja | nein | nein | nein | nein | teils |
| Cuore L55 | 1980 bis 1985 | nein | nein | nein |  |  |  |  |
| Cuore L70 | 1985 bis 1990 | nein | nein | nein |  |  |  |  |
| Mira Gino L700 | 1999 bis 2004 | nein | nein | nein | nein |  | nein | nein |
| Mira Gino L650 | 2004 bis 2009 | nein | nein | nein | nein | nein | nein | nein |
| Mira Cocoa L675 | 2009 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| Mira e:S LA300 | 2011 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Mira e:S LA350 | ab 2017 | nein | nein | nein | nein | nein | nein | nein |
| Mira Tocot LA550 | 2018 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| Move L600 | 1995 bis 1998 | nein | teils | nein |  |  |  |  |
| Move L900 | 1998 bis 2002 | nein | teils | nein | nein |  | nein | nein |
| Move L150 | 2002 bis 2006 | nein | nein | nein | nein |  | nein | nein |
| Move L175 | 2006 bis 2010 | nein | nein | nein | nein | nein | nein | nein |
| Move LA100 | 2010 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| Move LA150 | 2014 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| Move LA850 | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Move Canbus LA800 | 2016 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Move Canbus LA850 | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| Move Conte L575 | 2008 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Move Latte L550 | 2004 bis 2009 | nein | nein | nein | nein | nein | nein | nein |
| Tanto L350 | 2003 bis 2007 | nein | nein | nein | nein |  | nein | nein |
| Tanto L375 | 2007 bis 2013 | nein | nein | nein | nein | nein | nein | nein |
| Tanto LA600 | 2013 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Tanto LA650 | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| Tanto Exe L455 | 2009 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| Hijet L35 | 1960 bis 1966 |  | nein | nein |  |  |  |  |
| Hijet S35 | 1964 bis 1968 |  | nein | nein |  |  |  |  |
| Hijet S37 | 1968 bis 1972 |  | nein | nein |  |  |  |  |
| Hijet S38 | 1971 bis 1981 | nein | nein | nein |  |  |  |  |
| Hijet S60 | 1977 bis 1981 | nein | nein | nein |  |  |  |  |
| Hijet S65 | 1981 bis 2002 | nein | nein | nein |  |  |  |  |
| Hijet S80 | 1986 bis 2002 | nein | nein | nein |  |  |  |  |
| Hijet S100 | 1994 bis 1999 | nein | nein | nein |  |  |  |  |
| Hijet S200 | 1999 bis 2014 | nein | nein | nein | teils | nein | nein | nein |
| Hijet S320 | 2004 bis 2021 | nein | nein | nein | teils | nein | nein | nein |
| Hijet S700 | ab 2021 | nein | nein | nein | ja | nein | nein | nein |
| Hijet S500 | ab 2014 | nein | nein | nein | ja | nein | nein | nein |
| Zebra S88 | 1986 bis 1996 | nein | nein | nein |  |  |  |  |
| Zebra S90 | 1995 bis 2007 | nein | nein | nein |  |  |  |  |
| Gran Max S400 | ab 2007 | nein | nein | nein | nein | nein | nein | nein |
| Luxio S400 | ab 2009 | nein | nein | nein | nein | nein | nein | nein |
| Xenia F600 | 2003 bis 2011 | nein | nein | nein | nein | nein | nein | nein |
| Xenia F650 | 2011 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| Xenia W100 | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| Sigra B400 | ab 2016 | nein | nein | nein | nein | nein | nein | nein |
| Ayla B100 | 2013 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| Ayla A350 | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Terios F800 | ab 2017 | nein | nein | nein | ja | nein | nein | nein |
| Terios Kid J111 | 1998 bis 2012 | nein | nein | nein | nein | nein | nein | nein |
| Taruna F500 | 1999 bis 2006 | nein | nein | nein | nein |  | nein | nein |
| Rocky A200 | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| Rugger F70 | 1984 bis 2007 | nein | nein | nein | nein |  | nein | nein |
| Taft F10 | 1974 bis 1984 | nein | nein | nein |  |  |  |  |
| Taft LA900 | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| Boon M600 | 2010 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Boon M700 | 2016 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| Boon Luminas M502 | 2008 bis 2012 | nein | nein | nein | nein | nein | nein | nein |
| Sirion M600 | 2011 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| Sirion M800 | ab 2018 | nein | nein | nein | nein | nein | nein | nein |
| Thor M900 | ab 2016 | nein | nein | nein | nein | nein | nein | nein |
| Cast LA250 | 2015 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| Wake LA700 | 2014 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Copen LA400 | 2014 bis 2026 | nein | nein | nein | nein | nein | nein | nein |
| Esse L235 | 2005 bis 2011 | nein | nein | nein | nein | nein | nein | nein |
| Sonica L405 | 2006 bis 2009 | nein | nein | nein | nein | nein | nein | nein |
| Naked L750 | 1999 bis 2003 | nein | nein | nein | nein |  | nein | nein |
| Max L950 | 2001 bis 2005 | nein | nein | nein | nein |  | nein | nein |
| Opti L300 | 1992 bis 1998 | nein | nein | nein |  |  |  |  |
| Opti L800 | 1998 bis 2002 | nein | nein | nein | nein |  | nein | nein |
| Leeza L100 | 1986 bis 1993 | nein | nein | nein |  |  |  |  |
| Midget MP | 1957 bis 1972 |  | nein | nein |  |  |  |  |
| Midget K100 | 1996 bis 2001 | nein | nein | nein | nein |  | nein | nein |
| Charade G10 | 1977 bis 1983 | nein | nein | nein |  |  |  |  |
| Charmant A10 | 1974 bis 1981 | nein | nein | nein |  |  |  |  |
| Charmant A35 | 1981 bis 1988 | nein | nein | nein |  |  |  |  |
| Fellow L37 | 1966 bis 1970 |  | nein | nein |  |  |  |  |
| Fellow Max L38 | 1970 bis 1976 |  | nein | nein |  |  |  |  |
| Max Cuore L40 | 1976 bis 1980 |  | nein | nein |  |  |  |  |
| Consorte EP30 | 1969 bis 1977 |  | nein | nein |  |  |  |  |
| Compagno F30 | 1963 bis 1970 |  | nein | nein |  |  |  |  |
| Altis XV20 | 2000 bis 2001 | nein | nein | nein | nein |  | nein | nein |
| Altis XV30 | 2001 bis 2006 | nein | nein | nein | nein |  | nein | nein |
| Altis XV40 | 2006 bis 2011 | nein | nein | nein | nein | nein | nein | nein |
| Altis XV50 | 2012 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Altis XV70 | 2017 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| Mebius ZVW41 | 2013 bis 2021 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Dallara (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Stradale I | ab 2017 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Dangel (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Boxer 4x4 I | 2015 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Combo 4x4 I | 2024 bis 2024 | nein | ja | nein | nein | nein | nein | nein |
| Ducato 4x4 I | 2012 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Expert 4x4 I | 2015 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Jumper 4x4 I | 2016 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Jumpy 4x4 I | 2016 bis 2017 | nein | ja | nein | nein | nein | nein | nein |
| Partner 4x4 I | 2013 bis 2024 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Datsun (49)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 280Z S30 | 1975 bis 1978 |  | nein | nein |  |  |  |  |
| 1000 110 | 1955 bis 1957 |  | nein | nein |  |  |  |  |
| 1000 210 | 1957 bis 1959 |  | nein | nein |  |  |  |  |
| 1200 Pickup B120 | 1971 bis 2008 | nein | nein | nein | nein | ja | ja | nein |
| 240Z S30 | 1969 bis 1973 |  | nein | nein |  |  |  |  |
| 260Z S30 | 1974 bis 1978 |  | nein | nein |  |  |  |  |
| 280ZX S130 | 1978 bis 1983 | nein | nein | nein |  |  |  |  |
| Bluebird 310 | 1959 bis 1963 |  | nein | nein |  |  |  |  |
| Bluebird 410 | 1963 bis 1967 |  | nein | nein |  |  |  |  |
| Bluebird 510 | 1967 bis 1973 |  | nein | nein |  |  |  |  |
| Bluebird 610 | 1971 bis 1977 |  | nein | nein |  |  |  |  |
| Bluebird 810 | 1976 bis 1980 |  | nein | nein |  |  |  |  |
| Cherry E10 | 1970 bis 1977 |  | nein | nein |  |  |  |  |
| Cherry F10 | 1974 bis 1978 |  | nein | nein |  |  |  |  |
| Cherry N10 | 1978 bis 1982 | nein | nein | nein |  |  |  |  |
| DA DA | 1947 bis 1950 |  | nein | nein |  |  |  |  |
| DB DB | 1948 bis 1954 |  | nein | nein |  |  |  |  |
| DC-3 DC-3 | 1952 bis 1952 |  | nein | nein |  |  |  |  |
| DS DS | 1950 bis 1954 |  | nein | nein |  |  |  |  |
| Go AD0 | 2014 bis 2022 | nein | nein | nein | nein | ja | ja | nein |
| Roadster I | 1932 bis 1941 |  | nein | nein |  |  |  |  |
| Sports S211 | 1959 bis 1960 |  | nein | nein |  |  |  |  |
| Sports SPL212 | 1960 bis 1962 |  | nein | nein |  |  |  |  |
| Sports SP310 | 1963 bis 1965 |  | nein | nein |  |  |  |  |
| Sports SP311 | 1965 bis 1970 |  | nein | nein |  |  |  |  |
| Sports SR311 | 1967 bis 1970 |  | nein | nein |  |  |  |  |
| Stanza T11 | 1981 bis 1986 | nein | nein | nein |  |  |  |  |
| Sunny B10 | 1966 bis 1969 |  | nein | nein |  |  |  |  |
| Sunny B110 | 1970 bis 1973 |  | nein | nein |  |  |  |  |
| Sunny B210 | 1973 bis 1977 |  | nein | nein |  |  |  |  |
| Sunny B310 | 1977 bis 1982 | nein | nein | nein |  |  |  |  |
| Truck 1121 | 1946 bis 1955 |  | nein | nein |  |  |  |  |
| Truck 120 | 1955 bis 1961 |  | nein | nein |  |  |  |  |
| Truck 320 | 1961 bis 1965 |  | nein | nein |  |  |  |  |
| Truck 520 | 1965 bis 1972 |  | nein | nein |  |  |  |  |
| Truck 620 | 1972 bis 1979 |  | nein | nein |  |  |  |  |
| Truck 720 | 1979 bis 1993 | nein | nein | nein |  |  |  |  |
| Type 11 11 | 1932 bis 1932 |  | nein | nein |  |  |  |  |
| Type 12 12 | 1933 bis 1933 |  | nein | nein |  |  |  |  |
| Type 13 13 | 1934 bis 1935 |  | nein | nein |  |  |  |  |
| Type 14 14 | 1935 bis 1936 |  | nein | nein |  |  |  |  |
| Type 15 15 | 1936 bis 1937 |  | nein | nein |  |  |  |  |
| Type 16 16 | 1937 bis 1938 |  | nein | nein |  |  |  |  |
| Type 17 17 | 1938 bis 1944 |  | nein | nein |  |  |  |  |
| Violet 710 | 1973 bis 1978 |  | nein | nein |  |  |  |  |
| Violet A10 | 1977 bis 1984 | nein | nein | nein |  |  |  |  |
| mi-DO BD0 | 2015 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| on-DO BD0 | 2014 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| redi-GO CD0 | 2016 bis 2022 | nein | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Dayun (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Yuanzhi M1 I | ab 2021 | nein | nein |  | nein | nein | nein | nein |
| Yuehu ES3 I | ab 2021 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>De La Chapelle (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 55 I | ab 1985 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>De Tomaso (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Deauville I | 1971 bis 1985 | nein | nein | nein |  |  |  |  |
| Guarà I | 1994 bis 2004 | nein | nein | nein |  |  |  |  |
| Longchamp I | 1972 bis 1989 | nein | nein | nein |  |  |  |  |
| Mangusta I | 1967 bis 1971 |  | nein | nein |  |  |  |  |
| P72 I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| Pantera I | 1971 bis 1992 | nein | nein | nein |  |  |  |  |
| Vallelunga I | 1964 bis 1967 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Dearcc (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| EV10 I | 2017 bis 2018 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Deepal (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| S05 I | ab 2026 | nein | ja | nein | nein | nein | nein | nein |
| S07 I | ab 2026 | ja | ja |  | nein | nein | nein | nein |
| G318 I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| L06 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| S09 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| SL03 I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>DeLorean (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| DMC-12 I | 1981 bis 1983 | nein | ja | nein |  |  |  |  |

</details>

<details><summary>Denza (14)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 500 I | 2014 bis 2019 | nein | nein |  | nein | nein | nein | nein |
| B5 I | ab 2023 | ja | nein | nein | nein | nein | nein | nein |
| B8 I | ab 2024 | ja | nein | nein | nein | nein | nein | nein |
| D9 I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| N7 I | 2023 bis 2026 | nein | nein |  | nein | nein | nein | nein |
| N8 I | 2019 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| N8 II | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| N8L I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| N9 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Z I | ab 2026 | nein | nein |  | nein | nein | nein | nein |
| Z9 I | ab 2024 | ja | nein | nein | nein | nein | nein | nein |
| Z9S I | ab 2026 | nein | nein |  | nein | nein | nein | nein |
| X I | 2019 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| B3 I | ab 2026 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>DeSoto (10)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Airflow SE to S2 | 1934 bis 1936 |  | nein | nein |  |  |  |  |
| Airstream SF and S1 | 1935 bis 1936 |  | nein | nein |  |  |  |  |
| Adventurer I | 1956 bis 1960 |  | nein | nein |  |  |  |  |
| Rebel (South Africa) I | 1961 bis 1963 |  | nein | nein |  |  |  |  |
| Custom I | 1946 bis 1952 |  | nein | nein |  |  |  |  |
| Diplomat I | 1946 bis 1962 |  | nein | nein |  |  |  |  |
| Firedome I | 1952 bis 1959 |  | nein | nein |  |  |  |  |
| Fireflite I | 1955 bis 1960 |  | nein | nein |  |  |  |  |
| Firesweep I | 1957 bis 1959 |  | nein | nein |  |  |  |  |
| Powermaster I | 1953 bis 1954 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Devaux (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Coupe I | ab 2006 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Devrim (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Devrim I | 1961 bis 1961 |  | nein | nein |  |  |  |  |

</details>

<details><summary>DFSK (8)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| C-Series I | ab 2009 | ja | nein | nein | nein | nein | nein | nein |
| Fengon 380 I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| Fengon 500 I | ab 2019 | ja | ja | nein | nein | nein | nein | nein |
| Fengon 580 I | ab 2016 | nein | nein | nein | nein | nein | nein | nein |
| Fengon 580 II | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| Fengon ix5 I | ab 2018 | nein | nein | nein | nein | nein | nein | nein |
| Fengon ix7 I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| Fengon Mini EV I | ab 2022 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>DKW (11)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| F 10 I | 1949 bis 1950 |  | nein | nein |  |  |  |  |
| F 102 I | 1964 bis 1966 |  | nein | nein |  |  |  |  |
| F 11 / F 12 I | 1963 bis 1965 |  | nein | nein |  |  |  |  |
| F 8 I | 1939 bis 1942 |  | nein | nein |  |  |  |  |
| F 89 I | 1950 bis 1954 |  | nein | nein |  |  |  |  |
| F 91 I | 1953 bis 1955 |  | nein | nein |  |  |  |  |
| F 93 / F 94 I | 1955 bis 1959 |  | nein | nein |  |  |  |  |
| Junior I | 1959 bis 1963 |  | nein | nein |  |  |  |  |
| Monza I | 1956 bis 1958 |  | nein | nein |  |  |  |  |
| Munga I | 1956 bis 1968 |  | nein | nein |  |  |  |  |
| Schnellaster I | 1949 bis 1962 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Dodge (145)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Neon I | 1994 bis 1999 | ja | nein | nein | nein |  | ja | nein |
| Neon II | 2000 bis 2005 | ja | nein | nein | nein |  | ja | teils |
| Caliber I | 2006 bis 2012 | ja | ja | nein | teils | ja | ja | teils |
| Dart I | 2013 bis 2016 | ja | ja | nein | ja | ja | ja | teils |
| Avenger II | 2007 bis 2014 | ja | teils | nein | nein | ja | ja | teils |
| Stratus I | 1995 bis 2000 | ja | nein | nein | nein |  | ja | teils |
| Intrepid II | 1998 bis 2004 | ja | nein | nein | nein |  | ja | teils |
| Charger VI | 2006 bis 2010 | ja | nein | nein | ja | ja | ja | teils |
| Charger VII | 2011 bis 2023 | ja | nein | nein | ja | ja | ja | teils |
| Charger VIII | ab 2024 | ja | ja | nein | ja | ja | ja | teils |
| Challenger III | 2008 bis 2023 | ja | nein | nein | ja | ja | ja | teils |
| Magnum I | 2005 bis 2008 | ja | teils | nein | nein | ja | ja | teils |
| Viper I | 1992 bis 2002 | ja | nein | nein | nein |  | ja | nein |
| Viper III | 2003 bis 2010 | ja | nein | nein | nein | ja | ja | teils |
| Viper V | 2013 bis 2017 | ja | nein | nein | nein | ja | ja | teils |
| Caravan III | 1996 bis 2000 | ja | nein | nein | nein |  | ja | teils |
| Caravan IV | 2001 bis 2007 | ja | nein | nein | nein |  | ja | teils |
| Grand Caravan V | 2008 bis 2020 | ja | nein | nein | ja | ja | ja | teils |
| Journey I | 2008 bis 2020 | ja | ja | nein | teils | ja | ja | teils |
| Nitro I | 2007 bis 2011 | ja | ja | nein | nein | ja | ja | teils |
| Durango I | 1998 bis 2003 | ja | nein | nein | ja |  | ja | teils |
| Durango II | 2004 bis 2009 | ja | nein | nein | ja | ja | ja | teils |
| Durango III | ab 2011 | ja | teils | nein | ja | ja | ja | teils |
| Dakota II | 1997 bis 2004 | ja | nein | nein | ja |  | ja | teils |
| Dakota III | 2005 bis 2011 | ja | nein | nein | ja | ja | ja | teils |
| Ram II | 1994 bis 2001 | ja | nein | nein | nein |  | ja | teils |
| Ram III | 2002 bis 2008 | ja | nein | nein | nein | ja | ja | teils |
| Hornet I | 2023 bis 2025 | ja | nein | nein | ja | ja | ja | teils |
| Stratus II | 2001 bis 2006 | ja | nein | nein | nein |  | ja | nein |
| Avenger I | 1995 bis 2000 | ja | nein | nein | nein |  | ja | nein |
| Intrepid I | 1993 bis 1997 | ja | nein | nein | nein |  | ja | nein |
| Ram Van III | 1994 bis 2003 | ja | nein | nein | nein |  | ja | nein |
| Sprinter (USA) T1N | 2003 bis 2006 | ja | nein | nein | nein |  | ja | nein |
| Sprinter (USA) W906 | 2007 bis 2009 | ja | nein | nein | nein | ja | ja | nein |
| Kingsway I | 1940 bis 1959 |  | nein | nein |  |  |  |  |
| Husky (Europe) I | 1970 bis 1979 |  | nein | nein |  |  |  |  |
| 50 Series I | 1979 bis 1993 | nein | nein | nein |  |  |  |  |
| SpaceVan I | 1967 bis 1978 |  | nein | nein |  |  |  |  |
| Coronet I | 1949 bis 1952 |  | nein | nein |  |  |  |  |
| Coronet II | 1953 bis 1954 |  | nein | nein |  |  |  |  |
| Coronet III | 1955 bis 1956 |  | nein | nein |  |  |  |  |
| Coronet IV | 1957 bis 1959 |  | nein | nein |  |  |  |  |
| Coronet V | 1965 bis 1970 |  | nein | nein |  |  |  |  |
| Coronet VI | 1971 bis 1974 |  | nein | nein |  |  |  |  |
| Coronet VII | 1975 bis 1976 |  | nein | nein |  |  |  |  |
| Meadowbrook I | 1949 bis 1954 |  | nein | nein |  |  |  |  |
| Wayfarer I | 1949 bis 1952 |  | nein | nein |  |  |  |  |
| Royal I | 1954 bis 1954 |  | nein | nein |  |  |  |  |
| Royal II | 1955 bis 1956 |  | nein | nein |  |  |  |  |
| Royal III | 1957 bis 1959 |  | nein | nein |  |  |  |  |
| Custom Royal I and II | 1955 bis 1959 |  | nein | nein |  |  |  |  |
| Custom D24 | 1946 bis 1949 |  | nein | nein |  |  |  |  |
| Lancer I | 1961 bis 1962 |  | nein | nein |  |  |  |  |
| Lancer II | 1985 bis 1989 | ja | nein | nein |  |  |  |  |
| Matador I | 1960 bis 1960 |  | nein | nein |  |  |  |  |
| Polara I | 1960 bis 1961 |  | nein | nein |  |  |  |  |
| Polara II | 1962 bis 1964 |  | nein | nein |  |  |  |  |
| Polara III | 1965 bis 1968 |  | nein | nein |  |  |  |  |
| Polara IV | 1969 bis 1973 |  | nein | nein |  |  |  |  |
| Dart A | 1960 bis 1961 |  | nein | nein |  |  |  |  |
| Dart B | 1962 bis 1962 |  | nein | nein |  |  |  |  |
| Dart C | 1963 bis 1966 |  | nein | nein |  |  |  |  |
| Dart D | 1967 bis 1976 |  | nein | nein |  |  |  |  |
| Monaco I | 1965 bis 1968 |  | nein | nein |  |  |  |  |
| Monaco II | 1969 bis 1973 |  | nein | nein |  |  |  |  |
| Monaco III | 1974 bis 1977 |  | nein | nein |  |  |  |  |
| Monaco IV | 1977 bis 1978 |  | nein | nein |  |  |  |  |
| Monaco V | 1990 bis 1992 | ja | nein | nein |  |  |  |  |
| Custom 880 I | 1962 bis 1965 |  | nein | nein |  |  |  |  |
| 330 I | 1963 bis 1964 |  | nein | nein |  |  |  |  |
| 440 I | 1963 bis 1964 |  | nein | nein |  |  |  |  |
| Charger I | 1966 bis 1967 |  | nein | nein |  |  |  |  |
| Charger II | 1968 bis 1970 |  | nein | nein |  |  |  |  |
| Charger III | 1971 bis 1974 |  | nein | nein |  |  |  |  |
| Charger IV | 1975 bis 1978 |  | nein | nein |  |  |  |  |
| Charger V | 1982 bis 1987 | ja | nein | nein |  |  |  |  |
| Challenger I | 1970 bis 1974 |  | nein | nein |  |  |  |  |
| Challenger II | 1978 bis 1983 | nein | nein | nein |  |  |  |  |
| Aspen I | 1976 bis 1980 |  | nein | nein |  |  |  |  |
| Diplomat I and II | 1977 bis 1989 | nein | nein | nein |  |  |  |  |
| St. Regis I | 1979 bis 1981 | nein | nein | nein |  |  |  |  |
| Magnum (1978 to 1979) I | 1978 bis 1979 |  | nein | nein |  |  |  |  |
| Mirada I | 1980 bis 1983 | ja | nein | nein |  |  |  |  |
| Omni I | 1978 bis 1990 | ja | nein | nein |  |  |  |  |
| 400 I | 1982 bis 1983 | nein | nein | nein |  |  |  |  |
| 600 I | 1983 bis 1988 | ja | nein | nein |  |  |  |  |
| Daytona I | 1984 bis 1993 | ja | nein | nein |  |  |  |  |
| Shadow I | 1987 bis 1994 | ja | nein | nein |  |  |  |  |
| Spirit I | 1989 bis 1995 | ja | nein | nein |  |  |  |  |
| Dynasty I | 1988 bis 1993 | ja | nein | nein |  |  |  |  |
| Aries K | 1981 bis 1989 | ja | nein | nein |  |  |  |  |
| Colt I | 1971 bis 1973 |  | nein | nein |  |  |  |  |
| Colt II | 1974 bis 1977 |  | nein | nein |  |  |  |  |
| Colt III | 1977 bis 1979 |  | nein | nein |  |  |  |  |
| Colt IV | 1979 bis 1984 | nein | nein | nein |  |  |  |  |
| Colt V | 1985 bis 1988 | ja | nein | nein |  |  |  |  |
| Colt VI | 1989 bis 1992 | ja | nein | nein |  |  |  |  |
| Colt VII | 1993 bis 1995 | ja | nein | nein |  |  |  |  |
| Stealth I | 1991 bis 1996 | ja | nein | nein | nein |  | ja | nein |
| Ramcharger I | 1974 bis 1980 |  | nein | nein |  |  |  |  |
| Ramcharger II | 1981 bis 1993 | ja | nein | nein |  |  |  |  |
| Ram I (D and W) | 1981 bis 1993 | ja | nein | nein |  |  |  |  |
| D-Series I | 1961 bis 1965 |  | nein | nein |  |  |  |  |
| D-Series II | 1965 bis 1971 |  | nein | nein |  |  |  |  |
| D-Series III | 1972 bis 1980 |  | nein | nein |  |  |  |  |
| Power Wagon Military Type | 1946 bis 1978 |  | nein | nein |  |  |  |  |
| C-Serie I | 1954 bis 1960 |  | nein | nein |  |  |  |  |
| B-Serie Pickup I | 1948 bis 1953 |  | nein | nein |  |  |  |  |
| A100 I | 1964 bis 1970 |  | nein | nein |  |  |  |  |
| Ram Van I | 1971 bis 1978 |  | nein | nein |  |  |  |  |
| Ram Van II | 1979 bis 1997 | ja | nein | nein | nein |  | ja | nein |
| Rampage I | 1982 bis 1984 | nein | nein | nein |  |  |  |  |
| Dakota I | 1987 bis 1996 | ja | nein | nein | ja |  | ja | nein |
| Caravan I | 1984 bis 1990 | ja | nein | nein |  |  |  |  |
| Caravan II | 1991 bis 1995 | ja | nein | nein |  |  |  |  |
| WC G-502 and G-505 | 1940 bis 1945 |  | nein | nein |  |  |  |  |
| M37 I | 1951 bis 1968 |  | nein | nein |  |  |  |  |
| Ram 50 I | 1979 bis 1986 | nein | nein | nein |  |  |  |  |
| Ram 50 II | 1987 bis 1993 | ja | nein | nein |  |  |  |  |
| Raider I | 1987 bis 1989 | ja | nein | nein |  |  |  |  |
| D5, D6 and D7 I | 1937 bis 1937 |  | nein | nein |  |  |  |  |
| D8, D9 and D10 I | 1938 bis 1938 |  | nein | nein |  |  |  |  |
| Omni 024 I | 1979 bis 1982 | nein | nein | nein |  |  |  |  |
| Town Panel and Town Wagon I | 1954 bis 1966 |  | nein | nein |  |  |  |  |
| T-Serie T V and W | 1939 bis 1947 |  | nein | nein |  |  |  |  |
| Attitude (Mexico) I (MC) | 2006 bis 2011 | nein | nein | nein | nein | ja | ja | nein |
| Attitude (Mexico) II (RB) | 2011 bis 2015 | nein | nein | nein | nein | ja | ja | nein |
| Attitude (Mexico) III (A10) | 2015 bis 2025 | nein | nein | nein | nein | ja | ja | nein |
| Attitude (Mexico) IV | ab 2025 | nein | nein | nein | nein | ja | ja | nein |
| Journey (Mexico) II | 2022 bis 2026 | nein | nein | nein | nein | ja | ja | nein |
| Dart (Spain) Barreiros | 1965 bis 1970 |  | nein | nein |  |  |  |  |
| 3700 (Spain) GT | 1971 bis 1977 |  | nein | nein |  |  |  |  |
| Polara (Argentina) I | 1968 bis 1980 |  | nein | nein |  |  |  |  |
| Vision (Mexico) I | 2015 bis 2019 | nein | nein | nein | nein | ja | ja | nein |
| Phoenix (Australia) I | 1960 bis 1973 |  | nein | nein |  |  |  |  |
| Neon (Mexico) III | 2017 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| i10 (Mexico) I | 2007 bis 2015 | nein | nein | nein | nein | ja | ja | nein |
| Brisa (Venezuela) I | 2002 bis 2009 | nein | nein | nein | nein | ja | ja | nein |
| Ramcharger (Mexico) III | 1999 bis 2001 | nein | nein | nein | nein |  | ja | nein |
| Crusader (Canada) I | 1951 bis 1958 |  | nein | nein |  |  |  |  |
| Regent (Canada) I | 1951 bis 1959 |  | nein | nein |  |  |  |  |
| Mayfair (Canada) I | 1953 bis 1959 |  | nein | nein |  |  |  |  |
| 1500 (Argentina) I | 1971 bis 1982 | nein | nein | nein |  |  |  |  |
| Dart (Brazil) I | 1969 bis 1981 | nein | nein | nein |  |  |  |  |
| Polara (Brazil) I | 1973 bis 1981 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Dongfeng (49)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Box I | ab 2024 | ja | ja |  | nein | nein | nein | nein |
| 007 I | ab 2024 | ja | nein | nein | nein | nein | nein | nein |
| Vigo I | ab 2024 | ja | nein |  | nein | nein | nein | nein |
| A9 I | 2016 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Aeolus A30 I | 2014 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Aeolus A60 I | ab 2011 | nein | nein | nein | nein | nein | nein | nein |
| Aeolus AX3 I | 2015 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Aeolus AX4 I | 2017 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Aeolus AX5 I | 2016 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Aeolus AX7 I | 2014 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Aeolus AX7 II | 2016 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Aeolus AX7 III | 2018 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| Aeolus E30 I | 2015 bis 2016 | nein | nein |  | nein | nein | nein | nein |
| Aeolus Haohan I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Aeolus Haoji I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| Aeolus L60 I | 2015 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Aeolus S30 I | 2009 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Aeolus Yixuan I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| Aeolus Yixuan GS I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| Aeolus Yixuan Max I | 2021 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| EV400 I | ab 2018 | nein | nein |  | nein | nein | nein | nein |
| eπ 007 I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| eπ 008 I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| Fengguang 330 I | ab 2013 | nein | nein | nein | nein | nein | nein | nein |
| Fengguang 330S I | ab 2017 | nein | nein | nein | nein | nein | nein | nein |
| Fengguang 370 I | 2016 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Fengguang S560 I | ab 2017 | nein | nein | nein | nein | nein | nein | nein |
| Forthing Jingyi S50 I | ab 2014 | nein | nein | nein | nein | nein | nein | nein |
| Forthing Jingyi X3 I | 2014 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Forthing Jingyi X5 I | 2013 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Forthing Jingyi X5 II | ab 2016 | nein | nein | nein | nein | nein | nein | nein |
| Forthing Jingyi X6 I | 2016 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Forthing Lingzhi I | ab 2001 | nein | nein | nein | nein | nein | nein | nein |
| Forthing Lingzhi Plus I | ab 2013 | nein | nein | nein | nein | nein | nein | nein |
| Forthing S500 I | 2015 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Forthing SX6 I | 2016 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| Forthing T5 I | ab 2018 | nein | nein | nein | nein | nein | nein | nein |
| Forthing T5 Evo I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| Forthing Xinghai S7 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Forthing Xinghai V9 I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| Forthing Xinghai X5 I | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| Forthing Yacht I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| Huashen Tianlai I | 2017 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Rich I | ab 2014 | ja | nein | nein | nein | nein | nein | nein |
| Rich II | ab 2017 | ja | nein | nein | nein | nein | nein | nein |
| Ruilida V-series I | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| Yufeng I | ab 2012 | nein | nein | nein | nein | nein | nein | nein |
| Z9 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Forthing S60 EV I | 2016 bis 2024 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Donkervoort (9)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| D10 I | 1988 bis 1989 | nein | nein | nein |  |  |  |  |
| D8 I Ford | 1993 bis 1998 | nein | nein | nein |  |  |  |  |
| D8 II Audi | 1999 bis 2012 | nein | nein | nein | nein | nein | nein | nein |
| D8 GT I | 2007 bis 2012 | nein | nein | nein | nein | nein | nein | nein |
| D8 GTO I | 2013 bis 2022 | nein | ja | nein | nein | nein | nein | nein |
| F22 I | 2022 bis 2025 | nein | ja | nein | nein | nein | nein | nein |
| P24 RS I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| S7 I | 1978 bis 1984 | nein | nein | nein |  |  |  |  |
| S8 I | 1984 bis 1994 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Dorcen (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| G60 I | 2018 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| G60s I | 2019 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| G70S I | 2018 bis 2021 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>DR (17)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 1 I | 2009 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| 1.0 I | 2023 bis 2026 | nein | nein |  | nein | nein | nein | nein |
| 2 I | 2010 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| 3 I | ab 2016 | nein | nein | nein | nein | nein | nein | nein |
| 4 I | 2016 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| 4.0 I | 2022 bis 2024 | nein | nein | nein | nein | nein | nein | nein |
| 5 I | 2007 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| 5 II | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| 5 Stilnovo I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| 6 I | 2016 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| 6 II | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| 6 Stilnovo I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| 7.0 I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| CityCross I | 2013 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| F35 I | 2020 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| PK8 I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Zero I | 2015 bis 2019 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Drako (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| GTE I | ab 2019 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>DS (12)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| DS 3 I | 2009 bis 2019 | ja | ja | nein | nein | ja | nein | nein |
| DS 4 I | 2011 bis 2018 | ja | ja | nein | nein | ja | nein | nein |
| DS 5 I | 2011 bis 2018 | ja | teils | nein | nein | ja | nein | nein |
| DS 3 Crossback I | ab 2019 | ja | ja | nein | nein | ja | nein | nein |
| DS 7 I | ab 2017 | ja | ja | nein | nein | ja | nein | nein |
| DS 4 II | ab 2021 | ja | ja | nein | nein | ja | nein | nein |
| DS 9 I | 2021 bis 2023 | ja | ja | nein | nein | ja | nein | nein |
| N°8 I | ab 2025 | ja | ja |  | nein | ja | nein | nein |
| N°7 I | ab 2026 | ja | ja | nein | nein | ja | nein | nein |
| DS 6 I | 2014 bis 2020 | nein | nein | nein | nein | ja | nein | nein |
| DS 5LS I | 2014 bis 2019 | nein | nein | nein | nein | ja | nein | nein |
| DS 4S I | 2015 bis 2019 | nein | nein | nein | nein | ja | nein | nein |

</details>

<details><summary>Due (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| First I | 2011 bis 2016 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>e.GO (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Life I | 2019 bis 2024 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Eagle (9)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Medallion I | 1987 bis 1989 | ja | nein | nein |  |  |  |  |
| Premier I | 1987 bis 1992 | ja | nein | nein |  |  |  |  |
| Summit I | 1989 bis 1992 | ja | nein | nein |  |  |  |  |
| Summit II | 1992 bis 1996 | ja | nein | nein |  |  |  |  |
| Summit Wagon I | 1992 bis 1996 | nein | nein | nein |  |  |  |  |
| Talon I | 1989 bis 1994 | ja | nein | nein |  |  |  |  |
| Talon II | 1994 bis 1998 | ja | nein | nein | nein |  | ja | nein |
| Vision I | 1992 bis 1997 | ja | nein | nein | nein |  | ja | nein |
| Vista I | 1988 bis 1992 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Ebro (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| S400 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| S700 I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| S800 I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| S900 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Edsel (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Bermuda I | 1957 bis 1958 |  | nein | nein |  |  |  |  |
| Citation I | 1958 bis 1958 |  | nein | nein |  |  |  |  |
| Corsair I | 1958 bis 1959 |  | nein | nein |  |  |  |  |
| Pacer I | 1958 bis 1958 |  | nein | nein |  |  |  |  |
| Ranger I | 1957 bis 1960 |  | nein | nein |  |  |  |  |
| Roundup I | 1958 bis 1958 |  | nein | nein |  |  |  |  |
| Villager I | 1958 bis 1960 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Effa (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| M100 I | 2007 bis 2010 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Efini (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| MS-6 GE | 1991 bis 1994 | nein | nein | nein |  |  |  |  |
| MPV LV | 1991 bis 1997 | nein | nein | nein |  |  |  |  |
| MS-8 I | 1992 bis 1997 | nein | nein | nein |  |  |  |  |
| MS-9 HD | 1991 bis 1996 | nein | nein | nein |  |  |  |  |
| RX-7 FD | 1991 bis 1997 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Elcat (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Cityvan I | 1990 bis 2002 | nein | nein |  |  |  |  |  |

</details>

<details><summary>Electra Meccanica (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Solo I | 2018 bis 2023 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Elfin (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| MS8 Streamliner I | ab 2006 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Eli (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Zero I | ab 2022 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Enovate (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| ME5 I | 2021 bis 2024 | nein | nein | nein | nein | nein | nein | nein |
| ME7 I | 2019 bis 2024 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Enranger (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 737 I | ab 2015 | nein | nein | nein | nein | nein | nein | nein |
| G3 I | 2014 bis 2020 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Epicland (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| X9 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Erad (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Spacia I | 1993 bis 2005 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Esagono (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Grifo I | 2023 bis 2024 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Esemka (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Bima I | 2019 bis 2021 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Estrima (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Birò I | ab 2009 | nein | nein |  | nein | nein | nein | nein |
| Birò Fast I | 2018 bis 2023 | nein | nein |  | nein | nein | nein | nein |
| Birò Van I | 2017 bis 2025 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Eunos (8)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 100 BG | 1989 bis 1994 | nein | nein | nein |  |  |  |  |
| Cargo SS | 1990 bis 1993 | nein | nein | nein |  |  |  |  |
| Roadster NA | 1989 bis 1997 | nein | nein | nein |  |  |  |  |
| 300 I | 1988 bis 1992 | nein | nein | nein |  |  |  |  |
| 500 CA | 1992 bis 1999 | nein | nein | nein |  |  |  |  |
| 800 TA | 1993 bis 2002 | nein | nein | nein |  |  |  |  |
| Cosmo JC | 1990 bis 1995 | nein | nein | nein |  |  |  |  |
| Presso EC | 1991 bis 1998 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Everus (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| S1 I | 2011 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| VE-1 I | 2018 bis 2022 | ja | nein |  | nein | nein | nein | nein |
| EA6 I | 2019 bis 2024 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>EVO (11)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 3 I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| 4 I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| 5 I | 2020 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| 5 II | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| 6 I | 2020 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| 6 II | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| 7 I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| 7 Kairos I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Cross 4 I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| Cuatro I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Spazio I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Evum (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| aCar I | ab 2022 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Excalibur (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 35 X I | 1966 bis 1969 |  | nein | nein |  |  |  |  |
| Limited Edition 100 I | 1991 bis 1997 | nein | nein | nein | nein |  | nein | nein |
| Series I I | 1965 bis 1969 |  | nein | nein |  |  |  |  |
| Series II I | 1970 bis 1975 |  | nein | nein |  |  |  |  |
| Series III I | 1975 bis 1980 |  | nein | nein |  |  |  |  |
| Series IV I | 1980 bis 1985 | nein | nein | nein |  |  |  |  |
| Series V I | 1985 bis 1993 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Exeed (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| LX I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| Sterra ES I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Sterra ET I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| TX I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| VX I | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| Yaoguang I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Facel Vega (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Excellence I | 1958 bis 1964 |  | nein | nein |  |  |  |  |
| FV I | 1955 bis 1958 |  | nein | nein |  |  |  |  |
| Facel 6 I | 1964 bis 1964 |  | nein | nein |  |  |  |  |
| Facel II I | 1961 bis 1964 |  | nein | nein |  |  |  |  |
| Facel III I | 1963 bis 1964 |  | nein | nein |  |  |  |  |
| Facellia I | 1960 bis 1963 |  | nein | nein |  |  |  |  |
| HK 500 I | 1958 bis 1961 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Fang Cheng Bao (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Formula S I | ab 2026 | nein | nein |  | nein | nein | nein | nein |
| Tai 3 I | ab 2025 | ja | nein |  | nein | nein | nein | nein |
| Ti9 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Bao 5 I | ab 2023 | ja | nein | nein | nein | nein | nein | nein |
| Bao 8 I | ab 2024 | ja | nein | nein | nein | nein | nein | nein |
| Shark I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Faraday Future (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| FF 91 I | 2023 bis 2026 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Farizon (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| SV I | ab 2024 | ja | ja |  | nein | nein | nein | nein |
| Xingxiang V I | ab 2022 | nein | nein |  | nein | nein | nein | nein |
| Xingxiang V7E I | ab 2025 | ja | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Farus (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Cabriolet I | 1985 bis 1991 | nein | nein | nein |  |  |  |  |
| ML-929 I | 1978 bis 1984 | nein | nein | nein |  |  |  |  |
| Quadro I | 1989 bis 1991 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>FAW (35)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Bestune B30 I | 2015 bis 2020 | ja | nein | nein | nein | nein | nein | nein |
| Bestune B50 I | 2009 bis 2016 | ja | nein | nein | nein | nein | nein | nein |
| Bestune B50 II | 2016 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Bestune B70 I | 2006 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| Bestune B70 II | 2014 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Bestune B70 III | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| Bestune B70S I | 2022 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| Bestune B90 I | 2012 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Bestune E01 I | 2020 bis 2025 | nein | nein |  | nein | nein | nein | nein |
| Bestune NAT I | ab 2021 | ja | nein |  | nein | nein | nein | nein |
| Bestune Pony I | ab 2024 | nein | nein |  | nein | nein | nein | nein |
| Bestune T33 I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| Bestune T55 I | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| Bestune T77 I | ab 2018 | nein | nein | nein | nein | nein | nein | nein |
| Bestune T90 I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Bestune T99 I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| Bestune X40 I | 2016 bis 2021 | ja | nein | nein | nein | nein | nein | nein |
| Bestune X80 I | 2013 bis 2020 | ja | nein | nein | nein | nein | nein | nein |
| Bestune Yueyi 03 I | ab 2024 | nein | nein |  | nein | nein | nein | nein |
| Bestune Yueyi 08 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| FAW-GM Kuncheng I | 2011 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| Jiabao V52 I | 1999 bis 2009 | nein | nein | nein | nein | nein | nein | nein |
| Jiabao V70 I | 2009 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| Jiabao V75 I | ab 2015 | nein | nein | nein | nein | nein | nein | nein |
| Jiabao V80 I | ab 2013 | nein | nein | nein | nein | nein | nein | nein |
| Junpai A50 I | 2018 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Junpai A70 I | 2016 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| Junpai CX65 I | 2018 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Junpai D60 I | 2014 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Junpai D80 I | 2018 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Oley I | 2012 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Vita I | 2006 bis 2015 | ja | nein | nein | nein | nein | nein | nein |
| Weizhi V2 I | 2010 bis 2013 | ja | nein | nein | nein | nein | nein | nein |
| Xiali N5 I | 2009 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Xiali N7 I | 2013 bis 2019 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Ferrari (52)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 308 I | 1975 bis 1985 | ja | ja | nein |  |  |  |  |
| Testarossa I | 1984 bis 1996 | ja | teils | nein |  |  |  |  |
| 328 I | 1985 bis 1989 | ja | ja | nein |  |  |  |  |
| F40 I | 1987 bis 1992 | nein | ja | nein |  |  |  |  |
| 348 I | 1989 bis 1995 | ja | ja | nein |  |  |  |  |
| F355 I | 1994 bis 1999 | ja | ja | nein | nein |  | nein | nein |
| 456 I | 1992 bis 2003 | ja | ja | nein | nein |  | nein | nein |
| 550 I | 1996 bis 2002 | ja | ja | nein | nein |  | nein | nein |
| 360 I | 1999 bis 2005 | ja | ja | nein | nein |  | nein | nein |
| 575M I | 2002 bis 2006 | ja | nein | nein | nein |  | nein | nein |
| Enzo I | 2002 bis 2004 | nein | ja | nein | nein |  | nein | nein |
| F430 I | 2004 bis 2009 | ja | ja | nein | nein | nein | nein | nein |
| 612 Scaglietti I | 2004 bis 2011 | ja | ja | nein | nein | nein | nein | nein |
| 599 I | 2006 bis 2012 | ja | ja | nein | nein | nein | nein | nein |
| California I | 2008 bis 2017 | ja | ja | nein | nein | nein | nein | nein |
| 458 I | 2009 bis 2015 | ja | ja | nein | nein | nein | nein | nein |
| FF I | 2011 bis 2016 | ja | ja | nein | nein | nein | nein | nein |
| F12 I | 2012 bis 2017 | ja | ja | nein | nein | nein | nein | nein |
| 488 I | 2015 bis 2019 | ja | ja | nein | nein | nein | nein | nein |
| 812 I | 2017 bis 2024 | ja | ja | nein | nein | nein | nein | nein |
| Portofino I | 2017 bis 2023 | ja | ja | nein | nein | nein | nein | nein |
| F8 I | 2019 bis 2023 | ja | ja | nein | nein | nein | nein | nein |
| Roma I | ab 2019 | ja | ja | nein | nein | nein | nein | nein |
| SF90 I | ab 2019 | ja | ja | nein | nein | nein | nein | nein |
| 296 I | ab 2021 | ja | ja | nein | nein | nein | nein | nein |
| Purosangue I | ab 2022 | ja | ja | nein | nein | nein | nein | nein |
| 12Cilindri I | ab 2025 | ja | ja | nein | nein | nein | nein | nein |
| F80 I | ab 2026 | nein | teils | nein | nein | nein | nein | nein |
| Amalfi I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| 166 Inter I | 1948 bis 1950 |  | nein | nein |  |  |  |  |
| 195 Inter I | 1950 bis 1951 |  | nein | nein |  |  |  |  |
| 212 Inter I | 1951 bis 1952 |  | nein | nein |  |  |  |  |
| America I | 1950 bis 1967 |  | nein | nein |  |  |  |  |
| 250 I | 1952 bis 1964 |  | nein | nein |  |  |  |  |
| 330 I | 1963 bis 1968 |  | nein | nein |  |  |  |  |
| 275 I | 1964 bis 1968 |  | nein | nein |  |  |  |  |
| 365 I | 1966 bis 1971 |  | nein | nein |  |  |  |  |
| Dino 206/246 | 1967 bis 1974 |  | nein | nein |  |  |  |  |
| 365 GTB/4 I | 1968 bis 1973 |  | nein | nein |  |  |  |  |
| 365 GTC/4 I | 1971 bis 1972 |  | nein | nein |  |  |  |  |
| 400 I | 1972 bis 1989 | ja | nein | nein |  |  |  |  |
| 308 GT4 I | 1973 bis 1980 |  | nein | nein |  |  |  |  |
| 512 BB I | 1973 bis 1984 | nein | nein | nein |  |  |  |  |
| Mondial I | 1980 bis 1993 | ja | nein | nein |  |  |  |  |
| 288 GTO I | 1984 bis 1987 | nein | nein | nein |  |  |  |  |
| F50 I | 1995 bis 1997 | nein | nein | nein | nein |  | nein | nein |
| LaFerrari I | 2013 bis 2018 | ja | nein | nein | nein | nein | nein | nein |
| GTC4Lusso I | 2016 bis 2020 | nein | teils | nein | nein | nein | nein | nein |
| Monza SP I | 2019 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Daytona SP3 I | 2022 bis 2025 | ja | nein | nein | nein | nein | nein | nein |
| 849 Testarossa I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Luce I | ab 2026 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Fiat (115)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 126 I | 1972 bis 2000 | nein | teils | nein |  |  |  |  |
| 127 I | 1971 bis 1983 | nein | ja | nein |  |  |  |  |
| 128 I | 1969 bis 1985 | nein | ja | nein |  |  |  |  |
| 131 I | 1974 bis 1984 | nein | teils | nein |  |  |  |  |
| Panda I | 1980 bis 2003 | ja | teils | nein | ja |  | ja | nein |
| Panda II | 2003 bis 2012 | ja | teils | nein | ja | ja | ja | ja |
| Panda III | ab 2011 | ja | nein | nein | ja | ja | ja | ja |
| Grande Panda I | ab 2024 | nein | nein | nein | nein | ja | ja | nein |
| Uno I | 1983 bis 1995 | ja | ja | nein |  |  |  |  |
| Ritmo I | 1978 bis 1988 | nein | ja | nein |  |  |  |  |
| Regata I | 1983 bis 1990 | nein | teils | nein |  |  |  |  |
| Croma I | 1985 bis 1996 | nein | nein | nein |  |  |  |  |
| Croma II | 2005 bis 2011 | ja | nein | nein | nein | ja | ja | nein |
| Tipo I | 1988 bis 1995 | ja | nein | nein |  |  |  |  |
| Tipo II | ab 2015 | ja | ja | nein | nein | ja | ja | nein |
| Punto I | 1993 bis 1999 | ja | nein | nein | nein |  | ja | nein |
| Punto II | 1999 bis 2010 | ja | ja | nein | nein | ja | ja | nein |
| Grande Punto III | 2005 bis 2018 | ja | nein | nein | nein | ja | ja | nein |
| Cinquecento I | 1991 bis 1998 | nein | ja | nein | nein |  | ja | nein |
| Seicento I | 1998 bis 2010 | ja | ja | nein | nein | ja | ja | nein |
| Bravo I | 1995 bis 2001 | ja | teils | nein | ja |  | ja | nein |
| Bravo II | 2007 bis 2014 | ja | ja | nein | ja | ja | ja | nein |
| Marea I | 1996 bis 2002 | ja | teils | nein | nein |  | ja | nein |
| Multipla I | 1998 bis 2010 | ja | ja | nein | nein | ja | ja | nein |
| Stilo I | 2001 bis 2007 | ja | teils | nein | nein |  | ja | nein |
| Idea I | 2003 bis 2012 | ja | teils | nein | nein | ja | ja | nein |
| Ulysse I | 1994 bis 2002 | ja | nein | nein | nein |  | ja | nein |
| Ulysse II | 2002 bis 2010 | nein | teils | nein | nein | ja | ja | nein |
| Ulysse III | 2022 bis 2024 | nein | ja |  | nein | ja | ja | nein |
| Barchetta I | 1995 bis 2005 | ja | ja | nein | nein |  | ja | nein |
| Coupé I | 1993 bis 2000 | ja | ja | nein | nein |  | ja | nein |
| 500 I | 2007 bis 2024 | ja | ja | nein | ja | ja | ja | ja |
| 500e II | ab 2020 | ja | ja | nein | ja | ja | ja | nein |
| 500L I | 2012 bis 2022 | ja | ja | nein | nein | ja | ja | nein |
| 500X I | 2014 bis 2024 | ja | ja | nein | ja | ja | ja | nein |
| 600 II | ab 2023 | ja | ja | nein | nein | ja | ja | nein |
| Sedici I | 2006 bis 2014 | nein | ja | nein | nein | ja | ja | nein |
| Freemont I | 2011 bis 2016 | ja | ja | nein | nein | ja | ja | nein |
| Fullback I | 2016 bis 2019 | ja | ja | nein | nein | ja | ja | nein |
| 124 Spider II | 2016 bis 2019 | ja | ja | nein | nein | ja | ja | nein |
| Doblò I | 2000 bis 2010 | ja | ja | nein | nein | ja | ja | nein |
| Doblò II | 2010 bis 2022 | ja | ja | nein | nein | ja | ja | nein |
| Doblò III | ab 2022 | nein | ja | nein | nein | ja | ja | nein |
| Fiorino III | ab 2007 | ja | ja | nein | teils | ja | ja | nein |
| Scudo I | 1995 bis 2007 | ja | teils | nein | nein |  | ja | nein |
| Scudo II | 2007 bis 2016 | ja | ja | nein | nein | ja | ja | nein |
| Scudo III | ab 2022 | ja | ja | nein | nein | ja | ja | nein |
| Ducato I | 1982 bis 1994 | nein | nein | nein |  |  |  |  |
| Ducato II | 1994 bis 2006 | ja | nein | nein | nein |  | ja | nein |
| Ducato III | ab 2006 | ja | nein | nein | nein | ja | ja | nein |
| Talento I | 2016 bis 2021 | ja | ja | nein | nein | ja | ja | nein |
| Fastback I | ab 2022 | nein | nein | nein | ja | ja | ja | nein |
| Linea I | 2007 bis 2015 | ja | nein | nein | nein | ja | ja | nein |
| Albea I | 2002 bis 2012 | ja | nein | nein | nein | ja | ja | nein |
| 500e I | 2013 bis 2019 | ja | nein |  | ja | ja | ja | nein |
| 147 I | 1976 bis 1996 | nein | nein | nein |  |  |  |  |
| Oggi I | 1983 bis 1985 | nein | nein | nein |  |  |  |  |
| Panorama I | 1980 bis 1986 | nein | nein | nein |  |  |  |  |
| Duna I | 1985 bis 2000 | nein | nein | nein |  |  |  |  |
| Fiorino I | 1977 bis 1995 | nein | nein | nein |  |  |  |  |
| Fiorino II | 1988 bis 2014 | nein | nein | nein | ja | ja | ja | nein |
| Tempra I | 1990 bis 2002 | nein | nein | nein |  |  |  |  |
| Palio I | 1996 bis 2020 | ja | teils | nein | nein | ja | ja | nein |
| Siena I | 1996 bis 2016 | ja | nein | nein | nein | ja | ja | nein |
| Strada I | 1998 bis 2021 | nein | nein | nein | nein | ja | ja | nein |
| 508 Balilla | 1932 bis 1937 |  | nein | nein |  |  |  |  |
| 1500 1935 | 1935 bis 1950 |  | nein | nein |  |  |  |  |
| 500 Topolino I | 1936 bis 1955 |  | nein | nein |  |  |  |  |
| 1100 I | 1937 bis 1953 |  | nein | nein |  |  |  |  |
| 1100 103 | 1953 bis 1969 |  | nein | nein |  |  |  |  |
| 1400 I | 1950 bis 1958 |  | nein | nein |  |  |  |  |
| 8V I | 1952 bis 1954 |  | nein | nein |  |  |  |  |
| 600 I | 1955 bis 1985 | nein | nein | nein |  |  |  |  |
| 500 Nuova | 1957 bis 1975 |  | nein | nein |  |  |  |  |
| 1200 I | 1957 bis 1961 |  | nein | nein |  |  |  |  |
| 1800 I | 1959 bis 1968 |  | nein | nein |  |  |  |  |
| 1300 I | 1961 bis 1972 |  | nein | nein |  |  |  |  |
| 2300 I | 1961 bis 1968 |  | nein | nein |  |  |  |  |
| 850 I | 1964 bis 1973 |  | nein | nein |  |  |  |  |
| 124 I | 1966 bis 1974 |  | nein | nein |  |  |  |  |
| 124 Spider I | 1966 bis 1985 | nein | nein | nein |  |  |  |  |
| 124 Sport Coupé I | 1967 bis 1975 |  | nein | nein |  |  |  |  |
| 125 I | 1967 bis 1982 | nein | nein | nein |  |  |  |  |
| Dino I | 1966 bis 1972 |  | nein | nein |  |  |  |  |
| 130 I | 1969 bis 1977 |  | nein | nein |  |  |  |  |
| 132 I | 1972 bis 1981 | nein | nein | nein |  |  |  |  |
| Argenta I | 1981 bis 1985 | nein | nein | nein |  |  |  |  |
| X1/9 I | 1972 bis 1989 | nein | nein | nein |  |  |  |  |
| 133 I | 1974 bis 1982 | nein | nein | nein |  |  |  |  |
| 238 I | 1965 bis 1983 | nein | nein | nein |  |  |  |  |
| 241 I | 1965 bis 1974 |  | nein | nein |  |  |  |  |
| 242 I | 1974 bis 1987 | nein | nein | nein |  |  |  |  |
| 900T I | 1976 bis 1985 | nein | nein | nein |  |  |  |  |
| Campagnola I | 1951 bis 1987 | nein | nein | nein |  |  |  |  |
| Uno Mille | 1984 bis 2014 | nein | nein | nein | nein | ja | ja | nein |
| Uno 327 | 2010 bis 2021 | nein | nein | nein | nein | ja | ja | nein |
| Fiorino 327 | ab 2013 | nein | nein | nein | teils | ja | ja | nein |
| Palio II | 2011 bis 2018 | nein | nein | nein | nein | ja | ja | nein |
| Grand Siena II | 2012 bis 2021 | nein | nein | nein | nein | ja | ja | nein |
| Strada II | ab 2020 | nein | nein | nein | nein | ja | ja | nein |
| Mobi I | ab 2016 | nein | nein | nein | nein | ja | ja | nein |
| Argo I | ab 2017 | nein | nein | nein | nein | ja | ja | nein |
| Cronos I | ab 2018 | nein | nein | nein | nein | ja | ja | nein |
| Toro I | ab 2016 | nein | nein | nein | nein | ja | ja | nein |
| Pulse I | ab 2021 | nein | nein | nein | nein | ja | ja | nein |
| Titano I | ab 2023 | nein | nein | nein | nein | ja | ja | nein |
| 125 (Argentina) I | 1972 bis 1982 | nein | nein | nein |  |  |  |  |
| 128 (Argentina) I | 1971 bis 1990 | nein | nein | nein |  |  |  |  |
| 1500 (Argentina) I | 1963 bis 1972 |  | nein | nein |  |  |  |  |
| 600 (Argentina) I | 1960 bis 1982 | nein | nein | nein |  |  |  |  |
| Doblò (Brazil) 223 | 2001 bis 2021 | nein | nein | nein | nein | ja | ja | nein |
| Fiorino (South America) 147 | 1977 bis 1988 | nein | nein | nein |  |  |  |  |
| Fiorino (South America) 146 | 1988 bis 2014 | nein | nein | nein | nein | ja | ja | nein |
| Fiorino (South America) 327 | ab 2013 | nein | nein | nein | nein | ja | ja | nein |
| Idea (Brazil) 350 | 2005 bis 2016 | nein | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Fiberfab (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Avenger GT I | 1966 bis 1978 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Fisker (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Karma I | 2011 bis 2012 | nein | ja | nein | nein | nein | nein | teils |
| Ocean I | 2022 bis 2024 | nein | ja |  | nein | nein | nein | nein |

</details>

<details><summary>FNM (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 2000 JK | 1960 bis 1968 |  | nein | nein |  |  |  |  |
| 2150 I | 1969 bis 1974 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Foday (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Explorer I | 2002 bis 2006 | nein | nein | nein | nein |  | nein | nein |
| Lion F22 I | ab 2015 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Force (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Gurkha I | ab 2008 | nein | nein | nein | nein | nein | nein | nein |
| Traveller I | ab 1987 | nein | nein | nein | nein | nein | nein | nein |
| Trax I | ab 1988 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Ford (415)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Fiesta Mk1 | 1976 bis 1983 | ja | ja | nein |  |  |  |  |
| Fiesta Mk2 | 1983 bis 1989 | ja | teils | nein |  |  |  |  |
| Fiesta Mk3 | 1989 bis 1997 | ja | teils | nein | ja |  | ja | nein |
| Fiesta Mk4 | 1995 bis 2002 | ja | teils | nein | ja |  | ja | nein |
| Fiesta Mk5 | 2002 bis 2008 | ja | teils | nein | ja | ja | ja | ja |
| Fiesta Mk6 | 2008 bis 2019 | ja | ja | ja | ja | ja | ja | ja |
| Fiesta Mk7 | 2017 bis 2023 | ja | ja | nein | ja | ja | ja | ja |
| Ka I | 1996 bis 2008 | ja | teils | nein | ja | ja | ja | nein |
| Ka II | 2008 bis 2016 | ja | nein | nein | ja | ja | ja | teils |
| Ka+ III | 2016 bis 2021 | ja | ja | nein | nein | ja | ja | teils |
| Fusion JU | 2002 bis 2012 | ja | nein | nein | teils | ja | ja | teils |
| B-Max JK | 2012 bis 2017 | ja | ja | nein | ja | ja | ja | teils |
| Puma I | 1997 bis 2002 | ja | teils | nein | ja |  | ja | nein |
| Puma II | ab 2019 | ja | ja | nein | ja | ja | ja | teils |
| EcoSport B515 | 2013 bis 2022 | ja | ja | nein | ja | ja | ja | teils |
| Escort Mk3 | 1980 bis 1986 | ja | ja | nein |  |  |  |  |
| Escort Mk4 | 1986 bis 1990 | ja | nein | nein |  |  |  |  |
| Escort Mk5 | 1990 bis 1995 | ja | nein | nein |  |  |  |  |
| Escort Mk6 | 1995 bis 2000 | ja | teils | nein | nein |  | ja | nein |
| Orion I | 1983 bis 1993 | ja | teils | nein |  |  |  |  |
| Focus Mk1 | 1998 bis 2004 | ja | teils | nein | ja |  | ja | ja |
| Focus Mk2 | 2004 bis 2011 | ja | ja | ja | ja | ja | ja | ja |
| Focus Mk3 | 2010 bis 2018 | ja | ja | nein | ja | ja | ja | ja |
| Focus Mk4 | 2018 bis 2025 | ja | ja | nein | ja | ja | ja | ja |
| C-Max I | 2003 bis 2010 | ja | nein | nein | ja | ja | ja | teils |
| C-Max II | 2010 bis 2019 | ja | ja | nein | ja | ja | ja | teils |
| Sierra I | 1982 bis 1993 | ja | ja | nein |  |  |  |  |
| Mondeo Mk1 | 1993 bis 1996 | ja | nein | nein |  |  |  |  |
| Mondeo Mk2 | 1996 bis 2000 | ja | nein | nein | ja |  | ja | nein |
| Mondeo Mk3 | 2000 bis 2007 | ja | nein | nein | ja |  | ja | ja |
| Mondeo Mk4 | 2007 bis 2014 | ja | teils | nein | ja | ja | ja | ja |
| Mondeo Mk5 | 2014 bis 2022 | ja | ja | nein | ja | ja | ja | ja |
| Granada Mk3 | 1977 bis 1985 | ja | nein | nein |  |  |  |  |
| Scorpio I | 1985 bis 1994 | ja | nein | nein |  |  |  |  |
| Scorpio II | 1994 bis 1998 | ja | teils | nein | nein |  | ja | nein |
| Taunus TC3 | 1979 bis 1982 | ja | nein | nein |  |  |  |  |
| Capri III | 1978 bis 1986 | ja | nein | nein |  |  |  |  |
| Capri IV | ab 2024 | ja | ja |  | nein | ja | ja | teils |
| Probe I | 1989 bis 1992 | ja | nein | nein |  |  |  |  |
| Probe II | 1993 bis 1997 | ja | nein | nein | nein |  | ja | nein |
| Cougar I | 1998 bis 2002 | ja | ja | nein | nein |  | ja | nein |
| Galaxy I | 1995 bis 2006 | ja | nein | nein | nein |  | ja | nein |
| Galaxy II | 2006 bis 2015 | ja | ja | nein | nein | ja | ja | teils |
| Galaxy III | 2015 bis 2023 | ja | ja | nein | nein | ja | ja | teils |
| S-Max I | 2006 bis 2015 | ja | ja | nein | ja | ja | ja | teils |
| S-Max II | 2015 bis 2023 | ja | ja | nein | ja | ja | ja | teils |
| Kuga I | 2008 bis 2012 | ja | teils | nein | ja | ja | ja | ja |
| Kuga II | 2012 bis 2019 | ja | ja | nein | ja | ja | ja | ja |
| Kuga III | ab 2019 | ja | ja | nein | ja | ja | ja | ja |
| Edge II | 2016 bis 2020 | nein | nein | nein | ja | ja | ja | ja |
| Explorer EV | ab 2024 | ja | nein |  | ja | ja | ja | teils |
| Transit Mk2 | 1978 bis 1986 | ja | nein | nein |  |  |  |  |
| Transit Mk3 | 1986 bis 2000 | ja | nein | nein |  |  |  |  |
| Transit Mk6 | 2000 bis 2006 | ja | nein | nein | ja |  | ja | nein |
| Transit Mk7 | 2006 bis 2014 | ja | nein | nein | ja | ja | ja | ja |
| Transit Mk8 | ab 2013 | ja | ja | nein | ja | ja | ja | ja |
| Transit Connect I | 2002 bis 2013 | ja | teils | nein | ja | ja | ja | teils |
| Transit Connect II | 2013 bis 2022 | ja | ja | nein | ja | ja | ja | teils |
| Transit Connect III | ab 2022 | ja | nein | nein | ja | ja | ja | teils |
| Transit Custom I | 2012 bis 2023 | ja | ja | nein | ja | ja | ja | teils |
| Transit Custom II | ab 2023 | ja | ja | nein | ja | ja | ja | teils |
| Transit Courier I | 2014 bis 2023 | ja | ja | nein | nein | ja | ja | teils |
| Transit Courier II | ab 2023 | ja | ja | nein | nein | ja | ja | nein |
| Ranger T6 | 2011 bis 2022 | ja | ja | nein | ja | ja | ja | teils |
| Ranger P703 | ab 2022 | ja | ja | nein | ja | ja | ja | teils |
| Mustang Fox | 1979 bis 1993 | ja | nein | nein |  |  |  |  |
| Mustang SN95 | 1994 bis 2004 | ja | nein | nein | ja |  | ja | teils |
| Mustang S197 | 2005 bis 2014 | ja | ja | nein | ja | ja | ja | teils |
| Mustang S550 | 2015 bis 2023 | ja | ja | nein | ja | ja | ja | ja |
| Mustang S650 | ab 2024 | ja | nein | nein | ja | ja | ja | teils |
| Mustang Mach-E I | ab 2020 | ja | ja |  | teils | ja | ja | teils |
| F-150 VII | 1980 bis 1986 | ja | nein | nein |  |  |  |  |
| F-150 VIII | 1987 bis 1991 | ja | nein | nein |  |  |  |  |
| F-150 IX | 1992 bis 1996 | ja | nein | nein |  |  |  |  |
| F-150 X | 1997 bis 2003 | ja | nein | nein | ja |  | ja | teils |
| F-150 XI | 2004 bis 2008 | ja | nein | nein | ja | ja | ja | teils |
| F-150 XII | 2009 bis 2014 | ja | nein | nein | ja | ja | ja | teils |
| F-150 XIII | 2015 bis 2020 | ja | nein | nein | ja | ja | ja | ja |
| F-150 XIV | ab 2021 | ja | ja | nein | ja | ja | ja | teils |
| F-150 Lightning I | ab 2022 | ja | ja |  | teils | ja | ja | teils |
| F-250 Super Duty I | 1999 bis 2007 | ja | nein | nein | ja |  | ja | teils |
| F-250 Super Duty II | 2008 bis 2016 | ja | nein | nein | ja | ja | ja | teils |
| F-250 Super Duty III | 2017 bis 2022 | ja | nein | nein | ja | ja | ja | ja |
| Ranger I | 1983 bis 1992 | ja | nein | nein |  |  |  |  |
| Ranger II | 1993 bis 1997 | ja | nein | nein | ja |  | ja | nein |
| Ranger III | 1998 bis 2012 | ja | nein | nein | ja | ja | ja | teils |
| Maverick I | ab 2022 | ja | ja | nein | ja | ja | ja | teils |
| Explorer I | 1991 bis 1994 | ja | nein | nein |  |  |  |  |
| Explorer II | 1995 bis 2001 | ja | nein | nein | ja |  | ja | nein |
| Explorer III | 2002 bis 2005 | ja | teils | nein | ja |  | ja | teils |
| Explorer IV | 2006 bis 2010 | ja | nein | nein | ja | ja | ja | teils |
| Explorer V | 2011 bis 2019 | ja | nein | nein | ja | ja | ja | teils |
| Explorer VI | ab 2020 | ja | ja | nein | ja | ja | ja | teils |
| Expedition U43 | 1997 bis 2002 | ja | nein | nein | ja |  | ja | teils |
| Expedition U222 | 2003 bis 2006 | ja | nein | nein | ja |  | ja | teils |
| Expedition U324 | 2007 bis 2017 | ja | nein | nein | ja | ja | ja | teils |
| Expedition U553 | ab 2018 | ja | nein | nein | ja | ja | ja | teils |
| Excursion I | 2000 bis 2005 | ja | teils | nein | nein |  | ja | teils |
| Escape I | 2001 bis 2007 | ja | nein | nein | ja |  | ja | teils |
| Escape II | 2008 bis 2012 | ja | nein | nein | ja | ja | ja | teils |
| Escape III | 2013 bis 2019 | ja | nein | nein | ja | ja | ja | teils |
| Escape IV | ab 2020 | ja | nein | nein | teils | ja | ja | teils |
| Bronco V | 1992 bis 1996 | ja | nein | nein |  |  |  |  |
| Bronco VI | ab 2021 | ja | nein | nein | ja | ja | ja | teils |
| Bronco Sport I | ab 2021 | ja | ja | nein | ja | ja | ja | teils |
| Edge I | 2007 bis 2014 | ja | nein | nein | ja | ja | ja | teils |
| Edge II (USA) | 2015 bis 2024 | ja | nein | nein | ja | ja | ja | nein |
| Flex I | 2009 bis 2019 | ja | ja | nein | ja | ja | ja | teils |
| Taurus I | 1986 bis 1991 | ja | nein | nein |  |  |  |  |
| Taurus II | 1992 bis 1995 | ja | nein | nein |  |  |  |  |
| Taurus III | 1996 bis 1999 | ja | nein | nein | ja |  | ja | teils |
| Taurus IV | 2000 bis 2007 | ja | nein | nein | ja |  | ja | teils |
| Taurus V | 2008 bis 2009 | ja | nein | nein | ja | ja | ja | teils |
| Taurus VI | 2010 bis 2019 | ja | nein | nein | ja | ja | ja | teils |
| Fusion I | 2006 bis 2012 | ja | nein | nein | ja | ja | ja | teils |
| Fusion II | 2013 bis 2020 | ja | nein | nein | ja | ja | ja | ja |
| Crown Victoria I | 1992 bis 1997 | ja | nein | nein | ja |  | ja | nein |
| Crown Victoria II | 1998 bis 2012 | ja | nein | nein | ja | ja | ja | teils |
| Tempo I | 1984 bis 1994 | nein | teils | nein |  |  |  |  |
| Escort (USA) I | 1981 bis 1990 | nein | nein | nein |  |  |  |  |
| Escort (USA) II | 1991 bis 1996 | nein | nein | nein |  |  |  |  |
| Escort (USA) III | 1997 bis 2003 | ja | nein | nein | nein |  | ja | teils |
| Thunderbird X | 1989 bis 1997 | ja | nein | nein | nein |  | ja | nein |
| Thunderbird XI | 2002 bis 2005 | ja | nein | nein | nein |  | ja | teils |
| Windstar I | 1995 bis 1998 | ja | nein | nein | nein |  | ja | nein |
| Windstar II | 1999 bis 2003 | ja | teils | nein | nein |  | ja | teils |
| Freestar I | 2004 bis 2007 | ja | teils | nein | nein |  | ja | teils |
| E-Series IV | 1992 bis 2014 | ja | nein | nein | ja | ja | ja | nein |
| GT I | 2005 bis 2006 | ja | ja | nein | nein |  | ja | teils |
| GT II | 2017 bis 2022 | ja | ja | nein | nein | ja | ja | teils |
| Explorer Sport Trac I | 2001 bis 2005 | ja | nein | nein | nein |  | ja | nein |
| Explorer Sport Trac II | 2007 bis 2010 | ja | nein | nein | ja | ja | ja | nein |
| Taurus X I | 2008 bis 2009 | ja | ja | nein | ja | ja | ja | nein |
| Maverick II | 2001 bis 2007 | ja | teils | nein | nein |  | ja | nein |
| Five Hundred I | 2005 bis 2007 | ja | nein | nein | nein |  | ja | nein |
| Freestyle I | 2005 bis 2007 | ja | nein | nein | nein |  | ja | nein |
| Contour I | 1995 bis 2000 | ja | nein | nein | nein |  | ja | nein |
| Everest U268 | 2003 bis 2015 | ja | nein | nein | ja | ja | ja | nein |
| Everest U375 | 2015 bis 2022 | ja | nein | nein | ja | ja | ja | nein |
| Everest U704 | ab 2022 | ja | nein | nein | ja | ja | ja | nein |
| Territory (Australia) SX/SY | 2004 bis 2011 | nein | nein | nein | ja | ja | ja | nein |
| Territory (Australia) SZ | 2011 bis 2016 | nein | nein | nein | ja | ja | ja | nein |
| Territory CX743 | ab 2018 | ja | nein | nein | ja | ja | ja | nein |
| Model Y I | 1932 bis 1937 |  | nein | nein |  |  |  |  |
| Model C I | 1934 bis 1937 |  | nein | nein |  |  |  |  |
| 7W I | 1937 bis 1938 |  | nein | nein |  |  |  |  |
| 7Y I | 1938 bis 1939 |  | nein | nein |  |  |  |  |
| Köln I | 1933 bis 1936 |  | nein | nein |  |  |  |  |
| Rheinland I | 1933 bis 1936 |  | nein | nein |  |  |  |  |
| Eifel I | 1935 bis 1940 |  | nein | nein |  |  |  |  |
| Taunus G93A/G73A | 1939 bis 1952 |  | nein | nein |  |  |  |  |
| Taunus P1 (12M/15M) | 1952 bis 1962 |  | nein | nein |  |  |  |  |
| Taunus P2 (17M) | 1957 bis 1960 |  | nein | nein |  |  |  |  |
| Taunus P3 (17M) | 1960 bis 1964 |  | nein | nein |  |  |  |  |
| Taunus P4 (12M) | 1962 bis 1966 |  | nein | nein |  |  |  |  |
| Taunus P5 (17M/20M) | 1964 bis 1967 |  | nein | nein |  |  |  |  |
| Taunus P6 (12M/15M) | 1966 bis 1970 |  | nein | nein |  |  |  |  |
| Taunus P7 (17M/20M/26M) | 1967 bis 1971 |  | nein | nein |  |  |  |  |
| Taunus TC1/TC2 | 1970 bis 1979 |  | nein | nein |  |  |  |  |
| FK I | 1951 bis 1961 |  | nein | nein |  |  |  |  |
| Prefect E93A | 1938 bis 1949 |  | nein | nein |  |  |  |  |
| Prefect E493A | 1949 bis 1953 |  | nein | nein |  |  |  |  |
| Prefect 100E | 1953 bis 1959 |  | nein | nein |  |  |  |  |
| Prefect 107E | 1959 bis 1961 |  | nein | nein |  |  |  |  |
| Anglia E04A | 1939 bis 1948 |  | nein | nein |  |  |  |  |
| Anglia E494A | 1949 bis 1953 |  | nein | nein |  |  |  |  |
| Anglia 100E | 1953 bis 1959 |  | nein | nein |  |  |  |  |
| Anglia 105E | 1959 bis 1967 |  | nein | nein |  |  |  |  |
| Popular 103E | 1953 bis 1959 |  | nein | nein |  |  |  |  |
| Popular 100E | 1959 bis 1962 |  | nein | nein |  |  |  |  |
| Squire 100E | 1955 bis 1959 |  | nein | nein |  |  |  |  |
| Escort 100E | 1955 bis 1961 |  | nein | nein |  |  |  |  |
| Pilot E71A | 1947 bis 1951 |  | nein | nein |  |  |  |  |
| Consul Mk1 | 1951 bis 1956 |  | nein | nein |  |  |  |  |
| Consul Mk2 | 1956 bis 1962 |  | nein | nein |  |  |  |  |
| Consul Granada | 1972 bis 1975 |  | nein | nein |  |  |  |  |
| Zephyr Mk1 | 1951 bis 1956 |  | nein | nein |  |  |  |  |
| Zephyr Mk2 | 1956 bis 1962 |  | nein | nein |  |  |  |  |
| Zephyr Mk3 | 1962 bis 1966 |  | nein | nein |  |  |  |  |
| Zephyr Mk4 | 1966 bis 1972 |  | nein | nein |  |  |  |  |
| Corsair I | 1963 bis 1970 |  | nein | nein |  |  |  |  |
| Cortina Mk1 | 1962 bis 1966 |  | nein | nein |  |  |  |  |
| Cortina Mk2 | 1966 bis 1970 |  | nein | nein |  |  |  |  |
| Cortina Mk3 | 1970 bis 1976 |  | nein | nein |  |  |  |  |
| Cortina Mk4 | 1976 bis 1979 |  | nein | nein |  |  |  |  |
| Cortina Mk5 | 1979 bis 1982 | nein | nein | nein |  |  |  |  |
| Capri I | 1968 bis 1973 |  | nein | nein |  |  |  |  |
| Capri II | 1974 bis 1978 |  | nein | nein |  |  |  |  |
| Escort Mk1 | 1967 bis 1975 |  | nein | nein |  |  |  |  |
| Escort Mk2 | 1974 bis 1980 |  | nein | nein |  |  |  |  |
| Granada Mk1 | 1972 bis 1977 |  | nein | nein |  |  |  |  |
| RS200 I | 1984 bis 1986 | nein | nein | nein |  |  |  |  |
| Transit Mk1 | 1965 bis 1977 |  | nein | nein |  |  |  |  |
| Taunus Transit I | 1953 bis 1965 |  | nein | nein |  |  |  |  |
| Transit City I | ab 2026 | nein | nein |  | nein | ja | ja | nein |
| P100 I | 1982 bis 1987 | nein | nein | nein |  |  |  |  |
| P100 II | 1988 bis 1995 | nein | nein | nein |  |  |  |  |
| Maverick R20 | 1993 bis 1999 | ja | nein | nein |  |  |  |  |
| Vedette I | 1948 bis 1954 |  | nein | nein |  |  |  |  |
| Vendôme I | 1953 bis 1954 |  | nein | nein |  |  |  |  |
| Comète I | 1951 bis 1954 |  | nein | nein |  |  |  |  |
| E83W I | 1938 bis 1957 |  | nein | nein |  |  |  |  |
| Thames 300E I | 1954 bis 1961 |  | nein | nein |  |  |  |  |
| Thames 400E I | 1957 bis 1965 |  | nein | nein |  |  |  |  |
| A-Series I | 1973 bis 1983 | nein | nein | nein |  |  |  |  |
| Falcon XK | 1960 bis 1962 |  | nein | nein |  |  |  |  |
| Falcon XL | 1962 bis 1964 |  | nein | nein |  |  |  |  |
| Falcon XM | 1964 bis 1965 |  | nein | nein |  |  |  |  |
| Falcon XP | 1965 bis 1966 |  | nein | nein |  |  |  |  |
| Falcon XR | 1966 bis 1968 |  | nein | nein |  |  |  |  |
| Falcon XT | 1968 bis 1969 |  | nein | nein |  |  |  |  |
| Falcon XW | 1969 bis 1970 |  | nein | nein |  |  |  |  |
| Falcon XY | 1970 bis 1972 |  | nein | nein |  |  |  |  |
| Falcon XA | 1972 bis 1973 |  | nein | nein |  |  |  |  |
| Falcon XB | 1973 bis 1976 |  | nein | nein |  |  |  |  |
| Falcon XC | 1976 bis 1979 |  | nein | nein |  |  |  |  |
| Falcon Ute XF | 1984 bis 1993 | ja | nein | nein |  |  |  |  |
| Falcon Ute AU | 1999 bis 2002 | ja | nein | nein |  |  |  |  |
| Falcon Ute BA/BF | 2002 bis 2008 | ja | nein | nein | nein | ja | ja | nein |
| Falcon Ute FG/FG X | 2008 bis 2016 | ja | nein | nein | nein | ja | ja | nein |
| Courier Mazda I | 1972 bis 1976 |  | nein | nein |  |  |  |  |
| Courier Mazda II | 1977 bis 1985 | ja | nein | nein |  |  |  |  |
| Courier Mazda III | 1985 bis 1998 | ja | nein | nein |  |  |  |  |
| Raider I | 1991 bis 1997 | nein | nein | nein |  |  |  |  |
| Econovan II | 1977 bis 1983 | ja | nein | nein |  |  |  |  |
| Econovan III | 1983 bis 1999 | ja | nein | nein |  |  |  |  |
| Econovan IV | 1999 bis 2020 | ja | nein | nein | nein | ja | ja | nein |
| Freda SG | 1995 bis 2005 | nein | nein | nein |  |  |  |  |
| i-Max CR | 2007 bis 2011 | nein | nein | nein | nein | ja | ja | nein |
| Pronto DA52 | 1999 bis 2007 | nein | nein | nein | nein |  | ja | nein |
| Telstar V | 1997 bis 1999 | ja | nein | nein |  |  |  |  |
| Figo I | 2010 bis 2015 | nein | nein | nein | nein | ja | ja | nein |
| Figo II | 2015 bis 2021 | nein | nein | nein | nein | ja | ja | nein |
| GPW I | 1941 bis 1945 |  | nein | nein |  |  |  |  |
| V8 Model B/18/40 | 1932 bis 1934 |  | nein | nein |  |  |  |  |
| V8 Model 48/68 | 1935 bis 1936 |  | nein | nein |  |  |  |  |
| V8 1937 | 1937 bis 1940 |  | nein | nein |  |  |  |  |
| V8 1941 | 1941 bis 1948 |  | nein | nein |  |  |  |  |
| GPA I | 1942 bis 1943 |  | nein | nein |  |  |  |  |
| Custom I | 1949 bis 1951 |  | nein | nein |  |  |  |  |
| Custom II | 1957 bis 1959 |  | nein | nein |  |  |  |  |
| Custom III | 1964 bis 1981 | nein | nein | nein |  |  |  |  |
| Customline I | 1952 bis 1954 |  | nein | nein |  |  |  |  |
| Customline II | 1955 bis 1956 |  | nein | nein |  |  |  |  |
| Mainline I | 1952 bis 1956 |  | nein | nein |  |  |  |  |
| Crestline I | 1952 bis 1954 |  | nein | nein |  |  |  |  |
| Fairlane (USA) I | 1955 bis 1956 |  | nein | nein |  |  |  |  |
| Fairlane (USA) II | 1957 bis 1959 |  | nein | nein |  |  |  |  |
| Fairlane (USA) III | 1960 bis 1961 |  | nein | nein |  |  |  |  |
| Fairlane (USA) IV | 1962 bis 1965 |  | nein | nein |  |  |  |  |
| Fairlane (USA) V | 1966 bis 1967 |  | nein | nein |  |  |  |  |
| Fairlane (USA) VI | 1968 bis 1969 |  | nein | nein |  |  |  |  |
| Fairlane (USA) VII | 1970 bis 1970 |  | nein | nein |  |  |  |  |
| Galaxie I | 1959 bis 1959 |  | nein | nein |  |  |  |  |
| Galaxie II | 1960 bis 1964 |  | nein | nein |  |  |  |  |
| Galaxie III | 1965 bis 1968 |  | nein | nein |  |  |  |  |
| Galaxie IV | 1969 bis 1974 |  | nein | nein |  |  |  |  |
| LTD I | 1965 bis 1968 |  | nein | nein |  |  |  |  |
| LTD II | 1969 bis 1978 |  | nein | nein |  |  |  |  |
| LTD III | 1979 bis 1982 | nein | nein | nein |  |  |  |  |
| LTD IV | 1983 bis 1986 | nein | nein | nein |  |  |  |  |
| LTD II I | 1977 bis 1979 |  | nein | nein |  |  |  |  |
| LTD Crown Victoria I | 1980 bis 1991 | nein | nein | nein |  |  |  |  |
| Country Sedan I | 1952 bis 1974 |  | nein | nein |  |  |  |  |
| Country Squire I | 1950 bis 1951 |  | nein | nein |  |  |  |  |
| Country Squire II | 1952 bis 1954 |  | nein | nein |  |  |  |  |
| Country Squire III | 1955 bis 1956 |  | nein | nein |  |  |  |  |
| Country Squire IV | 1957 bis 1959 |  | nein | nein |  |  |  |  |
| Country Squire V | 1960 bis 1964 |  | nein | nein |  |  |  |  |
| Country Squire VI | 1965 bis 1968 |  | nein | nein |  |  |  |  |
| Country Squire VII | 1969 bis 1978 |  | nein | nein |  |  |  |  |
| Country Squire VIII | 1979 bis 1991 | nein | nein | nein |  |  |  |  |
| Del Rio I | 1957 bis 1958 |  | nein | nein |  |  |  |  |
| Parklane I | 1956 bis 1956 |  | nein | nein |  |  |  |  |
| Courier (van) I | 1952 bis 1960 |  | nein | nein |  |  |  |  |
| Courier (USA) I | 1972 bis 1982 | nein | nein | nein |  |  |  |  |
| Falcon (USA) I | 1960 bis 1963 |  | nein | nein |  |  |  |  |
| Falcon (USA) II | 1964 bis 1965 |  | nein | nein |  |  |  |  |
| Falcon (USA) III | 1966 bis 1970 |  | nein | nein |  |  |  |  |
| Ranchero I | 1957 bis 1959 |  | nein | nein |  |  |  |  |
| Ranchero II | 1960 bis 1965 |  | nein | nein |  |  |  |  |
| Ranchero III | 1966 bis 1967 |  | nein | nein |  |  |  |  |
| Ranchero IV | 1968 bis 1969 |  | nein | nein |  |  |  |  |
| Ranchero V | 1970 bis 1971 |  | nein | nein |  |  |  |  |
| Ranchero VI | 1972 bis 1976 |  | nein | nein |  |  |  |  |
| Ranchero VII | 1977 bis 1979 |  | nein | nein |  |  |  |  |
| Torino I | 1968 bis 1969 |  | nein | nein |  |  |  |  |
| Torino II | 1970 bis 1971 |  | nein | nein |  |  |  |  |
| Torino III | 1972 bis 1976 |  | nein | nein |  |  |  |  |
| Elite I | 1974 bis 1976 |  | nein | nein |  |  |  |  |
| GT40 I | 1964 bis 1969 |  | nein | nein |  |  |  |  |
| Mustang I | 1965 bis 1973 |  | nein | nein |  |  |  |  |
| Mustang II | 1974 bis 1978 |  | nein | nein |  |  |  |  |
| Thunderbird I | 1955 bis 1957 |  | nein | nein |  |  |  |  |
| Thunderbird II | 1958 bis 1960 |  | nein | nein |  |  |  |  |
| Thunderbird III | 1961 bis 1963 |  | nein | nein |  |  |  |  |
| Thunderbird IV | 1964 bis 1966 |  | nein | nein |  |  |  |  |
| Thunderbird V | 1967 bis 1971 |  | nein | nein |  |  |  |  |
| Thunderbird VI | 1972 bis 1976 |  | nein | nein |  |  |  |  |
| Thunderbird VII | 1977 bis 1979 |  | nein | nein |  |  |  |  |
| Thunderbird VIII | 1980 bis 1982 | ja | nein | nein |  |  |  |  |
| Thunderbird IX | 1983 bis 1988 | ja | nein | nein |  |  |  |  |
| Maverick (USA) 1970 | 1970 bis 1977 |  | nein | nein |  |  |  |  |
| Pinto I | 1971 bis 1980 |  | nein | nein |  |  |  |  |
| Granada (USA) I | 1975 bis 1980 |  | nein | nein |  |  |  |  |
| Granada (USA) II | 1981 bis 1982 | nein | nein | nein |  |  |  |  |
| Fairmont (USA) I | 1978 bis 1983 | nein | nein | nein |  |  |  |  |
| Durango I | 1979 bis 1982 | nein | nein | nein |  |  |  |  |
| EXP I | 1982 bis 1985 | nein | nein | nein |  |  |  |  |
| EXP II | 1985 bis 1988 | nein | nein | nein |  |  |  |  |
| Focus (USA) I | 2000 bis 2007 | nein | nein | nein | nein |  | ja | nein |
| Focus (USA) II | 2008 bis 2011 | nein | nein | nein | nein | ja | ja | nein |
| Bronco I | 1966 bis 1977 |  | nein | nein |  |  |  |  |
| Bronco II | 1978 bis 1979 |  | nein | nein |  |  |  |  |
| Bronco III | 1980 bis 1986 | ja | nein | nein |  |  |  |  |
| Bronco IV | 1987 bis 1991 | ja | nein | nein |  |  |  |  |
| Bronco II I | 1984 bis 1990 | nein | nein | nein |  |  |  |  |
| Aerostar I | 1986 bis 1997 | ja | nein | nein | nein |  | ja | nein |
| F-100 I | 1948 bis 1952 |  | nein | nein |  |  |  |  |
| F-100 II | 1953 bis 1956 |  | nein | nein |  |  |  |  |
| F-100 III | 1957 bis 1960 |  | nein | nein |  |  |  |  |
| F-100 IV | 1961 bis 1966 |  | nein | nein |  |  |  |  |
| F-100 V | 1967 bis 1972 |  | nein | nein |  |  |  |  |
| F-100 VI | 1973 bis 1979 |  | nein | nein |  |  |  |  |
| F-250 VII | 1980 bis 1986 | ja | nein | nein |  |  |  |  |
| F-250 VIII | 1987 bis 1991 | ja | nein | nein |  |  |  |  |
| F-250 IX | 1992 bis 1997 | ja | nein | nein | nein |  | ja | nein |
| F-250 X | 1997 bis 1999 | ja | nein | nein | nein |  | ja | nein |
| E-Series I | 1961 bis 1967 |  | nein | nein |  |  |  |  |
| E-Series II | 1968 bis 1974 |  | nein | nein |  |  |  |  |
| E-Series III | 1975 bis 1991 | ja | nein | nein |  |  |  |  |
| Ranger (USA) T6 | 2019 bis 2023 | nein | nein | nein | nein | ja | ja | nein |
| Ranger (USA) P703 | ab 2024 | nein | nein | nein | nein | ja | ja | nein |
| Expedition U717 | ab 2025 | ja | nein | nein | ja | ja | ja | nein |
| F-250 Super Duty IV | ab 2023 | ja | nein | nein | ja | ja | ja | nein |
| Versailles (France) I | 1954 bis 1957 |  | nein | nein |  |  |  |  |
| Landau (Australia) I | 1973 bis 1976 |  | nein | nein |  |  |  |  |
| Fairlane (Argentina) I | 1969 bis 1982 | nein | nein | nein |  |  |  |  |
| Prefect (Australia) A53A/A493A | 1946 bis 1953 |  | nein | nein |  |  |  |  |
| Anglia (Australia) A54A/A494A | 1946 bis 1953 |  | nein | nein |  |  |  |  |
| Maverick (Australia) Y60 | 1988 bis 1994 | nein | nein | nein |  |  |  |  |
| Escort (China) I | 2015 bis 2023 | nein | nein | nein | nein | ja | ja | nein |
| Taurus (China) I | 2015 bis 2022 | nein | nein | nein | nein | ja | ja | nein |
| Mondeo (China) V | ab 2022 | nein | nein | nein | nein | ja | ja | nein |
| Mondeo Sport (China) I | ab 2021 | nein | nein | nein | nein | ja | ja | nein |
| Equator (China) I | ab 2021 | nein | nein | nein | nein | ja | ja | nein |
| Edge L (China) III | ab 2023 | nein | nein | nein | nein | ja | ja | nein |
| Bronco New Energy (China) I | ab 2025 | nein | nein | nein | nein | ja | ja | nein |
| Focus Classic (China) I | 2011 bis 2014 | nein | nein | nein | nein | ja | ja | nein |
| Focus (Argentina) II | 2008 bis 2016 | nein | nein | nein | nein | ja | ja | nein |
| Escort (Argentina) VI | 1996 bis 2004 | nein | nein | nein |  |  |  |  |
| Escort (Brazil) IV | 1987 bis 1996 | nein | nein | nein |  |  |  |  |
| Galaxy (Argentina) I | 1991 bis 1996 | nein | nein | nein |  |  |  |  |
| Fiesta (Mexico) V | 2002 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| Fiesta (Brazil) IV | 1996 bis 2006 | nein | nein | nein |  |  |  |  |
| Transit (China) VE83 | 1997 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| Transit (China) V348 | ab 2008 | nein | nein | nein | nein | ja | ja | nein |
| Transit Custom (China) I | ab 2016 | nein | nein | nein | nein | ja | ja | nein |
| Bantam I | 1983 bis 2011 | nein | nein | nein |  |  |  |  |
| Belina I | 1970 bis 1991 | nein | nein | nein |  |  |  |  |
| Capri SA | 1989 bis 1994 | ja | nein | nein |  |  |  |  |
| Corcel I | 1968 bis 1977 |  | nein | nein |  |  |  |  |
| Corcel II | 1977 bis 1986 | nein | nein | nein |  |  |  |  |
| Corsair UA | 1989 bis 1992 | nein | nein | nein |  |  |  |  |
| Del Rey I | 1981 bis 1991 | nein | nein | nein |  |  |  |  |
| EcoSport I | 2003 bis 2012 | ja | nein | nein | ja | ja | ja | nein |
| F-1000 I | 1979 bis 1998 | nein | nein | nein |  |  |  |  |
| Falcon XD | 1979 bis 1982 | ja | nein | nein |  |  |  |  |
| Falcon XE | 1982 bis 1984 | ja | nein | nein |  |  |  |  |
| Falcon XF | 1984 bis 1988 | ja | nein | nein |  |  |  |  |
| Falcon EA | 1988 bis 1991 | ja | nein | nein |  |  |  |  |
| Falcon EB | 1991 bis 1993 | ja | nein | nein |  |  |  |  |
| Falcon ED | 1993 bis 1994 | ja | nein | nein |  |  |  |  |
| Falcon EF | 1994 bis 1996 | ja | nein | nein |  |  |  |  |
| Falcon EL | 1996 bis 1998 | ja | nein | nein |  |  |  |  |
| Falcon AU | 1998 bis 2002 | ja | nein | nein |  |  |  |  |
| Falcon BA | 2002 bis 2005 | ja | nein | nein |  |  |  |  |
| Falcon BF | 2005 bis 2010 | ja | nein | nein | nein | ja | ja | nein |
| Falcon FG | 2008 bis 2014 | ja | nein | nein | nein | ja | ja | nein |
| Falcon FG X | 2014 bis 2016 | ja | nein | nein | nein | ja | ja | nein |
| Falcon Ute XG | 1993 bis 1996 | ja | nein | nein |  |  |  |  |
| Falcon Ute XH | 1996 bis 1999 | ja | nein | nein |  |  |  |  |
| Festiva I | 1986 bis 1990 | ja | nein | nein |  |  |  |  |
| Festiva II | 1993 bis 2000 | ja | nein | nein |  |  |  |  |
| Ikon I | 1999 bis 2011 | nein | nein | nein | nein | ja | ja | nein |
| Ixion CP | 1999 bis 2004 | nein | nein | nein |  |  |  |  |
| Laser KA | 1981 bis 1985 | ja | nein | nein |  |  |  |  |
| Laser KC | 1985 bis 1990 | ja | nein | nein |  |  |  |  |
| Laser KF | 1989 bis 1994 | ja | nein | nein |  |  |  |  |
| Laser KJ | 1994 bis 1999 | ja | nein | nein |  |  |  |  |
| Laser KN | 1999 bis 2005 | ja | nein | nein | nein |  | ja | nein |
| Pampa I | 1982 bis 1997 | nein | nein | nein |  |  |  |  |
| Royale I | 1992 bis 1996 | nein | nein | nein |  |  |  |  |
| Telstar AR | 1982 bis 1987 | ja | nein | nein |  |  |  |  |
| Telstar AT | 1987 bis 1991 | ja | nein | nein |  |  |  |  |
| Telstar AX | 1991 bis 1997 | ja | nein | nein |  |  |  |  |
| Territory CX743MCA | ab 2022 | ja | nein | nein | ja | ja | ja | nein |
| Verona I | 1989 bis 1992 | nein | nein | nein |  |  |  |  |
| Verona II | 1993 bis 1996 | nein | nein | nein |  |  |  |  |
| Versailles I | 1991 bis 1996 | nein | nein | nein |  |  |  |  |
| Cortina (Australia) TC-TF | 1970 bis 1983 | nein | nein | nein |  |  |  |  |
| Courier (Brazil) I | 1996 bis 2013 | nein | nein | nein | nein | ja | ja | nein |
| F-100 (Argentina) I | 1964 bis 2011 | nein | nein | nein | nein | ja | ja | nein |
| Fairlane (Australia) I | 1959 bis 2007 | ja | nein | nein | nein |  | ja | nein |
| Falcon (Argentina) I | 1962 bis 1991 | nein | nein | nein |  |  |  |  |
| Fiesta (Brazil) V | 2002 bis 2014 | nein | nein | nein | nein | ja | ja | nein |
| Galaxie (Brazil) I | 1967 bis 1983 | nein | nein | nein |  |  |  |  |
| Ka (South America) II | 2008 bis 2013 | nein | nein | nein | nein | ja | ja | nein |
| Ka (South America) III | 2014 bis 2021 | nein | nein | nein | nein | ja | ja | nein |
| Landau (Brazil) I | 1971 bis 1983 | nein | nein | nein |  |  |  |  |
| Maverick (Brazil) I | 1973 bis 1979 |  | nein | nein |  |  |  |  |
| Ranger PE/PG International | 1998 bis 2006 | ja | nein | nein | ja |  | ja | nein |
| Ranger PJ/PK International | 2006 bis 2011 | ja | nein | nein | ja | ja | ja | nein |
| Taunus (Argentina) TC | 1974 bis 1984 | nein | nein | nein |  |  |  |  |
| Taunus (Turkey) TC | 1984 bis 1994 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Foton (14)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Grand General G9 I | 2021 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Gratour V3 I | ab 2014 | nein | nein | nein | nein | nein | nein | nein |
| Midi I | 2008 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| MP-X I | ab 2007 | nein | nein | nein | nein | nein | nein | nein |
| Saga I | 2003 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Sauvana I | 2014 bis 2021 | ja | nein | nein | nein | nein | nein | nein |
| Smart Smurf E7 I | ab 2022 | nein | nein |  | nein | nein | nein | nein |
| Toano I | ab 2015 | nein | nein | nein | nein | nein | nein | nein |
| Toano Grand-V I | ab 2024 | nein | nein |  | nein | nein | nein | nein |
| Tunland I | ab 2011 | ja | nein | nein | nein | nein | nein | nein |
| Tunland Yutu I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| View I | 2007 bis 2014 | ja | nein | nein | nein | nein | nein | nein |
| View II | ab 2014 | ja | nein | nein | nein | nein | nein | nein |
| View i-series I | ab 2024 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Foxtron (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Bria I | ab 2025 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>FPV (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| F6X I | 2008 bis 2009 | nein | nein | nein | nein | nein | nein | nein |
| F6 I | 2004 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| GT I | 2004 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| Pursuit I | 2003 bis 2014 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Framo (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| V 901 I | 1951 bis 1954 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Freight Rover (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 200 / 300 I | 1984 bis 1989 | nein | nein | nein |  |  |  |  |
| Sherpa K2 | 1982 bis 1984 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Freightliner (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Sprinter (USA) T1N | 2001 bis 2006 | nein | nein | nein | nein |  | nein | nein |
| Sprinter (USA) W906 | 2007 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| Sprinter (USA) W907 | 2019 bis 2021 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Frisian Motors (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Electric UTV I | 2011 bis 2019 | nein | nein |  | nein | nein | nein | nein |
| FM-50 I | ab 2015 | nein | nein |  | nein | nein | nein | nein |
| FM-90 I | ab 2021 | nein | nein |  | nein | nein | nein | nein |
| Leffert I | ab 2016 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Frontenac (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Frontenac I | 1960 bis 1960 |  | nein | nein |  |  |  |  |

</details>

<details><summary>FSM (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 126p I | 1973 bis 2000 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>FSO (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Lanos I | 2004 bis 2008 | nein | nein | nein | nein | nein | nein | nein |
| Polonez I | 1978 bis 2002 | nein | nein | nein | nein |  | nein | nein |
| Syrena I | 1957 bis 1983 | nein | nein | nein |  |  |  |  |
| Warszawa I | 1951 bis 1973 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Fuldamobil (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| N to S-7 I | 1951 bis 1969 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Fuso (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Canter Van E26 | ab 2014 | nein | nein | nein | nein | nein | nein | nein |
| Rosa B10 | 1960 bis 1973 |  | nein | nein |  |  |  |  |
| Rosa B200 | 1973 bis 1986 | nein | nein | nein |  |  |  |  |
| Rosa BE4 | 1986 bis 1997 | nein | nein | nein |  |  |  |  |
| Rosa BE6/BE7 | ab 1997 | ja | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>GAC (47)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Aion V II | ab 2024 | ja | nein |  | ja | nein | nein | nein |
| Aion i60 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Aion LX I | 2019 bis 2026 | ja | nein |  | nein | nein | nein | nein |
| Aion N60 I | ab 2026 | nein | nein |  | nein | nein | nein | nein |
| Aion RT I | ab 2024 | nein | nein |  | nein | nein | nein | nein |
| Aion S I | ab 2021 | ja | nein |  | nein | nein | nein | nein |
| Aion S II | 2023 bis 2026 | ja | nein |  | nein | nein | nein | nein |
| Aion UT I | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| Aion V I | 2020 bis 2024 | ja | nein |  | teils | nein | nein | nein |
| Aion Y I | ab 2021 | ja | nein |  | nein | nein | nein | nein |
| E8 I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Emkoo I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| Empow I | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| GA3S I | 2013 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| GA4 I | 2018 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| GA5 I | 2010 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| GA6 I | 2014 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| GA6 II | 2019 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| GA8 I | 2016 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| GA8 II | 2020 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| GE3 I | 2017 bis 2020 | ja | nein |  | nein | nein | nein | nein |
| GS3 I | 2017 bis 2022 | ja | nein | nein | nein | nein | nein | nein |
| GS3 II | ab 2023 | ja | nein | nein | nein | nein | nein | nein |
| GS4 I | 2015 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| GS4 II | 2019 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| GS4 III | 2021 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| GS4 IV | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| GS4 V | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| GS5 I | 2011 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| GS5 II | 2018 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| GS7 I | 2017 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| GS8 I | 2016 bis 2022 | ja | nein | nein | nein | nein | nein | nein |
| GS8 II | ab 2021 | ja | nein | nein | nein | nein | nein | nein |
| Hycan A06 I | ab 2022 | nein | nein |  | nein | nein | nein | nein |
| Hycan V09 I | 2023 bis 2025 | nein | nein |  | nein | nein | nein | nein |
| Hyptec A800 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Hyptec GT I | ab 2023 | nein | nein |  | nein | nein | nein | nein |
| Hyptec GT II | ab 2026 | nein | nein |  | nein | nein | nein | nein |
| Hyptec HL I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Hyptec HT I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Hyptec SSR I | ab 2023 | nein | nein |  | nein | nein | nein | nein |
| M6 I | ab 2018 | nein | nein | nein | nein | nein | nein | nein |
| M8 I | 2017 bis 2025 | ja | nein | nein | nein | nein | nein | nein |
| M8 II | ab 2022 | ja | nein | nein | nein | nein | nein | nein |
| Xiangwang S7 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Xiangwang S9 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Yue 7 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Garia (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Monaco I | 2015 bis 2018 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Geely (60)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Emgrand EC7 | 2009 bis 2016 | ja | ja | nein | nein | nein | nein | teils |
| EX5 I | ab 2024 | ja | ja |  | nein | nein | nein | teils |
| Starray EM-i I | ab 2026 | ja | ja | nein | nein | nein | nein | nein |
| E2 I | ab 2026 | ja | ja |  | nein | nein | nein | nein |
| Monjaro EM-i I | ab 2026 | nein | ja | nein | nein | nein | nein | nein |
| Binrui I | 2018 bis 2026 | nein | nein | nein | nein | nein | nein | nein |
| Binyue I | ab 2018 | nein | nein | nein | nein | nein | nein | nein |
| Borui I | 2015 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Borui GE I | 2018 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Boyue I | 2016 bis 2024 | nein | nein | nein | nein | nein | nein | nein |
| Boyue II | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| Boyue III | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| Boyue V | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Boyue VI | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| CD I | 2009 bis 2011 | nein | nein | nein | nein | nein | nein | nein |
| CK I | 2005 bis 2016 | ja | nein | nein | nein | nein | nein | nein |
| Emgrand II | 2014 bis 2018 | ja | nein | nein | nein | nein | nein | nein |
| Emgrand III | 2018 bis 2021 | ja | nein | nein | nein | nein | nein | nein |
| Emgrand IV | ab 2021 | ja | nein | nein | nein | nein | nein | nein |
| Emgrand V | ab 2025 | ja | nein | nein | nein | nein | nein | nein |
| Emgrand EC8 I | 2010 bis 2014 | ja | nein | nein | nein | nein | nein | nein |
| Emgrand L I | 2016 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| Emgrand L II | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| Emgrand S I | 2016 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Emgrand S II | 2021 bis 2024 | nein | nein | nein | nein | nein | nein | nein |
| Englon SC5-RV I | 2011 bis 2015 | ja | nein | nein | nein | nein | nein | nein |
| Galaxy A7 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Galaxy Cruiser 700 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Galaxy E8 I | ab 2024 | nein | nein |  | nein | nein | nein | nein |
| Galaxy L6 I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Galaxy L7 I | 2023 bis 2026 | ja | nein | nein | nein | nein | nein | nein |
| Galaxy M7 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Galaxy M9 I | ab 2025 | ja | nein | nein | nein | nein | nein | nein |
| Galaxy Starshine 6 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Galaxy Starshine 7 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Galaxy Starshine 8 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Galaxy TT I | ab 2026 | nein | nein |  | nein | nein | nein | nein |
| Geometry A I | ab 2019 | nein | nein |  | nein | nein | nein | nein |
| Geometry C I | ab 2020 | nein | nein |  | nein | nein | nein | nein |
| Geometry E I | ab 2022 | nein | nein |  | nein | nein | nein | nein |
| GX9 I | 2014 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Haoyue I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| Haoyue II | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| HQ I | 1998 bis 2006 | nein | nein | nein | nein |  | nein | nein |
| Icon I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| Jiaji I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| LC I | 2008 bis 2016 | ja | nein | nein | nein | nein | nein | nein |
| MK I | 2006 bis 2020 | ja | nein | nein | nein | nein | nein | nein |
| Panda Mini EV I | ab 2022 | nein | nein |  | nein | nein | nein | nein |
| Xingrui I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| Xingyue L I | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| Xingyue S I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| Yuanjing I | 2009 bis 2015 | ja | nein | nein | nein | nein | nein | nein |
| Yuanjing II | 2013 bis 2017 | ja | nein | nein | nein | nein | nein | nein |
| Yuanjing S1 I | 2017 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Yuanjing X1 I | 2017 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Yuanjing X3 I | ab 2017 | ja | nein | nein | nein | nein | nein | nein |
| Yuanjing X6 I | 2012 bis 2016 | ja | nein | nein | nein | nein | nein | nein |
| Yuanjing X6 II | 2016 bis 2024 | ja | nein | nein | nein | nein | nein | nein |
| Yuanjing X6 III | ab 2024 | ja | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>GEM (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| e2 I | ab 1998 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Genesis (8)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| G70 IK | ab 2017 | ja | ja | nein | ja | ja | ja | teils |
| G80 DH | 2016 bis 2020 | ja | nein | nein | ja | ja | ja | teils |
| G80 RG3 | ab 2020 | ja | nein | nein | ja | ja | ja | teils |
| G90 HI | 2016 bis 2021 | ja | nein | nein | nein | ja | ja | teils |
| G90 RS4 | ab 2021 | ja | nein | nein | nein | ja | ja | teils |
| GV60 JW1 | ab 2021 | ja | ja |  | teils | ja | ja | teils |
| GV70 JK1 | ab 2020 | ja | ja | nein | nein | ja | ja | teils |
| GV80 JX1 | ab 2020 | ja | teils | nein | ja | ja | ja | teils |

</details>

<details><summary>Geo (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Metro I | 1989 bis 1994 | nein | nein | nein |  |  |  |  |
| Metro II | 1994 bis 1997 | nein | nein | nein | nein |  | nein | nein |
| Prizm I | 1989 bis 1992 | nein | nein | nein |  |  |  |  |
| Prizm II | 1992 bis 1997 | nein | nein | nein | nein |  | nein | nein |
| Spectrum I | 1989 bis 1989 | nein | nein | nein |  |  |  |  |
| Storm I | 1989 bis 1993 | nein | nein | nein |  |  |  |  |
| Tracker I | 1989 bis 1997 | nein | nein | nein | nein |  | nein | nein |

</details>

<details><summary>Ginetta (8)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| G15 I | 1968 bis 1974 |  | nein | nein |  |  |  |  |
| G21 I | 1973 bis 1978 |  | nein | nein |  |  |  |  |
| G26 I | 1984 bis 1992 | nein | nein | nein |  |  |  |  |
| G32 I | 1989 bis 1992 | nein | nein | nein |  |  |  |  |
| G4 I | 1959 bis 1969 |  | nein | nein |  |  |  |  |
| G4 II | 1981 bis 1989 | nein | nein | nein |  |  |  |  |
| G40 I | ab 2008 | nein | nein | nein | nein | nein | nein | nein |
| G60 I | 2012 bis 2015 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Giocattolo (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Group B I | 1986 bis 1989 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Glas (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 1004 / 1204 / 1304 I | 1962 bis 1968 |  | nein | nein |  |  |  |  |
| 1700 I | 1964 bis 1967 |  | nein | nein |  |  |  |  |
| GT I | 1964 bis 1968 |  | nein | nein |  |  |  |  |
| Goggomobil I | 1955 bis 1969 |  | nein | nein |  |  |  |  |
| Isar I | 1958 bis 1965 |  | nein | nein |  |  |  |  |
| V8 I | 1966 bis 1968 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Glickenhaus (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| SCG 003 I | ab 2014 | nein | nein | nein | nein | nein | nein | nein |
| SCG 004 I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>GLM (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| ZZ EV | 2014 bis 2021 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>GMC (37)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Sierra GMT400 | 1988 bis 1998 | ja | nein | nein | ja |  | ja | nein |
| Sierra GMT800 | 1999 bis 2006 | ja | nein | nein | ja |  | ja | teils |
| Sierra GMT900 | 2007 bis 2013 | ja | nein | nein | ja | ja | ja | teils |
| Sierra K2XX | 2014 bis 2018 | ja | nein | nein | ja | ja | ja | teils |
| Sierra T1XX | ab 2019 | ja | teils | nein | ja | ja | ja | teils |
| Yukon GMT400 | 1992 bis 1999 | ja | nein | nein | ja |  | ja | nein |
| Yukon GMT800 | 2000 bis 2006 | ja | nein | nein | ja |  | ja | teils |
| Yukon GMT900 | 2007 bis 2014 | ja | nein | nein | ja | ja | ja | teils |
| Yukon K2XX | 2015 bis 2020 | ja | nein | nein | ja | ja | ja | teils |
| Yukon T1XX | ab 2021 | ja | nein | nein | ja | ja | ja | teils |
| Jimmy II | 1995 bis 2005 | ja | nein | nein | nein |  | ja | teils |
| Envoy II | 2002 bis 2009 | ja | teils | nein | nein | ja | ja | teils |
| Acadia I | 2007 bis 2016 | ja | nein | nein | ja | ja | ja | teils |
| Acadia II | 2017 bis 2023 | ja | nein | nein | ja | ja | ja | teils |
| Acadia III | ab 2024 | ja | nein | nein | ja | ja | ja | nein |
| Terrain I | 2010 bis 2017 | ja | nein | nein | ja | ja | ja | teils |
| Terrain II | 2018 bis 2024 | ja | nein | nein | ja | ja | ja | teils |
| Terrain III | ab 2025 | ja | nein | nein | ja | ja | ja | nein |
| Canyon I | 2004 bis 2012 | ja | nein | nein | ja | ja | ja | teils |
| Canyon II | 2015 bis 2022 | ja | nein | nein | ja | ja | ja | teils |
| Canyon III | ab 2023 | ja | nein | nein | ja | ja | ja | nein |
| Savana I | ab 1996 | ja | nein | nein | nein | ja | ja | teils |
| Hummer EV I | ab 2022 | ja | nein |  | nein | ja | ja | teils |
| Sonoma II | 1994 bis 2004 | ja | nein | nein | nein |  | ja | nein |
| Safari II | 1995 bis 2005 | ja | nein | nein | nein |  | ja | nein |
| Suburban GMT400 | 1992 bis 1999 | ja | nein | nein | nein |  | ja | nein |
| C/K III | 1973 bis 1991 | nein | nein | nein |  |  |  |  |
| Vandura III | 1971 bis 1996 | nein | nein | nein | nein |  | ja | nein |
| Yukon XL GMT800 | 2000 bis 2006 | nein | nein | nein | nein |  | ja | nein |
| Yukon XL GMT900 | 2007 bis 2014 | nein | nein | nein | nein | ja | ja | nein |
| Yukon XL K2XX | 2015 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| Yukon XL T1XX | ab 2021 | nein | nein | nein | nein | ja | ja | nein |
| Sprint I | 1971 bis 1977 |  | nein | nein |  |  |  |  |
| Caballero I | 1978 bis 1987 | nein | nein | nein |  |  |  |  |
| Syclone I | 1991 bis 1991 | nein | nein | nein |  |  |  |  |
| Typhoon I | 1992 bis 1993 | nein | nein | nein |  |  |  |  |
| Chevette I | 1992 bis 1995 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Goggomobil (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Dart I | 1959 bis 1962 |  | nein | nein |  |  |  |  |
| Goggomobil I | 1955 bis 1969 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Goliath (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| GD 750 I | 1949 bis 1955 |  | nein | nein |  |  |  |  |
| GP 1100 I | 1957 bis 1961 |  | nein | nein |  |  |  |  |
| GP 700 I | 1950 bis 1957 |  | nein | nein |  |  |  |  |
| Goli I | 1955 bis 1961 |  | nein | nein |  |  |  |  |
| Jagdwagen Typ 34 | 1957 bis 1960 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Gonow (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Aoosed GX5 I | 2010 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| GX6 I | 2014 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Saboo I | 2010 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| Way I | 2012 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Xinglang I | 2013 bis 2016 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Goupil (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| G2 I | ab 2020 | nein | nein |  | nein | nein | nein | nein |
| G3 I | 2007 bis 2020 | nein | nein |  | nein | nein | nein | nein |
| G4 I | ab 2017 | nein | ja |  | nein | nein | nein | nein |
| G5 I | 2010 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| G6 I | ab 2020 | nein | ja |  | nein | nein | nein | nein |

</details>

<details><summary>Great Wall (67)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Haval H6 III | ab 2020 | ja | teils | nein | teils | nein | nein | teils |
| Haval Jolion I | ab 2020 | ja | nein | nein | teils | nein | nein | teils |
| WEY Coffee 01 I | ab 2021 | nein | nein | nein | nein | nein | nein | teils |
| Tank 300 I | ab 2020 | ja | nein | nein | nein | nein | nein | teils |
| Poer I | ab 2019 | ja | nein | nein | nein | nein | nein | teils |
| Haval H2 I | 2014 bis 2021 | ja | nein | nein | nein | nein | nein | nein |
| Haval H9 I | ab 2014 | ja | nein | nein | nein | nein | nein | nein |
| Tank 500 I | ab 2021 | ja | nein | nein | nein | nein | nein | nein |
| Cannon Alpha I | ab 2024 | ja | nein | nein | nein | nein | nein | nein |
| Coolbear I | 2009 bis 2015 | ja | nein | nein | nein | nein | nein | nein |
| Cowry I | 2007 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| Deer I | 1996 bis 2013 | ja | nein | nein | nein | nein | nein | nein |
| Florid I | 2008 bis 2013 | nein | nein | nein | nein | nein | nein | nein |
| Haval Big Dog I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| Haval Big Dog II | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Haval Chitu I | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| Haval Cool Dog I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| Haval F5 I | 2018 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Haval F7 I | 2018 bis 2024 | nein | nein | nein | nein | nein | nein | nein |
| Haval H1 I | 2012 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| Haval H1 II | 2014 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Haval H10 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Haval H2s I | 2016 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Haval H3 I | 2005 bis 2014 | ja | nein | nein | nein | nein | nein | nein |
| Haval H4 I | 2017 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Haval H5 I | 2010 bis 2020 | ja | nein | nein | nein | nein | nein | nein |
| Haval H5 II | ab 2023 | ja | nein | nein | nein | nein | nein | nein |
| Haval H6 I | 2011 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Haval H6 II | ab 2017 | nein | nein | nein | teils | nein | nein | nein |
| Haval H6 Coupe I | 2015 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| Haval H6 Coupe II | 2017 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Haval H6 Coupe III | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| Haval H7 I | 2015 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Haval H8 I | 2013 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| Haval H9 II | ab 2024 | ja | nein | nein | nein | nein | nein | nein |
| Haval M6 I | 2017 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Haval M6 II | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| Haval Raptor I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Haval Shenshou I | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| Haval Xiaolong I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Haval Xiaolong Max I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| King Kong Cannon I | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| Pegasus I | 2003 bis 2008 | ja | nein | nein | nein | nein | nein | nein |
| Peri I | 2007 bis 2010 | nein | nein | nein | nein | nein | nein | nein |
| Safe I | 2002 bis 2009 | ja | nein | nein | nein | nein | nein | nein |
| Sailor I | 2001 bis 2010 | ja | nein | nein | nein | nein | nein | nein |
| Sing I | 2005 bis 2008 | nein | nein | nein | nein | nein | nein | nein |
| SoCool I | 2003 bis 2010 | ja | nein | nein | nein | nein | nein | nein |
| Tank 300 II | ab 2026 | ja | nein | nein | nein | nein | nein | nein |
| Tank 400 I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Tank 700 I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| Voleex C10 I | 2010 bis 2014 | ja | nein | nein | nein | nein | nein | nein |
| Voleex C30 I | 2010 bis 2018 | ja | nein | nein | nein | nein | nein | nein |
| Voleex C50 I | 2012 bis 2016 | ja | nein | nein | nein | nein | nein | nein |
| WEY Gaoshan I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| WEY Gaoshan II | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| WEY Lanshan I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| WEY Lanshan II | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| WEY Latte I | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| WEY Macchiato I | 2021 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| WEY P8 I | 2017 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| WEY V9X I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| WEY VV5 I | 2017 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| WEY VV6 I | 2018 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| WEY VV7 I | 2017 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Wingle I | ab 2006 | ja | nein | nein | nein | nein | nein | nein |
| Wingle 7 I | ab 2018 | ja | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Grecav (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Eke I | 2002 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| Eke Pick Up I | 2005 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| Sonique I | 2010 bis 2015 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>GSM (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Dart I | 1958 bis 1966 |  | nein | nein |  |  |  |  |
| Flamingo I | 1962 bis 1966 |  | nein | nein |  |  |  |  |

</details>

<details><summary>GTA Spano (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Spano I | ab 2012 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Gumpert (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Apollo I | 2005 bis 2012 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Gurgel (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| BR-800 I | 1988 bis 1992 | nein | nein | nein |  |  |  |  |
| Carajás I | 1984 bis 1995 | nein | nein | nein |  |  |  |  |
| Itaipu I | 1975 bis 1976 |  | nein |  |  |  |  |  |
| Motomachine I | 1991 bis 1991 | nein | nein | nein |  |  |  |  |
| Supermini I | 1992 bis 1995 | nein | nein | nein |  |  |  |  |
| X-12 I | 1974 bis 1988 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Gutbrod (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Superior I | 1950 bis 1954 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Hafei (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Baili I | 1997 bis 2004 | nein | nein | nein | nein |  | nein | nein |
| Lobo I | 2002 bis 2011 | ja | nein | nein | nein | nein | nein | nein |
| Minyi I | 2003 bis 2012 | nein | nein | nein | nein | nein | nein | nein |
| Minyi II | 2012 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| Saibao III I | 2005 bis 2012 | ja | nein | nein | nein | nein | nein | nein |
| Saibao V I | 2006 bis 2007 | nein | nein | nein | nein |  | nein | nein |
| Xiaobawang I | 2008 bis 2018 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Haima (14)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 2 I | 2009 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| 3 I | 2007 bis 2013 | nein | nein | nein | nein | nein | nein | nein |
| 7 I | ab 2010 | nein | nein | nein | nein | nein | nein | nein |
| 8S I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| Aishang I | 2012 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| F7 I | 2016 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Familia M5 I | 2014 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Freema I | 2011 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| Fstar I | 2010 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| M3 I | 2013 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| M8 I | 2013 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| S5 I | 2014 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| S5 II | 2018 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| S5 Young I | 2017 bis 2018 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Hanomag (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| F 20 to F 35 I | 1967 bis 1974 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Hanteng (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| V7 I | 2019 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| X5 I | 2016 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| X7 I | 2016 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| X8 I | 2019 bis 2021 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Hawtai (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| B11 I | 2010 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| Bolgheri I | 2011 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| Lusheng E70 I | 2013 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| Shengdafei I | 2009 bis 2023 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Heinkel (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Kabine I | 1956 bis 1958 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Hengchi (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 5 I | 2022 bis 2023 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Hennessey (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Venom F5 I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| Venom GT I | 2010 bis 2014 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Higer (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| H5C I | ab 2004 | nein | nein | nein | nein | nein | nein | nein |
| Longwei I | ab 2013 | nein | nein | nein | nein | nein | nein | nein |
| Paradise I | ab 2014 | nein | nein | nein | nein | nein | nein | nein |
| Yujun I | 2011 bis 2014 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Hillman (11)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Minx I (1931) | 1931 bis 1939 |  | nein | nein |  |  |  |  |
| Minx Mark I to VIII | 1945 bis 1956 |  | nein | nein |  |  |  |  |
| Minx Series I to VI | 1956 bis 1967 |  | nein | nein |  |  |  |  |
| Minx New Minx | 1967 bis 1970 |  | nein | nein |  |  |  |  |
| Super Minx Mark I to IV | 1961 bis 1967 |  | nein | nein |  |  |  |  |
| Imp Mark I to III | 1963 bis 1976 |  | nein | nein |  |  |  |  |
| Husky Mark 1 | 1954 bis 1957 |  | nein | nein |  |  |  |  |
| Husky Series I to III | 1958 bis 1965 |  | nein | nein |  |  |  |  |
| Husky Imp | 1967 bis 1970 |  | nein | nein |  |  |  |  |
| Avenger I | 1970 bis 1976 |  | nein | nein |  |  |  |  |
| Hunter I | 1966 bis 1977 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Hindustan (8)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Landmaster I | 1954 bis 1957 |  | nein | nein |  |  |  |  |
| Ambassador Mk I | 1957 bis 1963 |  | nein | nein |  |  |  |  |
| Ambassador Mk II | 1963 bis 1975 |  | nein | nein |  |  |  |  |
| Ambassador Mk III | 1975 bis 1979 |  | nein | nein |  |  |  |  |
| Ambassador Mk 4 | 1979 bis 1990 | nein | nein | nein |  |  |  |  |
| Ambassador Nova | 1990 bis 1999 | nein | nein | nein |  |  |  |  |
| Ambassador Classic | 1992 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| Contessa I | 1984 bis 2002 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Hino (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Contessa PC | 1961 bis 1964 |  | nein | nein |  |  |  |  |
| Contessa PD | 1964 bis 1969 |  | nein | nein |  |  |  |  |
| Briska FG | 1961 bis 1965 |  | nein | nein |  |  |  |  |
| Briska FH | 1965 bis 1968 |  | nein | nein |  |  |  |  |

</details>

<details><summary>HiPhi (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| X I | 2020 bis 2024 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Hispano Suiza (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Carmen I | ab 2019 | nein | nein |  | nein | nein | nein | nein |
| J12 I | 1931 bis 1938 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Hofstetter (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Turbo I | 1986 bis 1993 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Holden (125)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Commodore VE | 2006 bis 2013 | ja | nein | nein | ja | ja | ja | teils |
| Commodore VF | 2013 bis 2017 | ja | ja | nein | ja | ja | ja | teils |
| Commodore ZB | 2018 bis 2020 | nein | nein | nein | ja | ja | ja | teils |
| Colorado RG | 2012 bis 2020 | ja | nein | nein | ja | ja | ja | teils |
| Cruze YG | 2002 bis 2006 | ja | nein | nein | ja |  | ja | nein |
| Cruze JG/JH | 2009 bis 2016 | ja | nein | nein | ja | ja | ja | nein |
| Captiva CG | 2006 bis 2018 | ja | nein | nein | nein | ja | ja | nein |
| Barina TK | 2005 bis 2012 | ja | nein | nein | nein | ja | ja | nein |
| Barina TM | 2011 bis 2019 | ja | nein | nein | nein | ja | ja | nein |
| Barina Spark MJ | 2010 bis 2016 | ja | nein | nein | nein | ja | ja | nein |
| Spark MP | 2016 bis 2020 | ja | nein | nein | nein | ja | ja | nein |
| Trax TJ | 2013 bis 2020 | ja | nein | nein | nein | ja | ja | nein |
| Astra BK/BL | 2017 bis 2019 | ja | nein | nein | nein | ja | ja | nein |
| Malibu VIII | 2012 bis 2017 | ja | nein | nein | nein | ja | ja | nein |
| Epica EP | 2007 bis 2012 | ja | nein | nein | nein | ja | ja | nein |
| Viva JF | 2005 bis 2010 | ja | nein | nein | nein | ja | ja | nein |
| Statesman WM | 2006 bis 2013 | ja | nein | nein | nein | ja | ja | nein |
| Colorado RC | 2008 bis 2012 | ja | nein | nein | ja | ja | ja | nein |
| Equinox EQ | 2017 bis 2021 | ja | nein | nein | nein | ja | ja | nein |
| Acadia II | 2018 bis 2021 | ja | nein | nein | nein | ja | ja | nein |
| 48-215 FX | 1948 bis 1953 |  | nein | nein |  |  |  |  |
| FJ FJ | 1953 bis 1956 |  | nein | nein |  |  |  |  |
| FE FE | 1956 bis 1958 |  | nein | nein |  |  |  |  |
| FC FC | 1958 bis 1960 |  | nein | nein |  |  |  |  |
| FB FB | 1960 bis 1961 |  | nein | nein |  |  |  |  |
| EK EK | 1961 bis 1962 |  | nein | nein |  |  |  |  |
| EJ EJ | 1962 bis 1963 |  | nein | nein |  |  |  |  |
| EH EH | 1963 bis 1965 |  | nein | nein |  |  |  |  |
| HD HD | 1965 bis 1966 |  | nein | nein |  |  |  |  |
| HR HR | 1966 bis 1968 |  | nein | nein |  |  |  |  |
| Kingswood HK | 1968 bis 1969 |  | nein | nein |  |  |  |  |
| Kingswood HT | 1969 bis 1970 |  | nein | nein |  |  |  |  |
| Kingswood HG | 1970 bis 1971 |  | nein | nein |  |  |  |  |
| Kingswood HQ | 1971 bis 1974 |  | nein | nein |  |  |  |  |
| Kingswood HJ | 1974 bis 1976 |  | nein | nein |  |  |  |  |
| Kingswood HX | 1976 bis 1977 |  | nein | nein |  |  |  |  |
| Kingswood HZ | 1977 bis 1980 |  | nein | nein |  |  |  |  |
| Utility WB | 1980 bis 1985 | nein | nein | nein |  |  |  |  |
| Brougham HK to HG | 1968 bis 1971 |  | nein | nein |  |  |  |  |
| Sandman HQ to HZ | 1974 bis 1980 |  | nein | nein |  |  |  |  |
| Statesman HQ to WB | 1971 bis 1985 | nein | nein | nein |  |  |  |  |
| Monaro HK to HG | 1968 bis 1971 |  | nein | nein |  |  |  |  |
| Monaro HQ to HZ | 1971 bis 1979 |  | nein | nein |  |  |  |  |
| Monaro V2/VZ | 2001 bis 2006 | ja | nein | nein | nein |  | ja | nein |
| Torana HB | 1967 bis 1969 |  | nein | nein |  |  |  |  |
| Torana LC | 1969 bis 1972 |  | nein | nein |  |  |  |  |
| Torana LJ | 1972 bis 1974 |  | nein | nein |  |  |  |  |
| Torana TA | 1974 bis 1975 |  | nein | nein |  |  |  |  |
| Torana LH | 1974 bis 1976 |  | nein | nein |  |  |  |  |
| Torana LX | 1976 bis 1978 |  | nein | nein |  |  |  |  |
| Torana UC | 1978 bis 1980 |  | nein | nein |  |  |  |  |
| Gemini TX to TG | 1975 bis 1984 | nein | nein | nein |  |  |  |  |
| Gemini RB | 1985 bis 1987 | nein | nein | nein |  |  |  |  |
| Commodore VB | 1978 bis 1980 |  | nein | nein |  |  |  |  |
| Commodore VC | 1980 bis 1981 | nein | nein | nein |  |  |  |  |
| Commodore VH | 1981 bis 1984 | nein | nein | nein |  |  |  |  |
| Commodore VK | 1984 bis 1986 | nein | nein | nein |  |  |  |  |
| Commodore VL | 1986 bis 1988 | nein | nein | nein |  |  |  |  |
| Commodore VN | 1988 bis 1991 | ja | nein | nein |  |  |  |  |
| Commodore VP | 1991 bis 1993 | ja | nein | nein |  |  |  |  |
| Commodore VR | 1993 bis 1995 | ja | nein | nein |  |  |  |  |
| Commodore VS | 1995 bis 1997 | ja | nein | nein |  |  |  |  |
| Commodore VT | 1997 bis 2000 | ja | nein | nein |  |  |  |  |
| Commodore VX | 2000 bis 2002 | ja | nein | nein |  |  |  |  |
| Commodore VY | 2002 bis 2004 | ja | nein | nein |  |  |  |  |
| Commodore VZ | 2004 bis 2007 | ja | nein | nein | ja |  | ja | nein |
| Ute VG | 1990 bis 1991 | nein | nein | nein |  |  |  |  |
| Ute VP | 1992 bis 1993 | nein | nein | nein |  |  |  |  |
| Ute VR | 1993 bis 1995 | nein | nein | nein |  |  |  |  |
| Ute VS | 1995 bis 2000 | nein | nein | nein |  |  |  |  |
| Ute VU | 2000 bis 2003 | ja | nein | nein |  |  |  |  |
| Ute VY/VZ | 2003 bis 2007 | ja | nein | nein | nein |  | ja | nein |
| Ute VE | 2007 bis 2013 | ja | nein | nein | nein | ja | ja | nein |
| Ute VF | 2013 bis 2017 | ja | nein | nein | nein | ja | ja | nein |
| Crewman VY/VZ | 2003 bis 2007 | ja | nein | nein | nein |  | ja | nein |
| One Tonner VY/VZ | 2003 bis 2005 | ja | nein | nein |  |  |  |  |
| Adventra VY/VZ | 2003 bis 2006 | ja | nein | nein | nein |  | ja | nein |
| Caprice VQ | 1990 bis 1994 | nein | nein | nein |  |  |  |  |
| Caprice VR | 1994 bis 1995 | nein | nein | nein |  |  |  |  |
| Caprice VS | 1995 bis 1999 | nein | nein | nein |  |  |  |  |
| Caprice WH | 1999 bis 2003 | ja | nein | nein |  |  |  |  |
| Caprice WK | 2003 bis 2004 | nein | nein | nein |  |  |  |  |
| Caprice WL | 2004 bis 2006 | nein | nein | nein | nein |  | ja | nein |
| Caprice WM/WN | 2006 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| Camira JB | 1982 bis 1984 | nein | nein | nein |  |  |  |  |
| Camira JD | 1984 bis 1987 | nein | nein | nein |  |  |  |  |
| Camira JE | 1987 bis 1989 | nein | nein | nein |  |  |  |  |
| Astra LB/LC | 1984 bis 1987 | nein | nein | nein |  |  |  |  |
| Astra LD | 1987 bis 1989 | nein | nein | nein |  |  |  |  |
| Astra TR | 1995 bis 1998 | nein | nein | nein |  |  |  |  |
| Astra TS | 1998 bis 2005 | nein | nein | nein |  |  |  |  |
| Astra AH | 2004 bis 2009 | nein | nein | nein | nein | ja | ja | nein |
| Astra PJ | 2015 bis 2016 | nein | nein | nein | nein | ja | ja | nein |
| Nova LE/LF | 1989 bis 1994 | nein | nein | nein |  |  |  |  |
| Nova LG | 1994 bis 1996 | nein | nein | nein |  |  |  |  |
| Apollo JK/JL | 1989 bis 1993 | nein | nein | nein |  |  |  |  |
| Apollo JM/JP | 1993 bis 1997 | nein | nein | nein |  |  |  |  |
| Barina MB/ML | 1985 bis 1988 | ja | nein | nein |  |  |  |  |
| Barina MF/MH | 1989 bis 1994 | ja | nein | nein |  |  |  |  |
| Barina SB | 1994 bis 2000 | ja | nein | nein |  |  |  |  |
| Barina XC | 2001 bis 2005 | ja | nein | nein |  |  |  |  |
| Combo SB | 1996 bis 2002 | nein | nein | nein |  |  |  |  |
| Combo XC | 2002 bis 2013 | nein | nein | nein | nein | ja | ja | nein |
| Tigra XC | 2005 bis 2007 | nein | nein | nein | nein |  | ja | nein |
| Calibra I | 1991 bis 1997 | nein | nein | nein |  |  |  |  |
| Vectra A | 1988 bis 1995 | nein | nein | nein |  |  |  |  |
| Vectra B | 1997 bis 2002 | nein | nein | nein |  |  |  |  |
| Vectra C | 2003 bis 2008 | nein | nein | nein | nein | ja | ja | nein |
| Zafira TT | 2001 bis 2005 | nein | nein | nein |  |  |  |  |
| Insignia GA | 2015 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| Cascada I | 2015 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| Volt I | 2012 bis 2015 | nein | nein | nein | nein | ja | ja | nein |
| Rodeo KB | 1980 bis 1988 | nein | nein | nein |  |  |  |  |
| Rodeo TF | 1988 bis 2003 | ja | nein | nein |  |  |  |  |
| Rodeo RA | 2003 bis 2008 | ja | nein | nein | nein | ja | ja | nein |
| Trailblazer RG | 2012 bis 2020 | ja | nein | nein | nein | ja | ja | nein |
| Jackaroo UBS I | 1981 bis 1991 | ja | nein | nein |  |  |  |  |
| Jackaroo UBS II | 1992 bis 2003 | ja | nein | nein |  |  |  |  |
| Frontera UT | 1995 bis 1998 | nein | nein | nein |  |  |  |  |
| Frontera UE | 1998 bis 2003 | nein | nein | nein |  |  |  |  |
| Suburban K8 | 1998 bis 2001 | nein | nein | nein |  |  |  |  |
| Shuttle WFR | 1982 bis 1990 | nein | nein | nein |  |  |  |  |
| Scurry NB | 1985 bis 1987 | nein | nein | nein |  |  |  |  |
| Drover I | 1985 bis 1987 | nein | nein | nein |  |  |  |  |
| Piazza YB | 1986 bis 1987 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Hommell (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Barquette I | 1998 bis 2003 | nein | nein | nein | nein |  | nein | nein |
| Berlinette I | 1994 bis 2003 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Honda (226)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Civic III | 1983 bis 1987 | ja | ja | nein |  |  |  |  |
| Civic IV | 1987 bis 1991 | ja | teils | nein |  |  |  |  |
| Civic V | 1991 bis 1995 | ja | ja | nein |  |  |  |  |
| Civic VI | 1995 bis 2000 | ja | ja | nein | ja |  | ja | nein |
| Civic VII | 2000 bis 2005 | ja | teils | nein | ja |  | ja | ja |
| Civic VIII | 2005 bis 2011 | ja | ja | nein | ja | ja | ja | ja |
| Civic IX | 2011 bis 2016 | ja | teils | nein | ja | ja | ja | ja |
| Civic X | 2015 bis 2021 | ja | ja | nein | ja | ja | ja | ja |
| Civic XI | ab 2021 | ja | ja | nein | ja | ja | ja | ja |
| CRX I | 1983 bis 1987 | ja | nein | nein |  |  |  |  |
| CRX II | 1987 bis 1992 | ja | nein | nein |  |  |  |  |
| CRX III | 1992 bis 1998 | ja | nein | nein | nein |  | ja | nein |
| Accord II | 1981 bis 1985 | ja | nein | nein |  |  |  |  |
| Accord III | 1985 bis 1989 | ja | teils | nein |  |  |  |  |
| Accord IV | 1989 bis 1993 | ja | ja | nein |  |  |  |  |
| Accord V | 1993 bis 1998 | ja | ja | nein | ja |  | ja | nein |
| Accord VI | 1997 bis 2002 | ja | teils | nein | ja |  | ja | teils |
| Accord VII | 2002 bis 2008 | ja | ja | nein | ja | ja | ja | teils |
| Accord VIII | 2008 bis 2015 | ja | ja | nein | ja | ja | ja | teils |
| Accord IX | 2012 bis 2017 | ja | ja | nein | ja | ja | ja | teils |
| Accord X | 2017 bis 2022 | ja | teils | nein | ja | ja | ja | teils |
| Accord XI | ab 2022 | ja | nein | nein | ja | ja | ja | teils |
| Odyssey RL1 | 1999 bis 2004 | ja | nein | nein | ja |  | ja | teils |
| Odyssey RL3 | 2005 bis 2010 | ja | nein | nein | ja | ja | ja | teils |
| Odyssey RL5 | 2011 bis 2017 | ja | nein | nein | ja | ja | ja | teils |
| Odyssey RL6 | ab 2018 | ja | nein | nein | ja | ja | ja | teils |
| Pilot I | 2003 bis 2008 | ja | nein | nein | ja | ja | ja | teils |
| Pilot II | 2009 bis 2015 | ja | nein | nein | ja | ja | ja | teils |
| Pilot III | 2016 bis 2022 | ja | ja | nein | ja | ja | ja | teils |
| Pilot IV | ab 2023 | ja | nein | nein | ja | ja | ja | teils |
| Ridgeline I | 2006 bis 2014 | ja | nein | nein | ja | ja | ja | teils |
| Ridgeline II | ab 2017 | ja | nein | nein | ja | ja | ja | teils |
| Element I | 2003 bis 2011 | ja | teils | nein | teils | ja | ja | teils |
| Passport III | 2019 bis 2025 | ja | nein | nein | ja | ja | ja | teils |
| Passport IV | ab 2026 | ja | nein | nein | ja | ja | ja | nein |
| Prologue I | ab 2024 | ja | ja |  | ja | ja | ja | nein |
| Clarity I | 2017 bis 2021 | ja | ja | nein | ja | ja | ja | nein |
| Crosstour I | 2010 bis 2015 | ja | ja | nein | ja | ja | ja | nein |
| Prelude II | 1982 bis 1987 | ja | nein | nein |  |  |  |  |
| Prelude III | 1987 bis 1991 | ja | nein | nein |  |  |  |  |
| Prelude IV | 1991 bis 1996 | ja | nein | nein |  |  |  |  |
| Prelude V | 1996 bis 2001 | ja | teils | nein | teils |  | ja | nein |
| Prelude VI | ab 2025 | ja | ja | nein | ja | ja | ja | teils |
| Integra DC2 | 1993 bis 2001 | ja | teils | nein | nein |  | ja | nein |
| S2000 AP1 | 1999 bis 2009 | ja | ja | nein | ja | ja | ja | teils |
| NSX NA1 | 1990 bis 2005 | ja | nein | nein | nein |  | ja | nein |
| NSX NC1 | 2016 bis 2022 | nein | nein | nein | nein | ja | ja | teils |
| Legend KA9 | 1996 bis 2004 | ja | nein | nein | nein |  | ja | nein |
| Legend KB1 | 2004 bis 2012 | ja | teils | nein | nein | ja | ja | teils |
| Logo GA3 | 1996 bis 2001 | ja | ja | nein | nein |  | ja | nein |
| Jazz GD | 2001 bis 2008 | ja | teils | nein | ja | ja | ja | ja |
| Jazz GE | 2008 bis 2014 | ja | ja | nein | ja | ja | ja | ja |
| Jazz GK | 2013 bis 2020 | ja | ja | nein | ja | ja | ja | ja |
| Jazz GR | ab 2020 | ja | ja | nein | ja | ja | ja | ja |
| CR-V I | 1995 bis 2001 | ja | teils | nein | ja |  | ja | nein |
| CR-V II | 2001 bis 2006 | ja | teils | nein | ja |  | ja | teils |
| CR-V III | 2006 bis 2012 | ja | teils | nein | ja | ja | ja | ja |
| CR-V IV | 2011 bis 2017 | ja | teils | nein | ja | ja | ja | ja |
| CR-V V | 2016 bis 2022 | ja | ja | nein | ja | ja | ja | ja |
| CR-V VI | ab 2022 | ja | ja | nein | ja | ja | ja | teils |
| HR-V I | 1998 bis 2006 | ja | teils | nein | ja |  | ja | nein |
| HR-V II | 2015 bis 2022 | ja | ja | nein | ja | ja | ja | teils |
| HR-V III | ab 2021 | ja | ja | nein | ja | ja | ja | teils |
| ZR-V I | ab 2023 | ja | ja | nein | ja | ja | ja | teils |
| Insight ZE1 | 1999 bis 2006 | ja | nein | nein | ja |  | ja | teils |
| Insight ZE2 | 2009 bis 2014 | ja | teils | nein | ja | ja | ja | teils |
| Stream RN | 2000 bis 2006 | ja | teils | nein | nein |  | ja | nein |
| FR-V BE | 2004 bis 2009 | ja | ja | nein | nein | ja | ja | teils |
| e ZC7 | 2020 bis 2024 | ja | ja |  | nein | ja | ja | teils |
| e:Ny1 I | ab 2023 | ja | ja |  | nein | ja | ja | teils |
| CR-Z I | 2010 bis 2016 | ja | ja | nein | ja | ja | ja | nein |
| City GD | 2002 bis 2008 | nein | nein | nein | ja | ja | ja | nein |
| City GM2 | 2008 bis 2013 | ja | nein | nein | ja | ja | ja | nein |
| City GM6 | 2013 bis 2023 | ja | nein | nein | ja | ja | ja | nein |
| City GN | ab 2019 | nein | nein | nein | ja | ja | ja | nein |
| Shuttle GK8 | 2015 bis 2022 | nein | nein | nein | ja | ja | ja | nein |
| Accord I | 1976 bis 1981 | ja | nein | nein |  |  |  |  |
| Civic I | 1972 bis 1979 |  | nein | nein |  |  |  |  |
| Civic II | 1979 bis 1983 | ja | nein | nein |  |  |  |  |
| Civic Shuttle IV | 1987 bis 1996 | ja | nein | nein |  |  |  |  |
| Concerto I | 1988 bis 1995 | ja | nein | nein |  |  |  |  |
| Legend KA1 | 1985 bis 1990 | nein | nein | nein |  |  |  |  |
| Legend KA7 | 1990 bis 1995 | ja | nein | nein |  |  |  |  |
| N360 I | 1967 bis 1972 |  | nein | nein |  |  |  |  |
| Prelude I | 1978 bis 1982 | ja | nein | nein |  |  |  |  |
| Quintet I | 1980 bis 1985 | nein | nein | nein |  |  |  |  |
| S600 I | 1964 bis 1966 |  | nein | nein |  |  |  |  |
| S800 I | 1966 bis 1970 |  | nein | nein |  |  |  |  |
| Super-N I | ab 2026 | ja | nein |  | nein | ja | ja | nein |
| Z I | 1970 bis 1974 |  | nein | nein |  |  |  |  |
| Clarity Fuel Cell FCX | 2008 bis 2014 | nein | nein |  | nein | ja | ja | nein |
| Clarity Fuel Cell I | 2016 bis 2021 | nein | nein |  | nein | ja | ja | nein |
| EV Plus I | 1997 bis 1999 | nein | nein |  | nein |  | ja | nein |
| HR-V (North America) RZ | ab 2022 | ja | nein | nein | nein | ja | ja | nein |
| Insight ZE4 | 2018 bis 2022 | ja | nein | nein | ja | ja | ja | nein |
| Passport I | 1994 bis 1997 | ja | nein | nein | ja |  | ja | nein |
| Passport II | 1998 bis 2002 | ja | nein | nein | ja |  | ja | nein |
| Accord (USA) VI | 1997 bis 2002 | ja | nein | nein | nein |  | ja | nein |
| Accord (USA) VII | 2002 bis 2007 | ja | nein | nein | nein |  | ja | nein |
| Accord (USA) VIII | 2007 bis 2012 | ja | nein | nein | nein | ja | ja | nein |
| 1300 I | 1969 bis 1972 |  | nein | nein |  |  |  |  |
| 145 I | 1972 bis 1974 |  | nein | nein |  |  |  |  |
| Acty I | 1977 bis 1988 | nein | nein | nein |  |  |  |  |
| Acty II | 1988 bis 1999 | nein | nein | nein |  |  |  |  |
| Acty III | 1999 bis 2009 | nein | nein | nein | nein | ja | ja | nein |
| Acty HA8 | 2009 bis 2021 | nein | nein | nein | nein | ja | ja | nein |
| Acty Van HH5 | 1999 bis 2018 | nein | nein | nein | nein | ja | ja | nein |
| Airwave GJ1 | 2005 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| Amaze II | 2018 bis 2024 | nein | nein | nein | nein | ja | ja | nein |
| Amaze III | ab 2024 | nein | nein | nein | nein | ja | ja | nein |
| Ascot CB | 1989 bis 1993 | nein | nein | nein |  |  |  |  |
| Ascot CE | 1993 bis 1997 | nein | nein | nein |  |  |  |  |
| Ascot Innova CB3 | 1992 bis 1996 | nein | nein | nein |  |  |  |  |
| Avancier TA | 1999 bis 2003 | nein | nein | nein | nein |  | ja | nein |
| Avancier (China) TG | ab 2016 | nein | nein | nein | nein | ja | ja | nein |
| Ballade I | 1980 bis 1983 | nein | nein | nein |  |  |  |  |
| Ballade (South Africa) V | 2011 bis 2025 | nein | nein | nein | nein | ja | ja | nein |
| Beat PP1 | 1991 bis 1996 | nein | nein | nein |  |  |  |  |
| Breeze I | 2019 bis 2022 | nein | nein | nein | nein | ja | ja | nein |
| Breeze II | ab 2022 | nein | nein | nein | nein | ja | ja | nein |
| Capa GA4 | 1998 bis 2002 | nein | nein | nein | nein |  | ja | nein |
| City GA | 1986 bis 1995 | nein | nein | nein |  |  |  |  |
| Crider I | 2013 bis 2018 | nein | nein | nein | nein | ja | ja | nein |
| Crider II | 2018 bis 2025 | nein | nein | nein | nein | ja | ja | nein |
| Crossroad LJ | 1993 bis 1998 | nein | nein | nein |  |  |  |  |
| Crossroad RT1 | 2007 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| Domani MA | 1992 bis 1997 | nein | nein | nein |  |  |  |  |
| Domani MB | 1997 bis 2000 | nein | nein | nein |  |  |  |  |
| e:N2 I | ab 2024 | nein | nein |  | nein | ja | ja | nein |
| e:NS1 I | 2022 bis 2025 | nein | nein |  | nein | ja | ja | nein |
| Elevate DG5 | ab 2023 | nein | nein | nein | nein | ja | ja | nein |
| Elysion RR | 2004 bis 2013 | nein | nein | nein | nein | ja | ja | nein |
| Elysion (China) RC | ab 2015 | nein | nein | nein | nein | ja | ja | nein |
| Freed II | 2016 bis 2024 | nein | nein | nein | nein | ja | ja | nein |
| Freed GT | ab 2024 | nein | nein | nein | nein | ja | ja | nein |
| Fit Shuttle GG7 | 2011 bis 2015 | nein | nein | nein | nein | ja | ja | nein |
| Gienia I | 2016 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| Greiz I | 2015 bis 2019 | nein | nein | nein | nein | ja | ja | nein |
| Horizon I | 1994 bis 1999 | nein | nein | nein |  |  |  |  |
| Insight RM7 | ab 2026 | nein | nein |  | nein | ja | ja | nein |
| Inspire CB5 | 1989 bis 1995 | nein | nein | nein |  |  |  |  |
| Inspire UA1 | 1995 bis 1998 | nein | nein | nein |  |  |  |  |
| Inspire UA4 | 1998 bis 2003 | nein | nein | nein | nein |  | ja | nein |
| Inspire UC1 | 2003 bis 2007 | nein | nein | nein | nein |  | ja | nein |
| Inspire CP3 | 2007 bis 2012 | nein | nein | nein | nein | ja | ja | nein |
| Inspire (China) CV | 2018 bis 2023 | nein | nein | nein | nein | ja | ja | nein |
| Inspire (China) CY | ab 2023 | nein | nein | nein | nein | ja | ja | nein |
| Integra DA1 | 1985 bis 1989 | nein | nein | nein |  |  |  |  |
| Integra DA5 | 1989 bis 1993 | ja | nein | nein |  |  |  |  |
| Integra (China) I | ab 2021 | nein | nein | nein | nein | ja | ja | nein |
| Integra SJ EK3 | 1996 bis 2001 | nein | nein | nein |  |  |  |  |
| Jade FR4 | 2013 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| Jazz (Japan) UCS69 | 1993 bis 1996 | nein | nein | nein |  |  |  |  |
| L700 I | 1965 bis 1967 |  | nein | nein |  |  |  |  |
| LaGreat RL1 | 1999 bis 2005 | nein | nein | nein | nein |  | ja | nein |
| Legend KC2 | 2014 bis 2021 | nein | nein | nein | nein | ja | ja | nein |
| Life SA | 1971 bis 1974 |  | nein | nein |  |  |  |  |
| Life JA4 | 1997 bis 1998 | nein | nein | nein |  |  |  |  |
| Life JB1 | 1998 bis 2003 | nein | nein | nein | nein |  | ja | nein |
| Life JB5 | 2003 bis 2008 | nein | nein | nein | nein | ja | ja | nein |
| Life JC1 | 2008 bis 2014 | nein | nein | nein | nein | ja | ja | nein |
| Life (China) I | 2020 bis 2025 | nein | nein | nein | nein | ja | ja | nein |
| Life Step Van I | 1972 bis 1974 |  | nein | nein |  |  |  |  |
| MDX YD1 | 2003 bis 2006 | nein | nein | nein | nein |  | ja | nein |
| N-Box JF1 | 2011 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| N-Box JF3 | 2017 bis 2023 | nein | nein | nein | nein | ja | ja | nein |
| N-Box JF5 | ab 2023 | nein | nein | nein | nein | ja | ja | nein |
| N-Box Slash JF1 | 2014 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| N-One JG1 | 2012 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| N-One JG3 | ab 2020 | nein | nein | nein | nein | ja | ja | nein |
| N-Van JJ1 | ab 2018 | nein | nein | nein | nein | ja | ja | nein |
| N-WGN JH1 | 2013 bis 2019 | nein | nein | nein | nein | ja | ja | nein |
| N-WGN JH3 | ab 2019 | nein | nein | nein | nein | ja | ja | nein |
| Orthia EL | 1996 bis 2002 | nein | nein | nein |  |  |  |  |
| P7 I | ab 2025 | nein | nein |  | nein | ja | ja | nein |
| Partner EY | 1996 bis 2006 | nein | nein | nein |  |  |  |  |
| Partner GJ3 | 2006 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| Rafaga CE4 | 1993 bis 1997 | nein | nein | nein |  |  |  |  |
| S500 I | 1963 bis 1964 |  | nein | nein |  |  |  |  |
| S660 JW5 | 2015 bis 2022 | nein | nein | nein | nein | ja | ja | nein |
| S7 I | ab 2025 | nein | nein |  | nein | ja | ja | nein |
| S-MX RH1 | 1996 bis 2002 | nein | nein | nein |  |  |  |  |
| Spirior I | 2009 bis 2014 | nein | nein | nein | nein | ja | ja | nein |
| Spirior II | 2015 bis 2018 | nein | nein | nein | nein | ja | ja | nein |
| Stepwgn RF1 | 1996 bis 2001 | nein | nein | nein |  |  |  |  |
| Stepwgn RF3 | 2001 bis 2005 | nein | nein | nein | nein |  | ja | nein |
| Stepwgn RG | 2005 bis 2009 | nein | nein | nein | nein | ja | ja | nein |
| Stepwgn RK | 2009 bis 2015 | nein | nein | nein | nein | ja | ja | nein |
| Stepwgn RP1 | 2015 bis 2022 | nein | nein | nein | nein | ja | ja | nein |
| Stepwgn RP6 | ab 2022 | nein | nein | nein | nein | ja | ja | nein |
| Street I | 1981 bis 1988 | nein | nein | nein |  |  |  |  |
| Street HH | 1988 bis 2001 | nein | nein | nein |  |  |  |  |
| T360 I | 1963 bis 1967 |  | nein | nein |  |  |  |  |
| That's JD1 | 2002 bis 2007 | nein | nein | nein | nein |  | ja | nein |
| TN360 I | 1967 bis 1977 |  | nein | nein |  |  |  |  |
| Today JW1 | 1985 bis 1998 | nein | nein | nein |  |  |  |  |
| Today II | 1993 bis 1998 | nein | nein | nein |  |  |  |  |
| Torneo CF | 1997 bis 2002 | nein | nein | nein |  |  |  |  |
| Tourmaster I | 1996 bis 1998 | nein | nein | nein | nein |  | ja | nein |
| Vamos I | 1970 bis 1973 |  | nein | nein |  |  |  |  |
| Vamos HM1 | 1999 bis 2018 | nein | nein | nein | nein | ja | ja | nein |
| Vigor SZ | 1981 bis 1985 | nein | nein | nein |  |  |  |  |
| Vigor CA | 1985 bis 1989 | nein | nein | nein |  |  |  |  |
| WR-V I | 2017 bis 2023 | nein | nein | nein | nein | ja | ja | nein |
| XR-V I | 2014 bis 2022 | nein | nein | nein | nein | ja | ja | nein |
| XR-V II | ab 2022 | nein | nein | nein | nein | ja | ja | nein |
| Z PA1 | 1998 bis 2002 | nein | nein | nein | nein |  | ja | nein |
| Zest JE1 | 2006 bis 2012 | nein | nein | nein | nein | ja | ja | nein |
| Amaze I | 2013 bis 2018 | nein | nein | nein | nein | ja | ja | nein |
| BR-V I | 2016 bis 2021 | nein | nein | nein | nein | ja | ja | nein |
| BR-V II | ab 2021 | nein | nein | nein | nein | ja | ja | nein |
| Brio I | 2011 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| Brio II | ab 2018 | nein | nein | nein | nein | ja | ja | nein |
| City AA | 1981 bis 1986 | ja | nein | nein |  |  |  |  |
| City SX8 | 1996 bis 2002 | nein | nein | nein | ja |  | ja | nein |
| Freed I | 2008 bis 2016 | nein | nein | nein | nein | ja | ja | nein |
| Integra DC5 | 2001 bis 2006 | ja | nein | nein | nein |  | ja | nein |
| Mobilio GB1 | 2001 bis 2008 | nein | nein | nein | nein | ja | ja | nein |
| Mobilio DD4 | 2014 bis 2024 | nein | nein | nein | nein | ja | ja | nein |
| Odyssey RA1 International | 1994 bis 1999 | ja | nein | nein |  |  |  |  |
| Odyssey RA6 International | 1999 bis 2003 | ja | nein | nein | ja |  | ja | nein |
| Odyssey RB1 International | 2003 bis 2008 | ja | nein | nein | ja | ja | ja | nein |
| Odyssey RB3 International | 2008 bis 2013 | ja | nein | nein | ja | ja | ja | nein |
| Odyssey RC1 International | 2013 bis 2021 | ja | nein | nein | ja | ja | ja | nein |
| Stream RN6 | 2006 bis 2014 | nein | nein | nein | nein | ja | ja | nein |
| WR-V II | ab 2022 | nein | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Hongqi (32)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| HS5 I | ab 2019 | nein | nein | nein | nein | nein | nein | teils |
| H9 I | ab 2020 | nein | nein | nein | nein | nein | nein | teils |
| E-HS9 I | ab 2020 | ja | teils |  | nein | nein | nein | teils |
| EH7 I | ab 2024 | nein | ja |  | nein | nein | nein | teils |
| CA72 I | 1958 bis 1965 |  | nein | nein |  |  |  |  |
| CA770 I | 1966 bis 1981 | nein | nein | nein |  |  |  |  |
| Dongfeng CA71 I | 1958 bis 1961 |  | nein | nein |  |  |  |  |
| E-HS3 I | 2018 bis 2023 | nein | nein |  | nein | nein | nein | nein |
| E-QM5 I | ab 2021 | nein | nein |  | nein | nein | nein | nein |
| G919 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Guoli I | 2014 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Guoli II | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Guoya I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| Guoyue I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| H5 I | 2017 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| H5 II | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| H6 I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| H7 I | 2013 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| H7 II | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| H9 II | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| HQ9 I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| HQE I | ab 2009 | nein | nein | nein | nein | nein | nein | nein |
| HS3 I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| HS6 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| HS7 I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| HS7 II | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| HS9 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| LS5 I | 2015 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| LS7 I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| Tiangong 05 I | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| Tiangong 06 I | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| Tiangong 08 I | ab 2024 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Hotchkiss (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Anjou I | 1950 bis 1954 |  | nein | nein |  |  |  |  |
| Artois I | 1948 bis 1950 |  | nein | nein |  |  |  |  |
| Gregoire I | 1950 bis 1953 |  | nein | nein |  |  |  |  |
| M201 I | 1955 bis 1966 |  | nein | nein |  |  |  |  |

</details>

<details><summary>HSV (27)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| SV88 VL | 1988 bis 1988 | nein | nein | nein |  |  |  |  |
| SV5000 VN | 1989 bis 1991 | nein | nein | nein |  |  |  |  |
| Astra SV1800 LD | 1988 bis 1989 | nein | nein | nein |  |  |  |  |
| ClubSport VN to VS | 1990 bis 1997 | nein | nein | nein |  |  |  |  |
| ClubSport VT to VZ | 1997 bis 2006 | nein | nein | nein | nein |  | nein | nein |
| ClubSport E Series and Gen-F | 2006 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| GTS VP to VS | 1992 bis 1997 | nein | nein | nein |  |  |  |  |
| GTS VT to VZ | 1997 bis 2006 | nein | nein | nein | nein |  | nein | nein |
| GTS E Series and Gen-F | 2006 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Maloo VG to VS | 1990 bis 2000 | nein | nein | nein |  |  |  |  |
| Maloo VU to VZ | 2000 bis 2007 | nein | nein | nein | nein |  | nein | nein |
| Maloo E Series and Gen-F | 2007 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Senator VP to VS | 1992 bis 1997 | nein | nein | nein |  |  |  |  |
| Senator VT to VZ | 1997 bis 2006 | nein | nein | nein | nein |  | nein | nein |
| Senator E Series and Gen-F | 2006 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Grange VS | 1996 bis 1999 | nein | nein | nein |  |  |  |  |
| Grange WH to WL | 1999 bis 2006 | nein | nein | nein | nein |  | nein | nein |
| Grange WM/WN | 2006 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Statesman VQ to VS | 1990 bis 1996 | nein | nein | nein |  |  |  |  |
| Manta VS/VT | 1995 bis 1998 | nein | nein | nein |  |  |  |  |
| XU6 VT/VX | 1998 bis 2002 | nein | nein | nein |  |  |  |  |
| Coupé V2/VZ | 2001 bis 2006 | nein | nein | nein | nein |  | nein | nein |
| Avalanche VY/VZ | 2003 bis 2005 | nein | nein | nein |  |  |  |  |
| VXR AH | 2006 bis 2009 | nein | nein | nein | nein | nein | nein | nein |
| W427 VE | 2008 bis 2008 | nein | nein | nein | nein | nein | nein | nein |
| Jackaroo I | 1993 bis 1993 | nein | nein | nein |  |  |  |  |
| SportsCat RG | 2018 bis 2020 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Huajing (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| S I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Huali (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Happy Messenger I | 2003 bis 2013 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Huanghai (11)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Aurora I | 2006 bis 2010 | ja | nein | nein | nein | nein | nein | nein |
| Challenger I | 2009 bis 2012 | nein | nein | nein | nein | nein | nein | nein |
| Landscape F1 I | 2008 bis 2012 | nein | nein | nein | nein | nein | nein | nein |
| Landscape V3 I | 2010 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| Major I | 2004 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| N1 I | ab 2014 | nein | nein | nein | nein | nein | nein | nein |
| N2 I | ab 2015 | nein | nein | nein | nein | nein | nein | nein |
| N3 I | 2017 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Plutus I | 2007 bis 2012 | nein | nein | nein | nein | nein | nein | nein |
| Plutus II | 2012 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Raytour I | ab 2016 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Hudson (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Commodore I and II | 1941 bis 1952 |  | nein | nein |  |  |  |  |
| Hornet I and II | 1950 bis 1957 |  | nein | nein |  |  |  |  |
| Italia I | 1953 bis 1954 |  | nein | nein |  |  |  |  |
| Jet I | 1953 bis 1954 |  | nein | nein |  |  |  |  |
| Pacemaker I | 1949 bis 1952 |  | nein | nein |  |  |  |  |
| Wasp I and II | 1951 bis 1956 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Humber (10)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Hawk Mark I to VI | 1945 bis 1957 |  | nein | nein |  |  |  |  |
| Hawk Series I to IVA | 1957 bis 1967 |  | nein | nein |  |  |  |  |
| Super Snipe I (1938) | 1938 bis 1940 |  | nein | nein |  |  |  |  |
| Super Snipe Mark I to IV | 1945 bis 1958 |  | nein | nein |  |  |  |  |
| Super Snipe Series I to V | 1958 bis 1967 |  | nein | nein |  |  |  |  |
| Sceptre Mark I and II | 1963 bis 1967 |  | nein | nein |  |  |  |  |
| Sceptre Mark III | 1967 bis 1976 |  | nein | nein |  |  |  |  |
| Pullman and Imperial I (1930) | 1930 bis 1940 |  | nein | nein |  |  |  |  |
| Pullman and Imperial Mark I to IV | 1945 bis 1954 |  | nein | nein |  |  |  |  |
| Imperial I (1964) | 1964 bis 1967 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Hummer (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| H1 I | 1992 bis 2006 | nein | ja | nein | nein |  | ja | nein |
| H2 I | 2003 bis 2009 | ja | ja | nein | nein | ja | ja | teils |
| H3 I | 2006 bis 2010 | ja | teils | nein | nein | ja | ja | teils |

</details>

<details><summary>Hurtan (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Albaycín I | ab 2003 | nein | nein | nein | nein | nein | nein | nein |
| T2 I | 1997 bis 2002 | nein | nein | nein | nein |  | nein | nein |

</details>

<details><summary>Hyundai (123)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Pony X1 | 1975 bis 1990 | nein | nein | nein |  |  |  |  |
| Excel X2 | 1985 bis 1994 | ja | nein | nein |  |  |  |  |
| Accent X3 | 1994 bis 1999 | ja | nein | nein | ja |  | ja | nein |
| Accent LC | 1999 bis 2005 | ja | teils | nein | ja |  | ja | nein |
| Accent MC | 2005 bis 2011 | ja | teils | nein | ja | ja | ja | teils |
| Getz TB | 2002 bis 2011 | ja | teils | nein | nein | ja | ja | teils |
| Atos MX | 1997 bis 2008 | ja | ja | nein | nein | ja | ja | nein |
| i10 PA | 2007 bis 2013 | ja | nein | nein | ja | ja | ja | teils |
| i10 IA | 2013 bis 2019 | ja | ja | nein | ja | ja | ja | teils |
| i10 AC3 | ab 2019 | ja | ja | nein | ja | ja | ja | teils |
| i20 PB | 2008 bis 2014 | ja | nein | nein | ja | ja | ja | ja |
| i20 GB | 2014 bis 2020 | ja | ja | nein | ja | ja | ja | ja |
| i20 BC3 | ab 2020 | ja | ja | nein | ja | ja | ja | teils |
| Bayon BC3 | ab 2021 | ja | ja | nein | ja | ja | ja | teils |
| ix20 JC | 2010 bis 2019 | ja | ja | nein | nein | ja | ja | teils |
| i30 FD | 2007 bis 2012 | ja | ja | nein | ja | ja | ja | ja |
| i30 GD | 2012 bis 2017 | ja | ja | nein | ja | ja | ja | ja |
| i30 PD | ab 2017 | ja | ja | nein | ja | ja | ja | ja |
| Elantra J1 | 1990 bis 1995 | nein | nein | nein |  |  |  |  |
| Elantra J2 | 1995 bis 2000 | ja | teils | nein | ja |  | ja | nein |
| Elantra XD | 2000 bis 2006 | ja | teils | nein | ja |  | ja | teils |
| Elantra HD | 2006 bis 2010 | ja | nein | nein | ja | ja | ja | teils |
| Elantra MD | 2010 bis 2015 | ja | nein | nein | ja | ja | ja | teils |
| Elantra AD | 2015 bis 2020 | ja | nein | nein | ja | ja | ja | teils |
| Elantra CN7 | ab 2020 | ja | nein | nein | ja | ja | ja | teils |
| Sonata Y2 | 1988 bis 1993 | ja | nein | nein |  |  |  |  |
| Sonata Y3 | 1993 bis 1998 | ja | nein | nein | ja |  | ja | nein |
| Sonata EF | 1998 bis 2004 | ja | teils | nein | ja |  | ja | teils |
| Sonata NF | 2004 bis 2009 | ja | teils | nein | ja | ja | ja | teils |
| Sonata YF | 2009 bis 2014 | ja | nein | nein | ja | ja | ja | teils |
| Sonata LF | 2014 bis 2019 | ja | nein | nein | ja | ja | ja | teils |
| Sonata DN8 | ab 2019 | ja | nein | nein | ja | ja | ja | teils |
| XG XG | 1998 bis 2005 | ja | teils | nein | nein |  | ja | teils |
| Grandeur TG | 2005 bis 2011 | ja | teils | nein | teils | ja | ja | teils |
| i40 VF | 2011 bis 2019 | ja | ja | nein | ja | ja | ja | teils |
| Coupé RD | 1996 bis 2002 | ja | teils | nein | nein |  | ja | nein |
| Coupé GK | 2001 bis 2008 | ja | ja | nein | nein | ja | ja | teils |
| Veloster FS | 2011 bis 2018 | ja | ja | nein | ja | ja | ja | teils |
| Matrix FC | 2001 bis 2010 | ja | ja | nein | nein | ja | ja | teils |
| Trajet FO | 2000 bis 2008 | ja | ja | nein | nein | ja | ja | nein |
| H-1 A1 | 1997 bis 2007 | ja | nein | nein | nein |  | ja | nein |
| H-1 TQ | 2007 bis 2021 | ja | teils | nein | nein | ja | ja | teils |
| Staria US4 | ab 2021 | ja | ja | nein | ja | ja | ja | teils |
| Galloper I | 1991 bis 2003 | ja | teils | nein | nein |  | ja | nein |
| Terracan HP | 2001 bis 2007 | ja | teils | nein | nein |  | ja | nein |
| Santa Fe SM | 2000 bis 2006 | ja | teils | nein | ja |  | ja | teils |
| Santa Fe CM | 2006 bis 2012 | ja | teils | nein | ja | ja | ja | teils |
| Santa Fe DM | 2012 bis 2018 | ja | ja | nein | ja | ja | ja | teils |
| Santa Fe TM | 2018 bis 2023 | ja | ja | nein | ja | ja | ja | teils |
| Santa Fe MX5 | ab 2023 | ja | ja | nein | ja | ja | ja | teils |
| Tucson JM | 2004 bis 2010 | ja | teils | nein | ja | ja | ja | ja |
| ix35 LM | 2009 bis 2015 | ja | ja | nein | nein | ja | ja | ja |
| Tucson TL | 2015 bis 2020 | ja | ja | nein | ja | ja | ja | ja |
| Tucson NX4 | ab 2020 | ja | ja | nein | ja | ja | ja | ja |
| Kona OS | 2017 bis 2023 | ja | ja | nein | ja | ja | ja | ja |
| Kona SX2 | ab 2023 | ja | ja | nein | ja | ja | ja | teils |
| Ioniq AE | 2016 bis 2022 | ja | ja | nein | ja | ja | ja | teils |
| Ioniq 5 NE | ab 2021 | ja | ja |  | ja | ja | ja | teils |
| Ioniq 6 CE | ab 2022 | ja | ja |  | ja | ja | ja | teils |
| Inster AX1 | ab 2024 | ja | ja |  | nein | ja | ja | teils |
| Palisade LX2 | 2018 bis 2025 | ja | teils | nein | ja | ja | ja | teils |
| Palisade II | ab 2026 | ja | nein | nein | ja | ja | ja | nein |
| Santa Cruz NX4a | ab 2021 | ja | teils | nein | ja | ja | ja | teils |
| Genesis Coupe BK | 2008 bis 2016 | ja | nein | nein | nein | ja | ja | teils |
| Accent IV | 2012 bis 2017 | ja | nein | nein | ja | ja | ja | nein |
| Accent V | 2018 bis 2022 | ja | nein | nein | ja | ja | ja | nein |
| Venue I | ab 2020 | ja | ja | nein | ja | ja | ja | nein |
| Genesis I | 2009 bis 2014 | ja | nein | nein | ja | ja | ja | nein |
| Genesis II | 2015 bis 2016 | ja | nein | nein | ja | ja | ja | nein |
| Genesis Coupe I | 2010 bis 2016 | nein | nein | nein | nein | ja | ja | nein |
| Veracruz I | 2007 bis 2012 | ja | teils | nein | ja | ja | ja | nein |
| Equus I | 2011 bis 2016 | ja | nein | nein | nein | ja | ja | nein |
| Ioniq 9 I | ab 2025 | ja | ja |  | ja | ja | ja | teils |
| Ioniq 3 I | ab 2026 | nein | ja |  | nein | ja | ja | nein |
| Nexo I | ab 2018 | ja | ja |  | nein | ja | ja | nein |
| HB20 I | 2012 bis 2019 | nein | nein | nein | ja | ja | ja | nein |
| HB20 II | ab 2019 | nein | nein | nein | ja | ja | ja | nein |
| Entourage I | 2006 bis 2009 | ja | nein | nein | nein | ja | ja | nein |
| Stellar I | 1983 bis 1992 | ja | nein | nein |  |  |  |  |
| Sonata Y1 | 1985 bis 1988 | nein | nein | nein |  |  |  |  |
| Grandeur L | 1986 bis 1992 | ja | nein | nein |  |  |  |  |
| Grandeur LX | 1992 bis 1998 | ja | nein | nein |  |  |  |  |
| Grandeur HG | 2011 bis 2017 | ja | nein | nein | ja | ja | ja | nein |
| Grandeur IG | 2016 bis 2022 | ja | nein | nein | ja | ja | ja | nein |
| Grandeur GN7 | ab 2022 | ja | nein | nein | ja | ja | ja | nein |
| Dynasty LX | 1996 bis 2005 | nein | nein | nein | nein |  | ja | nein |
| Equus LZ | 1999 bis 2009 | nein | nein | nein | nein | ja | ja | nein |
| Scoupe I | 1990 bis 1995 | ja | nein | nein |  |  |  |  |
| Accent BN7 | ab 2023 | nein | nein | nein | ja | ja | ja | nein |
| Santro AH2 | 2018 bis 2022 | nein | nein | nein | nein | ja | ja | nein |
| Eon HA | 2011 bis 2019 | nein | nein | nein | nein | ja | ja | nein |
| Xcent BA | 2014 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| Aura AI3 | ab 2020 | nein | nein | nein | nein | ja | ja | nein |
| Exter AI3 | ab 2023 | nein | nein | nein | nein | ja | ja | nein |
| Creta GS | 2014 bis 2021 | ja | nein | nein | nein | ja | ja | nein |
| Creta SU2 | ab 2019 | nein | nein | nein | nein | ja | ja | nein |
| Alcazar SU2i | ab 2021 | nein | nein | nein | nein | ja | ja | nein |
| Venue QU2 | ab 2025 | nein | nein | nein | ja | ja | ja | nein |
| Stargazer KS | ab 2022 | nein | nein | nein | nein | ja | ja | nein |
| Custo KU | ab 2021 | nein | nein | nein | nein | ja | ja | nein |
| Celesta I | 2017 bis 2023 | nein | nein | nein | nein | ja | ja | nein |
| Reina CB | 2017 bis 2021 | nein | nein | nein | nein | ja | ja | nein |
| Mistra CF | 2013 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| Mistra DU2 | 2020 bis 2023 | nein | nein | nein | nein | ja | ja | nein |
| Lafesta SQ | 2018 bis 2025 | ja | nein | nein | nein | ja | ja | nein |
| Mufasa NU2 | ab 2023 | nein | nein | nein | nein | ja | ja | nein |
| Elexio OE1 | ab 2025 | nein | nein |  | nein | ja | ja | nein |
| ix35 NU | 2017 bis 2023 | nein | ja | nein | nein | ja | ja | nein |
| Casper AX1 | ab 2021 | nein | nein | nein | nein | ja | ja | nein |
| Aslan AG | 2014 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| Nexo NH2 | ab 2025 | nein | nein |  | nein | ja | ja | nein |
| Veloster JS | 2018 bis 2022 | ja | nein | nein | ja | ja | ja | nein |
| Santamo I | 1996 bis 2002 | nein | nein | nein | nein |  | ja | nein |
| H350 EU | ab 2014 | ja | nein | nein | nein | ja | ja | nein |
| ST1 I | ab 2024 | nein | nein |  | nein | ja | ja | nein |
| Elantra CN8 | ab 2026 | nein | nein | nein | ja | ja | ja | nein |
| Tucson NX5 | ab 2026 | nein | nein | nein | ja | ja | ja | nein |
| i20 BC4 | ab 2026 | nein | nein | nein | ja | ja | ja | nein |
| Porter I | 1977 bis 1981 | ja | nein | nein |  |  |  |  |
| Porter II | 1986 bis 1996 | ja | nein | nein |  |  |  |  |
| Porter III | 1996 bis 2004 | ja | nein | nein | nein |  | ja | nein |
| Porter HR | ab 2004 | ja | nein | nein | nein | ja | ja | nein |
| Grace I | 1986 bis 2004 | nein | nein | nein | nein |  | ja | nein |

</details>

<details><summary>ICH-X (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| K2 I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| K3 I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>IES (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 3CV I | 1983 bis 1989 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>IFA (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| F 8 I | 1949 bis 1955 |  | nein | nein |  |  |  |  |
| F 9 I | 1950 bis 1956 |  | nein | nein |  |  |  |  |
| P 70 I | 1955 bis 1959 |  | nein | nein |  |  |  |  |

</details>

<details><summary>IKA (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Bergantín I | 1960 bis 1962 |  | nein | nein |  |  |  |  |
| Estanciera I | 1957 bis 1970 |  | nein | nein |  |  |  |  |
| Torino I | 1966 bis 1981 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>IM (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| L6 I | ab 2024 | nein | nein |  | nein | nein | nein | nein |
| L7 I | ab 2022 | nein | nein |  | nein | nein | nein | nein |
| LS6 I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| LS7 I | ab 2022 | nein | nein |  | nein | nein | nein | nein |
| LS8 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| LS9 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Imperial (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Imperial III | 1967 bis 1968 |  | nein | nein |  |  |  |  |
| Imperial IV | 1969 bis 1973 |  | nein | nein |  |  |  |  |
| Imperial V | 1974 bis 1975 |  | nein | nein |  |  |  |  |
| Imperial I | 1955 bis 1956 |  | nein | nein |  |  |  |  |
| Imperial II | 1957 bis 1966 |  | nein | nein |  |  |  |  |
| Imperial VI | 1981 bis 1983 | nein | nein | nein |  |  |  |  |
| LeBaron I to V | 1957 bis 1975 |  | nein | nein |  |  |  |  |

</details>

<details><summary>IMV (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 1000 Mini I | 1970 bis 1972 |  | nein | nein |  |  |  |  |
| 1300 I | 1969 bis 1972 |  | nein | nein |  |  |  |  |
| 1500 / 1750 Maxi I | 1970 bis 1972 |  | nein | nein |  |  |  |  |
| Renault 4 I | 1973 bis 1992 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>INEOS (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Grenadier I | ab 2022 | ja | ja | nein | nein | nein | nein | teils |
| Grenadier Quartermaster I | ab 2023 | ja | nein | nein | nein | nein | nein | teils |

</details>

<details><summary>Infiniti (31)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Q45 G50 | 1990 bis 1996 | nein | nein | nein |  |  |  |  |
| Q45 Y33 | 1997 bis 2001 | ja | nein | nein | nein |  | ja | teils |
| Q45 F50 | 2002 bis 2006 | ja | nein | nein | nein |  | ja | teils |
| G20 P10 | 1991 bis 1996 | nein | nein | nein |  |  |  |  |
| I30 A32 | 1996 bis 1999 | ja | teils | nein | nein |  | ja | teils |
| G35 V35 | 2003 bis 2007 | ja | nein | nein | ja |  | ja | teils |
| G37 V36 | 2008 bis 2013 | ja | teils | nein | ja | ja | ja | teils |
| M Y50 | 2003 bis 2010 | ja | nein | nein | nein | ja | ja | teils |
| M Y51 | 2011 bis 2019 | ja | teils | nein | nein | ja | ja | teils |
| Q50 V37 | 2014 bis 2024 | ja | ja | nein | ja | ja | ja | teils |
| Q60 CV37 | 2016 bis 2022 | ja | ja | nein | ja | ja | ja | teils |
| FX S50 | 2003 bis 2008 | ja | nein | nein | ja | ja | ja | teils |
| FX S51 | 2009 bis 2017 | ja | ja | nein | ja | ja | ja | teils |
| EX J50 | 2008 bis 2017 | ja | teils | nein | nein | ja | ja | teils |
| QX50 J55 | 2018 bis 2025 | ja | nein | nein | ja | ja | ja | teils |
| QX56 JA60 | 2004 bis 2010 | ja | nein | nein | nein | ja | ja | teils |
| QX80 Z62 | 2011 bis 2024 | ja | nein | nein | teils | ja | ja | teils |
| QX80 Z63 | ab 2025 | ja | nein | nein | ja | ja | ja | teils |
| QX60 L50 | 2013 bis 2020 | ja | nein | nein | ja | ja | ja | teils |
| QX60 L51 | ab 2021 | ja | nein | nein | ja | ja | ja | teils |
| Q30 H15 | 2015 bis 2019 | ja | ja | nein | nein | ja | ja | teils |
| QX55 I | 2022 bis 2025 | ja | ja | nein | ja | ja | ja | nein |
| QX65 I | ab 2027 | nein | ja | nein | nein | ja | ja | nein |
| I30 A33 | 2000 bis 2001 | ja | nein | nein | nein |  | ja | nein |
| I35 A33 | 2002 bis 2004 | ja | nein | nein | nein |  | ja | nein |
| QX4 R50 | 1997 bis 2003 | ja | nein | nein | nein |  | ja | nein |
| G20 P11 | 1999 bis 2002 | nein | nein | nein | nein |  | ja | nein |
| J30 Y32 | 1993 bis 1997 | nein | nein | nein | nein |  | ja | nein |
| M30 F31 | 1990 bis 1992 | nein | nein | nein |  |  |  |  |
| M45 Y34 | 2003 bis 2004 | ja | nein | nein | nein |  | ja | nein |
| ESQ F15 | 2014 bis 2019 | nein | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Innocenti (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 950 Sport I | 1960 bis 1969 |  | nein | nein |  |  |  |  |
| Mini Bertone | 1974 bis 1993 | nein | nein | nein |  |  |  |  |
| Mini Minor I | 1965 bis 1975 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Inokom (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Atos MX | 2002 bis 2011 | nein | nein | nein | nein | nein | nein | nein |
| Elantra I | 2012 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Getz TB | 2006 bis 2011 | nein | nein | nein | nein | nein | nein | nein |
| Matrix FC | 2004 bis 2010 | nein | nein | nein | nein | nein | nein | nein |
| Permas I | 1998 bis 2004 | nein | nein | nein | nein |  | nein | nein |
| Santa Fe II | 2007 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| i10 PA | 2008 bis 2018 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Intermeccanica (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Indra I | 1971 bis 1975 |  | nein | nein |  |  |  |  |
| Italia I | 1968 bis 1970 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Isdera (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Imperator 108i I | 1984 bis 2001 | nein | nein | nein |  |  |  |  |
| Spyder I | 1983 bis 1992 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Iso (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Fidia I | 1967 bis 1974 |  | nein | nein |  |  |  |  |
| Grifo I | 1964 bis 1974 |  | nein | nein |  |  |  |  |
| Isetta I | 1953 bis 1955 |  | nein | nein |  |  |  |  |
| Lele I | 1969 bis 1974 |  | nein | nein |  |  |  |  |
| Rivolta IR 300 | 1962 bis 1970 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Isuzu (50)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Piazza JR | 1981 bis 1992 | ja | teils | nein |  |  |  |  |
| Gemini JT | 1985 bis 1990 | nein | ja | nein |  |  |  |  |
| Trooper UBS1 | 1981 bis 1991 | ja | nein | nein |  |  |  |  |
| Trooper UBS2 | 1991 bis 2002 | ja | nein | nein | nein |  | ja | nein |
| Pick-up TF | 1988 bis 2002 | ja | nein | nein | nein |  | ja | nein |
| D-Max I | 2002 bis 2012 | ja | nein | nein | nein | nein | ja | nein |
| D-Max II | 2012 bis 2020 | ja | ja | nein | nein | nein | ja | teils |
| D-Max III | ab 2020 | ja | ja | nein | nein | nein | ja | teils |
| Grafter N35 | ab 2009 | nein | nein | nein | nein | nein | ja | nein |
| Rodeo UE | 1998 bis 2004 | ja | nein | nein | nein |  | ja | teils |
| Ascender I | 2003 bis 2008 | ja | teils | nein | nein | nein | ja | teils |
| Amigo I | 1989 bis 1994 | nein | nein | nein |  |  |  |  |
| Amigo II | 1998 bis 2004 | nein | nein | nein | nein |  | ja | nein |
| Rodeo I | 1990 bis 1997 | nein | nein | nein | nein |  | ja | nein |
| VehiCROSS I | 1997 bis 2001 | ja | nein | nein | nein |  | ja | nein |
| Axiom I | 2001 bis 2004 | nein | nein | nein | nein |  | ja | nein |
| Hombre I | 1996 bis 2000 | nein | nein | nein | nein |  | ja | nein |
| i-Series I | 2005 bis 2008 | nein | nein | nein | nein | nein | ja | nein |
| Oasis I | 1996 bis 1999 | nein | nein | nein | nein |  | ja | nein |
| Minx Hillman | 1953 bis 1964 |  | nein | nein |  |  |  |  |
| Bellel I | 1961 bis 1967 |  | nein | nein |  |  |  |  |
| Bellett I | 1963 bis 1973 |  | nein | nein |  |  |  |  |
| Florian I | 1967 bis 1983 | nein | nein | nein |  |  |  |  |
| 117 Coupé PA | 1968 bis 1981 | nein | nein | nein |  |  |  |  |
| Statesman de Ville HQ | 1973 bis 1976 |  | nein | nein |  |  |  |  |
| Gemini PF | 1974 bis 1987 | nein | nein | nein |  |  |  |  |
| Gemini III | 1990 bis 1993 | nein | nein | nein |  |  |  |  |
| Gemini IV | 1993 bis 1997 | nein | nein | nein |  |  |  |  |
| Gemini V | 1997 bis 2000 | nein | nein | nein |  |  |  |  |
| Aska I | 1983 bis 1989 | nein | nein | nein |  |  |  |  |
| Aska II | 1990 bis 1993 | nein | nein | nein |  |  |  |  |
| Aska III | 1994 bis 1997 | nein | nein | nein |  |  |  |  |
| Aska IV | 1998 bis 2002 | nein | nein | nein |  |  |  |  |
| Vertex I | 1996 bis 2001 | nein | nein | nein |  |  |  |  |
| Piazza JT | 1991 bis 1993 | nein | nein | nein |  |  |  |  |
| Faster KB I | 1972 bis 1980 |  | nein | nein |  |  |  |  |
| Faster KB II | 1980 bis 1994 | nein | nein | nein |  |  |  |  |
| MU I | 1989 bis 1998 | nein | nein | nein | nein |  | ja | nein |
| MU II | 1998 bis 2005 | ja | nein | nein | nein |  | ja | nein |
| MU-7 510 | 2004 bis 2013 | nein | nein | nein | nein | nein | ja | nein |
| MU-X RF | 2013 bis 2021 | ja | nein | nein | nein | nein | ja | nein |
| MU-X RJ | ab 2020 | ja | nein | nein | nein | nein | ja | nein |
| Panther I | 1991 bis 2000 | nein | nein | nein | nein |  | ja | nein |
| Panther II | 2000 bis 2020 | nein | nein | nein | nein | nein | ja | nein |
| Traga PHR54 | ab 2018 | nein | nein | nein | nein | nein | ja | nein |
| Fargo I | 1980 bis 1995 | ja | nein | nein |  |  |  |  |
| Fargo II | 1995 bis 2001 | nein | nein | nein |  |  |  |  |
| Filly E50 | 1997 bis 2002 | nein | nein | nein |  |  |  |  |
| Como E25 | 2001 bis 2012 | nein | nein | nein | nein | nein | ja | nein |
| Como E26 | ab 2012 | nein | nein | nein | nein | nein | ja | nein |

</details>

<details><summary>Italdesign (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Aztec I | 1988 bis 1992 | nein | nein | nein |  |  |  |  |
| Zerouno I | 2017 bis 2019 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Iveco (10)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Daily I | 1978 bis 1990 | ja | nein | nein |  |  |  |  |
| Daily II | 1990 bis 1999 | ja | nein | nein |  |  |  |  |
| Daily III | 1999 bis 2006 | ja | nein | nein | nein |  | nein | nein |
| Daily IV | 2006 bis 2011 | ja | nein | nein | nein | nein | nein | nein |
| Daily V | 2011 bis 2014 | ja | nein | nein | nein | nein | nein | nein |
| Daily VI | 2014 bis 2019 | ja | ja | nein | nein | nein | nein | nein |
| Daily VII | ab 2019 | ja | nein | nein | nein | nein | nein | nein |
| eJolly I | ab 2026 | nein | ja |  | nein | nein | nein | nein |
| eSuperJolly I | ab 2026 | nein | ja |  | nein | nein | nein | nein |
| Massif I | 2007 bis 2011 | ja | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>JAC (38)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| E30X I | ab 2024 | ja | nein |  | nein | nein | nein | nein |
| E-JS4 I | ab 2022 | ja | nein |  | nein | nein | nein | nein |
| A5 Plus I | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| Binyue I | 2008 bis 2012 | nein | nein | nein | nein | nein | nein | nein |
| Heyue I | ab 2011 | ja | nein | nein | nein | nein | nein | nein |
| Heyue A20 I | ab 2013 | ja | nein | nein | nein | nein | nein | nein |
| Heyue A30 I | ab 2012 | ja | nein | nein | nein | nein | nein | nein |
| Heyue Tongyue I | 2008 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| QX I | ab 2021 | ja | nein | nein | nein | nein | nein | nein |
| Refine A60 I | 2015 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Refine M2 I | 2011 bis 2018 | ja | nein | nein | nein | nein | nein | nein |
| Refine M3 I | ab 2014 | nein | nein | nein | nein | nein | nein | nein |
| Refine M4 I | ab 2016 | nein | nein | nein | nein | nein | nein | nein |
| Refine M5 I | 2002 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| Refine M5 II | 2011 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| Refine RF8 I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| Refine S2 I | ab 2015 | ja | nein | nein | nein | nein | nein | nein |
| Refine S3 I | ab 2013 | ja | nein | nein | nein | nein | nein | nein |
| Refine S4 I | 2018 bis 2022 | ja | nein | nein | nein | nein | nein | nein |
| Refine S5 I | 2013 bis 2019 | ja | nein | nein | nein | nein | nein | nein |
| Refine S7 I | 2017 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Rein I | 2007 bis 2013 | nein | nein | nein | nein | nein | nein | nein |
| Ruiling I | 2009 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| Sehol A5 I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| Sehol E10X I | ab 2021 | nein | nein |  | nein | nein | nein | nein |
| Sehol E20X I | 2018 bis 2022 | ja | nein |  | nein | nein | nein | nein |
| Sehol X4 I | ab 2020 | ja | nein | nein | nein | nein | nein | nein |
| Sehol X6 I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| Sehol X7 I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| Shuailing T6 I | ab 2015 | ja | nein | nein | nein | nein | nein | nein |
| Shuailing T8 I | ab 2018 | ja | nein | nein | nein | nein | nein | nein |
| Sunray I | ab 2010 | ja | nein | nein | nein | nein | nein | nein |
| T9 Ute I | ab 2020 | ja | nein | nein | nein | nein | nein | nein |
| V7 I | 2018 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| Van Baolu I | ab 2024 | nein | nein |  | nein | nein | nein | nein |
| X8 I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| Yiwei 3 I | ab 2023 | nein | nein |  | nein | nein | nein | nein |
| Yueyue I | 2010 bis 2019 | ja | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Jaecoo (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| J7 I | ab 2023 | ja | ja | nein | nein | nein | nein | teils |
| J8 I | ab 2024 | ja | ja | nein | nein | nein | nein | teils |
| J5 I | ab 2025 | ja | ja | nein | nein | nein | nein | teils |

</details>

<details><summary>Jaguar (17)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| XJ XJ40 | 1986 bis 1994 | ja | teils | nein |  |  |  |  |
| XJ X300 | 1994 bis 1997 | ja | teils | nein | nein |  | ja | nein |
| XJ X308 | 1997 bis 2003 | ja | teils | nein | nein |  | ja | nein |
| XJ X350 | 2003 bis 2009 | ja | ja | nein | nein | ja | ja | nein |
| XJ X351 | 2009 bis 2019 | ja | ja | nein | nein | ja | ja | nein |
| XJS I | 1975 bis 1996 | ja | ja | nein |  |  |  |  |
| XK X100 | 1996 bis 2006 | ja | teils | nein | nein |  | ja | nein |
| XK X150 | 2006 bis 2014 | ja | teils | nein | teils | ja | ja | nein |
| S-Type I | 1999 bis 2008 | ja | teils | nein | nein | ja | ja | nein |
| X-Type I | 2001 bis 2009 | ja | teils | nein | nein | ja | ja | nein |
| XF X250 | 2007 bis 2015 | ja | ja | nein | teils | ja | ja | nein |
| XF X260 | 2015 bis 2024 | ja | ja | nein | ja | ja | ja | nein |
| XE X760 | 2015 bis 2024 | ja | ja | nein | nein | ja | ja | nein |
| F-Type X152 | 2013 bis 2024 | ja | ja | nein | ja | ja | ja | nein |
| F-Pace X761 | ab 2016 | ja | ja | nein | teils | ja | ja | nein |
| E-Pace X540 | ab 2017 | ja | ja | nein | ja | ja | ja | nein |
| I-Pace X590 | ab 2018 | ja | ja |  | teils | ja | ja | nein |

</details>

<details><summary>JDM (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Abaca I | 2004 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Aloes I | 2008 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Roxsy I | 2011 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Typ 08 I | 2004 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Typ 97 I | 2000 bis 2008 | nein | nein | nein | nein | nein | nein | nein |
| Xheos I | 2013 bis 2017 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Jeep (42)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Cherokee XJ | 1984 bis 2001 | ja | ja | nein | ja |  | ja | nein |
| Wrangler YJ | 1987 bis 1995 | ja | nein | nein |  |  |  |  |
| Wrangler TJ | 1996 bis 2006 | ja | teils | nein | ja |  | ja | teils |
| Wrangler JK | 2007 bis 2018 | ja | ja | nein | ja | ja | ja | teils |
| Wrangler JL | ab 2018 | ja | ja | nein | ja | ja | ja | teils |
| Grand Cherokee ZJ | 1993 bis 1998 | ja | teils | nein | ja |  | ja | nein |
| Grand Cherokee WJ | 1999 bis 2004 | ja | nein | nein | ja |  | ja | teils |
| Grand Cherokee WK | 2005 bis 2010 | ja | teils | nein | ja | ja | ja | teils |
| Grand Cherokee WK2 | 2011 bis 2021 | ja | ja | nein | ja | ja | ja | teils |
| Grand Cherokee WL | ab 2021 | ja | ja | nein | ja | ja | ja | teils |
| Cherokee KJ | 2002 bis 2007 | ja | teils | nein | ja |  | ja | teils |
| Cherokee KK | 2008 bis 2012 | ja | teils | nein | ja | ja | ja | teils |
| Cherokee KL | 2014 bis 2023 | ja | ja | nein | ja | ja | ja | teils |
| Cherokee VI | ab 2026 | ja | nein | nein | nein | ja | ja | nein |
| Commander XK | 2006 bis 2010 | ja | ja | nein | nein | ja | ja | teils |
| Compass MK | 2007 bis 2016 | ja | teils | nein | ja | ja | ja | teils |
| Compass MP | ab 2017 | ja | ja | nein | ja | ja | ja | teils |
| Compass III | ab 2025 | ja | nein | nein | ja | ja | ja | nein |
| Renegade BU | ab 2014 | ja | ja | nein | ja | ja | ja | teils |
| Avenger I | ab 2023 | ja | ja | nein | ja | ja | ja | teils |
| Gladiator JT | ab 2019 | ja | teils | nein | ja | ja | ja | teils |
| Wagoneer WS | ab 2022 | ja | teils | nein | teils | ja | ja | teils |
| Recon I | ab 2026 | nein | nein |  | nein | ja | ja | nein |
| Wagoneer S I | ab 2024 | ja | nein |  | nein | ja | ja | nein |
| CJ-5 I | 1955 bis 1983 | nein | nein | nein |  |  |  |  |
| CJ-6 I | 1955 bis 1981 | nein | nein | nein |  |  |  |  |
| CJ-7 I | 1976 bis 1986 | ja | nein | nein |  |  |  |  |
| CJ-8 Scrambler | 1981 bis 1986 | ja | nein | nein |  |  |  |  |
| Jeepster Commando C101 | 1967 bis 1971 |  | nein | nein |  |  |  |  |
| Commando C104 | 1972 bis 1973 |  | nein | nein |  |  |  |  |
| Forward Control FC | 1956 bis 1965 |  | nein | nein |  |  |  |  |
| Gladiator (SJ) SJ | 1962 bis 1971 |  | nein | nein |  |  |  |  |
| Pickup J10 and J20 SJ | 1971 bis 1988 | nein | nein | nein |  |  |  |  |
| Wagoneer SJ | 1963 bis 1983 | nein | nein | nein |  |  |  |  |
| Wagoneer XJ | 1984 bis 1990 | ja | nein | nein |  |  |  |  |
| Grand Wagoneer SJ | 1984 bis 1991 | nein | nein | nein |  |  |  |  |
| Grand Wagoneer ZJ | 1993 bis 1993 | ja | nein | nein |  |  |  |  |
| Cherokee SJ | 1974 bis 1983 | ja | nein | nein |  |  |  |  |
| Comanche MJ | 1986 bis 1992 | ja | nein | nein |  |  |  |  |
| DJ DJ-3A to DJ-5M | 1955 bis 1984 | nein | nein | nein |  |  |  |  |
| Grand Commander K8 | 2018 bis 2022 | nein | nein | nein | nein | ja | ja | nein |
| Commander (Brazil) II | ab 2021 | nein | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Jetour (13)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Dashing I | ab 2022 | ja | nein | nein | nein | nein | nein | nein |
| T1 I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| T2 I | ab 2023 | ja | nein | nein | nein | nein | nein | nein |
| TX I | ab 2026 | nein | nein |  | nein | nein | nein | nein |
| X70 I | ab 2018 | ja | nein | nein | nein | nein | nein | nein |
| X70 II | ab 2020 | ja | nein | nein | nein | nein | nein | nein |
| X70L I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| X90 I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| X90 II | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| X95 I | 2019 bis 2024 | nein | nein | nein | nein | nein | nein | nein |
| Zongheng F700 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Zongheng G700 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| X50 I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Jetta (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| VA3 I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| VA7 I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| M6 I | ab 2026 | nein | nein |  | nein | nein | nein | nein |
| VS5 I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| VS7 I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| VS8 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Ji Yue (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 01 I | 2023 bis 2024 | nein | nein |  | nein | nein | nein | nein |
| 07 I | 2024 bis 2024 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>JMC (8)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Baodian I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| E-Fushun I | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| Teshun I | ab 2017 | nein | nein | nein | nein | nein | nein | nein |
| Yuhu I | ab 2012 | nein | nein | nein | nein | nein | nein | nein |
| Yuhu II | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Yuhu 7 I | ab 2017 | nein | nein | nein | nein | nein | nein | nein |
| Yusheng S330 I | 2016 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| Yusheng S350 I | 2010 bis 2024 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>JMEV (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| EV3 I | ab 2019 | nein | nein |  | nein | nein | nein | nein |
| Xiaoqilin I | ab 2022 | nein | nein |  | nein | nein | nein | nein |
| Yi I | ab 2021 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Joylong (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| A-series I | ab 2009 | nein | nein | nein | nein | nein | nein | nein |
| iFly I | ab 2014 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>JPX (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Montez I | 1994 bis 2001 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Kaipan (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 14 I | ab 2006 | nein | nein | nein | nein | nein | nein | nein |
| 47 I | 1997 bis 2006 | nein | nein | nein | nein |  | nein | nein |

</details>

<details><summary>Kaiser (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Darrin I | 1953 bis 1954 |  | nein | nein |  |  |  |  |
| Dragon I | 1953 bis 1953 |  | nein | nein |  |  |  |  |
| Frazer I | 1946 bis 1951 |  | nein | nein |  |  |  |  |
| Henry J I | 1950 bis 1954 |  | nein | nein |  |  |  |  |
| Jeep M715 I | 1967 bis 1969 |  | nein | nein |  |  |  |  |
| Special I and II | 1946 bis 1955 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Kaiyi (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Kunlun I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| Shiyue I | ab 2023 | nein | nein |  | nein | nein | nein | nein |
| Showjet I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| Xuandu I | ab 2021 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Kama (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Ruijie I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Kandi (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| K10 I | 2015 bis 2017 | nein | nein |  | nein | nein | nein | nein |
| K12 I | 2016 bis 2018 | nein | nein |  | nein | nein | nein | nein |
| K23 I | 2018 bis 2021 | nein | nein |  | nein | nein | nein | nein |
| K27 I | ab 2018 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Karma (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| GS-6 I | 2021 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Revero I | 2016 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Revero GT II | ab 2020 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Karsan (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| J10 I | 2010 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| Jest I | ab 2013 | nein | nein | nein | nein | nein | nein | nein |
| e-Jest I | ab 2018 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Kawei (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| W1 I | 2014 bis 2017 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Kewet (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| El-Jet I | 1991 bis 1998 | nein | nein |  |  |  |  |  |

</details>

<details><summary>Keyton (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| EX80 I | ab 2015 | nein | nein | nein | nein | nein | nein | nein |
| M70 I | ab 2014 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Kia (94)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Pride DA | 1987 bis 2000 | ja | ja | nein | nein |  | ja | nein |
| Sephia FA | 1992 bis 1997 | ja | teils | nein | nein |  | ja | nein |
| Shuma FB | 1997 bis 2004 | ja | ja | nein | nein |  | ja | nein |
| Rio DC | 2000 bis 2005 | ja | teils | nein | ja |  | ja | teils |
| Rio JB | 2005 bis 2011 | ja | nein | nein | ja | ja | ja | teils |
| Rio UB | 2011 bis 2017 | ja | nein | nein | ja | ja | ja | teils |
| Rio YB | 2017 bis 2023 | ja | ja | nein | ja | ja | ja | teils |
| Picanto SA | 2004 bis 2011 | ja | ja | nein | ja | ja | ja | teils |
| Picanto TA | 2011 bis 2017 | ja | teils | nein | ja | ja | ja | ja |
| Picanto JA | ab 2017 | ja | ja | nein | ja | ja | ja | ja |
| Cerato LD | 2003 bis 2008 | ja | teils | nein | ja | ja | ja | teils |
| Cerato TD | 2008 bis 2013 | ja | ja | nein | ja | ja | ja | teils |
| Cee'd ED | 2006 bis 2012 | ja | teils | nein | nein | ja | ja | ja |
| Cee'd JD | 2012 bis 2018 | ja | ja | nein | nein | ja | ja | ja |
| Ceed CD | ab 2018 | ja | ja | nein | teils | ja | ja | ja |
| XCeed CD | ab 2019 | ja | ja | nein | ja | ja | ja | teils |
| Carens FC | 1999 bis 2006 | ja | teils | nein | ja |  | ja | nein |
| Carens UN | 2006 bis 2013 | ja | teils | nein | ja | ja | ja | teils |
| Carens RP | 2013 bis 2019 | ja | ja | nein | ja | ja | ja | teils |
| Venga YN | 2009 bis 2019 | ja | ja | nein | nein | ja | ja | teils |
| Soul AM | 2008 bis 2014 | ja | teils | nein | ja | ja | ja | teils |
| Soul PS | 2014 bis 2019 | ja | ja | nein | ja | ja | ja | teils |
| Soul SK3 | ab 2019 | ja | ja |  | ja | ja | ja | teils |
| Sportage NB-7 | 1993 bis 2004 | ja | nein | nein | ja |  | ja | nein |
| Sportage KM | 2004 bis 2010 | ja | teils | nein | ja | ja | ja | teils |
| Sportage SL | 2010 bis 2016 | ja | ja | nein | ja | ja | ja | ja |
| Sportage QL | 2016 bis 2021 | ja | ja | nein | ja | ja | ja | ja |
| Sportage NQ5 | ab 2021 | ja | ja | nein | ja | ja | ja | ja |
| Sorento BL | 2002 bis 2009 | ja | teils | nein | ja | ja | ja | teils |
| Sorento XM | 2009 bis 2014 | ja | teils | nein | ja | ja | ja | teils |
| Sorento UM | 2014 bis 2020 | ja | ja | nein | ja | ja | ja | teils |
| Sorento MQ4 | ab 2020 | ja | ja | nein | ja | ja | ja | teils |
| Carnival UP | 1998 bis 2006 | ja | teils | nein | ja |  | ja | nein |
| Carnival VQ | 2006 bis 2014 | ja | teils | nein | ja | ja | ja | teils |
| Carnival YP | 2014 bis 2020 | ja | nein | nein | ja | ja | ja | teils |
| Carnival KA4 | ab 2020 | ja | nein | nein | ja | ja | ja | teils |
| Magentis MS | 2000 bis 2005 | ja | teils | nein | nein |  | ja | teils |
| Magentis MG | 2005 bis 2010 | ja | teils | nein | nein | ja | ja | teils |
| Optima TF | 2010 bis 2015 | ja | ja | nein | ja | ja | ja | teils |
| Optima JF | 2015 bis 2020 | ja | ja | nein | ja | ja | ja | teils |
| K5 DL3 | ab 2020 | ja | teils | nein | ja | ja | ja | teils |
| Opirus GH | 2003 bis 2010 | ja | ja | nein | nein | ja | ja | teils |
| Niro DE | 2016 bis 2022 | ja | ja | nein | ja | ja | ja | ja |
| Niro SG2 | ab 2022 | ja | ja | nein | ja | ja | ja | teils |
| Stonic YB | ab 2017 | ja | ja | nein | ja | ja | ja | teils |
| Stinger CK | 2017 bis 2023 | ja | ja | nein | teils | ja | ja | teils |
| EV6 CV | ab 2021 | ja | ja |  | ja | ja | ja | teils |
| EV9 MV | ab 2023 | ja | ja |  | ja | ja | ja | teils |
| EV3 SV1 | ab 2024 | ja | ja |  | ja | ja | ja | teils |
| Telluride ON | 2019 bis 2026 | ja | ja | nein | teils | ja | ja | teils |
| Telluride II | ab 2027 | ja | nein | nein | ja | ja | ja | nein |
| Forte YD | 2013 bis 2018 | ja | nein | nein | ja | ja | ja | teils |
| Forte BD | 2018 bis 2024 | ja | nein | nein | ja | ja | ja | teils |
| Seltos I | 2021 bis 2026 | ja | nein | nein | ja | ja | ja | nein |
| Seltos II | ab 2026 | ja | nein | nein | ja | ja | ja | nein |
| Cadenza I | 2009 bis 2016 | ja | nein | nein | teils | ja | ja | nein |
| Cadenza II | 2017 bis 2020 | ja | nein | nein | ja | ja | ja | nein |
| EV4 I | ab 2025 | ja | ja |  | nein | ja | ja | teils |
| EV5 I | ab 2025 | ja | ja |  | nein | ja | ja | teils |
| EV2 I | ab 2026 | ja | ja |  | nein | ja | ja | nein |
| K4 I | ab 2025 | ja | ja | nein | ja | ja | ja | nein |
| PV5 I | ab 2025 | ja | ja |  | nein | ja | ja | nein |
| Sonet QY | ab 2020 | nein | nein | nein | ja | ja | ja | nein |
| Tasman TK | ab 2025 | ja | nein | nein | ja | ja | ja | nein |
| Concord I | 1987 bis 1995 | nein | nein | nein |  |  |  |  |
| Capital I | 1989 bis 1996 | nein | nein | nein |  |  |  |  |
| Avella I | 1994 bis 1999 | ja | nein | nein |  |  |  |  |
| Potentia I | 1992 bis 2002 | nein | nein | nein | nein |  | ja | nein |
| Enterprise I | 1998 bis 2002 | nein | nein | nein | nein |  | ja | nein |
| Elan I | 1996 bis 1999 | nein | nein | nein | nein |  | ja | nein |
| Clarus I | 1995 bis 2001 | ja | nein | nein |  |  |  |  |
| Joice I | 1999 bis 2002 | ja | teils | nein | nein |  | ja | nein |
| Retona I | 1998 bis 2003 | ja | nein | nein | nein |  | ja | nein |
| Mohave HM | 2008 bis 2024 | ja | nein | nein | nein | ja | ja | nein |
| K9 KH | 2012 bis 2018 | ja | nein | nein | nein | ja | ja | nein |
| K9 RJ | 2018 bis 2026 | ja | nein | nein | nein | ja | ja | nein |
| K8 GL3 | ab 2021 | nein | nein | nein | nein | ja | ja | nein |
| K3 BL7 | ab 2023 | nein | nein | nein | nein | ja | ja | nein |
| K4 PF | 2014 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| Pegas AB | ab 2017 | nein | nein | nein | nein | ja | ja | nein |
| Syros AY | ab 2025 | nein | nein | nein | nein | ja | ja | nein |
| KX3 KC | 2015 bis 2019 | nein | nein | nein | nein | ja | ja | nein |
| KX7 I | 2017 bis 2021 | nein | nein | nein | nein | ja | ja | nein |
| Ray TAM | ab 2011 | ja | nein | nein | nein | ja | ja | nein |
| Pregio I | 1995 bis 2006 | ja | nein | nein | nein |  | ja | nein |
| Carens KY | ab 2021 | nein | nein | nein | ja | ja | ja | nein |
| Rio QB | 2011 bis 2017 | ja | nein | nein | ja | ja | ja | nein |
| Rio FB | 2017 bis 2026 | ja | nein | nein | teils | ja | ja | nein |
| Sportage NP | ab 2018 | ja | nein | nein | ja | ja | ja | nein |
| PV7 LW1 | ab 2026 | nein | nein |  | nein | ja | ja | nein |
| Bongo I | 1980 bis 1994 | ja | nein | nein |  |  |  |  |
| Besta I | 1990 bis 1997 | ja | nein | nein |  |  |  |  |
| Bongo III | 1997 bis 2004 | ja | nein | nein | nein |  | ja | nein |
| Bongo PU | ab 2005 | ja | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>King Long (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Jockey I | ab 2014 | nein | nein | nein | nein | nein | nein | nein |
| Kairui I | ab 2018 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Kleinschnittger (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| F 125 I | 1950 bis 1957 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Koenigsegg (9)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Agera I | 2010 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| CC850 I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| CC8S I | 2002 bis 2003 | nein | nein | nein | nein |  | nein | nein |
| CCR I | 2004 bis 2006 | nein | nein | nein | nein |  | nein | nein |
| CCX I | 2006 bis 2010 | nein | nein | nein | nein | nein | nein | nein |
| Gemera I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Jesko I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| One:1 I | 2014 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| Regera I | 2016 bis 2022 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>KTM (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| X-Bow I | ab 2008 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Kyburz (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| DXP I | ab 2018 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>L'Automobile (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Ventura I | 1978 bis 1983 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Lada (9)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 2105 Klassik | 1980 bis 2012 | nein | ja | nein | nein | nein | nein | nein |
| Niva 2121 | ab 1977 | nein | ja | nein | nein | nein | nein | nein |
| Samara I | 1984 bis 2013 | nein | teils | nein | nein | nein | nein | nein |
| 110 I | 1995 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| Kalina I | 2004 bis 2018 | nein | teils | nein | nein | nein | nein | nein |
| Priora I | 2007 bis 2018 | nein | ja | nein | nein | nein | nein | nein |
| Granta I | ab 2011 | nein | teils | nein | nein | nein | nein | nein |
| Vesta I | ab 2015 | nein | ja | nein | nein | nein | nein | nein |
| Largus I | ab 2012 | nein | ja | nein | nein | nein | nein | nein |

</details>

<details><summary>Laforza (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Laforza I | 1989 bis 2003 | nein | nein | nein | nein |  | nein | nein |

</details>

<details><summary>Lamborghini (25)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Countach I | 1974 bis 1990 | nein | ja | nein |  |  |  |  |
| Diablo I | 1990 bis 2001 | nein | ja | nein | nein |  | nein | nein |
| Murciélago I | 2001 bis 2010 | ja | teils | nein | nein | nein | nein | nein |
| Gallardo I | 2003 bis 2013 | ja | ja | nein | nein | nein | nein | nein |
| Aventador I | 2011 bis 2022 | nein | ja | nein | nein | nein | nein | nein |
| Huracán I | 2014 bis 2024 | nein | ja | nein | nein | nein | nein | nein |
| Urus I | ab 2018 | nein | ja | nein | nein | nein | nein | nein |
| Revuelto I | ab 2023 | nein | ja | nein | nein | nein | nein | nein |
| Temerario I | ab 2026 | nein | ja | nein | nein | nein | nein | nein |
| 350 GT I | 1964 bis 1966 |  | nein | nein |  |  |  |  |
| 400 GT I | 1966 bis 1968 |  | nein | nein |  |  |  |  |
| Miura I | 1966 bis 1973 |  | nein | nein |  |  |  |  |
| Islero I | 1968 bis 1969 |  | nein | nein |  |  |  |  |
| Espada I | 1968 bis 1978 |  | nein | nein |  |  |  |  |
| Jarama I | 1970 bis 1976 |  | nein | nein |  |  |  |  |
| Urraco I | 1972 bis 1979 |  | nein | nein |  |  |  |  |
| Silhouette I | 1976 bis 1979 |  | nein | nein |  |  |  |  |
| Jalpa I | 1981 bis 1988 | nein | nein | nein |  |  |  |  |
| LM002 I | 1986 bis 1993 | nein | nein | nein |  |  |  |  |
| Reventón I | 2007 bis 2009 | nein | nein | nein | nein | nein | nein | nein |
| Veneno I | 2013 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| Centenario I | 2016 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Sián I | 2020 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Countach LPI 800-4 II | 2022 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Fenomeno I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Lancia (42)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Delta I | 1979 bis 1994 | ja | nein | nein |  |  |  |  |
| Prisma I | 1982 bis 1989 | ja | ja | nein |  |  |  |  |
| Y10 I | 1985 bis 1995 | nein | ja | nein |  |  |  |  |
| Thema I | 1984 bis 1994 | ja | ja | nein |  |  |  |  |
| Dedra I | 1989 bis 1999 | ja | teils | nein | nein |  | ja | nein |
| Delta II | 1993 bis 1999 | ja | teils | nein | nein |  | ja | nein |
| Kappa I | 1994 bis 2001 | ja | teils | nein | nein |  | ja | nein |
| Y I | 1995 bis 2003 | ja | teils | nein | nein |  | ja | nein |
| Zeta I | 1994 bis 2002 | ja | nein | nein | nein |  | ja | nein |
| Lybra I | 1999 bis 2005 | ja | teils | nein | nein |  | ja | nein |
| Thesis I | 2001 bis 2009 | ja | ja | nein | nein | ja | ja | nein |
| Phedra I | 2002 bis 2010 | ja | teils | nein | nein | ja | ja | nein |
| Ypsilon II | 2003 bis 2011 | ja | ja | nein | nein | ja | ja | nein |
| Musa I | 2004 bis 2012 | ja | ja | nein | nein | ja | ja | nein |
| Delta III | 2008 bis 2014 | ja | ja | nein | nein | ja | ja | nein |
| Ypsilon III | 2011 bis 2024 | ja | ja | nein | nein | ja | ja | nein |
| Ypsilon IV | ab 2024 | ja | ja | nein | nein | ja | ja | nein |
| Voyager I | 2011 bis 2015 | ja | nein | nein | nein | ja | ja | nein |
| Thema II | 2011 bis 2014 | ja | nein | nein | nein | ja | ja | nein |
| Astura I | 1931 bis 1939 |  | nein | nein |  |  |  |  |
| Artena I | 1931 bis 1942 |  | nein | nein |  |  |  |  |
| Augusta I | 1933 bis 1936 |  | nein | nein |  |  |  |  |
| Aprilia I | 1937 bis 1949 |  | nein | nein |  |  |  |  |
| Ardea I | 1939 bis 1953 |  | nein | nein |  |  |  |  |
| Aurelia I | 1950 bis 1958 |  | nein | nein |  |  |  |  |
| Appia I | 1953 bis 1963 |  | nein | nein |  |  |  |  |
| Flaminia I | 1957 bis 1970 |  | nein | nein |  |  |  |  |
| Flavia I | 1961 bis 1971 |  | nein | nein |  |  |  |  |
| Flavia II | 2012 bis 2014 | nein | ja | nein | nein | ja | ja | nein |
| Fulvia I | 1963 bis 1976 |  | nein | nein |  |  |  |  |
| 2000 I | 1971 bis 1975 |  | nein | nein |  |  |  |  |
| Beta I | 1972 bis 1984 | ja | nein | nein |  |  |  |  |
| Trevi I | 1980 bis 1984 | nein | nein | nein |  |  |  |  |
| Montecarlo I | 1975 bis 1981 | ja | nein | nein |  |  |  |  |
| Stratos I | 1973 bis 1978 |  | nein | nein |  |  |  |  |
| Gamma I | 1976 bis 1984 | nein | nein | nein |  |  |  |  |
| Rally 037 I | 1982 bis 1983 | nein | nein | nein |  |  |  |  |
| Delta S4 I | 1985 bis 1986 | nein | nein | nein |  |  |  |  |
| Jolly I | 1959 bis 1963 |  | nein | nein |  |  |  |  |
| Superjolly I | 1963 bis 1970 |  | nein | nein |  |  |  |  |
| Beta Autocarro | 1950 bis 1961 |  | nein | nein |  |  |  |  |
| Gamma L74 | ab 2026 | nein | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Land Rover (21)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Range Rover Classic | 1970 bis 1996 | ja | nein | nein |  |  |  |  |
| Range Rover P38A | 1994 bis 2002 | ja | teils | nein | ja |  | ja | nein |
| Range Rover L322 | 2002 bis 2012 | ja | ja | nein | ja | ja | ja | nein |
| Range Rover L405 | 2012 bis 2021 | ja | ja | nein | ja | ja | ja | nein |
| Range Rover L460 | ab 2021 | ja | ja | nein | ja | ja | ja | nein |
| Range Rover Sport L320 | 2005 bis 2013 | ja | ja | nein | nein | ja | ja | nein |
| Range Rover Sport L494 | 2013 bis 2022 | ja | ja | nein | nein | ja | ja | nein |
| Range Rover Sport L461 | ab 2022 | ja | ja | nein | nein | ja | ja | nein |
| Range Rover Evoque L538 | 2011 bis 2018 | ja | ja | nein | ja | ja | ja | nein |
| Range Rover Evoque L551 | ab 2018 | ja | ja | nein | ja | ja | ja | nein |
| Range Rover Velar L560 | ab 2017 | ja | ja | nein | ja | ja | ja | nein |
| Discovery I | 1989 bis 1998 | ja | nein | nein | ja |  | ja | nein |
| Discovery II | 1998 bis 2004 | ja | teils | nein | ja |  | ja | nein |
| Discovery 3 | 2004 bis 2009 | ja | nein | nein | ja | ja | ja | nein |
| Discovery 4 | 2009 bis 2016 | ja | ja | nein | ja | ja | ja | nein |
| Discovery 5 | ab 2017 | ja | ja | nein | ja | ja | ja | nein |
| Discovery Sport L550 | ab 2014 | ja | ja | nein | nein | ja | ja | nein |
| Freelander L314 | 1997 bis 2006 | ja | teils | nein | nein |  | ja | nein |
| Freelander L359 | 2006 bis 2014 | ja | nein | nein | nein | ja | ja | nein |
| Defender Classic | 1983 bis 2016 | ja | nein | nein | ja | ja | ja | nein |
| Defender L663 | ab 2019 | ja | ja | nein | ja | ja | ja | nein |

</details>

<details><summary>Landwind (9)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| CV7 I | 2007 bis 2011 | nein | nein | nein | nein | nein | nein | nein |
| CV9 I | 2006 bis 2011 | nein | nein | nein | nein | nein | nein | nein |
| Rongyao I | 2019 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| X2 I | 2017 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| X5 I | 2012 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| X6 I | ab 2001 | ja | nein | nein | nein | nein | nein | nein |
| X7 I | 2015 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| X8 I | 2009 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Xiaoyao I | 2017 bis 2021 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>LDV (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Convoy I | 1984 bis 2006 | nein | nein | nein | nein |  | nein | nein |
| Maxus I | 2004 bis 2009 | nein | nein | nein | nein | nein | nein | nein |
| Pilot I | 1996 bis 2005 | nein | nein | nein | nein |  | nein | nein |

</details>

<details><summary>Leapmotor (13)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| T03 I | ab 2020 | nein | ja |  | nein | nein | nein | teils |
| C10 I | ab 2023 | ja | ja | nein | nein | nein | nein | teils |
| B10 I | ab 2025 | ja | ja |  | nein | nein | nein | teils |
| C16 I | ab 2024 | nein | nein | nein | nein | nein | nein | teils |
| B05 I | ab 2026 | ja | ja |  | nein | nein | nein | nein |
| B03X I | ab 2026 | ja | ja |  | nein | nein | nein | nein |
| A05 I | ab 2026 | nein | nein |  | nein | nein | nein | nein |
| B01 I | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| C01 I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| C11 I | ab 2021 | ja | nein | nein | nein | nein | nein | nein |
| D19 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| D99 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| S01 I | 2019 bis 2021 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Leopaard (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Acuman I | 2011 bis 2012 | nein | nein | nein | nein | nein | nein | nein |
| CS3 I | 2019 bis 2020 | nein | nein |  | nein | nein | nein | nein |
| CS6 I | 2007 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| CS7 I | 2009 bis 2010 | nein | nein | nein | nein | nein | nein | nein |
| CT7 I | 2016 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Mattu I | 2017 bis 2020 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Lepas (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| L4 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Letin (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Mengo I | 2020 bis 2023 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>LEVC (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| L380 I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| VN5 I | ab 2020 | nein | ja | nein | nein | nein | nein | nein |

</details>

<details><summary>Lexus (48)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| LS XF10 | 1989 bis 1994 | nein | nein | nein |  |  |  |  |
| LS XF20 | 1994 bis 2000 | ja | nein | nein | ja |  | ja | nein |
| LS XF30 | 2000 bis 2006 | ja | nein | nein | ja |  | ja | teils |
| LS XF40 | 2006 bis 2017 | ja | ja | nein | ja | ja | ja | teils |
| LS XF50 | ab 2017 | ja | ja | nein | ja | ja | ja | teils |
| GS S140 | 1991 bis 1997 | nein | nein | nein | nein |  | ja | nein |
| GS S160 | 1997 bis 2005 | ja | ja | nein | nein |  | ja | teils |
| GS S190 | 2005 bis 2011 | ja | ja | nein | teils | ja | ja | teils |
| GS L10 | 2011 bis 2020 | ja | ja | nein | ja | ja | ja | teils |
| IS XE10 | 1998 bis 2005 | ja | teils | nein | ja |  | ja | teils |
| IS XE20 | 2005 bis 2013 | ja | nein | nein | ja | ja | ja | teils |
| IS XE30 | ab 2013 | ja | ja | nein | ja | ja | ja | teils |
| ES XV20 | 1996 bis 2001 | ja | nein | nein | ja |  | ja | teils |
| ES XV30 | 2001 bis 2006 | ja | nein | nein | ja |  | ja | teils |
| ES XV40 | 2006 bis 2012 | ja | nein | nein | ja | ja | ja | teils |
| ES XV60 | 2012 bis 2018 | ja | nein | nein | ja | ja | ja | teils |
| ES XZ10 | 2018 bis 2026 | ja | ja | nein | ja | ja | ja | teils |
| ES VIII | ab 2026 | ja | nein | nein | ja | ja | ja | nein |
| RX XU10 | 1998 bis 2003 | ja | teils | nein | teils |  | ja | teils |
| RX XU30 | 2003 bis 2009 | ja | ja | nein | ja | ja | ja | teils |
| RX AL10 | 2009 bis 2015 | ja | ja | nein | ja | ja | ja | teils |
| RX AL20 | 2015 bis 2022 | ja | ja | nein | ja | ja | ja | teils |
| RX ALA10 | ab 2022 | ja | ja | nein | ja | ja | ja | teils |
| NX AZ10 | 2014 bis 2021 | ja | ja | nein | ja | ja | ja | teils |
| NX AZ20 | ab 2021 | ja | ja | nein | ja | ja | ja | teils |
| UX ZA10 | ab 2018 | ja | ja | nein | teils | ja | ja | teils |
| CT A10 | 2011 bis 2022 | ja | ja | nein | ja | ja | ja | teils |
| LC Z100 | ab 2017 | ja | ja | nein | nein | ja | ja | teils |
| SC Z30 | 1991 bis 2000 | nein | nein | nein | nein |  | ja | nein |
| SC Z40 | 2001 bis 2010 | ja | ja | nein | nein | ja | ja | teils |
| GX J120 | 2002 bis 2009 | ja | nein | nein | teils | ja | ja | teils |
| GX J150 | 2009 bis 2023 | ja | nein | nein | ja | ja | ja | teils |
| GX J250 | ab 2024 | ja | nein | nein | ja | ja | ja | teils |
| LX J100 | 1998 bis 2007 | ja | nein | nein | nein |  | ja | teils |
| LX J200 | 2007 bis 2021 | ja | nein | nein | nein | ja | ja | teils |
| LX J300 | ab 2021 | ja | nein | nein | nein | ja | ja | teils |
| LBX I | ab 2023 | ja | ja | nein | nein | ja | ja | teils |
| RZ I | ab 2023 | ja | ja |  | ja | ja | ja | teils |
| LFA I | 2010 bis 2012 | nein | ja | nein | nein | ja | ja | teils |
| RC I | 2014 bis 2025 | ja | ja | nein | teils | ja | ja | nein |
| TX I | ab 2024 | ja | ja | nein | nein | ja | ja | nein |
| TZ I | ab 2027 | nein | ja |  | nein | ja | ja | nein |
| HS ANF10 | 2010 bis 2012 | ja | nein | nein | nein | ja | ja | nein |
| ES V20 | 1989 bis 1991 | ja | nein | nein |  |  |  |  |
| ES XV10 | 1991 bis 1996 | ja | nein | nein |  |  |  |  |
| LX J80 | 1995 bis 1997 | nein | nein | nein | nein |  | ja | nein |
| LM AH30 | 2020 bis 2023 | nein | nein | nein | nein | ja | ja | nein |
| LM AW10 | ab 2023 | nein | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Leyland Australia (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| P76 I | 1973 bis 1976 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Li Auto (12)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| L9 I | ab 2022 | ja | nein | nein | nein | nein | nein | teils |
| L8 I | ab 2022 | ja | nein | nein | nein | nein | nein | teils |
| L7 I | ab 2023 | ja | nein | nein | nein | nein | nein | teils |
| L6 I | ab 2024 | ja | ja | nein | nein | nein | nein | teils |
| MEGA I | ab 2024 | nein | ja |  | nein | nein | nein | teils |
| i6 I | ab 2025 | nein | ja |  | nein | nein | nein | nein |
| i8 I | ab 2025 | ja | nein |  | nein | nein | nein | nein |
| i9 I | ab 2026 | nein | nein |  | nein | nein | nein | nein |
| L6 II | ab 2026 | ja | nein | nein | nein | nein | nein | nein |
| L8 II | ab 2026 | ja | nein | nein | nein | nein | nein | nein |
| L9 II | ab 2026 | ja | nein | nein | nein | nein | nein | nein |
| One I | 2019 bis 2022 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Lifan (15)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 320 I | 2008 bis 2018 | ja | nein | nein | nein | nein | nein | nein |
| 520 I | 2006 bis 2012 | ja | nein | nein | nein | nein | nein | nein |
| 530 I | 2013 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| 620 I | 2008 bis 2018 | ja | nein | nein | nein | nein | nein | nein |
| 720 I | 2012 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| 820 I | 2015 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Foison I | 2011 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Lotto I | 2014 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| Maiwei I | 2016 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| X50 I | 2014 bis 2020 | ja | nein | nein | nein | nein | nein | nein |
| X60 I | 2011 bis 2018 | ja | nein | nein | nein | nein | nein | nein |
| X70 I | 2018 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| X80 I | 2017 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Xingshun I | 2011 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Xuanlang I | 2017 bis 2020 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Lightyear (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 0 I | 2022 bis 2023 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Ligier (21)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 162 Ambra I | 1995 bis 2005 | nein | nein | nein |  |  |  |  |
| Be Up I | 2002 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| IXO I | 2010 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| JS RC I | 2013 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| JS2 I | 1971 bis 1975 |  | nein | nein |  |  |  |  |
| JS20 I | 2000 bis 2005 | nein | nein | nein |  |  |  |  |
| JS28 I | 2004 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| JS30 I | 2005 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| JS4 I | 1980 bis 1987 | nein | nein | nein |  |  |  |  |
| JS50 I | ab 2013 | nein | nein | nein | nein | nein | nein | nein |
| JS60 I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| Myli I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Nova I | 2001 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Optima I | 1987 bis 1995 | nein | nein | nein |  |  |  |  |
| Optimax II | 2009 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Prima I | 1993 bis 2005 | nein | nein | nein |  |  |  |  |
| X-Too I | 2008 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| X-Too Max I | 2006 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| X-Too R I | 2008 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| X-Too RS I | 2009 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| X-Too S I | 2009 bis 2017 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Lincoln (54)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Town Car II | 1990 bis 1997 | ja | nein | nein | ja |  | ja | nein |
| Town Car III | 1998 bis 2011 | ja | nein | nein | ja | ja | ja | teils |
| Continental IX | 1995 bis 2002 | ja | nein | nein | nein |  | ja | nein |
| Continental X | 2017 bis 2020 | ja | nein | nein | ja | ja | ja | ja |
| LS I | 2000 bis 2006 | ja | ja | nein | nein |  | ja | teils |
| Navigator I | 1998 bis 2002 | ja | nein | nein | ja |  | ja | teils |
| Navigator II | 2003 bis 2006 | ja | nein | nein | ja |  | ja | teils |
| Navigator III | 2007 bis 2017 | ja | nein | nein | ja | ja | ja | teils |
| Navigator IV | ab 2018 | ja | nein | nein | ja | ja | ja | teils |
| MKZ I | 2006 bis 2012 | ja | nein | nein | ja | ja | ja | teils |
| MKZ II | 2013 bis 2020 | ja | nein | nein | ja | ja | ja | ja |
| MKX I | 2007 bis 2015 | ja | teils | nein | ja | ja | ja | teils |
| Nautilus I | 2016 bis 2023 | ja | ja | nein | teils | ja | ja | ja |
| Nautilus II | ab 2024 | ja | nein | nein | ja | ja | ja | nein |
| Aviator II | ab 2020 | ja | ja | nein | nein | ja | ja | teils |
| Corsair I | ab 2020 | ja | nein | nein | nein | ja | ja | teils |
| MKC I | 2015 bis 2019 | ja | nein | nein | ja | ja | ja | nein |
| MKS I | 2009 bis 2016 | ja | nein | nein | nein | ja | ja | nein |
| MKT I | 2010 bis 2019 | ja | nein | nein | nein | ja | ja | nein |
| Model K I | 1931 bis 1940 |  | nein | nein |  |  |  |  |
| Zephyr I | 1936 bis 1942 |  | nein | nein |  |  |  |  |
| H-Series I | 1946 bis 1948 |  | nein | nein |  |  |  |  |
| EL-Series I | 1949 bis 1951 |  | nein | nein |  |  |  |  |
| Custom I | 1941 bis 1942 |  | nein | nein |  |  |  |  |
| Cosmopolitan I | 1949 bis 1951 |  | nein | nein |  |  |  |  |
| Cosmopolitan II | 1952 bis 1954 |  | nein | nein |  |  |  |  |
| Capri I | 1952 bis 1955 |  | nein | nein |  |  |  |  |
| Capri II | 1956 bis 1957 |  | nein | nein |  |  |  |  |
| Capri III | 1958 bis 1959 |  | nein | nein |  |  |  |  |
| Premiere I | 1956 bis 1957 |  | nein | nein |  |  |  |  |
| Premiere II | 1958 bis 1960 |  | nein | nein |  |  |  |  |
| Continental I | 1940 bis 1948 |  | nein | nein |  |  |  |  |
| Continental II | 1956 bis 1957 |  | nein | nein |  |  |  |  |
| Continental III | 1958 bis 1960 |  | nein | nein |  |  |  |  |
| Continental IV | 1961 bis 1969 |  | nein | nein |  |  |  |  |
| Continental V | 1970 bis 1979 |  | nein | nein |  |  |  |  |
| Continental VI | 1980 bis 1980 |  | nein | nein |  |  |  |  |
| Continental VII | 1982 bis 1987 | ja | nein | nein |  |  |  |  |
| Continental VIII | 1988 bis 1994 | ja | nein | nein |  |  |  |  |
| Mark III | 1969 bis 1971 |  | nein | nein |  |  |  |  |
| Mark IV | 1972 bis 1976 |  | nein | nein |  |  |  |  |
| Mark V | 1977 bis 1979 |  | nein | nein |  |  |  |  |
| Mark VI | 1980 bis 1983 | nein | nein | nein |  |  |  |  |
| Mark VII | 1984 bis 1992 | nein | nein | nein |  |  |  |  |
| Mark VIII | 1993 bis 1998 | ja | nein | nein | nein |  | ja | nein |
| Versailles I | 1977 bis 1980 |  | nein | nein |  |  |  |  |
| Town Car I | 1981 bis 1989 | ja | nein | nein |  |  |  |  |
| Aviator I | 2003 bis 2005 | ja | nein | nein | nein |  | ja | nein |
| Blackwood I | 2002 bis 2003 | ja | nein | nein | nein |  | ja | nein |
| Mark LT I | 2006 bis 2008 | ja | nein | nein | nein | ja | ja | nein |
| Mark LT (Mexico) II | 2010 bis 2014 | nein | nein | nein | nein | ja | ja | nein |
| MKX II | 2016 bis 2018 | ja | nein | nein | ja | ja | ja | nein |
| Navigator V | ab 2025 | ja | nein | nein | ja | ja | ja | nein |
| Z (China) I | ab 2022 | nein | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Lingxi (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| L I | ab 2024 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Livan (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 7 I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Lloyd (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Arabella I | 1959 bis 1963 |  | nein | nein |  |  |  |  |
| LP 250 I | 1956 bis 1957 |  | nein | nein |  |  |  |  |
| LP 300 I | 1950 bis 1952 |  | nein | nein |  |  |  |  |
| LP 400 I | 1953 bis 1957 |  | nein | nein |  |  |  |  |
| LP 600 I | 1955 bis 1961 |  | nein | nein |  |  |  |  |
| LT I | 1952 bis 1961 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Lobini (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| H1 I | 2005 bis 2013 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Local Motors (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Rally Fighter I | 2010 bis 2016 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Lordstown (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Endurance I | 2022 bis 2023 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Lotus (29)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Esprit I | 1976 bis 2004 | ja | ja | nein | nein |  | nein | nein |
| Elan M100 | 1989 bis 1995 | ja | teils | nein |  |  |  |  |
| Elise S1 | 1996 bis 2001 | ja | ja | nein | nein |  | nein | nein |
| Elise S2 | 2001 bis 2011 | ja | ja | nein | nein | nein | nein | nein |
| Elise S3 | 2010 bis 2021 | ja | ja | nein | nein | nein | nein | nein |
| Evora I | 2009 bis 2021 | ja | ja | nein | nein | nein | nein | nein |
| Emira I | ab 2021 | ja | ja | nein | nein | nein | nein | nein |
| Eletre I | ab 2022 | ja | ja |  | nein | nein | nein | nein |
| Emeya I | ab 2024 | ja | ja |  | nein | nein | nein | nein |
| Mark VI I | 1952 bis 1957 |  | nein | nein |  |  |  |  |
| Seven I | 1957 bis 1973 |  | nein | nein |  |  |  |  |
| Eleven I | 1956 bis 1958 |  | nein | nein |  |  |  |  |
| Elite I | 1957 bis 1963 |  | nein | nein |  |  |  |  |
| Elite II | 1974 bis 1982 | nein | nein | nein |  |  |  |  |
| Elan I | 1962 bis 1973 |  | nein | nein |  |  |  |  |
| Elan +2 I | 1967 bis 1975 |  | nein | nein |  |  |  |  |
| Cortina I | 1963 bis 1970 |  | nein | nein |  |  |  |  |
| Europa I | 1966 bis 1975 |  | nein | nein |  |  |  |  |
| Europa S I | 2006 bis 2010 | ja | nein | nein | nein | nein | nein | nein |
| Eclat I | 1975 bis 1982 | nein | nein | nein |  |  |  |  |
| Excel I | 1982 bis 1992 | ja | nein | nein |  |  |  |  |
| Carlton I | 1990 bis 1992 | nein | nein | nein |  |  |  |  |
| 340R I | 2000 bis 2000 | nein | nein | nein |  |  |  |  |
| Exige S1 | 2000 bis 2001 | nein | nein | nein |  |  |  |  |
| Exige S2 | 2004 bis 2011 | ja | teils | nein | nein | nein | nein | nein |
| Exige S3 | 2012 bis 2021 | ja | ja | nein | nein | nein | nein | nein |
| 2-Eleven I | 2007 bis 2011 | ja | nein | nein | nein | nein | nein | nein |
| 3-Eleven I | 2015 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Evija I | ab 2023 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Lublin (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 3 I to III | 1993 bis 2007 | nein | nein | nein | nein |  | nein | nein |

</details>

<details><summary>Lucid (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Air I | ab 2021 | ja | ja |  | nein | nein | nein | nein |
| Gravity I | ab 2024 | nein | ja |  | nein | nein | nein | nein |

</details>

<details><summary>Luxeed (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| R7 I | ab 2024 | ja | nein | nein | nein | nein | nein | nein |
| RX I | ab 2026 | nein | nein |  | nein | nein | nein | nein |
| S7 I | ab 2023 | nein | nein |  | nein | nein | nein | nein |
| V9 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Luxgen (8)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| M7 I | 2009 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| S3 I | 2016 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| S5 I | 2012 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| U5 I | 2017 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| U6 I | 2013 bis 2026 | nein | nein | nein | nein | nein | nein | nein |
| U7 I | 2010 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| URX I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| n7 I | ab 2023 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Lynk & Co (12)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 01 I | ab 2017 | ja | ja | nein | nein | nein | nein | teils |
| 02 I | ab 2018 | nein | ja | nein | nein | nein | nein | teils |
| 03 I | ab 2018 | nein | teils | nein | nein | nein | nein | teils |
| 08 I | ab 2023 | nein | ja | nein | nein | nein | nein | teils |
| 05 I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| 06 I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| 07 I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| 09 I | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| 10 I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| 10 II | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| 900 I | ab 2025 | ja | nein | nein | nein | nein | nein | nein |
| Z20 I | ab 2024 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>M-Hero (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 917 I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| M817 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| X700 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Maextro (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| S800 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| V800 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Mahindra (37)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Thar II | ab 2020 | nein | teils | nein | nein | nein | nein | teils |
| XUV700 I | ab 2021 | ja | nein | nein | nein | nein | nein | teils |
| Scorpio-N I | ab 2022 | ja | nein | nein | nein | nein | nein | teils |
| XUV 3XO I | ab 2024 | ja | nein | nein | nein | nein | nein | teils |
| BE 6 I | ab 2025 | nein | ja |  | nein | nein | nein | teils |
| XEV 9e I | ab 2025 | nein | nein |  | nein | nein | nein | teils |
| CJ3A I | 1949 bis 1953 |  | nein | nein |  |  |  |  |
| CL CL 500 | 1994 bis 1996 | nein | nein | nein |  |  |  |  |
| CL CL 550 | 1996 bis 2005 | nein | nein | nein |  |  |  |  |
| Major I | 2004 bis 2010 | nein | nein | nein | nein | nein | nein | nein |
| Armada I | 1993 bis 2001 | nein | nein | nein |  |  |  |  |
| Maxx I | 2001 bis 2010 | nein | nein | nein | nein | nein | nein | nein |
| Bolero I | ab 2000 | nein | nein | nein | nein | nein | nein | nein |
| Scorpio I | ab 2002 | nein | nein | nein | nein | nein | nein | nein |
| Pikup I | ab 2006 | ja | nein | nein | nein | nein | nein | nein |
| Xylo I | 2009 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Verito I | 2007 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Verito Vibe I | 2013 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| REVAi I | 2001 bis 2012 | nein | nein |  | nein | nein | nein | nein |
| e2o I | 2013 bis 2017 | nein | nein |  | nein | nein | nein | nein |
| XUV500 I | 2011 bis 2021 | ja | nein | nein | nein | nein | nein | nein |
| Quanto I | 2012 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| TUV300 I | 2015 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Bolero Neo I | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| KUV100 I | 2016 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| Alturas G4 I | 2018 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Marazzo I | 2018 bis 2024 | nein | nein | nein | nein | nein | nein | nein |
| XUV300 I | 2019 bis 2024 | nein | nein | nein | nein | nein | nein | nein |
| XUV400 I | 2022 bis 2026 | nein | nein |  | nein | nein | nein | nein |
| Thar I | 2010 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Thar Roxx I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| Roxor I | ab 2018 | nein | nein | nein | nein | nein | nein | nein |
| Genio I | 2011 bis 2016 | ja | nein | nein | nein | nein | nein | nein |
| Maxximo I | 2010 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| Jeeto I | ab 2015 | nein | nein | nein | nein | nein | nein | nein |
| XEV 9S I | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| XUV 7XO I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Maico (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 500 I | 1955 bis 1958 |  | nein | nein |  |  |  |  |

</details>

<details><summary>MAN (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| TGE I | ab 2017 | nein | ja | nein | nein | nein | nein | nein |

</details>

<details><summary>Marcos (10)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| GT I | 1964 bis 1971 |  | nein | nein |  |  |  |  |
| Mantara I | 1992 bis 1997 | nein | nein | nein |  |  |  |  |
| Mantaray I | 1997 bis 2000 | nein | nein | nein | nein |  | nein | nein |
| Mantis I | 1970 bis 1971 |  | nein | nein |  |  |  |  |
| Mantis II | 1997 bis 2000 | nein | nein | nein | nein |  | nein | nein |
| Mantula I | 1983 bis 1993 | nein | nein | nein |  |  |  |  |
| Marcasite I | 2002 bis 2003 | nein | nein | nein | nein |  | nein | nein |
| Martina I | 1991 bis 1993 | nein | nein | nein |  |  |  |  |
| Mini Marcos I | 1965 bis 1975 |  | nein | nein |  |  |  |  |
| TSO I | 2004 bis 2007 | nein | nein | nein | nein |  | nein | nein |

</details>

<details><summary>Maserati (31)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Biturbo I | 1981 bis 1994 | ja | teils | nein |  |  |  |  |
| Ghibli II | 1992 bis 1997 | ja | ja | nein | nein |  | ja | nein |
| Quattroporte IV | 1994 bis 2001 | ja | ja | nein | nein |  | ja | nein |
| 3200 GT I | 1998 bis 2002 | ja | ja | nein | nein |  | ja | nein |
| Coupé I | 2001 bis 2007 | ja | ja | nein | nein |  | ja | nein |
| Quattroporte V | 2003 bis 2012 | ja | ja | nein | nein | nein | ja | nein |
| GranTurismo I | 2007 bis 2019 | ja | ja | nein | nein | nein | ja | nein |
| Quattroporte VI | 2013 bis 2023 | ja | ja | nein | nein | nein | ja | nein |
| Ghibli III | 2013 bis 2024 | ja | ja | nein | teils | nein | ja | nein |
| Levante I | 2016 bis 2024 | ja | ja | nein | nein | nein | ja | nein |
| MC20 I | ab 2020 | ja | ja | nein | nein | nein | ja | nein |
| Grecale I | ab 2022 | ja | ja | nein | nein | nein | ja | nein |
| GranTurismo II | ab 2023 | ja | ja | nein | nein | nein | ja | nein |
| A6 I | 1947 bis 1956 |  | nein | nein |  |  |  |  |
| 3500 GT I | 1957 bis 1964 |  | nein | nein |  |  |  |  |
| 5000 GT I | 1959 bis 1966 |  | nein | nein |  |  |  |  |
| Sebring I | 1962 bis 1969 |  | nein | nein |  |  |  |  |
| Mistral I | 1963 bis 1970 |  | nein | nein |  |  |  |  |
| Quattroporte I | 1963 bis 1969 |  | nein | nein |  |  |  |  |
| Mexico I | 1966 bis 1972 |  | nein | nein |  |  |  |  |
| Ghibli I | 1967 bis 1973 |  | nein | nein |  |  |  |  |
| Indy I | 1969 bis 1975 |  | nein | nein |  |  |  |  |
| Bora I | 1971 bis 1978 |  | nein | nein |  |  |  |  |
| Merak I | 1972 bis 1983 | nein | nein | nein |  |  |  |  |
| Khamsin I | 1974 bis 1982 | nein | nein | nein |  |  |  |  |
| Quattroporte II | 1976 bis 1978 |  | nein | nein |  |  |  |  |
| Kyalami I | 1976 bis 1983 | nein | nein | nein |  |  |  |  |
| Quattroporte III | 1979 bis 1990 | nein | nein | nein |  |  |  |  |
| Karif I | 1988 bis 1991 | nein | nein | nein |  |  |  |  |
| Shamal I | 1990 bis 1996 | ja | nein | nein |  |  |  |  |
| MC12 I | 2004 bis 2005 | nein | nein | nein | nein |  | ja | nein |

</details>

<details><summary>Mastretta (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| MXT I | 2011 bis 2014 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Matra (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Murena I | 1980 bis 1984 | nein | teils | nein |  |  |  |  |
| 530 I | 1967 bis 1973 |  | nein | nein |  |  |  |  |
| Bagheera I and II | 1973 bis 1980 |  | nein | nein |  |  |  |  |
| Djet I | 1962 bis 1968 |  | nein | nein |  |  |  |  |
| Rancho I | 1977 bis 1984 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Maxus (22)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Deliver 9 I | ab 2017 | ja | ja | nein | nein | nein | nein | teils |
| eDeliver 3 I | ab 2020 | ja | ja |  | nein | nein | nein | teils |
| eDeliver 9 I | ab 2021 | ja | ja |  | nein | nein | nein | teils |
| Mifa 9 I | ab 2021 | ja | nein |  | nein | nein | nein | teils |
| T60 I | ab 2017 | ja | nein | nein | nein | nein | nein | teils |
| T90 EV I | ab 2022 | ja | ja |  | nein | nein | nein | teils |
| Deliver 7 I | ab 2024 | ja | nein | nein | nein | nein | nein | nein |
| EV80 I | 2017 bis 2020 | ja | nein |  | nein | nein | nein | nein |
| V80 I | 2011 bis 2022 | ja | nein | nein | nein | nein | nein | nein |
| D90 I | ab 2017 | ja | nein | nein | nein | nein | nein | nein |
| Terron 9 I | ab 2025 | ja | nein | nein | nein | nein | nein | nein |
| Euniq 5 I | 2020 bis 2023 | ja | nein |  | nein | nein | nein | nein |
| eUniq 6 I | 2020 bis 2023 | ja | nein |  | nein | nein | nein | nein |
| D60 I | 2019 bis 2024 | nein | nein | nein | nein | nein | nein | nein |
| Dana V1 I | ab 2024 | ja | nein | nein | nein | nein | nein | nein |
| G10 I | ab 2014 | ja | nein | nein | nein | nein | nein | nein |
| G20 I | 2019 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| G50 I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| G70 I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| G90 I | ab 2022 | ja | nein | nein | nein | nein | nein | nein |
| T90 I | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| V70 I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Maybach (8)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 57/62 W240 | 2002 bis 2012 | ja | nein | nein | nein | ja | ja | nein |
| W 6 W 6 | 1931 bis 1935 |  | nein | nein |  |  |  |  |
| Zeppelin DS 7 DS 7 | 1930 bis 1934 |  | nein | nein |  |  |  |  |
| Zeppelin DS 8 DS 8 | 1930 bis 1939 |  | nein | nein |  |  |  |  |
| DSH DSH | 1934 bis 1937 |  | nein | nein |  |  |  |  |
| SW 35 SW | 1935 bis 1936 |  | nein | nein |  |  |  |  |
| SW 38 SW | 1936 bis 1939 |  | nein | nein |  |  |  |  |
| SW 42 SW | 1939 bis 1941 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Mazda (174)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 323 BD | 1980 bis 1985 | ja | nein | nein |  |  |  |  |
| 323 BF | 1985 bis 1989 | ja | nein | nein |  |  |  |  |
| 323 BG | 1989 bis 1994 | ja | nein | nein |  |  |  |  |
| 323 BA | 1994 bis 1998 | ja | nein | nein | nein |  | ja | nein |
| 323 BJ | 1998 bis 2003 | ja | teils | nein | nein |  | ja | nein |
| 3 BK | 2003 bis 2009 | ja | nein | nein | teils | ja | ja | ja |
| 3 BL | 2009 bis 2013 | ja | ja | nein | ja | ja | ja | ja |
| 3 BM | 2013 bis 2018 | ja | ja | nein | ja | ja | ja | ja |
| 3 BP | ab 2019 | ja | ja | nein | ja | ja | ja | ja |
| 626 GC | 1982 bis 1987 | ja | nein | nein |  |  |  |  |
| 626 GD | 1987 bis 1992 | ja | nein | nein |  |  |  |  |
| 626 GE | 1991 bis 1997 | ja | nein | nein | nein |  | ja | nein |
| 626 GF | 1997 bis 2002 | ja | teils | nein | nein |  | ja | nein |
| 6 GG | 2002 bis 2008 | ja | teils | nein | teils | ja | ja | teils |
| 6 GH | 2007 bis 2013 | ja | teils | nein | ja | ja | ja | teils |
| 6 GJ | 2012 bis 2024 | ja | ja | nein | ja | ja | ja | teils |
| 6e I | ab 2025 | ja | ja |  | nein | ja | ja | teils |
| 121 DB | 1991 bis 1996 | ja | nein | nein |  |  |  |  |
| 121 Fiesta | 1996 bis 2003 | ja | teils | nein | nein |  | ja | nein |
| Demio DW | 1998 bis 2003 | ja | ja | nein | nein |  | ja | nein |
| 2 DY | 2003 bis 2007 | ja | nein | nein | ja |  | ja | teils |
| 2 DE | 2007 bis 2014 | ja | ja | nein | ja | ja | ja | teils |
| 2 DJ | ab 2014 | ja | ja | nein | ja | ja | ja | teils |
| 2 Hybrid XP210 | ab 2022 | ja | ja | nein | nein | ja | ja | teils |
| MX-5 NA | 1989 bis 1998 | ja | nein | nein | ja |  | ja | nein |
| MX-5 NB | 1998 bis 2005 | ja | ja | nein | ja |  | ja | nein |
| MX-5 NC | 2005 bis 2015 | ja | ja | nein | ja | ja | ja | teils |
| MX-5 ND | ab 2015 | ja | ja | nein | ja | ja | ja | teils |
| RX-7 SA22C | 1978 bis 1985 | ja | nein | nein |  |  |  |  |
| RX-7 FC | 1985 bis 1992 | ja | nein | nein |  |  |  |  |
| RX-7 FD | 1992 bis 2002 | ja | nein | nein | nein |  | ja | nein |
| RX-8 SE3P | 2003 bis 2012 | ja | ja | nein | nein | ja | ja | teils |
| MX-3 EC | 1991 bis 1998 | ja | ja | nein | nein |  | ja | nein |
| MX-6 GE | 1991 bis 1997 | ja | teils | nein | nein |  | ja | nein |
| Xedos 6 CA | 1992 bis 1999 | ja | teils | nein | nein |  | ja | nein |
| Xedos 9 TA | 1993 bis 2002 | ja | ja | nein | nein |  | ja | nein |
| Premacy CP | 1999 bis 2005 | ja | teils | nein | nein |  | ja | nein |
| 5 CR | 2005 bis 2010 | ja | nein | nein | ja | ja | ja | teils |
| 5 CW | 2010 bis 2015 | ja | ja | nein | ja | ja | ja | teils |
| CX-7 ER | 2006 bis 2012 | ja | ja | nein | teils | ja | ja | teils |
| CX-5 KE | 2012 bis 2017 | ja | ja | nein | teils | ja | ja | ja |
| CX-5 KF | 2017 bis 2026 | ja | ja | nein | ja | ja | ja | ja |
| CX-5 III | ab 2026 | ja | nein | nein | ja | ja | ja | nein |
| CX-3 DK | 2015 bis 2022 | ja | ja | nein | ja | ja | ja | teils |
| CX-30 DM | ab 2019 | ja | ja | nein | teils | ja | ja | teils |
| CX-60 KH | ab 2022 | ja | ja | nein | ja | ja | ja | teils |
| CX-80 KL | ab 2024 | ja | ja | nein | nein | ja | ja | teils |
| MX-30 DR | ab 2020 | ja | ja | nein | ja | ja | ja | teils |
| BT-50 UN | 2006 bis 2011 | ja | nein | nein | ja | ja | ja | nein |
| BT-50 UP | 2011 bis 2020 | ja | nein | nein | ja | ja | ja | nein |
| BT-50 TF | ab 2020 | ja | nein | nein | ja | ja | ja | nein |
| B-Serie UF | 1985 bis 1998 | ja | nein | nein |  |  |  |  |
| CX-6e I | ab 2026 | ja | ja | nein | nein | ja | ja | nein |
| Tribute I | 2000 bis 2006 | ja | teils | nein | ja |  | ja | teils |
| Tribute II | 2007 bis 2011 | ja | nein | nein | ja | ja | ja | teils |
| CX-9 TB | 2006 bis 2015 | ja | nein | nein | ja | ja | ja | teils |
| CX-9 TC | 2016 bis 2023 | ja | nein | nein | ja | ja | ja | teils |
| CX-50 I | ab 2022 | ja | ja | nein | teils | ja | ja | teils |
| CX-90 I | ab 2023 | ja | nein | nein | ja | ja | ja | teils |
| Protegé BJ | 1999 bis 2003 | ja | nein | nein | nein |  | ja | teils |
| Millenia TA | 1995 bis 2002 | ja | ja | nein | nein |  | ja | teils |
| CX-70 I | ab 2025 | ja | nein | nein | ja | ja | ja | nein |
| B-Serie UN | 1998 bis 2006 | ja | nein | nein | ja |  | ja | nein |
| Rotary Pickup PA136 | 1974 bis 1977 |  | nein | nein |  |  |  |  |
| GLC FA | 1977 bis 1980 |  | nein | nein |  |  |  |  |
| GLC BD | 1981 bis 1985 | nein | nein | nein |  |  |  |  |
| B-Serie (USA) II | 1994 bis 1997 | ja | nein | nein | nein |  | ja | nein |
| B-Serie (USA) III | 1998 bis 2010 | ja | nein | nein | nein | ja | ja | nein |
| Navajo UN46 | 1991 bis 1994 | nein | nein | nein |  |  |  |  |
| K360 I | 1959 bis 1969 |  | nein | nein |  |  |  |  |
| R360 I | 1960 bis 1969 |  | nein | nein |  |  |  |  |
| B360 I | 1961 bis 1968 |  | nein | nein |  |  |  |  |
| Porter I | 1968 bis 1976 |  | nein | nein |  |  |  |  |
| Porter Cab KECA53 | 1969 bis 1976 |  | nein | nein |  |  |  |  |
| Porter Cab PC4D | 1977 bis 1989 | nein | nein | nein |  |  |  |  |
| Carol KPDA | 1962 bis 1970 |  | nein | nein |  |  |  |  |
| Chantez I | 1972 bis 1976 |  | nein | nein |  |  |  |  |
| Carol HB12/22/23 | 1998 bis 2004 | nein | nein | nein | nein |  | ja | nein |
| Carol HB24 | 2004 bis 2009 | nein | nein | nein | nein | ja | ja | nein |
| Carol HB25/35 | 2009 bis 2014 | nein | nein | nein | nein | ja | ja | nein |
| Carol HB36 | 2014 bis 2021 | nein | nein | nein | nein | ja | ja | nein |
| Carol HB37/97 | ab 2021 | nein | nein | nein | nein | ja | ja | nein |
| Scrum DG63 | 1999 bis 2013 | nein | nein | nein | nein | ja | ja | nein |
| Scrum DG16/DG17 | ab 2013 | nein | nein | nein | nein | ja | ja | nein |
| AZ-Wagon II | 1998 bis 2003 | nein | nein | nein | nein |  | ja | nein |
| AZ-Wagon III | 2003 bis 2008 | nein | nein | nein | nein | ja | ja | nein |
| AZ-Wagon IV | 2008 bis 2012 | nein | nein | nein | nein | ja | ja | nein |
| Flair I | 2012 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| Flair II | ab 2017 | nein | nein | nein | nein | ja | ja | nein |
| Flair Wagon I | 2012 bis 2013 | nein | nein | nein | nein | ja | ja | nein |
| Flair Wagon II | 2013 bis 2018 | nein | nein | nein | nein | ja | ja | nein |
| Flair Wagon III | 2017 bis 2023 | nein | nein | nein | nein | ja | ja | nein |
| Flair Wagon IV | ab 2023 | nein | nein | nein | nein | ja | ja | nein |
| Flair Crossover MS31/41 | 2014 bis 2019 | nein | nein | nein | nein | ja | ja | nein |
| Flair Crossover MS52/92 | ab 2020 | nein | nein | nein | nein | ja | ja | nein |
| AZ-Offroad I | 1998 bis 2014 | nein | nein | nein | nein | ja | ja | nein |
| Laputa I | 1999 bis 2006 | nein | nein | nein | nein |  | ja | nein |
| Spiano I | 2002 bis 2008 | nein | nein | nein | nein | ja | ja | nein |
| Familia I | 1963 bis 1968 |  | nein | nein |  |  |  |  |
| Familia FA2 | 1967 bis 1973 |  | nein | nein |  |  |  |  |
| Familia FA3 | 1973 bis 1977 |  | nein | nein |  |  |  |  |
| Familia Pickup (Thailand) FA2 | 1967 bis 1999 | nein | nein | nein |  |  |  |  |
| 323 FA | 1977 bis 1980 |  | nein | nein |  |  |  |  |
| 323 Estate FA | 1978 bis 1986 | nein | nein | nein |  |  |  |  |
| 323 (Indonesia) FA | 1990 bis 1997 | nein | nein | nein |  |  |  |  |
| 323 (Colombia) BF | 1986 bis 2004 | nein | nein | nein |  |  |  |  |
| 323 (South Africa) BF | 1986 bis 2003 | nein | nein | nein |  |  |  |  |
| Allegro (Colombia) BA | 1995 bis 1999 | nein | nein | nein |  |  |  |  |
| Allegro (Colombia) BJ | 1998 bis 2008 | nein | nein | nein | nein | ja | ja | nein |
| Étude BF | 1987 bis 1989 | nein | nein | nein |  |  |  |  |
| Lantis CB | 1993 bis 1998 | nein | nein | nein |  |  |  |  |
| Familia Van Y10 | 1994 bis 1999 | nein | nein | nein |  |  |  |  |
| Familia Van Y11 | 1999 bis 2008 | nein | nein | nein | nein | ja | ja | nein |
| Familia Van Y12 | 2007 bis 2018 | nein | nein | nein | nein | ja | ja | nein |
| Familia Van XP160 | ab 2018 | nein | nein | nein | nein | ja | ja | nein |
| Grand Familia I | 1971 bis 1978 |  | nein | nein |  |  |  |  |
| RX-3 S102A/S124A | 1971 bis 1978 |  | nein | nein |  |  |  |  |
| 616 I | 1970 bis 1978 |  | nein | nein |  |  |  |  |
| RX-2 S122A | 1970 bis 1978 |  | nein | nein |  |  |  |  |
| 626 CB | 1978 bis 1982 | nein | nein | nein |  |  |  |  |
| 626 (South Africa) GC | 1983 bis 1993 | nein | nein | nein |  |  |  |  |
| 626 (Colombia) GF | 1997 bis 2006 | nein | nein | nein | nein |  | ja | nein |
| Capella CG | 1994 bis 1997 | nein | nein | nein |  |  |  |  |
| Capella Wagon GV | 1988 bis 1999 | nein | nein | nein |  |  |  |  |
| Persona MA | 1988 bis 1992 | nein | nein | nein |  |  |  |  |
| MX-6 GD | 1987 bis 1992 | ja | nein | nein |  |  |  |  |
| Luce SU/SV | 1966 bis 1973 |  | nein | nein |  |  |  |  |
| 929 LA2/LA3 | 1972 bis 1979 |  | nein | nein |  |  |  |  |
| RX-4 LA2 | 1972 bis 1979 |  | nein | nein |  |  |  |  |
| 929 LA4 | 1977 bis 1981 | nein | nein | nein |  |  |  |  |
| 929 Estate LA4 | 1979 bis 1988 | nein | nein | nein |  |  |  |  |
| Cosmo L10 | 1967 bis 1972 |  | nein | nein |  |  |  |  |
| Cosmo CD | 1975 bis 1981 | nein | nein | nein |  |  |  |  |
| Cosmo HB | 1981 bis 1989 | nein | nein | nein |  |  |  |  |
| Roadpacer I | 1975 bis 1977 |  | nein | nein |  |  |  |  |
| 121 DA | 1987 bis 1991 | ja | nein | nein |  |  |  |  |
| Verisa DC | 2004 bis 2015 | nein | nein | nein | nein | ja | ja | nein |
| Proceed Levante I | 1995 bis 1997 | nein | nein | nein |  |  |  |  |
| Proceed Levante II | 1997 bis 2000 | nein | nein | nein | nein |  | ja | nein |
| Proceed Marvie UV | 1991 bis 1999 | nein | nein | nein |  |  |  |  |
| B-Serie BUA61 | 1961 bis 1965 |  | nein | nein |  |  |  |  |
| B-Serie BUD61 | 1965 bis 1977 |  | nein | nein |  |  |  |  |
| B-Serie PE/UC/UD | 1977 bis 1985 | nein | nein | nein |  |  |  |  |
| Bongo I | 1966 bis 1975 |  | nein | nein |  |  |  |  |
| Bongo BA2 | 1977 bis 1983 | nein | nein | nein |  |  |  |  |
| Bongo SS/SE | 1983 bis 1999 | ja | nein | nein |  |  |  |  |
| Bongo SK/SL | 1999 bis 2020 | ja | nein | nein | nein | ja | ja | nein |
| Bongo S403 | ab 2020 | nein | nein | nein | nein | ja | ja | nein |
| Bongo Brawny SR/SD | 1983 bis 1999 | ja | nein | nein |  |  |  |  |
| Bongo Brawny SK | 1999 bis 2010 | ja | nein | nein | nein | ja | ja | nein |
| Bongo Brawny H200 | ab 2019 | nein | nein | nein | nein | ja | ja | nein |
| Light Bus A/C | 1965 bis 1972 |  | nein | nein |  |  |  |  |
| Parkway AE/VE | 1972 bis 1982 | nein | nein | nein |  |  |  |  |
| Parkway WVL | 1982 bis 1997 | ja | nein | nein |  |  |  |  |
| Pathfinder XV-1 I | 1970 bis 1972 |  | nein | nein |  |  |  |  |
| Rustler I | 1983 bis 1990 | nein | nein | nein |  |  |  |  |
| Rustler II | 1990 bis 2001 | nein | nein | nein |  |  |  |  |
| CX-4 I | 2016 bis 2025 | nein | nein | nein | nein | ja | ja | nein |
| CX-30 EV (China) DM | 2021 bis 2023 | ja | nein |  | nein | ja | ja | nein |
| 3 (China) BK | 2006 bis 2013 | nein | nein | nein | nein | ja | ja | nein |
| 3 (Colombia) BK | 2004 bis 2014 | nein | nein | nein | nein | ja | ja | nein |
| 6 (China) GG | 2003 bis 2016 | nein | nein | nein | nein | ja | ja | nein |
| 6 (China) GH | 2009 bis 2016 | nein | nein | nein | nein | ja | ja | nein |
| 8 LY | 2006 bis 2016 | ja | nein | nein | nein | ja | ja | nein |
| 929 HB | 1981 bis 1986 | ja | nein | nein |  |  |  |  |
| 929 HC | 1986 bis 1991 | ja | nein | nein |  |  |  |  |
| 929 HD | 1991 bis 1996 | ja | nein | nein |  |  |  |  |
| 929 HE | 1995 bis 1999 | nein | nein | nein |  |  |  |  |
| Biante CC | 2008 bis 2018 | ja | nein | nein | nein | ja | ja | nein |
| Bongo Friendee SG | 1995 bis 2005 | nein | nein | nein |  |  |  |  |
| CX-8 KG | ab 2017 | ja | nein | nein | nein | ja | ja | nein |
| MPV LV | 1988 bis 1999 | ja | nein | nein | nein |  | ja | nein |
| MPV LW | 1999 bis 2006 | ja | teils | nein | nein |  | ja | nein |
| VX-1 ZE | 2013 bis 2017 | nein | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>McLaren (13)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| F1 I | 1992 bis 1998 | nein | ja | nein | nein |  | nein | nein |
| MP4-12C I | 2011 bis 2014 | ja | ja | nein | nein | nein | nein | nein |
| P1 I | 2013 bis 2015 | nein | ja | nein | nein | nein | nein | nein |
| 650S I | 2014 bis 2017 | ja | ja | nein | nein | nein | nein | nein |
| 570S I | 2015 bis 2021 | ja | teils | nein | nein | nein | nein | nein |
| 720S I | 2017 bis 2023 | ja | teils | nein | nein | nein | nein | nein |
| GT I | ab 2019 | ja | teils | nein | nein | nein | nein | nein |
| Artura I | ab 2021 | ja | teils | nein | nein | nein | nein | nein |
| 750S I | ab 2023 | ja | nein | nein | nein | nein | nein | nein |
| Senna I | 2018 bis 2019 | ja | nein | nein | nein | nein | nein | nein |
| Speedtail I | 2020 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Elva I | 2020 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| W1 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Mega (9)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Monte Carlo I | 1996 bis 1999 | nein | nein | nein | nein |  | nein | nein |
| Multitruck I | 2005 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Tjaffer I | 1994 bis 1997 | nein | nein | nein |  |  |  |  |
| Track I | 1992 bis 2000 | nein | nein | nein |  |  |  |  |
| Typ H I | 2003 bis 2005 | nein | nein | nein |  |  |  |  |
| Typ N I | 2006 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| e-City I | ab 2007 | nein | nein |  | nein | nein | nein | nein |
| e-Scouty I | ab 2023 | nein | nein |  | nein | nein | nein | nein |
| e-Worker I | 2012 bis 2019 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Mekong (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Star I | 1992 bis 1997 | nein | nein | nein | nein |  | nein | nein |

</details>

<details><summary>Melex (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| N.Car I | ab 2016 | nein | ja |  | nein | nein | nein | nein |
| N.Classic I | ab 2021 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Melkus (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| RS 1000 I | 1969 bis 1979 |  | nein | nein |  |  |  |  |
| RS 2000 I | 2009 bis 2012 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Mercedes-Benz (159)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| W123 W123 | 1976 bis 1986 | ja | teils | nein |  |  |  |  |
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
| CLC CL203 | 2008 bis 2011 | ja | teils | ja | ja | ja | ja | ja |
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
| CLA C178 | ab 2025 | ja | nein | nein | ja | ja | ja | teils |
| GLA X156 | 2013 bis 2020 | ja | ja | nein | teils | ja | ja | teils |
| GLA H247 | ab 2020 | ja | ja | nein | ja | ja | ja | teils |
| GLB X247 | 2019 bis 2026 | ja | ja | nein | ja | ja | ja | teils |
| GLB II | ab 2026 | ja | nein | nein | ja | ja | ja | nein |
| M-Klasse W163 | 1997 bis 2005 | ja | teils | nein | ja |  | ja | nein |
| M-Klasse W164 | 2005 bis 2011 | ja | ja | nein | ja | ja | ja | teils |
| M-Klasse W166 | 2011 bis 2019 | ja | ja | nein | teils | ja | ja | teils |
| GLE V167 | ab 2019 | ja | ja | nein | ja | ja | ja | teils |
| GL X164 | 2006 bis 2012 | ja | teils | nein | nein | ja | ja | teils |
| GL X166 | 2012 bis 2019 | ja | teils | nein | nein | ja | ja | teils |
| GLS X167 | ab 2019 | ja | ja | nein | nein | ja | ja | teils |
| GLK X204 | 2008 bis 2015 | ja | ja | nein | ja | ja | ja | teils |
| GLC X253 | 2015 bis 2022 | ja | ja | nein | ja | ja | ja | teils |
| GLC X254 | ab 2022 | ja | ja | nein | ja | ja | ja | teils |
| SLK R170 | 1996 bis 2004 | ja | ja | nein | ja |  | ja | nein |
| SLK R171 | 2004 bis 2011 | ja | teils | nein | ja | ja | ja | teils |
| SLK R172 | 2011 bis 2020 | ja | ja | nein | teils | ja | ja | teils |
| SL R230 | 2001 bis 2012 | ja | ja | nein | teils | ja | ja | nein |
| SL R231 | 2012 bis 2020 | ja | teils | nein | ja | ja | ja | teils |
| SL R232 | ab 2021 | ja | ja | nein | ja | ja | ja | teils |
| SLR C199 | 2003 bis 2009 | ja | ja | nein | nein | ja | ja | nein |
| SLS AMG C197 | 2010 bis 2014 | ja | ja | nein | nein | ja | ja | teils |
| AMG GT C190 | 2014 bis 2021 | ja | ja | nein | nein | ja | ja | teils |
| AMG GT C192 | ab 2023 | ja | ja | nein | nein | ja | ja | teils |
| R-Klasse W251 | 2005 bis 2013 | ja | teils | nein | nein | ja | ja | teils |
| Vaneo W414 | 2002 bis 2005 | ja | ja | nein | nein |  | ja | nein |
| Vito W638 | 1996 bis 2003 | ja | ja | nein | teils |  | ja | nein |
| Vito W639 | 2003 bis 2014 | ja | ja | nein | ja | ja | ja | ja |
| V-Klasse W447 | ab 2014 | ja | ja | nein | teils | ja | ja | teils |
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
| CLE C236 | ab 2023 | ja | ja | nein | nein | ja | ja | nein |
| C-Klasse Electric I | ab 2026 | nein | nein |  | nein | ja | ja | nein |
| GLC Electric I | ab 2026 | ja | nein |  | nein | ja | ja | nein |
| 130 W23 | 1934 bis 1936 |  | nein | nein |  |  |  |  |
| 150 W30 | 1934 bis 1936 |  | nein | nein |  |  |  |  |
| 170 W15 | 1931 bis 1936 |  | nein | nein |  |  |  |  |
| 170 H W28 | 1936 bis 1939 |  | nein | nein |  |  |  |  |
| 170 V W136 | 1935 bis 1955 |  | nein | nein |  |  |  |  |
| 170 S W191 | 1952 bis 1955 |  | nein | nein |  |  |  |  |
| 200 W21 | 1933 bis 1936 |  | nein | nein |  |  |  |  |
| 230 W143 | 1937 bis 1941 |  | nein | nein |  |  |  |  |
| 230 W153 | 1938 bis 1943 |  | nein | nein |  |  |  |  |
| 260 D W138 | 1935 bis 1940 |  | nein | nein |  |  |  |  |
| 290 W18 | 1933 bis 1937 |  | nein | nein |  |  |  |  |
| 320 W142 | 1937 bis 1942 |  | nein | nein |  |  |  |  |
| 380 W22 | 1933 bis 1934 |  | nein | nein |  |  |  |  |
| 500 K W29 | 1934 bis 1936 |  | nein | nein |  |  |  |  |
| 540 K W29 | 1936 bis 1940 |  | nein | nein |  |  |  |  |
| 770 W07 | 1930 bis 1938 |  | nein | nein |  |  |  |  |
| 770 W150 | 1938 bis 1944 |  | nein | nein |  |  |  |  |
| G4 W31 | 1934 bis 1939 |  | nein | nein |  |  |  |  |
| W120/W121 W120/W121 | 1953 bis 1962 |  | nein | nein |  |  |  |  |
| 190 SL W121 B II | 1955 bis 1963 |  | nein | nein |  |  |  |  |
| 219 W105 | 1956 bis 1959 |  | nein | nein |  |  |  |  |
| 220 W187 | 1951 bis 1955 |  | nein | nein |  |  |  |  |
| 220 S W180 | 1954 bis 1959 |  | nein | nein |  |  |  |  |
| 220 SE W128 | 1958 bis 1960 |  | nein | nein |  |  |  |  |
| 300 W186 | 1951 bis 1957 |  | nein | nein |  |  |  |  |
| 300 d W189 | 1957 bis 1962 |  | nein | nein |  |  |  |  |
| 300 S W188 | 1952 bis 1958 |  | nein | nein |  |  |  |  |
| 300 SL W198 | 1954 bis 1963 |  | nein | nein |  |  |  |  |
| W110 W110 | 1961 bis 1968 |  | nein | nein |  |  |  |  |
| W111 W111 | 1959 bis 1971 |  | nein | nein |  |  |  |  |
| W112 W112 | 1961 bis 1967 |  | nein | nein |  |  |  |  |
| SL W113 | 1963 bis 1971 |  | nein | nein |  |  |  |  |
| 600 W100 | 1964 bis 1981 | nein | nein | nein |  |  |  |  |
| S-Klasse W108/W109 | 1965 bis 1972 |  | nein | nein |  |  |  |  |
| W114/W115 W114/W115 | 1968 bis 1976 |  | nein | nein |  |  |  |  |
| S-Klasse W116 | 1972 bis 1980 |  | nein | nein |  |  |  |  |
| SLC C107 | 1971 bis 1981 | nein | nein | nein |  |  |  |  |
| CLK GTR C297 | 1998 bis 1999 | nein | nein | nein |  |  |  |  |
| AMG GT 4-Door X290 | 2018 bis 2025 | ja | nein | nein | nein | ja | ja | nein |
| AMG GT 4-Door C590 | ab 2026 | nein | nein |  | nein | ja | ja | nein |
| AMG GT SUV X591 | ab 2026 | nein | nein |  | nein | ja | ja | nein |
| AMG One C298 | 2022 bis 2025 | nein | nein | nein | nein | ja | ja | nein |
| AMG PureSpeed R232 | ab 2024 | nein | nein | nein | nein | ja | ja | nein |
| GLA H244/H248 | ab 2026 | nein | nein | nein | ja | ja | ja | nein |
| VLE W449 | ab 2026 | nein | nein |  | nein | ja | ja | nein |
| L 319 L 319 | 1955 bis 1968 |  | nein | nein |  |  |  |  |
| Harburger Transporter L 206/L 306 | 1970 bis 1977 |  | nein | nein |  |  |  |  |
| T2 T2 (1967) | 1967 bis 1986 | nein | nein | nein |  |  |  |  |
| T2 T2N | 1986 bis 1996 | ja | nein | nein |  |  |  |  |
| Vario T2 Vario | 1996 bis 2013 | ja | nein | nein | nein | ja | ja | nein |
| T1 T1 | 1977 bis 1995 | ja | nein | nein |  |  |  |  |
| N 1000/N 1300 N 1000 | 1975 bis 1980 |  | nein | nein |  |  |  |  |
| MB 100 MB 90 to MB 180 | 1981 bis 1987 | nein | nein | nein |  |  |  |  |
| MB 100 W631 | 1987 bis 1996 | ja | nein | nein |  |  |  |  |
| G-Klasse W461 | 1991 bis 2022 | ja | nein | nein | ja | ja | ja | nein |
| A-Klasse L (China) Z177 | ab 2019 | nein | nein | nein | nein | ja | ja | nein |
| C-Klasse L (China) V205 | 2014 bis 2021 | nein | nein | nein | nein | ja | ja | nein |
| C-Klasse L (China) V206 | ab 2021 | nein | nein | nein | nein | ja | ja | nein |
| C-Klasse Electric L (China) I | ab 2026 | nein | nein |  | nein | ja | ja | nein |
| CLA L (China) C178 | ab 2025 | nein | nein |  | nein | ja | ja | nein |
| E-Klasse L (China) V212 | 2010 bis 2016 | nein | nein | nein | nein | ja | ja | nein |
| E-Klasse L (China) V213 | 2016 bis 2023 | nein | nein | nein | nein | ja | ja | nein |
| E-Klasse L (China) V214 | ab 2023 | nein | nein | nein | nein | ja | ja | nein |
| GLC L (China) V253 | 2018 bis 2022 | nein | nein | nein | nein | ja | ja | nein |
| GLC L (China) V254 | ab 2022 | nein | nein | nein | nein | ja | ja | nein |
| GLC L Electric (China) I | ab 2026 | nein | nein |  | nein | ja | ja | nein |
| GLE L (China) V167 | ab 2026 | nein | nein | nein | nein | ja | ja | nein |
| R-Klasse (China) V251 | 2014 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| 200/230 E lang (China) W123/V123 | 1987 bis 1989 | nein | nein | nein |  |  |  |  |
| S-Klasse (South Africa) W126 | 1980 bis 1993 | nein | nein | nein |  |  |  |  |
| A-Klasse (Brazil) W168 | 1999 bis 2005 | nein | nein | nein | nein |  | ja | nein |
| Sprinter Classic (Russia) T1N | 2013 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| Sprinter (Argentina) W906 | ab 2012 | nein | nein | nein | nein | ja | ja | nein |
| MB 100/MB 140 (Asia) 661 | 1995 bis 2003 | ja | nein | nein |  |  |  |  |

</details>

<details><summary>Mercury (82)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Grand Marquis III | 1992 bis 1997 | ja | nein | nein | nein |  | ja | nein |
| Grand Marquis IV | 1998 bis 2011 | ja | nein | nein | nein | ja | ja | teils |
| Sable III | 1996 bis 1999 | ja | nein | nein | nein |  | ja | teils |
| Sable IV | 2000 bis 2005 | ja | nein | nein | nein |  | ja | teils |
| Mountaineer I | 1997 bis 2001 | ja | nein | nein | nein |  | ja | teils |
| Mountaineer II | 2002 bis 2010 | ja | nein | nein | nein | ja | ja | teils |
| Milan I | 2006 bis 2011 | ja | teils | nein | nein | ja | ja | teils |
| Mariner I | 2005 bis 2011 | ja | nein | nein | nein | ja | ja | teils |
| Villager I | 1993 bis 2002 | ja | nein | nein | nein |  | ja | nein |
| Cougar VIII | 1999 bis 2002 | ja | nein | nein | nein |  | ja | teils |
| Montego III | 2005 bis 2007 | ja | nein | nein | nein |  | ja | nein |
| Monterey Van | 2004 bis 2007 | ja | nein | nein | nein |  | ja | nein |
| Eight I | 1939 bis 1940 |  | nein | nein |  |  |  |  |
| Eight II | 1941 bis 1948 |  | nein | nein |  |  |  |  |
| Eight III | 1949 bis 1951 |  | nein | nein |  |  |  |  |
| Custom I | 1952 bis 1956 |  | nein | nein |  |  |  |  |
| Medalist I | 1956 bis 1958 |  | nein | nein |  |  |  |  |
| Montclair I | 1955 bis 1960 |  | nein | nein |  |  |  |  |
| Montclair II | 1964 bis 1968 |  | nein | nein |  |  |  |  |
| Monterey I | 1952 bis 1954 |  | nein | nein |  |  |  |  |
| Monterey II | 1955 bis 1956 |  | nein | nein |  |  |  |  |
| Monterey III | 1957 bis 1958 |  | nein | nein |  |  |  |  |
| Monterey IV | 1959 bis 1960 |  | nein | nein |  |  |  |  |
| Monterey V | 1961 bis 1964 |  | nein | nein |  |  |  |  |
| Monterey VI | 1965 bis 1968 |  | nein | nein |  |  |  |  |
| Monterey VII | 1969 bis 1974 |  | nein | nein |  |  |  |  |
| Colony Park I | 1957 bis 1958 |  | nein | nein |  |  |  |  |
| Colony Park II | 1959 bis 1960 |  | nein | nein |  |  |  |  |
| Colony Park III | 1961 bis 1964 |  | nein | nein |  |  |  |  |
| Colony Park IV | 1965 bis 1968 |  | nein | nein |  |  |  |  |
| Colony Park V | 1969 bis 1978 |  | nein | nein |  |  |  |  |
| Colony Park VI | 1979 bis 1991 | nein | nein | nein |  |  |  |  |
| Commuter I | 1957 bis 1960 |  | nein | nein |  |  |  |  |
| Commuter II | 1961 bis 1968 |  | nein | nein |  |  |  |  |
| Voyager I | 1957 bis 1958 |  | nein | nein |  |  |  |  |
| Turnpike Cruiser I | 1957 bis 1958 |  | nein | nein |  |  |  |  |
| Park Lane I | 1958 bis 1960 |  | nein | nein |  |  |  |  |
| Park Lane II | 1964 bis 1968 |  | nein | nein |  |  |  |  |
| Comet I | 1960 bis 1963 |  | nein | nein |  |  |  |  |
| Comet II | 1964 bis 1965 |  | nein | nein |  |  |  |  |
| Comet III | 1966 bis 1967 |  | nein | nein |  |  |  |  |
| Comet IV | 1968 bis 1969 |  | nein | nein |  |  |  |  |
| Comet V | 1971 bis 1977 |  | nein | nein |  |  |  |  |
| Cyclone I | 1964 bis 1971 |  | nein | nein |  |  |  |  |
| Meteor I | 1961 bis 1961 |  | nein | nein |  |  |  |  |
| Meteor II | 1962 bis 1963 |  | nein | nein |  |  |  |  |
| S-55 I | 1962 bis 1967 |  | nein | nein |  |  |  |  |
| Marauder I | 1963 bis 1965 |  | nein | nein |  |  |  |  |
| Marauder II | 1969 bis 1970 |  | nein | nein |  |  |  |  |
| Marauder III | 2003 bis 2004 | nein | nein | nein | nein |  | ja | nein |
| Cougar I | 1967 bis 1970 |  | nein | nein |  |  |  |  |
| Cougar II | 1971 bis 1973 |  | nein | nein |  |  |  |  |
| Cougar III | 1974 bis 1976 |  | nein | nein |  |  |  |  |
| Cougar IV | 1977 bis 1979 |  | nein | nein |  |  |  |  |
| Cougar V | 1980 bis 1982 | ja | nein | nein |  |  |  |  |
| Cougar VI | 1983 bis 1988 | ja | nein | nein |  |  |  |  |
| Cougar VII | 1989 bis 1997 | ja | nein | nein | nein |  | ja | nein |
| Marquis I | 1967 bis 1968 |  | nein | nein |  |  |  |  |
| Marquis II | 1969 bis 1978 |  | nein | nein |  |  |  |  |
| Marquis III | 1979 bis 1982 | nein | nein | nein |  |  |  |  |
| Marquis IV | 1983 bis 1986 | nein | nein | nein |  |  |  |  |
| Grand Marquis I | 1975 bis 1978 |  | nein | nein |  |  |  |  |
| Grand Marquis II | 1979 bis 1991 | ja | nein | nein |  |  |  |  |
| Montego I | 1968 bis 1971 |  | nein | nein |  |  |  |  |
| Montego II | 1972 bis 1976 |  | nein | nein |  |  |  |  |
| Capri I | 1970 bis 1978 |  | nein | nein |  |  |  |  |
| Capri II | 1979 bis 1986 | nein | nein | nein |  |  |  |  |
| Capri III | 1991 bis 1994 | nein | nein | nein |  |  |  |  |
| Bobcat I | 1974 bis 1980 |  | nein | nein |  |  |  |  |
| Monarch I | 1975 bis 1980 |  | nein | nein |  |  |  |  |
| Zephyr I | 1978 bis 1983 | nein | nein | nein |  |  |  |  |
| Lynx I | 1981 bis 1987 | nein | nein | nein |  |  |  |  |
| LN7 I | 1982 bis 1983 | nein | nein | nein |  |  |  |  |
| Topaz I | 1984 bis 1994 | nein | nein | nein |  |  |  |  |
| Sable I | 1986 bis 1991 | ja | nein | nein |  |  |  |  |
| Sable II | 1992 bis 1995 | ja | nein | nein |  |  |  |  |
| Sable V | 2008 bis 2009 | ja | nein | nein | nein | ja | ja | nein |
| Tracer I | 1987 bis 1989 | ja | nein | nein |  |  |  |  |
| Tracer II | 1991 bis 1996 | ja | nein | nein |  |  |  |  |
| Tracer III | 1997 bis 1999 | ja | nein | nein | nein |  | ja | nein |
| Mystique I | 1995 bis 2000 | ja | nein | nein | nein |  | ja | nein |
| M-Series I | 1947 bis 1968 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Merkur (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Scorpio I | 1987 bis 1989 | nein | nein | nein |  |  |  |  |
| XR4Ti I | 1984 bis 1989 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Messerschmitt (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| KR 175 I | 1953 bis 1955 |  | nein | nein |  |  |  |  |
| KR 200 I | 1955 bis 1964 |  | nein | nein |  |  |  |  |
| Tg 500 I | 1958 bis 1961 |  | nein | nein |  |  |  |  |

</details>

<details><summary>MG (88)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| MGF I | 1995 bis 2002 | ja | teils | nein | nein |  | nein | nein |
| TF I | 2002 bis 2011 | ja | teils | nein | nein | ja | nein | nein |
| ZR I | 2001 bis 2005 | ja | ja | nein | nein |  | nein | nein |
| ZS I | 2001 bis 2005 | ja | teils | nein | nein |  | nein | nein |
| ZT I | 2001 bis 2005 | ja | ja | nein | nein |  | nein | nein |
| MG3 I | 2013 bis 2024 | ja | nein | nein | ja | ja | nein | nein |
| MG3 II | ab 2024 | ja | ja | nein | ja | ja | nein | nein |
| ZS II | 2017 bis 2024 | ja | ja | nein | ja | ja | nein | nein |
| ZS III | ab 2024 | ja | ja | nein | ja | ja | nein | nein |
| HS I | 2018 bis 2024 | ja | ja | nein | ja | ja | nein | nein |
| HS II | ab 2024 | ja | ja | nein | ja | ja | nein | nein |
| MG5 I | ab 2020 | ja | ja |  | ja | ja | nein | nein |
| MG4 I | ab 2022 | ja | ja |  | ja | ja | nein | nein |
| Marvel R I | 2021 bis 2026 | ja | ja |  | nein | ja | nein | nein |
| Cyberster I | ab 2024 | ja | ja |  | nein | ja | nein | nein |
| S5 I | ab 2025 | ja | ja |  | nein | ja | nein | teils |
| MG4 EV Urban I | ab 2026 | ja | ja |  | nein | ja | nein | nein |
| S6 I | ab 2025 | ja | ja |  | nein | ja | nein | nein |
| S9 I | ab 2026 | ja | ja | nein | ja | ja | nein | nein |
| MG7 I | 2007 bis 2013 | nein | nein | nein | ja | ja | nein | nein |
| MG7 II | ab 2023 | nein | nein | nein | ja | ja | nein | nein |
| One I | ab 2021 | nein | nein | nein | ja | ja | nein | nein |
| GS I | 2015 bis 2019 | ja | nein | nein | nein | ja | nein | nein |
| MG6 I | 2010 bis 2017 | ja | nein | nein | nein | ja | nein | nein |
| IM6 I | ab 2025 | ja | nein |  | nein | ja | nein | nein |
| U9 I | ab 2025 | ja | nein | nein | nein | ja | nein | nein |
| GT I | 2015 bis 2019 | nein | nein | nein | ja | ja | nein | nein |
| GT II | ab 2020 | nein | nein | nein | ja | ja | nein | nein |
| 18/80 I | 1930 bis 1933 |  | nein | nein |  |  |  |  |
| M-type Midget I | 1930 bis 1932 |  | nein | nein |  |  |  |  |
| C-type Midget I | 1931 bis 1932 |  | nein | nein |  |  |  |  |
| D-type Midget I | 1931 bis 1932 |  | nein | nein |  |  |  |  |
| F-type Magna I | 1931 bis 1932 |  | nein | nein |  |  |  |  |
| J-type Midget I | 1932 bis 1934 |  | nein | nein |  |  |  |  |
| K-type Magnette I | 1932 bis 1934 |  | nein | nein |  |  |  |  |
| L-type Magna I | 1933 bis 1934 |  | nein | nein |  |  |  |  |
| N-type Magnette I | 1934 bis 1936 |  | nein | nein |  |  |  |  |
| P-type Midget I | 1934 bis 1936 |  | nein | nein |  |  |  |  |
| SA I | 1936 bis 1939 |  | nein | nein |  |  |  |  |
| VA I | 1937 bis 1939 |  | nein | nein |  |  |  |  |
| WA I | 1938 bis 1939 |  | nein | nein |  |  |  |  |
| T-type Midget TA | 1936 bis 1939 |  | nein | nein |  |  |  |  |
| T-type Midget TB | 1939 bis 1940 |  | nein | nein |  |  |  |  |
| T-type Midget TC | 1945 bis 1950 |  | nein | nein |  |  |  |  |
| T-type Midget TD | 1950 bis 1953 |  | nein | nein |  |  |  |  |
| T-type Midget TF | 1953 bis 1955 |  | nein | nein |  |  |  |  |
| Y-type I | 1947 bis 1953 |  | nein | nein |  |  |  |  |
| Magnette ZA/ZB | 1953 bis 1958 |  | nein | nein |  |  |  |  |
| Magnette Mk III/IV | 1959 bis 1968 |  | nein | nein |  |  |  |  |
| MGA I | 1955 bis 1962 |  | nein | nein |  |  |  |  |
| Midget I | 1961 bis 1979 |  | nein | nein |  |  |  |  |
| MGB I | 1962 bis 1980 |  | nein | nein |  |  |  |  |
| MGC I | 1967 bis 1969 |  | nein | nein |  |  |  |  |
| MGB GT V8 I | 1973 bis 1976 |  | nein | nein |  |  |  |  |
| 1100/1300 I | 1962 bis 1973 |  | nein | nein |  |  |  |  |
| Metro I | 1982 bis 1990 | ja | nein | nein |  |  |  |  |
| Maestro I | 1983 bis 1991 | nein | nein | nein |  |  |  |  |
| Montego I | 1985 bis 1991 | ja | nein | nein |  |  |  |  |
| RV8 I | 1992 bis 1995 | ja | nein | nein |  |  |  |  |
| XPower SV I | 2003 bis 2005 | nein | nein | nein | nein |  | nein | nein |
| MG6 II | 2017 bis 2026 | nein | nein | nein | nein | ja | nein | nein |
| IM5 I | ab 2025 | nein | nein |  | nein | ja | nein | nein |
| MG3 SW | 2008 bis 2011 | nein | nein | nein | teils | ja | nein | nein |
| MG5 AP12 | 2012 bis 2018 | nein | nein | nein | nein | ja | nein | nein |
| MG5 Sedan | ab 2020 | ja | nein | nein | ja | ja | nein | nein |
| 4X I | ab 2026 | nein | nein |  | nein | ja | nein | nein |
| 350 I | 2010 bis 2014 | nein | nein | nein | nein | ja | nein | nein |
| 360 I | 2017 bis 2019 | nein | nein | nein | nein | ja | nein | nein |
| 550 I | 2008 bis 2014 | nein | nein | nein | nein | ja | nein | nein |
| 750 I | 2008 bis 2016 | nein | nein | nein | nein | ja | nein | nein |
| E50 I | 2012 bis 2014 | nein | nein |  | nein | ja | nein | nein |
| Hector I | ab 2019 | nein | nein | nein | nein | ja | nein | nein |
| Hector Tomahawk I | ab 2026 | nein | nein | nein | nein | ja | nein | nein |
| Comet EV I | ab 2023 | nein | nein |  | nein | ja | nein | nein |
| Windsor EV I | ab 2024 | nein | nein |  | nein | ja | nein | nein |
| Gloster I | 2020 bis 2026 | nein | nein | nein | nein | ja | nein | nein |
| Majestor I | ab 2026 | nein | nein | nein | nein | ja | nein | nein |
| Binguo EV I | ab 2025 | nein | nein |  | nein | ja | nein | nein |
| VS I | ab 2022 | nein | nein | nein | nein | ja | nein | nein |
| Whale I | ab 2024 | nein | nein | nein | nein | ja | nein | nein |
| RX5 I | ab 2018 | nein | nein | nein | nein | ja | nein | nein |
| RX8 I | ab 2019 | nein | nein | nein | nein | ja | nein | nein |
| MG8 PHEV I | ab 2025 | nein | nein | nein | nein | ja | nein | nein |
| M9 I | ab 2023 | nein | nein |  | nein | ja | nein | nein |
| Maxus 7 I | ab 2024 | nein | nein | nein | nein | ja | nein | nein |
| G50 I | ab 2024 | nein | nein | nein | nein | ja | nein | nein |
| Extender I | ab 2019 | nein | nein | nein | nein | ja | nein | nein |
| V80 I | 2019 bis 2021 | nein | nein | nein | nein | ja | nein | nein |

</details>

<details><summary>Mia (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Mia I | 2011 bis 2013 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Micro (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Trend I | 2003 bis 2010 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Microcar (11)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Due I | ab 2015 | nein | nein | nein | nein | nein | nein | nein |
| F8C I | 2012 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Flex I | 2015 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| M.Go I | ab 2009 | nein | nein | nein | nein | nein | nein | nein |
| M8 I | 2012 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| MC Campus I | 2007 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| MC Cargo I | 2007 bis 2010 | nein | nein | nein | nein | nein | nein | nein |
| MC1 I | 2003 bis 2011 | nein | nein | nein | nein | nein | nein | nein |
| MC2 I | 2005 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| New Street I | 1994 bis 2005 | nein | nein | nein |  |  |  |  |
| Typ 40 I | 1998 bis 2005 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Microlino (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Lite I | ab 2024 | nein | nein |  | nein | nein | nein | nein |
| Microlino I | ab 2023 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Mikrus (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| MR-300 I | 1957 bis 1960 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Miles Electric (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| ZX40 I | 2005 bis 2013 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Minauto (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| S8 I | 2013 bis 2018 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Mini (12)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Mini Classic | 1959 bis 2000 | ja | nein | nein |  |  |  |  |
| Mini R50 | 2001 bis 2006 | ja | teils | nein | ja |  | nein | nein |
| Mini R56 | 2006 bis 2014 | ja | nein | nein | ja | ja | ja | ja |
| Mini F56 | 2014 bis 2024 | ja | teils | nein | ja | ja | ja | ja |
| Clubman F54 | 2015 bis 2024 | ja | ja | nein | ja | ja | ja | teils |
| Countryman R60 | 2010 bis 2016 | ja | ja | nein | ja | ja | ja | teils |
| Countryman F60 | 2017 bis 2024 | ja | ja | nein | ja | ja | ja | teils |
| Countryman U25 | ab 2023 | ja | ja | nein | ja | ja | ja | teils |
| Cooper J01 | ab 2024 | ja | nein |  | ja | ja | ja | teils |
| Cooper F66 | ab 2024 | ja | nein | nein | ja | ja | ja | teils |
| Aceman J05 | ab 2024 | ja | ja |  | nein | ja | ja | teils |
| Mini E R56 | 2009 bis 2010 | nein | nein |  | nein | ja | ja | nein |

</details>

<details><summary>Mitsubishi (169)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Starion I | 1982 bis 1989 | nein | teils | nein |  |  |  |  |
| Colt C10 | 1984 bis 1988 | nein | nein | nein |  |  |  |  |
| Colt C50 | 1988 bis 1992 | nein | nein | nein |  |  |  |  |
| Colt CA0 | 1992 bis 1996 | ja | nein | nein |  |  |  |  |
| Colt CJ0 | 1996 bis 2003 | ja | teils | nein | teils |  | ja | nein |
| Colt Z30 | 2004 bis 2012 | ja | ja | nein | ja | ja | ja | teils |
| Colt VII | ab 2023 | ja | ja | nein | ja | ja | ja | teils |
| Lancer CS | 2003 bis 2008 | ja | teils | nein | ja | ja | ja | teils |
| Lancer CY | 2007 bis 2017 | ja | ja | nein | ja | ja | ja | teils |
| Lancer Evolution I-III | 1992 bis 1996 | nein | nein | nein |  |  |  |  |
| Lancer Evolution IV-VI | 1996 bis 2001 | ja | nein | nein | nein |  | ja | nein |
| Lancer Evolution VII-IX | 2001 bis 2007 | ja | teils | nein | nein |  | ja | nein |
| Lancer Evolution X | 2007 bis 2016 | ja | ja | nein | nein | ja | ja | teils |
| Galant E30 | 1987 bis 1992 | nein | nein | nein |  |  |  |  |
| Galant E50 | 1992 bis 1996 | nein | nein | nein |  |  |  |  |
| Galant EA0 | 1996 bis 2003 | ja | ja | nein | nein |  | ja | nein |
| Carisma DA0 | 1995 bis 2004 | ja | ja | nein | nein |  | ja | nein |
| Space Star DG0 | 1998 bis 2005 | ja | teils | nein | nein |  | ja | nein |
| Space Star A00 | ab 2012 | ja | ja | nein | nein | ja | ja | teils |
| Space Wagon N30 | 1991 bis 1998 | ja | nein | nein | nein |  | ja | nein |
| Space Wagon N80 | 1998 bis 2004 | ja | teils | nein | nein |  | ja | nein |
| Space Runner N60 | 1999 bis 2002 | nein | teils | nein | nein |  | ja | nein |
| Grandis NA0 | 2003 bis 2011 | ja | ja | nein | nein | ja | ja | teils |
| Grandis II | ab 2025 | ja | ja | nein | nein | ja | ja | nein |
| Sigma F16 | 1990 bis 1996 | nein | ja | nein |  |  |  |  |
| 3000GT Z16 | 1990 bis 2000 | ja | ja | nein | nein |  | ja | nein |
| Pajero L040 | 1982 bis 1991 | nein | nein | nein |  |  |  |  |
| Pajero V20 | 1991 bis 1999 | ja | nein | nein | nein |  | ja | nein |
| Pajero V60 | 1999 bis 2006 | ja | nein | nein | nein |  | ja | nein |
| Pajero V80 | 2006 bis 2021 | ja | ja | nein | nein | ja | ja | teils |
| Pajero Pinin H60 | 1998 bis 2007 | ja | teils | nein | nein |  | ja | nein |
| L200 K74 | 1996 bis 2006 | ja | nein | nein | ja |  | ja | nein |
| L200 KB | 2005 bis 2015 | ja | teils | nein | ja | ja | ja | teils |
| L200 KL | ab 2015 | ja | ja | nein | ja | ja | ja | teils |
| Canter I | 1996 bis 2005 | nein | nein | nein |  |  |  |  |
| Canter II | 2005 bis 2012 | nein | teils | nein | nein | ja | ja | nein |
| Canter III | ab 2012 | nein | nein | nein | nein | ja | ja | nein |
| Outlander CU | 2001 bis 2006 | ja | teils | nein | ja |  | ja | teils |
| Outlander CW | 2006 bis 2012 | ja | teils | nein | ja | ja | ja | teils |
| Outlander GF | 2012 bis 2021 | ja | ja | nein | ja | ja | ja | teils |
| Outlander GN | ab 2021 | ja | ja | nein | ja | ja | ja | teils |
| ASX GA | 2010 bis 2022 | ja | ja | nein | ja | ja | ja | teils |
| ASX II | ab 2023 | ja | ja | nein | ja | ja | ja | teils |
| Eclipse Cross GK | ab 2017 | ja | ja | nein | teils | ja | ja | teils |
| Eclipse Cross II | ab 2025 | ja | nein |  | ja | ja | ja | nein |
| i-MiEV HA | 2009 bis 2021 | ja | ja |  | nein | ja | ja | teils |
| Eclipse D20 | 1989 bis 1994 | nein | nein | nein |  |  |  |  |
| Eclipse D30 | 1995 bis 1999 | ja | nein | nein | nein |  | ja | nein |
| Eclipse D50 | 2000 bis 2005 | ja | nein | nein | nein |  | ja | teils |
| Eclipse DK | 2006 bis 2012 | ja | nein | nein | nein | ja | ja | teils |
| Galant DJ | 2004 bis 2012 | ja | nein | nein | nein | ja | ja | teils |
| Endeavor I | 2004 bis 2011 | ja | teils | nein | nein | ja | ja | teils |
| Eclipse Sportback I | ab 2027 | nein | nein |  | nein | ja | ja | nein |
| Montero Sport I | 1997 bis 2004 | ja | nein | nein | nein |  | ja | nein |
| L200 LC | ab 2023 | ja | nein | nein | ja | ja | ja | nein |
| Pajero Sport KH | 2008 bis 2015 | ja | nein | nein | nein | ja | ja | nein |
| Pajero Sport KS | ab 2015 | ja | nein | nein | nein | ja | ja | nein |
| L300 P00 | 1986 bis 2015 | ja | nein | nein | nein | ja | ja | nein |
| Express X82 | 2020 bis 2022 | ja | nein | nein | nein | ja | ja | nein |
| Raider I | 2006 bis 2009 | ja | nein | nein | nein | ja | ja | nein |
| Diamante F30 | 1997 bis 2004 | ja | nein | nein | nein |  | ja | nein |
| Precis X1 | 1987 bis 1994 | nein | nein | nein |  |  |  |  |
| 500 I | 1960 bis 1962 |  | nein | nein |  |  |  |  |
| Colt 600 I | 1962 bis 1965 |  | nein | nein |  |  |  |  |
| Colt 800 A80 | 1965 bis 1971 |  | nein | nein |  |  |  |  |
| Colt 1000 A20 | 1963 bis 1970 |  | nein | nein |  |  |  |  |
| 360 LT20 | 1961 bis 1972 |  | nein | nein |  |  |  |  |
| Minica LA20 | 1962 bis 1969 |  | nein | nein |  |  |  |  |
| Minica A100 | 1969 bis 1981 | nein | nein | nein |  |  |  |  |
| Minica A103 | 1972 bis 1977 |  | nein | nein |  |  |  |  |
| Minica A106 | 1977 bis 1984 | nein | nein | nein |  |  |  |  |
| Minica H10 | 1984 bis 1989 | nein | nein | nein |  |  |  |  |
| Minica H20 | 1989 bis 1993 | nein | nein | nein |  |  |  |  |
| Minica H30 | 1993 bis 1998 | nein | nein | nein |  |  |  |  |
| Minica H40 | 1998 bis 2011 | nein | nein | nein | nein | ja | ja | nein |
| Toppo H20 | 1990 bis 1993 | nein | nein | nein |  |  |  |  |
| Toppo H30 | 1993 bis 1998 | nein | nein | nein |  |  |  |  |
| Toppo H40 | 1998 bis 2004 | nein | nein | nein | nein |  | ja | nein |
| Toppo H80 | 2008 bis 2013 | nein | nein | nein | nein | ja | ja | nein |
| Town Box U60 | 1999 bis 2011 | nein | nein | nein | nein | ja | ja | nein |
| Town Box DS64W | 2014 bis 2015 | nein | nein | nein | nein | ja | ja | nein |
| Town Box DS17W | ab 2015 | nein | nein | nein | nein | ja | ja | nein |
| Minicab LT30 | 1966 bis 1976 |  | nein | nein |  |  |  |  |
| Minicab T130 | 1971 bis 1976 |  | nein | nein |  |  |  |  |
| Minicab L010 | 1976 bis 1986 | nein | nein | nein |  |  |  |  |
| Minicab U10 | 1984 bis 1991 | nein | nein | nein |  |  |  |  |
| Minicab U40 | 1991 bis 1999 | nein | nein | nein |  |  |  |  |
| Minicab U60 | 1999 bis 2014 | nein | nein | nein | nein | ja | ja | nein |
| Minicab DS16T | ab 2014 | nein | nein | nein | nein | ja | ja | nein |
| Minicab MiEV U60V | ab 2011 | nein | nein |  | nein | ja | ja | nein |
| Pajero Mini H50 | 1994 bis 1998 | nein | nein | nein |  |  |  |  |
| Pajero Mini H53 | 1998 bis 2012 | nein | nein | nein | nein | ja | ja | nein |
| Pajero Junior H57A | 1995 bis 1998 | ja | nein | nein |  |  |  |  |
| eK H81W | 2001 bis 2006 | nein | nein | nein | nein |  | ja | nein |
| eK H82W | 2006 bis 2013 | nein | nein | nein | nein | ja | ja | nein |
| eK B11W | 2013 bis 2019 | nein | nein | nein | nein | ja | ja | nein |
| eK B33W | ab 2019 | nein | nein | nein | nein | ja | ja | nein |
| eK Space B11A | 2014 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| eK Space B34A | 2020 bis 2025 | nein | nein | nein | nein | ja | ja | nein |
| eK Space BA | ab 2025 | nein | nein | nein | nein | ja | ja | nein |
| Delica Mini B30A | 2023 bis 2025 | nein | nein | nein | nein | ja | ja | nein |
| Delica Mini BA | ab 2025 | nein | nein | nein | nein | ja | ja | nein |
| i HA1W | 2006 bis 2013 | nein | nein | nein | nein | ja | ja | nein |
| Galant A50 | 1969 bis 1973 |  | nein | nein |  |  |  |  |
| Galant A112 | 1973 bis 1977 |  | nein | nein |  |  |  |  |
| Galant A120 | 1976 bis 1982 | nein | nein | nein |  |  |  |  |
| Galant A160 | 1980 bis 1987 | nein | nein | nein |  |  |  |  |
| Galant E10 | 1983 bis 1990 | ja | nein | nein |  |  |  |  |
| Galant GTO A53 | 1970 bis 1977 |  | nein | nein |  |  |  |  |
| Galant FTO A61 | 1971 bis 1975 |  | nein | nein |  |  |  |  |
| Galant Lambda A120 | 1976 bis 1984 | nein | nein | nein |  |  |  |  |
| Lancer A70 | 1973 bis 1985 | nein | nein | nein |  |  |  |  |
| Lancer Celeste A70 | 1975 bis 1981 | nein | nein | nein |  |  |  |  |
| Lancer A170 | 1979 bis 1987 | nein | nein | nein |  |  |  |  |
| Lancer Fiore A150 | 1982 bis 1983 | nein | nein | nein |  |  |  |  |
| Lancer C10 | 1983 bis 1994 | nein | nein | nein |  |  |  |  |
| Lancer C60 | 1987 bis 1995 | ja | nein | nein |  |  |  |  |
| Lancer CB0 | 1991 bis 1996 | nein | nein | nein |  |  |  |  |
| Lancer CD0W | 1992 bis 2002 | nein | nein | nein | ja |  | ja | nein |
| Lancer CK0 | 1995 bis 2012 | nein | nein | nein | ja | ja | ja | nein |
| Colt A150 | 1978 bis 1989 | nein | nein | nein |  |  |  |  |
| Colt Z20 | 2002 bis 2012 | nein | nein | nein | ja | ja | ja | nein |
| Colt Plus Z20 | 2004 bis 2026 | nein | nein | nein | nein | ja | ja | nein |
| Mirage Dingo CQ0A | 1998 bis 2003 | nein | nein | nein | nein |  | ja | nein |
| Attrage A10 | 2013 bis 2024 | ja | nein | nein | nein | ja | ja | nein |
| Grand Lancer CS8A | 2017 bis 2024 | nein | nein | nein | nein | ja | ja | nein |
| Lancer Cargo Y12 | 2008 bis 2019 | nein | nein | nein | nein | ja | ja | nein |
| Cordia A210 | 1982 bis 1990 | nein | nein | nein |  |  |  |  |
| Tredia A210 | 1982 bis 1990 | nein | nein | nein |  |  |  |  |
| FTO DE0A | 1994 bis 2000 | nein | nein | nein |  |  |  |  |
| Debonair A30 | 1964 bis 1986 | nein | nein | nein |  |  |  |  |
| Debonair S10 | 1986 bis 1992 | nein | nein | nein |  |  |  |  |
| Debonair S20 | 1992 bis 1999 | nein | nein | nein |  |  |  |  |
| Proudia S30 | 1999 bis 2001 | nein | nein | nein | nein |  | ja | nein |
| Proudia BY51 | 2012 bis 2016 | nein | nein | nein | nein | ja | ja | nein |
| Diamante F10 | 1990 bis 1996 | nein | nein | nein |  |  |  |  |
| Magna TM | 1985 bis 1992 | nein | nein | nein |  |  |  |  |
| Magna TR | 1991 bis 1997 | ja | nein | nein |  |  |  |  |
| Magna TE | 1996 bis 2005 | ja | nein | nein | nein |  | ja | nein |
| 380 DB | 2005 bis 2008 | ja | nein | nein | nein | ja | ja | nein |
| Space Wagon D00 | 1983 bis 1991 | ja | nein | nein |  |  |  |  |
| Space Runner N10 | 1991 bis 1997 | ja | nein | nein |  |  |  |  |
| Savrin I | 2001 bis 2014 | nein | nein | nein | nein | ja | ja | nein |
| Dion CR0W | 2000 bis 2005 | nein | nein | nein | nein |  | ja | nein |
| Freeca I | 1997 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| Zinger I | 2005 bis 2015 | nein | nein | nein | nein | ja | ja | nein |
| Maven I | 2005 bis 2009 | nein | nein | nein | nein | ja | ja | nein |
| Delica T100 | 1968 bis 1979 |  | nein | nein |  |  |  |  |
| L300 L03 | ab 1979 | nein | nein | nein | nein | ja | ja | nein |
| L400 PA0 | 1994 bis 2007 | ja | nein | nein | nein |  | ja | nein |
| Delica D:5 CV0W | ab 2007 | ja | nein | nein | nein | ja | ja | nein |
| Delica D:2 MB15S | 2011 bis 2015 | nein | nein | nein | nein | ja | ja | nein |
| Delica D:2 MB36S | 2015 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| Delica D:2 MB37S | ab 2020 | nein | nein | nein | nein | ja | ja | nein |
| Delica D:3 M20 | 2011 bis 2019 | nein | nein | nein | nein | ja | ja | nein |
| Delica Cargo SK | 1999 bis 2011 | nein | nein | nein | nein | ja | ja | nein |
| Versa Van E26 | ab 2026 | nein | nein | nein | nein | ja | ja | nein |
| L200 L02 | 1978 bis 1986 | nein | nein | nein |  |  |  |  |
| L200 K00 | 1986 bis 2007 | ja | nein | nein | ja |  | ja | nein |
| Pajero LH | ab 2026 | nein | nein | nein | nein | ja | ja | nein |
| Pajero Evolution V55W | 1997 bis 1999 | nein | nein | nein | nein |  | ja | nein |
| Pajero Sport K90 | 1996 bis 2010 | ja | teils | nein | nein | ja | ja | nein |
| Xforce GR1W | ab 2023 | nein | nein | nein | nein | ja | ja | nein |
| Xpander NC1W | ab 2017 | nein | nein | nein | nein | ja | ja | nein |
| Destinator GT1W | ab 2025 | nein | nein | nein | nein | ja | ja | nein |
| Airtrek EV I | 2021 bis 2023 | ja | nein |  | nein | ja | ja | nein |
| ASX VR-e I | ab 2026 | nein | nein |  | nein | ja | ja | nein |
| Jeep J3 | 1953 bis 1998 | nein | nein | nein |  |  |  |  |
| Pistachio I | 1999 bis 1999 | nein | nein | nein | nein |  | ja | nein |

</details>

<details><summary>Mitsuoka (11)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Galue I | ab 1996 | nein | nein | nein | nein | nein | nein | nein |
| Himiko I | 2008 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| Himiko II | ab 2018 | nein | nein | nein | nein | nein | nein | nein |
| Nouera I | 2004 bis 2008 | nein | nein | nein | nein | nein | nein | nein |
| Nouera II | 2008 bis 2012 | nein | nein | nein | nein | nein | nein | nein |
| Orochi I | 2006 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| Rock Star I | 2018 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Viewt I | 1993 bis 2003 | nein | nein | nein |  |  |  |  |
| Viewt II | 2005 bis 2010 | nein | nein | nein | nein | nein | nein | nein |
| Viewt III | 2012 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| Viewt Story IV | ab 2023 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Miura (10)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 787 I | 1986 bis 1990 | nein | nein | nein |  |  |  |  |
| Saga I | 1984 bis 1988 | nein | nein | nein |  |  |  |  |
| Saga II | 1988 bis 1992 | nein | nein | nein |  |  |  |  |
| Spider I | 1983 bis 1988 | nein | nein | nein |  |  |  |  |
| Sport I | 1977 bis 1979 |  | nein | nein |  |  |  |  |
| Sport II | 1980 bis 1983 | nein | nein | nein |  |  |  |  |
| Targa I | 1982 bis 1988 | nein | nein | nein |  |  |  |  |
| Top Sport I | 1989 bis 1992 | nein | nein | nein |  |  |  |  |
| X11 I | 1990 bis 1992 | nein | nein | nein |  |  |  |  |
| X8 I | 1987 bis 1990 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Mobius (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 3 I | 2021 bis 2024 | nein | nein | nein | nein | nein | nein | nein |
| II I | 2014 bis 2016 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Moke (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Moke I | ab 2013 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Monteverdi (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Berlinetta I | 1972 bis 1976 |  | nein | nein |  |  |  |  |
| Hai 450 | 1970 bis 1973 |  | nein | nein |  |  |  |  |
| High Speed 375 I | 1967 bis 1976 |  | nein | nein |  |  |  |  |
| Safari I | 1976 bis 1982 | nein | nein | nein |  |  |  |  |
| Sahara I | 1978 bis 1980 |  | nein | nein |  |  |  |  |
| Sierra I | 1977 bis 1982 | nein | nein | nein |  |  |  |  |
| Tiara I | 1982 bis 1983 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Moretti (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 500 Coupe I | 1961 bis 1969 |  | nein | nein |  |  |  |  |
| Sportiva I | 1965 bis 1971 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Morgan (22)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 4/4 Series I | 1936 bis 1950 |  | nein | nein |  |  |  |  |
| 4/4 Series II | 1955 bis 1960 |  | nein | nein |  |  |  |  |
| 4/4 Series III | 1960 bis 1961 |  | nein | nein |  |  |  |  |
| 4/4 Series IV | 1961 bis 1963 |  | nein | nein |  |  |  |  |
| 4/4 Series V | 1963 bis 1968 |  | nein | nein |  |  |  |  |
| 4/4 1600 | 1968 bis 1993 | nein | nein | nein |  |  |  |  |
| 4/4 1800 | 1993 bis 2009 | nein | nein | nein | nein | nein | nein | nein |
| 4/4 1.6 Sigma | 2009 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| Plus 4 I | 1950 bis 1969 |  | nein | nein |  |  |  |  |
| Plus 4 II | 1985 bis 2000 | nein | nein | nein |  |  |  |  |
| Plus 4 III | 2005 bis 2020 | nein | ja | nein | nein | nein | nein | nein |
| Plus 4 Plus I | 1964 bis 1967 |  | nein | nein |  |  |  |  |
| Plus 8 I | 1968 bis 2004 | nein | nein | nein |  |  |  |  |
| Plus 8 II | 2012 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| Aero 8 I | 2000 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| Roadster I | 2004 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| 3 Wheeler I | 2012 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Plus Six I | 2019 bis 2025 | nein | ja | nein | nein | nein | nein | nein |
| Plus Four I | ab 2020 | nein | ja | nein | nein | nein | nein | nein |
| Super 3 I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| Midsummer I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| Supersport I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Mosler (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Intruder I | 1993 bis 2000 | nein | nein | nein | nein |  | nein | nein |
| MT900 I | 2001 bis 2011 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>MP Lafer (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| MP I | 1974 bis 1990 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Myers (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| NmG I | 2005 bis 2012 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Namco (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Pony I | 1974 bis 1983 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Nash (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 600 I | 1940 bis 1949 |  | nein | nein |  |  |  |  |
| Ambassador I | 1932 bis 1957 |  | nein | nein |  |  |  |  |
| Metropolitan I | 1953 bis 1961 |  | nein | nein |  |  |  |  |
| Nash-Healey I | 1950 bis 1954 |  | nein | nein |  |  |  |  |
| Rambler I | 1950 bis 1955 |  | nein | nein |  |  |  |  |
| Statesman I | 1950 bis 1956 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Nasr (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Şahin I | 1991 bis 2009 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Naza (8)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Bestari I | 2006 bis 2011 | nein | nein | nein | nein | nein | nein | nein |
| Citra FJ | 2005 bis 2012 | nein | nein | nein | nein | nein | nein | nein |
| Citra II Rondo UN | 2008 bis 2012 | nein | nein | nein | nein | nein | nein | nein |
| Forte TD | 2008 bis 2013 | nein | nein | nein | nein | nein | nein | nein |
| Ria KV-II | 2003 bis 2009 | nein | nein | nein | nein | nein | nein | nein |
| Sorento I | 2005 bis 2012 | nein | nein | nein | nein | nein | nein | nein |
| Suria SA | 2006 bis 2009 | nein | nein | nein | nein | nein | nein | nein |
| Sutera I | 2006 bis 2011 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Neckar (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Adria I | 1965 bis 1967 |  | nein | nein |  |  |  |  |
| Europa I | 1953 bis 1968 |  | nein | nein |  |  |  |  |
| Jagst I | 1956 bis 1969 |  | nein | nein |  |  |  |  |
| Weinsberg 500 I | 1959 bis 1963 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Neta (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Aya I | 2020 bis 2026 | ja | nein |  | nein | nein | nein | nein |
| GT I | 2023 bis 2024 | nein | nein |  | nein | nein | nein | nein |
| L I | 2024 bis 2024 | nein | nein | nein | nein | nein | nein | nein |
| N01 I | 2018 bis 2020 | nein | nein |  | nein | nein | nein | nein |
| S I | 2022 bis 2024 | nein | nein | nein | nein | nein | nein | nein |
| U I | 2020 bis 2026 | ja | nein |  | nein | nein | nein | nein |

</details>

<details><summary>NIO (15)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| ES8 I | 2018 bis 2022 | nein | nein |  | nein | nein | nein | teils |
| ES8 II | ab 2023 | nein | nein |  | nein | nein | nein | teils |
| ES6 I | ab 2019 | nein | ja |  | nein | nein | nein | teils |
| ES7 I | ab 2022 | nein | ja |  | nein | nein | nein | teils |
| ET7 I | ab 2022 | ja | ja |  | nein | nein | nein | teils |
| ET5 I | ab 2022 | nein | ja |  | nein | nein | nein | teils |
| Firefly I | ab 2025 | nein | ja |  | nein | nein | nein | nein |
| EC6 I | 2020 bis 2023 | nein | nein |  | nein | nein | nein | nein |
| EC6 II | ab 2023 | nein | nein |  | nein | nein | nein | nein |
| EC7 I | ab 2023 | nein | nein |  | nein | nein | nein | nein |
| EP9 I | 2016 bis 2019 | nein | nein |  | nein | nein | nein | nein |
| ES6 II | ab 2023 | nein | nein |  | nein | nein | nein | nein |
| ES8 III | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| ES9 I | ab 2026 | nein | nein |  | nein | nein | nein | nein |
| ET9 I | ab 2025 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Nissan (361)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Cherry N12 | 1982 bis 1986 | nein | nein | nein |  |  |  |  |
| Sunny B11 | 1981 bis 1986 | nein | nein | nein |  |  |  |  |
| Sunny N13 | 1986 bis 1991 | ja | nein | nein |  |  |  |  |
| Sunny N14 | 1990 bis 1995 | ja | nein | nein |  |  |  |  |
| Bluebird T12 | 1985 bis 1990 | ja | nein | nein |  |  |  |  |
| Micra K10 | 1982 bis 1992 | ja | teils | nein |  |  |  |  |
| Micra K11 | 1992 bis 2003 | ja | teils | nein | ja |  | ja | nein |
| Micra K12 | 2002 bis 2010 | ja | ja | nein | ja | ja | ja | ja |
| Micra K13 | 2010 bis 2020 | ja | ja | nein | ja | ja | ja | ja |
| Micra K14 | 2016 bis 2023 | ja | ja | nein | ja | ja | ja | ja |
| Micra K15 | ab 2025 | ja | ja |  | nein | ja | ja | teils |
| Almera N15 | 1995 bis 2000 | ja | teils | nein | nein |  | ja | nein |
| Almera N16 | 2000 bis 2006 | ja | teils | nein | nein |  | ja | teils |
| Almera Tino V10 | 2000 bis 2006 | ja | ja | nein | nein |  | ja | teils |
| Primera P10 | 1990 bis 1996 | ja | teils | nein |  |  |  |  |
| Primera P11 | 1996 bis 2002 | ja | teils | nein | nein |  | ja | nein |
| Primera P12 | 2001 bis 2008 | ja | ja | nein | nein | ja | ja | teils |
| Tiida C11 | 2004 bis 2012 | ja | ja | nein | nein | ja | ja | teils |
| Pulsar C13 | 2014 bis 2018 | ja | ja | nein | ja | ja | ja | teils |
| Note E11 | 2004 bis 2013 | ja | ja | nein | nein | ja | ja | teils |
| Note E12 | 2013 bis 2020 | ja | ja | nein | nein | ja | ja | teils |
| Cube Z12 | 2008 bis 2019 | ja | ja | nein | nein | ja | ja | teils |
| Pixo UA0 | 2009 bis 2013 | nein | ja | nein | nein | ja | ja | teils |
| Juke F15 | 2010 bis 2019 | ja | ja | nein | teils | ja | ja | ja |
| Juke F16 | ab 2019 | ja | ja | nein | ja | ja | ja | ja |
| Qashqai J10 | 2006 bis 2013 | ja | ja | nein | teils | ja | ja | ja |
| Qashqai J11 | 2013 bis 2021 | ja | ja | nein | ja | ja | ja | ja |
| Qashqai J12 | ab 2021 | ja | ja | nein | ja | ja | ja | ja |
| X-Trail T30 | 2000 bis 2007 | ja | teils | nein | teils |  | ja | teils |
| X-Trail T31 | 2007 bis 2015 | ja | teils | nein | ja | ja | ja | teils |
| X-Trail T32 | 2013 bis 2022 | ja | ja | nein | ja | ja | ja | teils |
| X-Trail T33 | ab 2021 | ja | ja | nein | ja | ja | ja | teils |
| Terrano WD21 | 1986 bis 1995 | nein | nein | nein |  |  |  |  |
| Terrano R20 | 1993 bis 2006 | ja | nein | nein | nein |  | ja | nein |
| Patrol Y60 | 1987 bis 1997 | ja | nein | nein | ja |  | ja | nein |
| Patrol Y61 | 1997 bis 2010 | ja | nein | nein | ja | ja | ja | nein |
| Patrol Y62 | 2010 bis 2024 | ja | nein | nein | ja | ja | ja | teils |
| Navara D21 | 1985 bis 1997 | ja | nein | nein |  |  |  |  |
| Navara D22 | 1997 bis 2005 | ja | nein | nein | ja |  | ja | nein |
| Navara D40 | 2005 bis 2015 | ja | nein | nein | ja | ja | ja | teils |
| Navara D23 | ab 2014 | ja | ja | nein | ja | ja | ja | teils |
| Murano Z50 | 2002 bis 2008 | ja | teils | nein | teils | ja | ja | teils |
| Murano Z51 | 2008 bis 2014 | ja | teils | nein | ja | ja | ja | teils |
| Murano Z52 | 2014 bis 2024 | ja | nein | nein | ja | ja | ja | teils |
| 300ZX Z31 | 1983 bis 1989 | ja | nein | nein |  |  |  |  |
| 300ZX Z32 | 1989 bis 2000 | ja | nein | nein | nein |  | ja | nein |
| 350Z Z33 | 2002 bis 2009 | ja | ja | nein | teils | ja | ja | teils |
| 370Z Z34 | 2008 bis 2020 | ja | ja | nein | teils | ja | ja | teils |
| Z RZ34 | ab 2022 | nein | ja | nein | teils | ja | ja | teils |
| GT-R R35 | 2007 bis 2025 | ja | ja | nein | nein | ja | ja | teils |
| Leaf ZE0 | 2010 bis 2017 | ja | nein |  | ja | ja | ja | teils |
| Leaf ZE1 | 2017 bis 2025 | ja | ja |  | ja | ja | ja | teils |
| Leaf ZE2 | ab 2025 | ja | nein |  | ja | ja | ja | teils |
| Ariya FE0 | ab 2022 | ja | ja |  | ja | ja | ja | teils |
| Serena C23 | 1991 bis 2001 | ja | nein | nein | nein |  | ja | nein |
| Primastar I | 2002 bis 2016 | nein | teils | nein | nein | ja | ja | nein |
| Primastar II | 2022 bis 2024 | ja | ja | nein | nein | ja | ja | nein |
| Interstar I | 2002 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| Interstar II | 2022 bis 2024 | ja | ja | nein | nein | ja | ja | nein |
| Interstar III | ab 2025 | nein | ja |  | nein | ja | ja | nein |
| NV200 M20 | ab 2009 | ja | ja | nein | teils | ja | ja | teils |
| Townstar I | ab 2021 | nein | ja | nein | nein | ja | ja | teils |
| NV300 I | 2016 bis 2021 | ja | ja | nein | nein | ja | ja | nein |
| NV400 I | 2012 bis 2021 | ja | ja | nein | nein | ja | ja | nein |
| Pathfinder R50 | 1995 bis 2004 | ja | nein | nein | ja |  | ja | teils |
| Pathfinder R51 | 2004 bis 2014 | ja | nein | nein | ja | ja | ja | teils |
| Pathfinder R52 | 2012 bis 2021 | ja | nein | nein | ja | ja | ja | teils |
| Pathfinder R53 | ab 2021 | ja | nein | nein | ja | ja | ja | teils |
| Altima L30 | 1998 bis 2001 | ja | nein | nein | ja |  | ja | teils |
| Altima L31 | 2002 bis 2006 | ja | nein | nein | ja |  | ja | teils |
| Altima L32 | 2007 bis 2012 | ja | nein | nein | ja | ja | ja | teils |
| Altima L33 | 2013 bis 2018 | ja | nein | nein | ja | ja | ja | teils |
| Altima L34 | ab 2019 | ja | nein | nein | ja | ja | ja | teils |
| Maxima A32 | 1995 bis 1999 | ja | nein | nein | ja |  | ja | teils |
| Maxima A33 | 2000 bis 2003 | ja | nein | nein | ja |  | ja | teils |
| Maxima A34 | 2004 bis 2008 | ja | nein | nein | ja | ja | ja | teils |
| Maxima A35 | 2009 bis 2015 | ja | nein | nein | ja | ja | ja | teils |
| Maxima A36 | 2016 bis 2023 | ja | nein | nein | ja | ja | ja | teils |
| Sentra B15 | 2000 bis 2006 | ja | nein | nein | ja |  | ja | teils |
| Sentra B16 | 2007 bis 2012 | ja | nein | nein | ja | ja | ja | teils |
| Sentra B17 | 2013 bis 2019 | ja | nein | nein | ja | ja | ja | teils |
| Sentra B18 | ab 2020 | ja | nein | nein | ja | ja | ja | teils |
| Versa C11 | 2007 bis 2012 | ja | nein | nein | ja | ja | ja | teils |
| Versa N17 | 2012 bis 2019 | ja | nein | nein | ja | ja | ja | teils |
| Versa N18 | 2020 bis 2025 | ja | nein | nein | ja | ja | ja | teils |
| Rogue S35 | 2008 bis 2013 | ja | nein | nein | ja | ja | ja | teils |
| Rogue T32 | 2014 bis 2020 | ja | nein | nein | ja | ja | ja | teils |
| Rogue T33 | ab 2021 | ja | nein | nein | ja | ja | ja | teils |
| Titan A60 | 2004 bis 2015 | ja | nein | nein | ja | ja | ja | teils |
| Titan A61 | 2016 bis 2024 | ja | nein | nein | ja | ja | ja | teils |
| Frontier D40 | 2005 bis 2021 | ja | nein | nein | ja | ja | ja | teils |
| Frontier D41 | ab 2022 | ja | nein | nein | ja | ja | ja | teils |
| Armada TA60 | 2004 bis 2015 | ja | nein | nein | ja | ja | ja | teils |
| Armada Y62 | 2017 bis 2024 | ja | nein | nein | ja | ja | ja | teils |
| Xterra WD22 | 2000 bis 2004 | ja | nein | nein | ja |  | ja | teils |
| Xterra N50 | 2005 bis 2015 | ja | nein | nein | ja | ja | ja | teils |
| Quest V42 | 2004 bis 2009 | ja | teils | nein | nein | ja | ja | teils |
| Kicks I | 2018 bis 2025 | ja | nein | nein | ja | ja | ja | nein |
| Kicks II | ab 2025 | ja | nein | nein | ja | ja | ja | nein |
| Murano IV | ab 2025 | ja | nein | nein | ja | ja | ja | nein |
| Armada III | ab 2025 | ja | nein | nein | ja | ja | ja | nein |
| NV F80 | 2012 bis 2021 | ja | nein | nein | ja | ja | ja | nein |
| Cherry N10 | 1981 bis 1982 | ja | nein | nein |  |  |  |  |
| Sunny Y10 | 1990 bis 1999 | ja | nein | nein |  |  |  |  |
| 200SX S12 | 1983 bis 1988 | nein | nein | nein |  |  |  |  |
| 200SX B14 | 1995 bis 1998 | nein | nein | nein | nein |  | ja | nein |
| 240SX S13 | 1989 bis 1994 | nein | nein | nein |  |  |  |  |
| 240SX S14 | 1995 bis 1998 | ja | nein | nein | nein |  | ja | nein |
| Altima U13 | 1993 bis 1997 | ja | nein | nein | ja |  | ja | nein |
| Axxess M11 | 1990 bis 1995 | nein | nein | nein |  |  |  |  |
| Frontier D22 | 1998 bis 2004 | ja | nein | nein | ja |  | ja | nein |
| Maxima G910 | 1981 bis 1984 | nein | nein | nein |  |  |  |  |
| Maxima PU11 | 1985 bis 1988 | nein | nein | nein |  |  |  |  |
| Pathfinder WD21 | 1987 bis 1995 | ja | nein | nein |  |  |  |  |
| Pickup D21 | 1986 bis 1997 | nein | nein | nein | nein |  | ja | nein |
| Quest V40 | 1993 bis 1998 | ja | nein | nein | nein |  | ja | nein |
| Quest V41 | 1999 bis 2002 | ja | nein | nein | nein |  | ja | nein |
| Quest RE52 | 2011 bis 2017 | ja | nein | nein | nein | ja | ja | nein |
| Rogue T34 | ab 2027 | nein | nein | nein | ja | ja | ja | nein |
| Sentra B11 | 1982 bis 1986 | nein | nein | nein |  |  |  |  |
| Sentra B12 | 1987 bis 1990 | nein | nein | nein |  |  |  |  |
| Sentra B13 | 1991 bis 1994 | nein | nein | nein |  |  |  |  |
| Sentra B14 | 1995 bis 1999 | ja | nein | nein | ja |  | ja | nein |
| Sentra B19 | ab 2026 | ja | nein | nein | ja | ja | ja | nein |
| Stanza T11 | 1981 bis 1986 | nein | nein | nein |  |  |  |  |
| Stanza T12 | 1986 bis 1989 | nein | nein | nein |  |  |  |  |
| Stanza U12 | 1989 bis 1992 | nein | nein | nein |  |  |  |  |
| 1400 B140 | 1971 bis 2008 | nein | nein | nein | nein | ja | ja | nein |
| 180SX RS13 | 1989 bis 1998 | nein | nein | nein |  |  |  |  |
| 200SX S13 | 1988 bis 1993 | ja | nein | nein |  |  |  |  |
| 200SX S14 | 1994 bis 2000 | ja | nein | nein |  |  |  |  |
| AD B11 | 1982 bis 1990 | nein | nein | nein |  |  |  |  |
| AD Y10 | 1990 bis 1999 | nein | nein | nein |  |  |  |  |
| AD Y11 | 1999 bis 2008 | nein | nein | nein | nein | ja | ja | nein |
| AD Y12 | 2006 bis 2025 | nein | nein | nein | nein | ja | ja | nein |
| Almera N17 | 2011 bis 2020 | ja | nein | nein | nein | ja | ja | nein |
| Almera N18 | ab 2019 | nein | nein | nein | nein | ja | ja | nein |
| Aprio I | 2007 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| Auster T12 | 1985 bis 1990 | nein | nein | nein |  |  |  |  |
| Avenir W10 | 1990 bis 1998 | nein | nein | nein |  |  |  |  |
| Avenir W11 | 1998 bis 2005 | nein | nein | nein | nein |  | ja | nein |
| Bassara JU30 | 1999 bis 2003 | nein | nein | nein | nein |  | ja | nein |
| Be-1 BK10 | 1987 bis 1988 | nein | nein | nein |  |  |  |  |
| Bluebird 910 | 1979 bis 1986 | nein | nein | nein |  |  |  |  |
| Bluebird U11 | 1983 bis 1990 | ja | nein | nein |  |  |  |  |
| Bluebird U12 | 1987 bis 1992 | nein | nein | nein |  |  |  |  |
| Bluebird U13 | 1991 bis 2007 | nein | nein | nein |  |  |  |  |
| Bluebird U14 | 1996 bis 2001 | nein | nein | nein | nein |  | ja | nein |
| Bluebird Sylphy G10 | 2000 bis 2005 | nein | nein | nein | nein |  | ja | nein |
| Bluebird Sylphy G11 | 2005 bis 2018 | nein | nein | nein | nein | ja | ja | nein |
| Caravan E20 | 1973 bis 1980 |  | nein | nein |  |  |  |  |
| Caravan E23 | 1980 bis 1986 | nein | nein | nein |  |  |  |  |
| Caravan E24 | 1986 bis 2015 | ja | nein | nein | nein | ja | ja | nein |
| Caravan E25 | 2001 bis 2014 | ja | nein | nein | nein | ja | ja | nein |
| Caravan E26 | ab 2012 | ja | nein | nein | nein | ja | ja | nein |
| Cedric 30 | 1960 bis 1965 |  | nein | nein |  |  |  |  |
| Cedric 130 | 1965 bis 1971 |  | nein | nein |  |  |  |  |
| Cedric 230 | 1971 bis 1975 |  | nein | nein |  |  |  |  |
| Cedric 330 | 1975 bis 1979 |  | nein | nein |  |  |  |  |
| Cedric 430 | 1979 bis 1983 | nein | nein | nein |  |  |  |  |
| Cedric Y30 | 1983 bis 1999 | ja | nein | nein |  |  |  |  |
| Cedric Y31 | 1987 bis 2014 | nein | nein | nein | nein | ja | ja | nein |
| Cedric Y32 | 1991 bis 1995 | nein | nein | nein |  |  |  |  |
| Cedric Y33 | 1995 bis 1999 | nein | nein | nein |  |  |  |  |
| Cedric Y34 | 1999 bis 2004 | nein | nein | nein | nein |  | ja | nein |
| Cefiro A31 | 1988 bis 1994 | nein | nein | nein |  |  |  |  |
| Cefiro A32 | 1994 bis 2000 | nein | nein | nein |  |  |  |  |
| Cefiro A33 | 1998 bis 2012 | nein | teils | nein | nein | ja | ja | nein |
| Cima Y31 | 1988 bis 1991 | nein | nein | nein |  |  |  |  |
| Cima Y32 | 1991 bis 1996 | nein | nein | nein |  |  |  |  |
| Cima Y33 | 1996 bis 2001 | nein | nein | nein | nein |  | ja | nein |
| Cima F50 | 2001 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| Cima Y51 | 2012 bis 2022 | nein | nein | nein | nein | ja | ja | nein |
| Civilian C240 | 1966 bis 1976 |  | nein | nein |  |  |  |  |
| Civilian C340 | 1976 bis 1982 | nein | nein | nein |  |  |  |  |
| Civilian W40 | 1982 bis 1999 | nein | nein | nein |  |  |  |  |
| Civilian W41 | 1999 bis 2021 | nein | nein | nein | nein | ja | ja | nein |
| Clipper U71 | 2003 bis 2013 | nein | nein | nein | nein | ja | ja | nein |
| Clipper EV LE0 | ab 2024 | nein | nein |  | nein | ja | ja | nein |
| Clipper Rio U71W | 2007 bis 2012 | nein | nein | nein | nein | ja | ja | nein |
| Crew K30 | 1993 bis 2009 | nein | nein | nein | nein | ja | ja | nein |
| Cube Z10 | 1998 bis 2002 | nein | nein | nein | nein |  | ja | nein |
| Cube Z11 | 2002 bis 2008 | nein | nein | nein | nein | ja | ja | nein |
| Dayz B21W | 2013 bis 2019 | nein | nein | nein | nein | ja | ja | nein |
| Dayz AA1 | ab 2019 | nein | nein | nein | nein | ja | ja | nein |
| Dayz Roox B21A | 2014 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| EXA N12 | 1982 bis 1986 | nein | nein | nein |  |  |  |  |
| EXA N13 | 1986 bis 1990 | nein | nein | nein |  |  |  |  |
| Elgrand E50 | 1997 bis 2002 | nein | nein | nein |  |  |  |  |
| Elgrand E51 | 2002 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| Elgrand E52 | 2010 bis 2026 | ja | nein | nein | nein | ja | ja | nein |
| Elgrand E53 | ab 2026 | nein | nein | nein | nein | ja | ja | nein |
| Expert W11 | 1999 bis 2006 | nein | nein | nein | nein |  | ja | nein |
| Fairlady Z S30 | 1969 bis 1978 |  | nein | nein |  |  |  |  |
| Fairlady Z S130 | 1978 bis 1983 | nein | nein | nein |  |  |  |  |
| Figaro FK10 | 1991 bis 1992 | nein | nein | nein |  |  |  |  |
| Frontier Pro P20 | ab 2025 | nein | nein | nein | nein | ja | ja | nein |
| Fuga Y50 | 2004 bis 2009 | nein | nein | nein | nein | ja | ja | nein |
| Fuga Y51 | 2009 bis 2022 | nein | nein | nein | nein | ja | ja | nein |
| Gloria A30 | 1967 bis 1971 |  | nein | nein |  |  |  |  |
| Gloria 230 | 1971 bis 1975 |  | nein | nein |  |  |  |  |
| Gloria 330 | 1975 bis 1979 |  | nein | nein |  |  |  |  |
| Gloria 430 | 1979 bis 1983 | nein | nein | nein |  |  |  |  |
| Gloria Y30 | 1983 bis 1999 | nein | nein | nein |  |  |  |  |
| Gloria Y31 | 1987 bis 1999 | nein | nein | nein |  |  |  |  |
| Gloria Y32 | 1991 bis 1995 | nein | nein | nein |  |  |  |  |
| Gloria Y33 | 1995 bis 1999 | nein | nein | nein |  |  |  |  |
| Gloria Y34 | 1999 bis 2004 | nein | nein | nein | nein |  | ja | nein |
| Gravite T15 | ab 2026 | nein | nein | nein | nein | ja | ja | nein |
| Homy B640 | 1965 bis 1973 |  | nein | nein |  |  |  |  |
| Hypermini EA0 | 1999 bis 2003 | nein | nein |  |  |  |  |  |
| Kait P15 | ab 2025 | nein | nein | nein | nein | ja | ja | nein |
| Kicks P15 | ab 2016 | nein | nein | nein | ja | ja | ja | nein |
| Kicks D15 | 2019 bis 2023 | nein | nein | nein | ja | ja | ja | nein |
| Kicks P16 | ab 2024 | nein | nein | nein | ja | ja | ja | nein |
| Kix H59A | 2008 bis 2012 | nein | nein | nein | nein | ja | ja | nein |
| Kubistar X76 | 2003 bis 2009 | nein | nein | nein | nein | ja | ja | nein |
| Lafesta B30 | 2004 bis 2012 | nein | nein | nein | nein | ja | ja | nein |
| Lafesta B35 | 2011 bis 2018 | nein | nein | nein | nein | ja | ja | nein |
| Lannia U15 | 2015 bis 2022 | nein | nein | nein | nein | ja | ja | nein |
| Largo GC22 | 1986 bis 1992 | nein | nein | nein |  |  |  |  |
| Largo W30 | 1992 bis 1999 | nein | nein | nein |  |  |  |  |
| Latio N17 | 2012 bis 2016 | nein | nein | nein | nein | ja | ja | nein |
| Laurel C30 | 1968 bis 1972 |  | nein | nein |  |  |  |  |
| Laurel C130 | 1972 bis 1977 |  | nein | nein |  |  |  |  |
| Laurel C230 | 1977 bis 1980 |  | nein | nein |  |  |  |  |
| Laurel C31 | 1980 bis 1984 | nein | nein | nein |  |  |  |  |
| Laurel C32 | 1984 bis 1989 | nein | nein | nein |  |  |  |  |
| Laurel C33 | 1989 bis 1993 | nein | nein | nein |  |  |  |  |
| Laurel C34 | 1993 bis 1997 | nein | nein | nein |  |  |  |  |
| Laurel C35 | 1997 bis 2002 | nein | nein | nein | nein |  | ja | nein |
| Leopard F30 | 1980 bis 1986 | nein | nein | nein |  |  |  |  |
| Leopard F31 | 1986 bis 1992 | nein | nein | nein |  |  |  |  |
| Leopard Y32 | 1992 bis 1996 | nein | nein | nein |  |  |  |  |
| Leopard Y33 | 1996 bis 2000 | nein | nein | nein | nein |  | ja | nein |
| Liberty M12 | 1998 bis 2004 | nein | nein | nein | nein |  | ja | nein |
| Livina L10 | 2006 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| Livina ND1W | ab 2019 | nein | nein | nein | nein | ja | ja | nein |
| Lucino B14 | 1994 bis 1999 | nein | nein | nein |  |  |  |  |
| Magnite DD0 | ab 2020 | nein | nein | nein | nein | ja | ja | nein |
| Maxima J30 | 1988 bis 1994 | nein | nein | nein |  |  |  |  |
| Mistral R20 | 1994 bis 1998 | nein | nein | nein |  |  |  |  |
| Moco MG21S | 2002 bis 2006 | nein | nein | nein | nein |  | ja | nein |
| Moco MG22S | 2006 bis 2011 | nein | nein | nein | nein | ja | ja | nein |
| Moco MG33S | 2011 bis 2016 | nein | nein | nein | nein | ja | ja | nein |
| N6 I | ab 2025 | nein | nein | nein | nein | ja | ja | nein |
| N7 I | ab 2025 | nein | nein |  | nein | ja | ja | nein |
| NP200 I | 2008 bis 2024 | nein | nein | nein | nein | ja | ja | nein |
| NT100 Clipper DR16T | ab 2013 | nein | nein | nein | nein | ja | ja | nein |
| NV100 Clipper DR64 | 2013 bis 2015 | nein | nein | nein | nein | ja | ja | nein |
| NV100 Clipper DR17 | ab 2015 | nein | nein | nein | nein | ja | ja | nein |
| NV250 I | 2019 bis 2021 | nein | ja | nein | nein | ja | ja | nein |
| NX B13 | 1990 bis 1996 | ja | nein | nein |  |  |  |  |
| NX7 I | ab 2026 | nein | nein | nein | nein | ja | ja | nein |
| NX8 I | ab 2026 | nein | nein | nein | nein | ja | ja | nein |
| Navara D27 | ab 2025 | ja | nein | nein | ja | ja | ja | nein |
| Note E13 | ab 2020 | nein | nein | nein | nein | ja | ja | nein |
| Otti H91W | 2005 bis 2006 | nein | nein | nein | nein |  | ja | nein |
| Otti H92W | 2006 bis 2013 | nein | nein | nein | nein | ja | ja | nein |
| Paladin WD22 | 2003 bis 2015 | nein | nein | nein | nein | ja | ja | nein |
| Pao PK10 | 1989 bis 1991 | nein | nein | nein |  |  |  |  |
| Patrol 4W60 | 1951 bis 1960 |  | nein | nein |  |  |  |  |
| Patrol 60 | 1960 bis 1980 |  | nein | nein |  |  |  |  |
| Patrol 160 | 1980 bis 1989 | nein | nein | nein |  |  |  |  |
| Patrol 260 | 1986 bis 2002 | nein | nein | nein |  |  |  |  |
| Patrol Y63 | ab 2024 | nein | nein | nein | ja | ja | ja | nein |
| Pickup 720 | 1983 bis 1993 | nein | nein | nein |  |  |  |  |
| Pickup (Mexico) D21 | 1993 bis 2008 | nein | nein | nein | nein | ja | ja | nein |
| Pino HC24S | 2007 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| Pintara R31 | 1986 bis 1990 | nein | nein | nein |  |  |  |  |
| Pintara U12 | 1989 bis 1992 | nein | nein | nein |  |  |  |  |
| Platina I | 2002 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| Prairie M10 | 1982 bis 1988 | nein | nein | nein |  |  |  |  |
| Prairie M11 | 1988 bis 1998 | nein | nein | nein |  |  |  |  |
| Presage U30 | 1998 bis 2003 | nein | nein | nein | nein |  | ja | nein |
| Presage U31 | 2003 bis 2009 | nein | nein | nein | nein | ja | ja | nein |
| Presea R10 | 1990 bis 1995 | nein | nein | nein |  |  |  |  |
| Presea R11 | 1995 bis 2000 | nein | nein | nein |  |  |  |  |
| President H150 | 1965 bis 1973 |  | nein | nein |  |  |  |  |
| President H250 | 1973 bis 1990 | nein | nein | nein |  |  |  |  |
| President HG50 | 1990 bis 2002 | nein | nein | nein |  |  |  |  |
| President PGF50 | 2003 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| Prince Royal A70 | 1966 bis 1967 |  | nein | nein |  |  |  |  |
| Pulsar N10 | 1978 bis 1982 | ja | nein | nein |  |  |  |  |
| Pulsar N12 | 1982 bis 1987 | ja | nein | nein |  |  |  |  |
| Pulsar N13 | 1986 bis 1991 | ja | nein | nein |  |  |  |  |
| Pulsar N14 | 1990 bis 1995 | ja | nein | nein |  |  |  |  |
| Pulsar N15 | 1995 bis 2000 | ja | nein | nein |  |  |  |  |
| Qashqai (China) J11 | ab 2015 | nein | nein | nein | nein | ja | ja | nein |
| R'nessa N30 | 1997 bis 2001 | nein | nein | nein | nein |  | ja | nein |
| Rasheen NB14 | 1994 bis 2000 | nein | nein | nein |  |  |  |  |
| Roox ML21S | 2009 bis 2013 | nein | nein | nein | nein | ja | ja | nein |
| Roox BA1 | 2020 bis 2025 | nein | nein | nein | nein | ja | ja | nein |
| Roox BA2 | ab 2025 | nein | nein | nein | nein | ja | ja | nein |
| S-Cargo G20 | 1989 bis 1991 | nein | nein | nein |  |  |  |  |
| Safari Y60 | 1987 bis 1997 | nein | nein | nein |  |  |  |  |
| Safari Y61 | 1997 bis 2007 | nein | nein | nein | nein |  | ja | nein |
| Sakura KE0 | ab 2022 | nein | nein |  | nein | ja | ja | nein |
| Santana M30 | 1984 bis 1989 | nein | nein | nein |  |  |  |  |
| Serena C24 | 1999 bis 2012 | nein | nein | nein | nein | ja | ja | nein |
| Serena C25 | 2005 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| Serena C26 | 2010 bis 2019 | nein | nein | nein | nein | ja | ja | nein |
| Serena C27 | 2016 bis 2026 | nein | nein | nein | nein | ja | ja | nein |
| Serena C28 | ab 2022 | nein | nein | nein | nein | ja | ja | nein |
| Silvia CSP311 | 1965 bis 1968 |  | nein | nein |  |  |  |  |
| Silvia S10 | 1975 bis 1979 |  | nein | nein |  |  |  |  |
| Silvia S110 | 1979 bis 1983 | nein | nein | nein |  |  |  |  |
| Silvia S12 | 1983 bis 1989 | nein | nein | nein |  |  |  |  |
| Silvia S13 | 1988 bis 1993 | nein | nein | nein |  |  |  |  |
| Silvia S14 | 1993 bis 2000 | nein | nein | nein |  |  |  |  |
| Silvia S15 | 1999 bis 2002 | ja | nein | nein | nein |  | ja | nein |
| Skyline C10 | 1968 bis 1972 |  | nein | nein |  |  |  |  |
| Skyline C110 | 1972 bis 1977 |  | nein | nein |  |  |  |  |
| Skyline C210 | 1977 bis 1981 | nein | nein | nein |  |  |  |  |
| Skyline R30 | 1981 bis 1987 | nein | nein | nein |  |  |  |  |
| Skyline R31 | 1985 bis 1990 | nein | nein | nein |  |  |  |  |
| Skyline R32 | 1989 bis 1994 | nein | nein | nein |  |  |  |  |
| Skyline R33 | 1993 bis 1998 | nein | nein | nein |  |  |  |  |
| Skyline R34 | 1998 bis 2002 | ja | nein | nein | nein |  | ja | nein |
| Skyline V35 | 2001 bis 2007 | nein | nein | nein | nein |  | ja | nein |
| Skyline V36 | 2006 bis 2016 | nein | nein | nein | nein | ja | ja | nein |
| Skyline V37 | ab 2014 | nein | nein | nein | nein | ja | ja | nein |
| Skyline Crossover J50 | 2009 bis 2016 | nein | nein | nein | nein | ja | ja | nein |
| Stagea WC34 | 1996 bis 2001 | nein | nein | nein | nein |  | ja | nein |
| Stagea M35 | 2001 bis 2007 | nein | nein | nein | nein |  | ja | nein |
| Sunny B12 | 1985 bis 1990 | ja | nein | nein |  |  |  |  |
| Sunny B13 | 1990 bis 1993 | nein | nein | nein |  |  |  |  |
| Sunny B14 | 1993 bis 2000 | nein | nein | nein |  |  |  |  |
| Sunny B15 | 1998 bis 2004 | nein | nein | nein | nein |  | ja | nein |
| Sylphy B17 | ab 2012 | ja | nein | nein | nein | ja | ja | nein |
| Sylphy B18 | ab 2019 | nein | nein | nein | nein | ja | ja | nein |
| Sylphy B19 | ab 2026 | nein | nein | nein | nein | ja | ja | nein |
| Teana J31 | 2003 bis 2009 | ja | nein | nein | nein | ja | ja | nein |
| Teana J32 | 2008 bis 2019 | ja | nein | nein | nein | ja | ja | nein |
| Teana L33 | 2013 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| Teana L34 | ab 2025 | nein | nein | nein | nein | ja | ja | nein |
| Tekton I | ab 2026 | nein | nein | nein | nein | ja | ja | nein |
| Terra WD23 | ab 2018 | nein | nein | nein | nein | ja | ja | nein |
| Terrano R50 | 1995 bis 2002 | nein | nein | nein |  |  |  |  |
| Terrano I | 2013 bis 2022 | nein | nein | nein | nein | ja | ja | nein |
| Tiida C12 | 2011 bis 2023 | ja | nein | nein | nein | ja | ja | nein |
| Tiida C13 | 2015 bis 2026 | ja | nein | nein | nein | ja | ja | nein |
| Tiida Latio C11 | 2004 bis 2012 | nein | nein | nein | nein | ja | ja | nein |
| Tino V10 | 1998 bis 2006 | nein | nein | nein | nein |  | ja | nein |
| Trade I | 1986 bis 2001 | nein | nein | nein |  |  |  |  |
| Tsubame Y10 | 1992 bis 2004 | nein | nein | nein |  |  |  |  |
| Tsuru B11 | 1984 bis 1987 | nein | nein | nein |  |  |  |  |
| Tsuru B12 | 1987 bis 1992 | nein | nein | nein |  |  |  |  |
| Tsuru B13 | 1992 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| Ute XFN | 1988 bis 1992 | nein | nein | nein |  |  |  |  |
| V-Drive N17 | 2019 bis 2026 | nein | nein | nein | nein | ja | ja | nein |
| Vanette C120 | 1978 bis 1988 | nein | nein | nein |  |  |  |  |
| Vanette C22 | 1985 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| Vanette S20 | 1994 bis 1999 | nein | nein | nein |  |  |  |  |
| Vanette S21 | 1998 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| Verita K11 | 1997 bis 2007 | nein | nein | nein | nein |  | ja | nein |
| Violet T11 | 1981 bis 1986 | nein | nein | nein |  |  |  |  |
| Wingroad Y10 | 1996 bis 1999 | nein | nein | nein | nein |  | ja | nein |
| Wingroad Y11 | 1999 bis 2005 | ja | nein | nein | nein |  | ja | nein |
| Wingroad Y12 | 2005 bis 2018 | ja | nein | nein | nein | ja | ja | nein |
| X-Trail T34 | ab 2026 | nein | nein | nein | ja | ja | ja | nein |

</details>

<details><summary>Niutron (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| NV I | 2022 bis 2022 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Noble (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| M10 I | 1999 bis 2000 | nein | nein | nein | nein |  | nein | nein |
| M12 I | 2000 bis 2008 | nein | nein | nein | nein | nein | nein | nein |
| M15 I | 2006 bis 2011 | nein | nein | nein | nein | nein | nein | nein |
| M400 I | 2006 bis 2007 | nein | nein | nein | nein |  | nein | nein |
| M500 I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| M600 I | 2010 bis 2018 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>NSU (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 1200 I | 1965 bis 1973 |  | nein | nein |  |  |  |  |
| Prinz I to 4 | 1958 bis 1973 |  | nein | nein |  |  |  |  |
| Prinz 1000 I | 1964 bis 1972 |  | nein | nein |  |  |  |  |
| Ro 80 I | 1967 bis 1977 |  | nein | nein |  |  |  |  |
| Sport-Prinz I | 1959 bis 1967 |  | nein | nein |  |  |  |  |
| TT I | 1965 bis 1972 |  | nein | nein |  |  |  |  |
| Wankel Spider I | 1964 bis 1967 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Nysa (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| N 59 to 522 I | 1959 bis 1994 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Oldsmobile (69)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Cutlass Ciera I | 1982 bis 1996 | ja | ja | nein |  |  |  |  |
| Cutlass Supreme V | 1988 bis 1997 | ja | nein | nein | nein |  | ja | nein |
| Eighty-Eight VIII | 1992 bis 1999 | ja | teils | nein | nein |  | ja | nein |
| Aurora I | 1995 bis 1999 | ja | nein | nein | nein |  | ja | nein |
| Aurora II | 2001 bis 2003 | ja | nein | nein | nein |  | ja | teils |
| Alero I | 1999 bis 2004 | ja | ja | nein | nein |  | ja | teils |
| Intrigue I | 1998 bis 2002 | ja | ja | nein | nein |  | ja | teils |
| Silhouette II | 1997 bis 2004 | ja | teils | nein | nein |  | ja | teils |
| Bravada III | 2002 bis 2004 | ja | nein | nein | nein |  | ja | teils |
| Achieva I | 1992 bis 1998 | ja | nein | nein | nein |  | ja | nein |
| F-Series I | 1930 bis 1938 |  | nein | nein |  |  |  |  |
| L-Series I | 1932 bis 1938 |  | nein | nein |  |  |  |  |
| Series 60 I | 1939 bis 1948 |  | nein | nein |  |  |  |  |
| Series 70 I | 1939 bis 1950 |  | nein | nein |  |  |  |  |
| 98 I | 1941 bis 1941 |  | nein | nein |  |  |  |  |
| 98 II | 1942 bis 1947 |  | nein | nein |  |  |  |  |
| 98 III | 1948 bis 1953 |  | nein | nein |  |  |  |  |
| 98 IV | 1954 bis 1956 |  | nein | nein |  |  |  |  |
| 98 V | 1957 bis 1958 |  | nein | nein |  |  |  |  |
| 98 VI | 1959 bis 1960 |  | nein | nein |  |  |  |  |
| 98 VII | 1961 bis 1964 |  | nein | nein |  |  |  |  |
| 98 VIII | 1965 bis 1970 |  | nein | nein |  |  |  |  |
| 98 IX | 1971 bis 1976 |  | nein | nein |  |  |  |  |
| 98 X | 1977 bis 1984 | nein | nein | nein |  |  |  |  |
| 98 XI | 1985 bis 1990 | nein | nein | nein |  |  |  |  |
| 98 XII | 1991 bis 1996 | ja | nein | nein | nein |  | ja | nein |
| Regency I | 1997 bis 1998 | ja | nein | nein | nein |  | ja | nein |
| Eighty-Eight I | 1949 bis 1953 |  | nein | nein |  |  |  |  |
| Eighty-Eight II | 1954 bis 1956 |  | nein | nein |  |  |  |  |
| Eighty-Eight III | 1957 bis 1958 |  | nein | nein |  |  |  |  |
| Eighty-Eight IV | 1959 bis 1960 |  | nein | nein |  |  |  |  |
| Eighty-Eight V | 1961 bis 1964 |  | nein | nein |  |  |  |  |
| Eighty-Eight VI | 1965 bis 1970 |  | nein | nein |  |  |  |  |
| Eighty-Eight VII | 1971 bis 1976 |  | nein | nein |  |  |  |  |
| Eighty-Eight VIIb | 1977 bis 1985 | nein | nein | nein |  |  |  |  |
| Eighty-Eight VIIc | 1986 bis 1991 | nein | nein | nein |  |  |  |  |
| Starfire I | 1961 bis 1966 |  | nein | nein |  |  |  |  |
| Starfire II | 1975 bis 1980 |  | nein | nein |  |  |  |  |
| Jetstar I I | 1964 bis 1965 |  | nein | nein |  |  |  |  |
| Cutlass I | 1961 bis 1963 |  | nein | nein |  |  |  |  |
| Cutlass II | 1964 bis 1967 |  | nein | nein |  |  |  |  |
| Cutlass III | 1968 bis 1972 |  | nein | nein |  |  |  |  |
| Cutlass IV | 1973 bis 1977 |  | nein | nein |  |  |  |  |
| Cutlass V | 1978 bis 1988 | nein | nein | nein |  |  |  |  |
| Cutlass VI | 1997 bis 1999 | ja | nein | nein | nein |  | ja | nein |
| Cutlass Supreme I | 1966 bis 1967 |  | nein | nein |  |  |  |  |
| Cutlass Supreme II | 1968 bis 1972 |  | nein | nein |  |  |  |  |
| Cutlass Supreme III | 1973 bis 1977 |  | nein | nein |  |  |  |  |
| Cutlass Supreme IV | 1978 bis 1988 | nein | nein | nein |  |  |  |  |
| Cutlass Calais I | 1985 bis 1991 | nein | nein | nein |  |  |  |  |
| 442 I | 1964 bis 1991 | nein | nein | nein |  |  |  |  |
| Hurst/Olds I | 1968 bis 1984 | nein | nein | nein |  |  |  |  |
| Vista Cruiser I | 1964 bis 1967 |  | nein | nein |  |  |  |  |
| Vista Cruiser II | 1968 bis 1972 |  | nein | nein |  |  |  |  |
| Vista Cruiser III | 1973 bis 1977 |  | nein | nein |  |  |  |  |
| Custom Cruiser I | 1971 bis 1976 |  | nein | nein |  |  |  |  |
| Custom Cruiser II | 1977 bis 1990 | nein | nein | nein |  |  |  |  |
| Custom Cruiser III | 1991 bis 1992 | nein | nein | nein |  |  |  |  |
| Toronado I | 1966 bis 1970 |  | nein | nein |  |  |  |  |
| Toronado II | 1971 bis 1978 |  | nein | nein |  |  |  |  |
| Toronado III | 1979 bis 1985 | nein | nein | nein |  |  |  |  |
| Toronado IV | 1986 bis 1992 | nein | nein | nein |  |  |  |  |
| Omega I | 1973 bis 1974 |  | nein | nein |  |  |  |  |
| Omega II | 1975 bis 1979 |  | nein | nein |  |  |  |  |
| Omega III | 1980 bis 1984 | nein | nein | nein |  |  |  |  |
| Firenza I | 1982 bis 1988 | nein | nein | nein |  |  |  |  |
| Bravada I | 1991 bis 1994 | nein | nein | nein |  |  |  |  |
| Bravada II | 1996 bis 2001 | nein | nein | nein | nein |  | ja | nein |
| Silhouette I | 1990 bis 1996 | nein | nein | nein | nein |  | ja | nein |

</details>

<details><summary>Omoda (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 5 I | ab 2022 | ja | ja | nein | nein | nein | nein | teils |
| 9 I | ab 2025 | nein | ja | nein | nein | nein | nein | nein |
| C7 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| O4 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Onvo (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| L60 I | ab 2024 | nein | nein |  | nein | nein | nein | nein |
| L90 I | ab 2025 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Opel (120)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Rekord E | 1977 bis 1986 | ja | teils | nein |  |  |  |  |
| Kadett D | 1979 bis 1984 | ja | teils | nein |  |  |  |  |
| Kadett E | 1984 bis 1991 | ja | teils | nein |  |  |  |  |
| Ascona C | 1981 bis 1988 | ja | teils | nein |  |  |  |  |
| Senator B | 1987 bis 1993 | ja | nein | nein |  |  |  |  |
| Omega A | 1986 bis 1994 | ja | ja | nein |  |  |  |  |
| Omega B | 1994 bis 2003 | ja | teils | nein | nein |  | nein | nein |
| Vectra A | 1988 bis 1995 | ja | ja | nein |  |  |  |  |
| Vectra B | 1995 bis 2002 | ja | ja | nein | nein |  | nein | nein |
| Vectra C | 2002 bis 2008 | ja | teils | nein | nein | ja | nein | nein |
| Insignia A | 2008 bis 2017 | ja | ja | nein | nein | ja | nein | ja |
| Insignia B | 2017 bis 2022 | ja | ja | nein | nein | ja | nein | ja |
| Calibra A | 1989 bis 1997 | ja | ja | nein | nein |  | nein | nein |
| Corsa A | 1982 bis 1993 | ja | teils | nein |  |  |  |  |
| Corsa B | 1993 bis 2000 | ja | ja | nein | nein |  | nein | nein |
| Corsa C | 2000 bis 2006 | ja | ja | nein | nein |  | nein | ja |
| Corsa D | 2006 bis 2014 | ja | ja | ja | nein | ja | nein | ja |
| Corsa E | 2014 bis 2019 | ja | ja | nein | nein | ja | nein | ja |
| Corsa F | ab 2019 | ja | ja | nein | teils | ja | nein | teils |
| Astra F | 1991 bis 2003 | ja | ja | nein | nein |  | nein | nein |
| Astra G | 1998 bis 2009 | ja | ja | nein | nein | ja | nein | ja |
| Astra H | 2004 bis 2014 | ja | ja | ja | nein | ja | nein | ja |
| Astra J | 2009 bis 2018 | ja | ja | ja | nein | ja | nein | ja |
| Astra K | 2015 bis 2021 | ja | ja | nein | nein | ja | nein | ja |
| Astra L | ab 2021 | ja | ja | nein | nein | ja | nein | teils |
| Tigra A | 1994 bis 2001 | ja | ja | nein | nein |  | nein | nein |
| Tigra TwinTop B | 2004 bis 2009 | ja | ja | nein | nein | ja | nein | nein |
| Zafira A | 1999 bis 2005 | ja | teils | nein | nein |  | nein | nein |
| Zafira B | 2005 bis 2014 | ja | ja | nein | nein | ja | nein | ja |
| Zafira Tourer C | 2011 bis 2019 | ja | ja | nein | nein | ja | nein | teils |
| Zafira Life I | ab 2019 | ja | ja | nein | nein | ja | nein | teils |
| Meriva A | 2003 bis 2010 | ja | ja | nein | nein | ja | nein | nein |
| Meriva B | 2010 bis 2017 | ja | ja | nein | nein | ja | nein | teils |
| Agila A | 2000 bis 2007 | ja | teils | nein | nein |  | nein | nein |
| Agila B | 2008 bis 2014 | ja | ja | nein | nein | ja | nein | teils |
| Frontera A | 1991 bis 1998 | ja | nein | nein | nein |  | nein | nein |
| Frontera B | 1998 bis 2004 | ja | nein | nein | nein |  | nein | nein |
| Frontera I | ab 2024 | ja | ja | nein | nein | ja | nein | teils |
| Monterey I | 1992 bis 1999 | ja | nein | nein | nein |  | nein | nein |
| Sintra I | 1996 bis 1999 | ja | ja | nein | nein |  | nein | nein |
| Speedster I | 2000 bis 2005 | ja | ja | nein | nein |  | nein | nein |
| GT I | 2007 bis 2009 | ja | ja | nein | nein | ja | nein | nein |
| Antara I | 2006 bis 2015 | ja | teils | nein | nein | ja | nein | nein |
| Mokka A | 2012 bis 2019 | ja | ja | nein | nein | ja | nein | teils |
| Mokka B | ab 2020 | ja | ja | nein | ja | ja | nein | teils |
| Adam I | 2012 bis 2019 | ja | ja | nein | nein | ja | nein | teils |
| Karl I | 2015 bis 2019 | ja | ja | nein | nein | ja | nein | teils |
| Crossland I | ab 2017 | ja | ja | nein | nein | ja | nein | teils |
| Grandland I | 2017 bis 2024 | ja | ja | nein | nein | ja | nein | teils |
| Grandland II | ab 2024 | ja | ja | nein | nein | ja | nein | teils |
| Ampera I | 2011 bis 2015 | ja | ja | nein | nein | ja | nein | teils |
| Ampera-e I | 2017 bis 2019 | ja | ja |  | nein | ja | nein | teils |
| Combo B | 1994 bis 2001 | ja | nein | nein | nein |  | nein | nein |
| Combo C | 2001 bis 2011 | ja | ja | nein | nein | ja | nein | nein |
| Combo D | 2011 bis 2018 | ja | ja | nein | nein | ja | nein | teils |
| Combo E | ab 2018 | ja | ja | nein | nein | ja | nein | teils |
| Vivaro A | 2001 bis 2014 | ja | teils | nein | nein | ja | nein | nein |
| Vivaro B | 2014 bis 2019 | ja | ja | nein | nein | ja | nein | teils |
| Vivaro C | ab 2019 | ja | ja | nein | nein | ja | nein | teils |
| Movano A | 1998 bis 2010 | ja | nein | nein | nein | ja | nein | nein |
| Movano B | 2010 bis 2021 | ja | ja | nein | nein | ja | nein | teils |
| Movano C | ab 2021 | ja | ja | nein | nein | ja | nein | teils |
| Signum C | 2003 bis 2008 | ja | nein | nein | nein | ja | nein | nein |
| 1,2 Liter I | 1931 bis 1935 |  | nein | nein |  |  |  |  |
| P4 I | 1935 bis 1937 |  | nein | nein |  |  |  |  |
| Super 6 I | 1937 bis 1938 |  | nein | nein |  |  |  |  |
| Olympia OL35 | 1935 bis 1937 |  | nein | nein |  |  |  |  |
| Olympia OL38 | 1937 bis 1949 |  | nein | nein |  |  |  |  |
| Olympia 1950 | 1950 bis 1953 |  | nein | nein |  |  |  |  |
| Olympia A | 1967 bis 1970 |  | nein | nein |  |  |  |  |
| Olympia Rekord I | 1953 bis 1957 |  | nein | nein |  |  |  |  |
| Rekord P1 | 1957 bis 1960 |  | nein | nein |  |  |  |  |
| Rekord P2 | 1960 bis 1963 |  | nein | nein |  |  |  |  |
| Rekord A | 1963 bis 1965 |  | nein | nein |  |  |  |  |
| Rekord B | 1965 bis 1966 |  | nein | nein |  |  |  |  |
| Rekord C | 1966 bis 1971 |  | nein | nein |  |  |  |  |
| Rekord D | 1972 bis 1977 |  | nein | nein |  |  |  |  |
| Kadett I | 1936 bis 1940 |  | nein | nein |  |  |  |  |
| Kadett A | 1962 bis 1965 |  | nein | nein |  |  |  |  |
| Kadett B | 1965 bis 1973 |  | nein | nein |  |  |  |  |
| Kadett C | 1973 bis 1979 |  | nein | nein |  |  |  |  |
| Kapitän I | 1938 bis 1940 |  | nein | nein |  |  |  |  |
| Kapitän 1948 | 1948 bis 1951 |  | nein | nein |  |  |  |  |
| Kapitän 1951 | 1951 bis 1953 |  | nein | nein |  |  |  |  |
| Kapitän 1953 | 1953 bis 1958 |  | nein | nein |  |  |  |  |
| Kapitän P1 | 1958 bis 1959 |  | nein | nein |  |  |  |  |
| Kapitän P2 | 1959 bis 1963 |  | nein | nein |  |  |  |  |
| Kapitän A | 1964 bis 1968 |  | nein | nein |  |  |  |  |
| Kapitän B | 1969 bis 1970 |  | nein | nein |  |  |  |  |
| Admiral I | 1937 bis 1939 |  | nein | nein |  |  |  |  |
| Admiral A | 1964 bis 1968 |  | nein | nein |  |  |  |  |
| Admiral B | 1969 bis 1977 |  | nein | nein |  |  |  |  |
| Diplomat A | 1964 bis 1968 |  | nein | nein |  |  |  |  |
| Diplomat B | 1969 bis 1977 |  | nein | nein |  |  |  |  |
| Commodore A | 1967 bis 1971 |  | nein | nein |  |  |  |  |
| Commodore B | 1972 bis 1977 |  | nein | nein |  |  |  |  |
| Commodore C | 1978 bis 1986 | nein | nein | nein |  |  |  |  |
| Ascona A | 1970 bis 1975 |  | nein | nein |  |  |  |  |
| Ascona B | 1975 bis 1981 | nein | nein | nein |  |  |  |  |
| Manta A | 1970 bis 1975 |  | nein | nein |  |  |  |  |
| Manta B | 1975 bis 1988 | ja | nein | nein |  |  |  |  |
| GT 1968 | 1968 bis 1973 |  | nein | nein |  |  |  |  |
| Senator A | 1978 bis 1986 | ja | nein | nein |  |  |  |  |
| Monza A | 1977 bis 1986 | ja | nein | nein |  |  |  |  |
| Cascada I | 2013 bis 2019 | ja | ja | nein | nein | ja | nein | nein |
| Combo A | 1986 bis 1993 | nein | nein | nein |  |  |  |  |
| Chevette I | 1980 bis 1982 | nein | nein | nein |  |  |  |  |
| Blitz 1952 | 1952 bis 1960 |  | nein | nein |  |  |  |  |
| Blitz A | 1960 bis 1965 |  | nein | nein |  |  |  |  |
| Blitz B | 1965 bis 1975 |  | nein | nein |  |  |  |  |
| Bedford Blitz CF | 1973 bis 1987 | nein | nein | nein |  |  |  |  |
| Arena I | 1997 bis 2001 | nein | nein | nein | nein |  | nein | nein |
| Campo TF | 1991 bis 2001 | ja | nein | nein | nein |  | nein | nein |
| Rocks-e I | ab 2021 | nein | nein |  | nein | ja | nein | nein |
| Corsa Utility C | 2004 bis 2010 | nein | nein | nein | nein | ja | nein | nein |
| Blazer I | 1995 bis 2002 | nein | nein | nein | nein |  | nein | nein |
| Kadett (South Africa) F | 1991 bis 1999 | nein | nein | nein |  |  |  |  |
| Commodore (South Africa) C | 1982 bis 1986 | nein | nein | nein |  |  |  |  |
| Corsa (South Africa) B | 1996 bis 2007 | nein | nein | nein | nein |  | nein | nein |
| Corsa (India) B | 2000 bis 2005 | nein | nein | nein | nein |  | nein | nein |

</details>

<details><summary>ORA (8)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 03 I | ab 2021 | ja | teils |  | nein | nein | nein | teils |
| 07 I | ab 2022 | nein | nein |  | nein | nein | nein | teils |
| 5 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Ballet Cat I | ab 2022 | nein | nein |  | nein | nein | nein | nein |
| Black Cat I | 2019 bis 2022 | nein | nein |  | nein | nein | nein | nein |
| iQ I | 2018 bis 2020 | nein | nein |  | nein | nein | nein | nein |
| White Cat I | 2020 bis 2022 | nein | nein |  | nein | nein | nein | nein |
| 7 I | ab 2022 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>OSCA (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 1600 GT I | 1960 bis 1963 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Otosan (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| P2 500 I | 1971 bis 1991 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Oullim (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Spirra I | 2008 bis 2017 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Packard (11)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 200 I | 1951 bis 1952 |  | nein | nein |  |  |  |  |
| 300 I | 1951 bis 1952 |  | nein | nein |  |  |  |  |
| Caribbean I | 1953 bis 1956 |  | nein | nein |  |  |  |  |
| Cavalier I | 1953 bis 1954 |  | nein | nein |  |  |  |  |
| Clipper I to III | 1941 bis 1957 |  | nein | nein |  |  |  |  |
| Executive I | 1956 bis 1956 |  | nein | nein |  |  |  |  |
| Four Hundred I | 1955 bis 1956 |  | nein | nein |  |  |  |  |
| Hawk I | 1958 bis 1958 |  | nein | nein |  |  |  |  |
| Patrician I | 1951 bis 1956 |  | nein | nein |  |  |  |  |
| Station Sedan I | 1948 bis 1950 |  | nein | nein |  |  |  |  |
| Super Eight I | 1933 bis 1951 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Pagani (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Huayra I | 2011 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Utopia I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| Zonda I | 1999 bis 2019 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Panhard (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 24 I | 1963 bis 1967 |  | nein | nein |  |  |  |  |
| CD I | 1963 bis 1965 |  | nein | nein |  |  |  |  |
| Dyna X I | 1945 bis 1954 |  | nein | nein |  |  |  |  |
| Dyna Z I | 1953 bis 1960 |  | nein | nein |  |  |  |  |
| Junior I | 1952 bis 1956 |  | nein | nein |  |  |  |  |
| PL 17 I | 1959 bis 1965 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Panoz (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| AIV Roadster I | 1996 bis 1999 | nein | nein | nein | nein |  | nein | nein |
| Esperante I | 2000 bis 2007 | nein | nein | nein | nein |  | nein | nein |
| Esperante II | 2014 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| Roadster I | 1992 bis 1995 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Panther (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| De Ville I | 1974 bis 1985 | nein | nein | nein |  |  |  |  |
| J72 I | 1972 bis 1981 | nein | nein | nein |  |  |  |  |
| Kallista I | 1982 bis 1990 | nein | nein | nein |  |  |  |  |
| Lima I | 1976 bis 1982 | nein | nein | nein |  |  |  |  |
| Rio I | 1975 bis 1977 |  | nein | nein |  |  |  |  |
| Solo I | 1989 bis 1990 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Passport (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Optima I | 1988 bis 1991 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Paxster (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Paxster I | 2020 bis 2025 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Pegaso (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Z-102 I | 1951 bis 1958 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Perodua (19)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Kancil L200 | 1994 bis 2009 | nein | nein | nein | nein | nein | nein | nein |
| Rusa I | 1996 bis 2007 | nein | nein | nein | nein |  | nein | nein |
| Kembara J100 | 1998 bis 2008 | nein | nein | nein | nein | nein | nein | nein |
| Kenari L900 | 2000 bis 2009 | nein | nein | nein | nein | nein | nein | nein |
| Kelisa L700 | 2001 bis 2007 | nein | nein | nein | nein |  | nein | nein |
| Myvi M300 | 2005 bis 2011 | nein | nein | nein | nein | nein | nein | nein |
| Myvi M600 | 2011 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Myvi M800 | ab 2017 | nein | nein | nein | nein | nein | nein | nein |
| Viva L251 | 2007 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| Nautica J200 | 2008 bis 2009 | nein | nein | nein | nein | nein | nein | nein |
| Alza M500 | 2009 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Alza W150 | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| Axia B200 | 2014 bis 2026 | nein | nein | nein | nein | nein | nein | nein |
| Axia A300 | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Bezza B300 | ab 2016 | nein | nein | nein | nein | nein | nein | nein |
| Aruz F850 | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| Ativa A270 | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| Traz AC200 | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| QV-E P101 | ab 2025 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Peugeot (103)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 104 I | 1972 bis 1988 | nein | teils | nein |  |  |  |  |
| 205 I | 1983 bis 1999 | ja | ja | nein |  |  |  |  |
| 305 I | 1977 bis 1989 | ja | ja | nein |  |  |  |  |
| 309 I | 1985 bis 1993 | ja | ja | nein |  |  |  |  |
| 405 I | 1987 bis 1997 | ja | ja | nein | nein |  | nein | nein |
| 505 I | 1979 bis 1992 | ja | teils | nein |  |  |  |  |
| 605 I | 1989 bis 1999 | ja | teils | nein | nein |  | nein | nein |
| 106 I | 1991 bis 2003 | ja | teils | nein | nein |  | nein | nein |
| 306 I | 1993 bis 2002 | ja | teils | nein | nein |  | nein | nein |
| 406 I | 1995 bis 2004 | ja | teils | nein | nein |  | nein | teils |
| 806 I | 1994 bis 2002 | ja | teils | nein | nein |  | nein | nein |
| 206 I | 1998 bis 2012 | ja | teils | nein | nein | ja | nein | ja |
| 307 I | 2001 bis 2008 | ja | teils | nein | nein | ja | nein | teils |
| 407 I | 2004 bis 2011 | ja | teils | nein | nein | ja | nein | teils |
| 607 I | 1999 bis 2010 | ja | ja | nein | nein | ja | nein | teils |
| 807 I | 2002 bis 2014 | ja | teils | nein | nein | ja | nein | teils |
| 1007 I | 2005 bis 2009 | ja | ja | nein | nein | ja | nein | nein |
| 107 I | 2005 bis 2014 | ja | ja | nein | ja | ja | nein | nein |
| 207 I | 2006 bis 2014 | ja | ja | nein | ja | ja | nein | ja |
| 308 I | 2007 bis 2013 | ja | nein | nein | ja | ja | nein | ja |
| 308 II | 2013 bis 2021 | ja | ja | nein | ja | ja | nein | ja |
| 308 III | ab 2021 | ja | ja | nein | ja | ja | nein | nein |
| 408 I | ab 2022 | ja | ja | nein | ja | ja | nein | nein |
| 508 I | 2010 bis 2018 | ja | teils | nein | ja | ja | nein | nein |
| 508 II | ab 2018 | ja | ja | nein | ja | ja | nein | nein |
| 108 I | 2014 bis 2021 | ja | ja | nein | nein | ja | nein | nein |
| 208 I | 2012 bis 2019 | ja | ja | nein | ja | ja | nein | ja |
| 208 II | ab 2019 | ja | ja | nein | ja | ja | nein | nein |
| 2008 I | 2013 bis 2019 | ja | ja | nein | ja | ja | nein | nein |
| 2008 II | ab 2019 | ja | ja | nein | ja | ja | nein | nein |
| 3008 I | 2009 bis 2016 | ja | ja | nein | ja | ja | nein | ja |
| 3008 II | 2016 bis 2023 | ja | ja | nein | ja | ja | nein | ja |
| 3008 III | ab 2023 | ja | ja | nein | ja | ja | nein | nein |
| 5008 I | 2009 bis 2017 | ja | ja | nein | ja | ja | nein | nein |
| 5008 II | 2017 bis 2023 | ja | ja | nein | ja | ja | nein | nein |
| 5008 III | ab 2024 | ja | ja | nein | ja | ja | nein | nein |
| 4007 I | 2007 bis 2012 | ja | teils | nein | nein | ja | nein | nein |
| iOn I | 2010 bis 2020 | ja | ja |  | nein | ja | nein | nein |
| RCZ I | 2010 bis 2015 | ja | ja | nein | ja | ja | nein | nein |
| Partner I | 1996 bis 2008 | ja | teils | nein | teils | ja | nein | nein |
| Partner II | 2008 bis 2018 | ja | ja | nein | ja | ja | nein | nein |
| Partner III | ab 2018 | ja | ja | nein | ja | ja | nein | nein |
| Expert I | 1995 bis 2007 | ja | teils | nein | nein |  | nein | nein |
| Expert II | 2007 bis 2016 | ja | ja | nein | nein | ja | nein | nein |
| Expert III | ab 2016 | ja | ja | nein | nein | ja | nein | nein |
| Boxer I | 1994 bis 2006 | ja | nein | nein | nein |  | nein | nein |
| Boxer II | ab 2006 | ja | nein | nein | nein | ja | nein | nein |
| Bipper I | 2008 bis 2018 | ja | ja | nein | nein | ja | nein | nein |
| 301 I | 2012 bis 2022 | ja | nein | nein | nein | ja | nein | nein |
| 4008 I | 2012 bis 2017 | ja | nein | nein | nein | ja | nein | nein |
| 207 Compact I | 2008 bis 2016 | nein | nein | nein | nein | ja | nein | nein |
| Hoggar I | 2011 bis 2015 | nein | nein | nein | nein | ja | nein | nein |
| 504 (Argentina) I | 1969 bis 1999 | nein | nein | nein |  |  |  |  |
| 504 I | 1968 bis 1983 | nein | nein | nein |  |  |  |  |
| 504 Pick-up I | 1979 bis 1993 | nein | nein | nein |  |  |  |  |
| J5 I | 1981 bis 1993 | ja | nein | nein |  |  |  |  |
| 404 I | 1960 bis 1975 |  | nein | nein |  |  |  |  |
| 404 Pick-up I | 1967 bis 1988 | nein | nein | nein |  |  |  |  |
| 304 I | 1969 bis 1980 |  | nein | nein |  |  |  |  |
| 203 I | 1948 bis 1960 |  | nein | nein |  |  |  |  |
| 403 I | 1955 bis 1966 |  | nein | nein |  |  |  |  |
| 204 I | 1965 bis 1976 |  | nein | nein |  |  |  |  |
| J7 I | 1965 bis 1980 |  | nein | nein |  |  |  |  |
| 604 I | 1975 bis 1985 | nein | nein | nein |  |  |  |  |
| J9 I | 1981 bis 1991 | nein | nein | nein |  |  |  |  |
| 201 I | 1930 bis 1937 |  | nein | nein |  |  |  |  |
| 202 I | 1938 bis 1949 |  | nein | nein |  |  |  |  |
| 301 1932 | 1932 bis 1936 |  | nein | nein |  |  |  |  |
| 302 I | 1936 bis 1938 |  | nein | nein |  |  |  |  |
| 401 I | 1934 bis 1935 |  | nein | nein |  |  |  |  |
| 402 I | 1935 bis 1942 |  | nein | nein |  |  |  |  |
| 601 I | 1934 bis 1935 |  | nein | nein |  |  |  |  |
| VLV I | 1941 bis 1945 |  | nein |  |  |  |  |  |
| D3 I | 1950 bis 1955 |  | nein | nein |  |  |  |  |
| D4 I | 1955 bis 1965 |  | nein | nein |  |  |  |  |
| SK I | 1933 bis 1938 |  | nein | nein |  |  |  |  |
| P4 I | 1981 bis 2016 | nein | nein | nein |  |  |  |  |
| 504 (Africa) Nigeria, Kenya | 1975 bis 2006 | nein | nein | nein |  |  |  |  |
| 504 (China) Pick-up | 1989 bis 1997 | nein | nein | nein |  |  |  |  |
| J9 (Turkey) Karsan | 1981 bis 2010 | nein | nein | nein |  |  |  |  |
| 505 (Argentina) I | 1981 bis 1995 | nein | nein | nein |  |  |  |  |
| 505 (China) I | 1990 bis 1997 | nein | nein | nein |  |  |  |  |
| 405 (Argentina) I | 1991 bis 2002 | nein | nein | nein |  |  |  |  |
| 206 (South America) I | 1999 bis 2013 | nein | nein | nein | nein | ja | nein | nein |
| 207 (China) I | 2008 bis 2013 | nein | nein | nein | nein | ja | nein | nein |
| 307 (Argentina) I | 2004 bis 2011 | nein | nein | nein | nein | ja | nein | nein |
| 307 (China) I | 2004 bis 2014 | nein | nein | nein | nein | ja | nein | nein |
| 308 (Argentina) I | 2011 bis 2021 | nein | nein | nein | nein | ja | nein | nein |
| 308 (China) I | 2011 bis 2016 | nein | nein | nein | nein | ja | nein | nein |
| 408 (China, Russia) I | 2010 bis 2022 | ja | nein | nein | nein | ja | nein | nein |
| 408 (China) II | ab 2014 | nein | nein | nein | nein | ja | nein | nein |
| 308 (China) II | 2016 bis 2021 | nein | nein | nein | nein | ja | nein | nein |
| 309 (India) I | 1995 bis 1997 | nein | nein | nein |  |  |  |  |
| 3008 (China) I | 2010 bis 2019 | nein | nein | nein | nein | ja | nein | nein |
| 4008 (China) II | ab 2016 | nein | nein | nein | nein | ja | nein | nein |
| 508 (China) II | ab 2018 | nein | nein | nein | nein | ja | nein | nein |
| 208 (Brazil) I | 2013 bis 2020 | nein | nein | nein | nein | ja | nein | nein |
| 2008 (Brazil) I | 2015 bis 2023 | nein | nein | nein | nein | ja | nein | nein |
| Partner (Argentina) I | 1998 bis 2026 | nein | nein | nein | nein | ja | nein | nein |
| Boxer (Brazil) I | 2000 bis 2016 | nein | nein | nein | nein | ja | nein | nein |
| Landtrek I | ab 2020 | ja | nein | nein | nein | ja | nein | nein |
| Pick Up I | 2017 bis 2020 | nein | nein | nein | nein | ja | nein | nein |
| 406 (Egypt) I | 1996 bis 2008 | nein | nein | nein | nein | ja | nein | nein |

</details>

<details><summary>PGO (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Cévennes I | ab 2008 | nein | nein | nein | nein | nein | nein | nein |
| Hemera I | ab 2008 | nein | nein | nein | nein | nein | nein | nein |
| Speedster 356 I | 1998 bis 2004 | nein | nein | nein | nein |  | nein | nein |
| Speedster II I | ab 2002 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Piaggio (9)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Ape 50 I | ab 1965 | nein | nein | nein | nein | nein | nein | nein |
| Ape 501 and 601 I | 1978 bis 1996 | nein | nein | nein |  |  |  |  |
| Ape Calessino I | 1969 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Ape Classic I | 2006 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Ape TM I | 2000 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| M500 I | 2005 bis 2005 | nein | nein | nein |  |  |  |  |
| Porter I | 1992 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Porter NP6 II | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| Quargo I | 2004 bis 2016 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Pilgrim (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Bulldog I | 1985 bis 1997 | nein | nein | nein |  |  |  |  |
| Family Tourer I | 1989 bis 2000 | nein | nein | nein |  |  |  |  |
| Speedster I | ab 2002 | nein | nein | nein | nein | nein | nein | nein |
| Sumo I | ab 1987 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Pininfarina (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| B95 I | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| Battista I | 2022 bis 2025 | nein | nein |  | nein | nein | nein | nein |
| Spidereuropa I | 1981 bis 1986 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Pinzgauer (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 710 / 712 I | 1971 bis 1985 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Plymouth (70)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Reliant K | 1981 bis 1989 | ja | teils | nein |  |  |  |  |
| Horizon I | 1978 bis 1990 | ja | ja | nein |  |  |  |  |
| Acclaim I | 1989 bis 1995 | ja | teils | nein |  |  |  |  |
| Voyager III | 1996 bis 2000 | ja | nein | nein | nein |  | ja | teils |
| Neon I | 1995 bis 2001 | ja | nein | nein | nein |  | ja | teils |
| Breeze I | 1996 bis 2000 | ja | ja | nein | nein |  | ja | teils |
| Prowler I | 1997 bis 2002 | ja | ja | nein | nein |  | ja | teils |
| Deluxe I | 1933 bis 1942 |  | nein | nein |  |  |  |  |
| Deluxe II | 1946 bis 1950 |  | nein | nein |  |  |  |  |
| Concord I | 1951 bis 1952 |  | nein | nein |  |  |  |  |
| Cambridge I | 1951 bis 1953 |  | nein | nein |  |  |  |  |
| Cranbrook I | 1951 bis 1953 |  | nein | nein |  |  |  |  |
| Plaza I | 1954 bis 1958 |  | nein | nein |  |  |  |  |
| Savoy I | 1954 bis 1954 |  | nein | nein |  |  |  |  |
| Savoy II | 1955 bis 1956 |  | nein | nein |  |  |  |  |
| Savoy III | 1957 bis 1959 |  | nein | nein |  |  |  |  |
| Savoy IV | 1960 bis 1961 |  | nein | nein |  |  |  |  |
| Savoy V | 1962 bis 1964 |  | nein | nein |  |  |  |  |
| Belvedere I | 1954 bis 1954 |  | nein | nein |  |  |  |  |
| Belvedere II | 1955 bis 1956 |  | nein | nein |  |  |  |  |
| Belvedere III | 1957 bis 1959 |  | nein | nein |  |  |  |  |
| Belvedere IV | 1960 bis 1961 |  | nein | nein |  |  |  |  |
| Belvedere V | 1962 bis 1964 |  | nein | nein |  |  |  |  |
| Belvedere VI | 1965 bis 1967 |  | nein | nein |  |  |  |  |
| Belvedere VII | 1968 bis 1970 |  | nein | nein |  |  |  |  |
| Fury I | 1959 bis 1959 |  | nein | nein |  |  |  |  |
| Fury II | 1960 bis 1961 |  | nein | nein |  |  |  |  |
| Fury III | 1962 bis 1964 |  | nein | nein |  |  |  |  |
| Fury IV | 1965 bis 1968 |  | nein | nein |  |  |  |  |
| Fury V | 1969 bis 1973 |  | nein | nein |  |  |  |  |
| Fury VI | 1974 bis 1974 |  | nein | nein |  |  |  |  |
| Fury VII | 1975 bis 1978 |  | nein | nein |  |  |  |  |
| Gran Fury I | 1975 bis 1977 |  | nein | nein |  |  |  |  |
| Gran Fury II | 1980 bis 1981 | nein | nein | nein |  |  |  |  |
| Gran Fury III | 1982 bis 1989 | nein | nein | nein |  |  |  |  |
| Satellite I | 1965 bis 1967 |  | nein | nein |  |  |  |  |
| Satellite II | 1968 bis 1970 |  | nein | nein |  |  |  |  |
| Satellite III | 1971 bis 1974 |  | nein | nein |  |  |  |  |
| GTX I to III | 1967 bis 1971 |  | nein | nein |  |  |  |  |
| Road Runner I | 1968 bis 1970 |  | nein | nein |  |  |  |  |
| Road Runner II | 1971 bis 1974 |  | nein | nein |  |  |  |  |
| Road Runner III | 1975 bis 1975 |  | nein | nein |  |  |  |  |
| Barracuda I | 1964 bis 1966 |  | nein | nein |  |  |  |  |
| Barracuda II | 1967 bis 1969 |  | nein | nein |  |  |  |  |
| Barracuda III | 1970 bis 1974 |  | nein | nein |  |  |  |  |
| Valiant I | 1960 bis 1962 |  | nein | nein |  |  |  |  |
| Valiant II | 1963 bis 1966 |  | nein | nein |  |  |  |  |
| Valiant III | 1967 bis 1973 |  | nein | nein |  |  |  |  |
| Valiant IV | 1974 bis 1976 |  | nein | nein |  |  |  |  |
| Duster I | 1970 bis 1976 |  | nein | nein |  |  |  |  |
| Volaré I | 1976 bis 1980 |  | nein | nein |  |  |  |  |
| Caravelle E | 1983 bis 1988 | nein | nein | nein |  |  |  |  |
| Turismo I | 1982 bis 1987 | nein | nein | nein |  |  |  |  |
| Scamp (Pickup) I | 1983 bis 1983 | nein | nein | nein |  |  |  |  |
| Sundance I | 1987 bis 1994 | ja | nein | nein |  |  |  |  |
| Laser I | 1990 bis 1994 | ja | nein | nein |  |  |  |  |
| Voyager I | 1984 bis 1990 | ja | nein | nein |  |  |  |  |
| Voyager II | 1991 bis 1995 | ja | nein | nein |  |  |  |  |
| Voyager (Bus) B | 1974 bis 1983 | nein | nein | nein |  |  |  |  |
| Champ I | 1979 bis 1982 | ja | nein | nein |  |  |  |  |
| Colt IV | 1983 bis 1984 | nein | nein | nein |  |  |  |  |
| Colt V | 1985 bis 1988 | ja | nein | nein |  |  |  |  |
| Colt VI | 1989 bis 1992 | ja | nein | nein |  |  |  |  |
| Colt VII | 1993 bis 1995 | ja | nein | nein |  |  |  |  |
| Cricket I | 1971 bis 1973 |  | nein | nein |  |  |  |  |
| Sapporo I | 1978 bis 1983 | nein | nein | nein |  |  |  |  |
| Trail Duster I | 1974 bis 1981 | nein | nein | nein |  |  |  |  |
| Arrow Truck I | 1979 bis 1982 | nein | nein | nein |  |  |  |  |
| Conquest I | 1984 bis 1986 | ja | nein | nein |  |  |  |  |
| Arrow I | 1976 bis 1980 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Polaris (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Slingshot I | ab 2014 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Polarsun (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Century I | 2005 bis 2009 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Polestar (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Polestar 1 I | 2019 bis 2021 | ja | ja | nein | nein | ja | ja | nein |
| Polestar 2 I | ab 2020 | ja | ja |  | ja | ja | ja | nein |
| Polestar 3 I | ab 2024 | ja | ja |  | nein | ja | ja | nein |
| Polestar 4 I | ab 2024 | ja | ja |  | ja | ja | ja | nein |
| Polestar 5 I | ab 2026 | ja | ja |  | nein | ja | ja | nein |

</details>

<details><summary>Polonez (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Caro / Atu I | 1991 bis 2002 | nein | nein | nein | nein |  | nein | nein |

</details>

<details><summary>Polski Fiat (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 125p I | 1967 bis 1991 | nein | nein | nein |  |  |  |  |
| 126p I | 1973 bis 2000 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Pontiac (96)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Firebird III | 1982 bis 1992 | nein | nein | nein |  |  |  |  |
| Firebird IV | 1993 bis 2002 | ja | nein | nein | nein |  | ja | nein |
| Fiero I | 1984 bis 1988 | nein | ja | nein |  |  |  |  |
| Grand Am IV | 1992 bis 1998 | ja | nein | nein | nein |  | ja | nein |
| Grand Am V | 1999 bis 2005 | ja | nein | nein | nein |  | ja | teils |
| Grand Prix V | 1988 bis 1996 | ja | nein | nein |  |  |  |  |
| Grand Prix VI | 1997 bis 2003 | ja | nein | nein | nein |  | ja | teils |
| Grand Prix VII | 2004 bis 2008 | ja | nein | nein | nein | ja | ja | teils |
| Bonneville IX | 2000 bis 2005 | ja | nein | nein | nein |  | ja | teils |
| Sunfire I | 1995 bis 2005 | ja | teils | nein | nein |  | ja | teils |
| Trans Sport II | 1997 bis 2005 | ja | teils | nein | nein |  | ja | teils |
| Aztek I | 2001 bis 2005 | ja | ja | nein | nein |  | ja | teils |
| Vibe I | 2003 bis 2008 | ja | nein | nein | nein | ja | ja | teils |
| Vibe II | 2009 bis 2010 | ja | nein | nein | nein | ja | ja | teils |
| G6 I | 2005 bis 2010 | ja | ja | nein | nein | ja | ja | teils |
| Solstice I | 2006 bis 2010 | ja | ja | nein | nein | ja | ja | teils |
| GTO V | 2004 bis 2006 | ja | ja | nein | nein |  | ja | teils |
| G8 I | 2008 bis 2009 | ja | ja | nein | nein | ja | ja | teils |
| Torrent I | 2006 bis 2009 | ja | nein | nein | nein | ja | ja | nein |
| G3 I | 2009 bis 2009 | ja | nein | nein | nein | ja | ja | nein |
| G5 I | 2007 bis 2009 | ja | nein | nein | nein | ja | ja | nein |
| Montana I | 1999 bis 2005 | ja | nein | nein | nein |  | ja | nein |
| Montana SV6 II | 2005 bis 2009 | nein | nein | nein | nein | ja | ja | nein |
| 6 Series 6 | 1935 bis 1940 |  | nein | nein |  |  |  |  |
| Eight Series 8 | 1933 bis 1940 |  | nein | nein |  |  |  |  |
| Torpedo I | 1940 bis 1948 |  | nein | nein |  |  |  |  |
| Streamliner I | 1941 bis 1951 |  | nein | nein |  |  |  |  |
| Chieftain I | 1949 bis 1954 |  | nein | nein |  |  |  |  |
| Chieftain II | 1955 bis 1957 |  | nein | nein |  |  |  |  |
| Chieftain III | 1958 bis 1958 |  | nein | nein |  |  |  |  |
| Pathfinder I | 1953 bis 1958 |  | nein | nein |  |  |  |  |
| Star Chief I | 1954 bis 1966 |  | nein | nein |  |  |  |  |
| Safari I | 1955 bis 1957 |  | nein | nein |  |  |  |  |
| Safari II | 1987 bis 1989 | nein | nein | nein |  |  |  |  |
| Bonneville I | 1958 bis 1958 |  | nein | nein |  |  |  |  |
| Bonneville II | 1959 bis 1960 |  | nein | nein |  |  |  |  |
| Bonneville III | 1961 bis 1964 |  | nein | nein |  |  |  |  |
| Bonneville IV | 1965 bis 1970 |  | nein | nein |  |  |  |  |
| Bonneville V | 1971 bis 1976 |  | nein | nein |  |  |  |  |
| Bonneville VI | 1977 bis 1981 | nein | nein | nein |  |  |  |  |
| Bonneville VII | 1982 bis 1986 | nein | nein | nein |  |  |  |  |
| Bonneville VIII | 1987 bis 1991 | nein | nein | nein |  |  |  |  |
| Bonneville 1992 | 1992 bis 1999 | nein | nein | nein | nein |  | ja | nein |
| Catalina I | 1959 bis 1960 |  | nein | nein |  |  |  |  |
| Catalina II | 1961 bis 1964 |  | nein | nein |  |  |  |  |
| Catalina III | 1965 bis 1970 |  | nein | nein |  |  |  |  |
| Catalina IV | 1971 bis 1976 |  | nein | nein |  |  |  |  |
| Catalina V | 1977 bis 1981 | nein | nein | nein |  |  |  |  |
| Ventura I | 1960 bis 1970 |  | nein | nein |  |  |  |  |
| Ventura II | 1971 bis 1977 |  | nein | nein |  |  |  |  |
| Executive I | 1966 bis 1970 |  | nein | nein |  |  |  |  |
| 2+2 I | 1964 bis 1967 |  | nein | nein |  |  |  |  |
| Parisienne I | 1959 bis 1960 |  | nein | nein |  |  |  |  |
| Parisienne II | 1961 bis 1964 |  | nein | nein |  |  |  |  |
| Parisienne III | 1965 bis 1970 |  | nein | nein |  |  |  |  |
| Parisienne IV | 1971 bis 1976 |  | nein | nein |  |  |  |  |
| Parisienne V | 1977 bis 1986 | nein | nein | nein |  |  |  |  |
| Grand Ville I | 1971 bis 1975 |  | nein | nein |  |  |  |  |
| Grand Safari I | 1971 bis 1976 |  | nein | nein |  |  |  |  |
| Grand Safari II | 1977 bis 1978 |  | nein | nein |  |  |  |  |
| Grand Prix I | 1962 bis 1964 |  | nein | nein |  |  |  |  |
| Grand Prix II | 1965 bis 1968 |  | nein | nein |  |  |  |  |
| Grand Prix III | 1969 bis 1972 |  | nein | nein |  |  |  |  |
| Grand Prix IV | 1973 bis 1977 |  | nein | nein |  |  |  |  |
| Grand Prix IVb | 1978 bis 1987 | nein | nein | nein |  |  |  |  |
| Grand Am I | 1973 bis 1975 |  | nein | nein |  |  |  |  |
| Grand Am II | 1978 bis 1980 |  | nein | nein |  |  |  |  |
| Grand Am III | 1985 bis 1991 | nein | nein | nein |  |  |  |  |
| Tempest I | 1961 bis 1963 |  | nein | nein |  |  |  |  |
| Tempest II | 1964 bis 1967 |  | nein | nein |  |  |  |  |
| Tempest III | 1968 bis 1970 |  | nein | nein |  |  |  |  |
| Tempest (Canada) I | 1987 bis 1991 | nein | nein | nein |  |  |  |  |
| LeMans I | 1961 bis 1963 |  | nein | nein |  |  |  |  |
| LeMans II | 1964 bis 1967 |  | nein | nein |  |  |  |  |
| LeMans III | 1968 bis 1972 |  | nein | nein |  |  |  |  |
| LeMans IV | 1973 bis 1977 |  | nein | nein |  |  |  |  |
| LeMans V | 1978 bis 1981 | nein | nein | nein |  |  |  |  |
| LeMans VI | 1988 bis 1993 | nein | nein | nein |  |  |  |  |
| GTO I | 1964 bis 1967 |  | nein | nein |  |  |  |  |
| GTO II | 1968 bis 1972 |  | nein | nein |  |  |  |  |
| GTO III | 1973 bis 1973 |  | nein | nein |  |  |  |  |
| GTO IV | 1974 bis 1974 |  | nein | nein |  |  |  |  |
| Firebird I | 1967 bis 1969 |  | nein | nein |  |  |  |  |
| Firebird II | 1970 bis 1981 | nein | nein | nein |  |  |  |  |
| Astre I | 1973 bis 1977 |  | nein | nein |  |  |  |  |
| Phoenix I | 1977 bis 1979 |  | nein | nein |  |  |  |  |
| Phoenix II | 1980 bis 1984 | nein | nein | nein |  |  |  |  |
| Sunbird I | 1976 bis 1980 |  | nein | nein |  |  |  |  |
| Sunbird II | 1982 bis 1987 | nein | nein | nein |  |  |  |  |
| Sunbird III | 1988 bis 1994 | nein | nein | nein |  |  |  |  |
| 1000 I | 1981 bis 1987 | nein | nein | nein |  |  |  |  |
| 6000 I | 1982 bis 1991 | nein | nein | nein |  |  |  |  |
| Firefly I | 1985 bis 1988 | nein | nein | nein |  |  |  |  |
| Sunrunner I | 1989 bis 1998 | nein | nein | nein | nein |  | ja | nein |
| Trans Sport I | 1990 bis 1996 | nein | nein | nein | nein |  | ja | nein |
| Matiz M200 | 2006 bis 2009 | nein | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Porsche (42)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 911 G-Modell | 1973 bis 1989 | ja | nein | nein |  |  |  |  |
| 911 964 | 1989 bis 1994 | ja | ja | nein |  |  |  |  |
| 911 993 | 1993 bis 1998 | ja | ja | nein | ja |  | ja | nein |
| 911 996 | 1997 bis 2006 | ja | ja | nein | ja |  | ja | nein |
| 911 997 | 2004 bis 2012 | ja | teils | nein | ja | ja | ja | teils |
| 911 991 | 2011 bis 2019 | ja | ja | nein | ja | ja | ja | teils |
| 911 992 | ab 2019 | ja | ja | nein | ja | ja | ja | teils |
| 924 I | 1976 bis 1988 | ja | teils | nein |  |  |  |  |
| 944 I | 1982 bis 1991 | ja | ja | nein |  |  |  |  |
| 928 I | 1977 bis 1995 | ja | ja | nein |  |  |  |  |
| 968 I | 1991 bis 1995 | ja | teils | nein |  |  |  |  |
| Boxster 986 | 1996 bis 2004 | ja | ja | nein | nein |  | ja | nein |
| Boxster 987 | 2004 bis 2012 | ja | teils | nein | nein | ja | ja | teils |
| Boxster 981 | 2012 bis 2016 | ja | ja | nein | nein | ja | ja | teils |
| 718 Boxster 982 | ab 2016 | ja | ja | nein | ja | ja | ja | teils |
| Cayman 987c | 2005 bis 2012 | ja | ja | nein | teils | ja | ja | teils |
| Cayman 981c | 2013 bis 2016 | ja | ja | nein | ja | ja | ja | teils |
| 718 Cayman 982c | ab 2016 | ja | ja | nein | ja | ja | ja | teils |
| Cayenne 9PA | 2002 bis 2010 | ja | ja | nein | teils | ja | ja | nein |
| Cayenne 92A | 2010 bis 2018 | ja | ja | nein | ja | ja | ja | teils |
| Cayenne 9Y0 | ab 2017 | ja | ja | nein | ja | ja | ja | teils |
| Panamera 970 | 2009 bis 2016 | ja | ja | nein | ja | ja | ja | teils |
| Panamera 971 | 2016 bis 2024 | ja | ja | nein | ja | ja | ja | teils |
| Panamera 972 | ab 2024 | ja | ja | nein | ja | ja | ja | teils |
| Macan 95B | 2014 bis 2026 | ja | ja | nein | ja | ja | ja | teils |
| Macan Electric XAB | ab 2024 | ja | nein |  | ja | ja | ja | teils |
| Taycan J1 | ab 2019 | ja | ja |  | teils | ja | ja | teils |
| Carrera GT 980 | 2003 bis 2006 | ja | ja | nein | nein |  | ja | nein |
| 918 Spyder 918 | 2013 bis 2015 | ja | ja | nein | nein | ja | ja | nein |
| Cayenne Electric I | ab 2026 | ja | nein |  | nein | ja | ja | nein |
| 356 Vor-A | 1948 bis 1955 |  | nein | nein |  |  |  |  |
| 356 A | 1955 bis 1959 |  | nein | nein |  |  |  |  |
| 356 B | 1959 bis 1963 |  | nein | nein |  |  |  |  |
| 356 C | 1963 bis 1965 |  | nein | nein |  |  |  |  |
| 550 Spyder I | 1953 bis 1956 |  | nein | nein |  |  |  |  |
| 904 I | 1964 bis 1965 |  | nein | nein |  |  |  |  |
| 911 Urmodell | 1964 bis 1973 |  | nein | nein |  |  |  |  |
| 912 I | 1965 bis 1969 |  | nein | nein |  |  |  |  |
| 912 E | 1975 bis 1976 |  | nein | nein |  |  |  |  |
| 914 I | 1969 bis 1976 |  | nein | nein |  |  |  |  |
| 959 I | 1986 bis 1993 | ja | nein | nein |  |  |  |  |
| 911 GT1 Straßenversion | 1996 bis 1999 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Portaro (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 240 to 280 I | 1975 bis 1995 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Praga (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Bohema I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| R1 I | ab 2012 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Prince (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Gloria BLSI | 1959 bis 1963 |  | nein | nein |  |  |  |  |
| Gloria S40 | 1962 bis 1967 |  | nein | nein |  |  |  |  |
| Sedan AISH | 1952 bis 1957 |  | nein | nein |  |  |  |  |
| Skyline ALSI | 1957 bis 1963 |  | nein | nein |  |  |  |  |
| Skyline S50 | 1963 bis 1968 |  | nein | nein |  |  |  |  |
| Skyway I | 1957 bis 1967 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Protea (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Protea I | 1957 bis 1958 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Proton (31)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Saga III | ab 2016 | nein | teils | nein | nein | nein | nein | teils |
| X70 I | ab 2018 | nein | ja | nein | nein | nein | nein | teils |
| X50 I | ab 2020 | nein | ja | nein | nein | nein | nein | teils |
| X90 I | ab 2023 | nein | nein | nein | nein | nein | nein | teils |
| e.MAS 7 I | ab 2024 | nein | ja |  | nein | nein | nein | teils |
| Saga C20 | 1985 bis 2008 | ja | nein | nein | nein | nein | nein | nein |
| Saga BT | 2008 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Saga P2-14A | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Wira C90 | 1993 bis 2009 | ja | nein | nein | nein | nein | nein | nein |
| Satria C90 | 1994 bis 2005 | ja | nein | nein | nein |  | nein | nein |
| Satria Neo BS | 2006 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| Putra C90 | 1996 bis 2004 | nein | nein | nein | nein |  | nein | nein |
| Perdana I | 1995 bis 2010 | nein | nein | nein | nein | nein | nein | nein |
| Perdana II | 2013 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Tiara I | 1996 bis 2000 | nein | nein | nein | nein |  | nein | nein |
| Juara I | 2001 bis 2004 | nein | nein | nein | nein |  | nein | nein |
| Waja I | 2000 bis 2011 | nein | nein | nein | nein | nein | nein | nein |
| Arena C90 | 2002 bis 2009 | ja | nein | nein | nein | nein | nein | nein |
| Gen-2 CM | 2004 bis 2012 | nein | nein | nein | nein | nein | nein | nein |
| Savvy I | 2005 bis 2011 | nein | nein | nein | nein | nein | nein | nein |
| Persona CM | 2007 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Persona BH | 2016 bis 2026 | nein | nein | nein | nein | nein | nein | nein |
| Exora I | 2009 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| Inspira I | 2010 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| Prevé I | 2012 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| Suprima S I | 2013 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Iriz P2-30A | 2014 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| Ertiga ZE | 2016 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| S70 I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| e.MAS 5 E22H | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| e.MAS 7 PHEV P145 | ab 2026 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Puma (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| GT DKW and VW | 1967 bis 1970 |  | nein | nein |  |  |  |  |
| GTB I | 1974 bis 1987 | nein | nein | nein |  |  |  |  |
| GTE I | 1970 bis 1980 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Purvis (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Eureka I | 1974 bis 1991 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Qiantu (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| K50 I | 2018 bis 2020 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Qingling (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Taga I | ab 2017 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Qoros (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 3 I | 2013 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| 5 I | 2016 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| 7 I | 2020 bis 2022 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Qvale (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Mangusta I | 1999 bis 2002 | nein | nein | nein | nein |  | nein | nein |

</details>

<details><summary>Radar (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| RD6 I | ab 2022 | ja | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Ram (16)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 1500 IV | 2009 bis 2024 | ja | ja | nein | ja | ja | ja | teils |
| 1500 V | ab 2019 | ja | ja | nein | ja | ja | ja | teils |
| 2500 IV | 2010 bis 2018 | ja | nein | nein | ja | ja | ja | teils |
| 2500 V | ab 2019 | ja | nein | nein | ja | ja | ja | teils |
| ProMaster I | ab 2014 | ja | nein | nein | ja | ja | ja | teils |
| ProMaster City I | 2015 bis 2022 | ja | nein | nein | nein | ja | ja | nein |
| Cargo Van I | 2012 bis 2015 | ja | nein | nein | nein | ja | ja | nein |
| 700 II | ab 2020 | nein | nein | nein | nein | ja | ja | nein |
| 1000 I | ab 2018 | nein | nein | nein | nein | ja | ja | nein |
| 1200 (Emirates) I | 2016 bis 2019 | nein | nein | nein | nein | ja | ja | nein |
| 1200 (Mexico) II | ab 2025 | nein | nein | nein | nein | ja | ja | nein |
| Dakota (South America) IV | ab 2025 | nein | nein | nein | nein | ja | ja | nein |
| ProMaster Rapid I | ab 2014 | nein | nein | nein | nein | ja | ja | nein |
| V700 City I | ab 2018 | nein | nein | nein | nein | ja | ja | nein |
| 700 I | 2015 bis 2021 | nein | nein | nein | nein | ja | ja | nein |
| Rampage I | ab 2023 | nein | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Rambler (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| American I to III | 1958 bis 1969 |  | nein | nein |  |  |  |  |
| Classic I and II | 1961 bis 1966 |  | nein | nein |  |  |  |  |
| Marlin I | 1965 bis 1967 |  | nein | nein |  |  |  |  |
| Rebel I | 1957 bis 1960 |  | nein | nein |  |  |  |  |
| Six I | 1956 bis 1960 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Rastrojero (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Rastrojero I | 1952 bis 1969 |  | nein | nein |  |  |  |  |
| Rastrojero II | 1969 bis 1979 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Ravon (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Nexia R3 T250 | 2016 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| R2 M300 | 2016 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| R4 I | 2016 bis 2020 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Rayton Fissore (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Magnum I | 1985 bis 1998 | nein | nein | nein | nein |  | nein | nein |

</details>

<details><summary>Renault (72)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 4 R4 | 1961 bis 1992 | nein | teils | nein |  |  |  |  |
| 5 I | 1972 bis 1985 | nein | teils | nein |  |  |  |  |
| 5 II | 1984 bis 1996 | nein | nein | nein |  |  |  |  |
| 9 I | 1981 bis 1989 | nein | teils | nein |  |  |  |  |
| 18 I | 1978 bis 1986 | nein | ja | nein |  |  |  |  |
| 19 I | 1988 bis 1996 | nein | ja | nein |  |  |  |  |
| 21 I | 1986 bis 1995 | nein | teils | nein |  |  |  |  |
| 25 I | 1984 bis 1992 | nein | teils | nein |  |  |  |  |
| Fuego I | 1980 bis 1986 | nein | ja | nein |  |  |  |  |
| Espace I | 1984 bis 1991 | nein | ja | nein |  |  |  |  |
| Espace II | 1991 bis 1996 | nein | ja | nein |  |  |  |  |
| Espace III | 1996 bis 2002 | nein | teils | nein | nein |  | nein | nein |
| Espace IV | 2002 bis 2015 | ja | ja | nein | nein | ja | nein | nein |
| Espace V | 2015 bis 2023 | ja | ja | nein | nein | ja | nein | nein |
| Espace VI | ab 2023 | ja | ja | nein | nein | ja | nein | nein |
| Clio I | 1990 bis 1998 | nein | teils | nein | ja |  | nein | nein |
| Clio II | 1998 bis 2012 | ja | teils | nein | ja | ja | nein | ja |
| Clio III | 2005 bis 2014 | ja | teils | ja | ja | ja | nein | ja |
| Clio IV | 2012 bis 2019 | ja | ja | ja | ja | ja | nein | nein |
| Clio V | 2019 bis 2025 | ja | ja | nein | ja | ja | nein | nein |
| Clio VI | ab 2025 | ja | ja | nein | ja | ja | nein | nein |
| Twingo I | 1993 bis 2007 | ja | ja | nein | ja |  | nein | nein |
| Twingo II | 2007 bis 2014 | ja | ja | nein | ja | ja | nein | nein |
| Twingo III | 2014 bis 2024 | ja | ja | nein | ja | ja | nein | nein |
| Twingo IV | ab 2026 | nein | ja |  | nein | ja | nein | nein |
| Mégane I | 1995 bis 2003 | nein | teils | nein | ja |  | nein | nein |
| Scénic I | 1996 bis 2003 | nein | teils | nein | ja |  | nein | nein |
| Mégane II | 2002 bis 2009 | ja | teils | nein | ja | ja | nein | nein |
| Scénic II | 2003 bis 2009 | ja | ja | nein | ja | ja | nein | nein |
| Mégane III | 2008 bis 2016 | ja | ja | nein | ja | ja | nein | nein |
| Scénic III | 2009 bis 2016 | ja | ja | nein | ja | ja | nein | nein |
| Mégane IV | 2016 bis 2023 | ja | ja | nein | ja | ja | nein | nein |
| Scénic IV | 2016 bis 2022 | ja | ja | nein | ja | ja | nein | nein |
| Mégane E-Tech I | ab 2022 | ja | ja |  | ja | ja | nein | nein |
| Scenic E-Tech V | ab 2024 | ja | ja |  | nein | ja | nein | nein |
| Laguna I | 1993 bis 2001 | nein | teils | nein | nein |  | nein | nein |
| Laguna II | 2001 bis 2007 | ja | teils | nein | teils |  | nein | nein |
| Laguna III | 2007 bis 2015 | ja | teils | nein | ja | ja | nein | nein |
| Safrane I | 1992 bis 2000 | nein | teils | nein | nein |  | nein | nein |
| Vel Satis I | 2001 bis 2009 | nein | ja | nein | nein | ja | nein | nein |
| Avantime I | 2001 bis 2003 | nein | ja | nein | nein |  | nein | nein |
| Modus I | 2004 bis 2012 | ja | ja | nein | nein | ja | nein | nein |
| Kangoo I | 1997 bis 2008 | ja | teils | nein | nein | ja | nein | nein |
| Kangoo II | 2008 bis 2021 | ja | ja | nein | nein | ja | nein | nein |
| Kangoo III | ab 2021 | nein | ja | nein | nein | ja | nein | nein |
| Trafic I | 1980 bis 2001 | nein | nein | nein |  |  |  |  |
| Trafic II | 2001 bis 2014 | nein | teils | nein | ja | ja | nein | nein |
| Trafic III | ab 2014 | ja | ja | nein | ja | ja | nein | nein |
| Master I | 1980 bis 1997 | nein | nein | nein |  |  |  |  |
| Master II | 1997 bis 2010 | ja | nein | nein | nein | ja | nein | nein |
| Master III | 2010 bis 2024 | ja | ja | nein | nein | ja | nein | nein |
| Master IV | ab 2024 | nein | ja | nein | nein | ja | nein | nein |
| Koleos I | 2008 bis 2015 | ja | teils | nein | nein | ja | nein | nein |
| Koleos II | 2016 bis 2023 | ja | ja | nein | nein | ja | nein | nein |
| Captur I | 2013 bis 2019 | ja | ja | nein | ja | ja | nein | nein |
| Captur II | ab 2019 | ja | ja | nein | ja | ja | nein | nein |
| Kadjar I | 2015 bis 2022 | ja | ja | nein | ja | ja | nein | nein |
| Austral I | ab 2022 | ja | ja | nein | nein | ja | nein | nein |
| Arkana I | ab 2019 | ja | ja | nein | nein | ja | nein | nein |
| Rafale I | ab 2024 | ja | ja | nein | nein | ja | nein | nein |
| Symbioz I | ab 2024 | ja | ja | nein | ja | ja | nein | nein |
| Zoe I | 2012 bis 2024 | ja | ja |  | ja | ja | nein | nein |
| 5 E-Tech I | ab 2024 | ja | ja |  | ja | ja | nein | nein |
| 4 E-Tech I | ab 2025 | ja | ja |  | nein | ja | nein | nein |
| Fluence I | 2009 bis 2016 | ja | teils | nein | nein | ja | nein | nein |
| Wind I | 2010 bis 2013 | nein | ja | nein | nein | ja | nein | nein |
| Express II | 2021 bis 2024 | nein | ja | nein | nein | ja | nein | nein |
| Talisman I | 2015 bis 2022 | ja | ja | nein | nein | ja | nein | nein |
| Duster I | 2010 bis 2017 | nein | nein | nein | ja | ja | nein | nein |
| Duster II | 2018 bis 2024 | nein | nein | nein | ja | ja | nein | nein |
| City K-ZE I | ab 2019 | nein | nein |  | nein | ja | nein | nein |
| Kwid I | ab 2015 | nein | nein | nein | nein | ja | nein | nein |

</details>

<details><summary>Reva (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Reva I | 2001 bis 2012 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Rimac (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Concept One I | 2013 bis 2016 | nein | nein |  | nein | nein | nein | nein |
| Nevera I | 2022 bis 2026 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Rising (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| F7 I | ab 2022 | nein | nein |  | nein | nein | nein | nein |
| R7 I | ab 2022 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Rivian (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| R1T I | ab 2021 | ja | teils |  | nein | nein | nein | nein |
| R1S I | ab 2021 | ja | nein |  | nein | nein | nein | nein |
| R2 I | ab 2027 | nein | nein |  | nein | nein | nein | nein |
| EDV I | ab 2021 | nein | nein |  | nein | nein | nein | nein |
| RCV I | ab 2023 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Roding (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Roadster 23 I | 2012 bis 2013 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Roewe (22)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 350 I | 2010 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| 550 I | 2008 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| 750 I | 2006 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| 950 I | 2012 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Clever I | 2020 bis 2025 | nein | nein |  | nein | nein | nein | nein |
| D6 I | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| D7 I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| E50 I | 2012 bis 2016 | nein | nein |  | nein | nein | nein | nein |
| i5 I | ab 2017 | nein | nein | nein | nein | nein | nein | nein |
| i6 I | 2017 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| i6 II | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| iMAX8 I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| Jiayue 07 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Jing I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| Marvel X I | 2018 bis 2026 | nein | nein |  | nein | nein | nein | nein |
| RX3 I | 2017 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| RX5 I | ab 2016 | nein | nein | nein | nein | nein | nein | nein |
| RX5 II | 2019 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| RX5 III | 2022 bis 2026 | nein | nein | nein | nein | nein | nein | nein |
| RX8 I | ab 2018 | nein | nein | nein | nein | nein | nein | nein |
| RX9 I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| W5 I | 2011 bis 2017 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Rolls-Royce (26)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Silver Spirit I | 1980 bis 1998 | ja | ja | nein |  |  |  |  |
| Silver Seraph I | 1998 bis 2002 | ja | ja | nein | nein |  | nein | nein |
| Phantom VII | 2003 bis 2017 | ja | teils | nein | nein | ja | ja | nein |
| Ghost I | 2009 bis 2020 | ja | ja | nein | nein | ja | ja | nein |
| Wraith I | 2013 bis 2023 | ja | ja | nein | nein | ja | ja | nein |
| Phantom VIII | ab 2017 | ja | teils | nein | nein | ja | ja | nein |
| Cullinan I | ab 2018 | ja | ja | nein | nein | ja | ja | nein |
| Ghost II | ab 2020 | ja | ja | nein | nein | ja | ja | nein |
| Spectre I | ab 2023 | ja | ja |  | nein | ja | ja | nein |
| Dawn I | 2015 bis 2023 | ja | nein | nein | nein | ja | ja | nein |
| 20/25 I | 1930 bis 1936 |  | nein | nein |  |  |  |  |
| 25/30 I | 1936 bis 1938 |  | nein | nein |  |  |  |  |
| Phantom I | 1930 bis 1931 |  | nein | nein |  |  |  |  |
| Phantom II | 1930 bis 1935 |  | nein | nein |  |  |  |  |
| Phantom III | 1936 bis 1939 |  | nein | nein |  |  |  |  |
| Wraith 1938 | 1938 bis 1939 |  | nein | nein |  |  |  |  |
| Silver Wraith I | 1946 bis 1958 |  | nein | nein |  |  |  |  |
| Silver Dawn 1949 | 1949 bis 1955 |  | nein | nein |  |  |  |  |
| Phantom IV | 1950 bis 1956 |  | nein | nein |  |  |  |  |
| Silver Cloud I to III | 1955 bis 1966 |  | nein | nein |  |  |  |  |
| Phantom V | 1959 bis 1968 |  | nein | nein |  |  |  |  |
| Silver Shadow I and II | 1965 bis 1980 |  | nein | nein |  |  |  |  |
| Phantom VI | 1968 bis 1990 | nein | nein | nein |  |  |  |  |
| Corniche I to IV | 1971 bis 1995 | ja | nein | nein |  |  |  |  |
| Camargue I | 1975 bis 1986 | nein | nein | nein |  |  |  |  |
| Corniche 2000 | 1999 bis 2002 | ja | nein | nein | nein |  | nein | nein |

</details>

<details><summary>Rossion (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Q1 I | 2008 bis 2018 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Rover (24)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| SD1 I | 1976 bis 1986 | nein | ja | nein |  |  |  |  |
| 200 I | 1984 bis 1989 | nein | nein | nein |  |  |  |  |
| 800 I | 1986 bis 1999 | ja | ja | nein |  |  |  |  |
| 200 II | 1989 bis 1995 | ja | nein | nein |  |  |  |  |
| 100 I | 1990 bis 1998 | ja | teils | nein | nein |  | nein | nein |
| 400 I | 1990 bis 1995 | ja | nein | nein |  |  |  |  |
| 600 I | 1993 bis 1999 | ja | teils | nein | nein |  | nein | nein |
| 200 III | 1995 bis 1999 | ja | teils | nein | nein |  | nein | nein |
| 400 II | 1995 bis 1999 | ja | teils | nein | nein |  | nein | nein |
| 75 I | 1999 bis 2005 | ja | ja | nein | nein |  | nein | nein |
| 25 I | 1999 bis 2005 | ja | teils | nein | nein |  | nein | nein |
| 45 I | 1999 bis 2005 | ja | teils | nein | nein |  | nein | nein |
| 10 I | 1930 bis 1947 |  | nein | nein |  |  |  |  |
| 12 I | 1934 bis 1948 |  | nein | nein |  |  |  |  |
| 14 I | 1933 bis 1948 |  | nein | nein |  |  |  |  |
| 16 I | 1937 bis 1948 |  | nein | nein |  |  |  |  |
| P3 I | 1948 bis 1949 |  | nein | nein |  |  |  |  |
| P4 I | 1949 bis 1964 |  | nein | nein |  |  |  |  |
| P5 I | 1958 bis 1973 |  | nein | nein |  |  |  |  |
| P6 I | 1963 bis 1977 |  | nein | nein |  |  |  |  |
| 200 Coupé I | 1992 bis 1998 | nein | nein | nein | nein |  | nein | nein |
| 400 Tourer I | 1994 bis 1998 | nein | nein | nein | nein |  | nein | nein |
| Streetwise I | 2003 bis 2005 | nein | teils | nein | nein |  | nein | nein |
| CityRover I | 2003 bis 2005 | nein | nein | nein | nein |  | nein | nein |

</details>

<details><summary>Rox (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 01 I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Ruf (17)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| BTR I | 1983 bis 1989 | nein | nein | nein |  |  |  |  |
| BTR2 I | 1993 bis 1998 | nein | nein | nein |  |  |  |  |
| CTR I | 1987 bis 1996 | nein | nein | nein |  |  |  |  |
| CTR Anniversary I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| CTR2 I | 1995 bis 1997 | nein | nein | nein |  |  |  |  |
| CTR3 I | ab 2007 | nein | nein | nein | nein | nein | nein | nein |
| R Kompressor I | 2006 bis 2009 | nein | nein | nein | nein | nein | nein | nein |
| RCT I | 1992 bis 1997 | nein | nein | nein |  |  |  |  |
| RGT I | ab 2000 | nein | nein | nein | nein | nein | nein | nein |
| RK I | 2005 bis 2008 | nein | nein | nein | nein | nein | nein | nein |
| RTurbo I | 2001 bis 2005 | nein | nein | nein | nein |  | nein | nein |
| Rt 12 I | 2004 bis 2012 | nein | nein | nein | nein | nein | nein | nein |
| RtR I | 2013 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| SCR I | 1978 bis 1981 | nein | nein | nein |  |  |  |  |
| SCR II | ab 2018 | nein | nein | nein | nein | nein | nein | nein |
| Turbo Florio I | 2015 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Turbo R I | 1998 bis 1998 | nein | nein | nein | nein |  | nein | nein |

</details>

<details><summary>Ruichi (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| EC75 I | ab 2024 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Ruixiang (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Hoen O2 I | ab 2023 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Saab (17)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 900 I | 1978 bis 1993 | ja | nein | nein |  |  |  |  |
| 99 I | 1968 bis 1984 | ja | teils | nein |  |  |  |  |
| 9000 I | 1984 bis 1998 | ja | teils | nein |  |  |  |  |
| 900 II | 1993 bis 1998 | ja | teils | nein | nein |  | ja | nein |
| 9-3 I | 1998 bis 2003 | ja | ja | nein | nein |  | ja | nein |
| 9-5 I | 1997 bis 2010 | ja | teils | nein | nein | nein | ja | nein |
| 9-3 II | 2002 bis 2014 | ja | ja | nein | nein | nein | ja | nein |
| 9-7X I | 2005 bis 2009 | ja | ja | nein | nein | nein | ja | nein |
| 9-5 II | 2010 bis 2012 | ja | teils | nein | nein | nein | ja | nein |
| 9-4X I | 2011 bis 2012 | ja | ja | nein | nein | nein | ja | nein |
| 92 I | 1949 bis 1957 |  | nein | nein |  |  |  |  |
| 96 I | 1960 bis 1980 |  | nein | nein |  |  |  |  |
| Sonett II | 1966 bis 1969 |  | nein | nein |  |  |  |  |
| Sonett III | 1970 bis 1974 |  | nein | nein |  |  |  |  |
| 90 I | 1984 bis 1987 | ja | nein | nein |  |  |  |  |
| 600 I | 1980 bis 1982 | nein | nein | nein |  |  |  |  |
| 9-2X I | 2004 bis 2006 | nein | nein | nein | nein |  | ja | nein |

</details>

<details><summary>Sabra (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Sport I | 1961 bis 1968 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Saipa (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Atlas I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Saleen (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 302 I | 2007 bis 2009 | nein | nein | nein | nein | nein | nein | nein |
| S281 I | 1996 bis 2010 | nein | nein | nein | nein | nein | nein | nein |
| S7 I | 2000 bis 2009 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Santa Matilde (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| SM 4.1 I | 1978 bis 1995 | nein | nein | nein |  |  |  |  |
| SM Cabriolet I | 1984 bis 1990 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Santana (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 2500 I | 1983 bis 1994 | nein | nein | nein |  |  |  |  |
| 400 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| 88 / 109 Series II to III | 1958 bis 1983 | nein | nein | nein |  |  |  |  |
| PS-10 I | 2002 bis 2011 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Sao Penza (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 323 BF | 1991 bis 1993 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Saturn (10)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| S-Series I | 1991 bis 2002 | ja | nein | nein | nein |  | ja | nein |
| L-Series I | 2000 bis 2005 | ja | teils | nein | nein |  | ja | teils |
| Ion I | 2003 bis 2007 | ja | nein | nein | nein |  | ja | teils |
| Vue I | 2002 bis 2007 | ja | nein | nein | nein |  | ja | teils |
| Vue II | 2008 bis 2010 | ja | nein | nein | nein | ja | ja | teils |
| Aura I | 2007 bis 2009 | ja | nein | nein | nein | ja | ja | teils |
| Sky I | 2007 bis 2010 | ja | ja | nein | nein | ja | ja | teils |
| Outlook I | 2007 bis 2010 | ja | teils | nein | nein | ja | ja | teils |
| Astra I | 2008 bis 2009 | ja | ja | nein | nein | ja | ja | teils |
| Relay I | 2005 bis 2007 | ja | nein | nein | nein |  | ja | nein |

</details>

<details><summary>Scion (10)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| xA XP60 | 2003 bis 2006 | ja | nein | nein | nein |  | ja | teils |
| xB XP30 | 2003 bis 2006 | ja | nein | nein | teils |  | ja | teils |
| xB E150 | 2007 bis 2015 | ja | nein | nein | ja | ja | ja | teils |
| tC AT10 | 2004 bis 2010 | ja | nein | nein | teils | ja | ja | teils |
| tC AGT20 | 2010 bis 2016 | ja | nein | nein | ja | ja | ja | teils |
| xD XP110 | 2007 bis 2014 | ja | ja | nein | nein | ja | ja | teils |
| iQ AJ10 | 2011 bis 2015 | ja | ja | nein | teils | ja | ja | teils |
| FR-S ZN6 | 2012 bis 2016 | ja | ja | nein | teils | ja | ja | teils |
| iA I | 2015 bis 2016 | ja | nein | nein | nein | ja | ja | teils |
| iM E180 | 2015 bis 2016 | ja | nein | nein | nein | ja | ja | teils |

</details>

<details><summary>SEAT (44)</summary>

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
| Alhambra I | 1996 bis 2010 | ja | nein | nein | ja | ja | ja | nein |
| Arosa I | 1997 bis 2004 | ja | ja | nein | nein |  | ja | nein |
| Toledo II | 1998 bis 2005 | ja | ja | nein | nein |  | ja | nein |
| Leon I | 1999 bis 2006 | ja | ja | nein | ja |  | ja | nein |
| Ibiza III | 2002 bis 2008 | ja | ja | nein | ja | ja | ja | nein |
| Cordoba II | 2002 bis 2009 | ja | teils | nein | nein | ja | ja | nein |
| Altea I | 2004 bis 2015 | ja | teils | nein | nein | ja | ja | teils |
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
| Leon IV | ab 2020 | ja | nein | nein | ja | ja | ja | ja |
| 1400 I | 1953 bis 1963 |  | nein | nein |  |  |  |  |
| 600 I | 1957 bis 1973 |  | nein | nein |  |  |  |  |
| 1500 I | 1963 bis 1973 |  | nein | nein |  |  |  |  |
| 850 I | 1966 bis 1974 |  | nein | nein |  |  |  |  |
| 124 I | 1968 bis 1980 |  | nein | nein |  |  |  |  |
| 1430 I | 1969 bis 1975 |  | nein | nein |  |  |  |  |
| 127 I | 1972 bis 1982 | nein | nein | nein |  |  |  |  |
| 132 I | 1973 bis 1982 | nein | nein | nein |  |  |  |  |
| 133 I | 1974 bis 1981 | nein | nein | nein |  |  |  |  |
| 131 I | 1975 bis 1984 | nein | nein | nein |  |  |  |  |
| 1200 Sport I | 1976 bis 1979 |  | nein | nein |  |  |  |  |
| 128 I | 1976 bis 1980 |  | nein | nein |  |  |  |  |
| Ritmo I | 1979 bis 1982 | nein | nein | nein |  |  |  |  |
| Panda I | 1980 bis 1986 | nein | nein | nein |  |  |  |  |
| Fura I | 1981 bis 1986 | nein | nein | nein |  |  |  |  |
| Terra I | 1987 bis 1996 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Sebring-Vanguard (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| CitiCar I | 1974 bis 1977 |  | nein |  |  |  |  |  |

</details>

<details><summary>Secma (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| F16 I | ab 2008 | nein | nein | nein | nein | nein | nein | nein |
| Fun I | 2003 bis 2007 | nein | nein | nein |  |  |  |  |
| Fun Buggy I | ab 2017 | nein | nein | nein | nein | nein | nein | nein |
| Fun Tech I | 1997 bis 2005 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Seres (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| SF5 I | ab 2019 | ja | nein | nein | nein | nein | nein | nein |
| E1 I | ab 2023 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Shanghai (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| SH760 I | 1964 bis 1991 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Share NGO (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| ZD I | 2019 bis 2022 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Shelby (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Cobra I | 1962 bis 1967 |  | nein | nein |  |  |  |  |
| Mustang I | 1965 bis 1971 |  | nein | nein |  |  |  |  |
| Series 1 I | 1998 bis 2005 | nein | nein | nein | nein |  | nein | nein |

</details>

<details><summary>Shineray (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| E3 I | ab 2024 | nein | nein |  | nein | nein | nein | nein |
| Jinhaishi I | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| Jinhaishi M I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Shuanghuan (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Laibao I | 2003 bis 2010 | nein | nein | nein | nein | nein | nein | nein |
| Laiwang I | 1998 bis 2003 | nein | nein | nein | nein |  | nein | nein |
| Noble I | 2004 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| SCEO I | 2005 bis 2011 | ja | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Siam Di Tella (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 1500 I | 1959 bis 1966 |  | nein | nein |  |  |  |  |
| Argenta I | 1961 bis 1963 |  | nein | nein |  |  |  |  |
| Magnette I | 1964 bis 1966 |  | nein | nein |  |  |  |  |
| Traveller I | 1963 bis 1966 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Siata (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 208 I | 1952 bis 1955 |  | nein | nein |  |  |  |  |
| 850 Spring I | 1967 bis 1970 |  | nein | nein |  |  |  |  |
| Daina I | 1950 bis 1958 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Silence (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| S04 I | ab 2023 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Simca (12)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 1000 I | 1961 bis 1978 |  | nein | nein |  |  |  |  |
| 1000 Coupe I | 1962 bis 1971 |  | nein | nein |  |  |  |  |
| 1100 I | 1967 bis 1985 | nein | nein | nein |  |  |  |  |
| 1300 / 1500 I | 1963 bis 1976 |  | nein | nein |  |  |  |  |
| 1307 / 1308 C6 | 1975 bis 1980 |  | nein | nein |  |  |  |  |
| 160 / 180 C180 | 1970 bis 1981 | nein | nein | nein |  |  |  |  |
| 5 I | 1936 bis 1948 |  | nein | nein |  |  |  |  |
| 6 I | 1947 bis 1950 |  | nein | nein |  |  |  |  |
| 8 I | 1938 bis 1951 |  | nein | nein |  |  |  |  |
| Ariane I | 1957 bis 1963 |  | nein | nein |  |  |  |  |
| Aronde I to III | 1951 bis 1964 |  | nein | nein |  |  |  |  |
| Vedette I | 1954 bis 1961 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Simca do Brasil (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Chambord I | 1958 bis 1967 |  | nein | nein |  |  |  |  |
| Esplanada I | 1966 bis 1969 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Singer (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Chamois I | 1964 bis 1970 |  | nein | nein |  |  |  |  |
| Gazelle I to VI | 1956 bis 1967 |  | nein | nein |  |  |  |  |
| Gazelle VII | 1967 bis 1970 |  | nein | nein |  |  |  |  |
| Vogue I to IV | 1961 bis 1966 |  | nein | nein |  |  |  |  |
| Vogue New Vogue | 1966 bis 1970 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Sinogold (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| GM3 I | 2018 bis 2023 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Sinotruk (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Bolden I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| Pioneer V I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| VGV U70 I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>SiTech (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| DEV1 I | 2018 bis 2026 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Škoda (59)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 105/120/130 Estelle | 1976 bis 1990 | nein | ja | nein |  |  |  |  |
| Favorit 781 | 1987 bis 1995 | nein | ja | nein |  |  |  |  |
| Felicia 6U | 1994 bis 2001 | ja | teils | nein | nein |  | ja | nein |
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
| 633 I | 1931 bis 1934 |  | nein | nein |  |  |  |  |
| 637 I | 1932 bis 1935 |  | nein | nein |  |  |  |  |
| Popular I | 1934 bis 1946 |  | nein | nein |  |  |  |  |
| Superb Typ 640 to 956 | 1934 bis 1949 |  | nein | nein |  |  |  |  |
| Rapid Typ 901 to 922 | 1935 bis 1947 |  | nein | nein |  |  |  |  |
| Favorit Typ 904 and 923 | 1936 bis 1941 |  | nein | nein |  |  |  |  |
| 1101/1102 I | 1946 bis 1952 |  | nein | nein |  |  |  |  |
| VOS I | 1949 bis 1952 |  | nein | nein |  |  |  |  |
| 1200 I | 1952 bis 1956 |  | nein | nein |  |  |  |  |
| 1201 I | 1954 bis 1961 |  | nein | nein |  |  |  |  |
| 440/445/450 I | 1955 bis 1959 |  | nein | nein |  |  |  |  |
| Octavia Typ 985 | 1959 bis 1971 |  | nein | nein |  |  |  |  |
| Felicia Typ 994 | 1959 bis 1964 |  | nein | nein |  |  |  |  |
| 1202 I | 1961 bis 1973 |  | nein | nein |  |  |  |  |
| 1000 MB/1100 MB I | 1964 bis 1969 |  | nein | nein |  |  |  |  |
| 1203 I | 1968 bis 1997 | nein | nein | nein |  |  |  |  |
| 100/110 I | 1969 bis 1977 |  | nein | nein |  |  |  |  |
| 110 R I | 1970 bis 1980 |  | nein | nein |  |  |  |  |
| Rapid Typ 743 | 1981 bis 1990 | nein | nein | nein |  |  |  |  |
| Beta I | 1994 bis 1999 | nein | nein | nein |  |  |  |  |
| Rapid (India) I | 2011 bis 2021 | nein | nein | nein | nein | ja | ja | nein |
| Rapid (China) NH | 2012 bis 2023 | nein | nein | nein | nein | ja | ja | nein |
| Rapid (Russia) NH | 2014 bis 2022 | nein | nein | nein | nein | ja | ja | nein |
| Octavia (China) III | 2014 bis 2023 | nein | nein | nein | nein | ja | ja | nein |
| Octavia Pro IV | 2021 bis 2026 | nein | nein | nein | nein | ja | ja | nein |
| Superb (China) III | 2016 bis 2026 | nein | nein | nein | nein | ja | ja | nein |
| Kodiaq (China) I | 2016 bis 2026 | nein | nein | nein | nein | ja | ja | nein |
| Kamiq (China) I | 2018 bis 2026 | nein | nein | nein | nein | ja | ja | nein |
| Kushaq I | ab 2021 | nein | nein | nein | nein | ja | ja | nein |
| Slavia I | ab 2022 | nein | nein | nein | nein | ja | ja | nein |
| Kylaq I | ab 2024 | nein | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Skywell (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| D11 I | ab 2015 | nein | nein | nein | nein | nein | nein | nein |
| EV6 I | ab 2021 | ja | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Smart (11)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Fortwo 450 | 1998 bis 2007 | ja | teils | nein | ja |  | ja | nein |
| Roadster 452 | 2003 bis 2005 | ja | ja | nein | nein |  | ja | nein |
| Forfour 454 | 2004 bis 2006 | ja | nein | nein | nein |  | ja | nein |
| Fortwo 451 | 2007 bis 2014 | ja | ja | nein | ja | ja | ja | teils |
| Fortwo 453 | 2014 bis 2024 | ja | ja | nein | ja | ja | ja | teils |
| Forfour 453 | 2014 bis 2021 | ja | ja | nein | nein | ja | ja | teils |
| #1 HX11 | ab 2022 | ja | ja |  | nein | ja | ja | teils |
| #3 HC11 | ab 2023 | ja | ja |  | nein | ja | ja | teils |
| #5 I | ab 2025 | ja | ja | nein | nein | ja | ja | teils |
| #2 I | ab 2026 | nein | nein |  | nein | ja | ja | nein |
| #6 (China) I | ab 2026 | nein | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Solectria (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Force I | 1991 bis 2004 | nein | nein |  |  |  |  |  |

</details>

<details><summary>Soueast (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| A5 I | 2018 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| DX3 I | ab 2016 | nein | nein | nein | nein | nein | nein | nein |
| DX5 I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| DX7 I | 2015 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| V5 I | 2012 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Lioncel I | 2003 bis 2008 | ja | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Sportequipe (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 5 I | 2023 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| 6 I | 2023 bis 2026 | nein | nein | nein | nein | nein | nein | nein |
| 6 GT I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| 7 I | 2023 bis 2025 | nein | nein | nein | nein | nein | nein | nein |
| 7 GTW I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| 8 I | 2023 bis 2026 | nein | nein | nein | nein | nein | nein | nein |
| 8 GT I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Spyker (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| C8 I | 2000 bis 2014 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>SsangYong (22)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Musso FJ | 1993 bis 2005 | ja | nein | nein | nein |  | nein | nein |
| Musso EV I | ab 2025 | nein | ja |  | nein | nein | nein | nein |
| Korando KJ | 1996 bis 2006 | ja | nein | nein | nein |  | nein | nein |
| Rexton Y200 | 2001 bis 2017 | ja | teils | nein | nein | nein | nein | nein |
| Kyron D100 | 2005 bis 2014 | ja | ja | nein | nein | nein | nein | teils |
| Actyon C100 | 2005 bis 2012 | ja | teils | nein | nein | nein | nein | teils |
| Rodius A100 | 2004 bis 2019 | ja | teils | nein | nein | nein | nein | teils |
| Korando C200 | 2010 bis 2019 | ja | ja | nein | nein | nein | nein | teils |
| Tivoli X100 | ab 2015 | ja | teils | nein | nein | nein | nein | teils |
| Rexton Y400 | ab 2017 | ja | ja | nein | nein | nein | nein | teils |
| Korando C300 | ab 2019 | ja | ja | nein | nein | nein | nein | teils |
| Torres J100 | ab 2022 | ja | ja | nein | nein | nein | nein | teils |
| Korando K4 | 1983 bis 1996 | nein | nein | nein |  |  |  |  |
| Istana I | 1995 bis 2003 | nein | nein | nein | nein |  | nein | nein |
| Chairman H | 1997 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| Chairman W | 2008 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Kallista I | 1991 bis 1993 | nein | nein | nein |  |  |  |  |
| Musso Sports P100 | 2002 bis 2006 | nein | nein | nein | nein |  | nein | nein |
| Actyon Sports Q100 | 2006 bis 2018 | ja | nein | nein | nein | nein | nein | nein |
| Musso Q200 | 2018 bis 2026 | ja | nein | nein | nein | nein | nein | nein |
| Musso Q300 | ab 2026 | ja | nein | nein | nein | nein | nein | nein |
| Actyon J120 | ab 2024 | nein | ja | nein | nein | nein | nein | nein |

</details>

<details><summary>SSC (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Tuatara I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| Ultimate Aero I | 2004 bis 2013 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Steyr-Puch (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 500 I | 1957 bis 1975 |  | nein | nein |  |  |  |  |
| G 460 and 461 | 1979 bis 2000 | nein | nein | nein | nein |  | nein | nein |
| Haflinger I | 1959 bis 1974 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Stint (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Bus I | ab 2020 | nein | nein |  | nein | nein | nein | nein |
| Cargo I | 2023 bis 2025 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>StreetScooter (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| B14 I | 2014 bis 2016 | nein | nein |  | nein | nein | nein | nein |
| Work I | 2016 bis 2022 | nein | ja |  | nein | nein | nein | nein |

</details>

<details><summary>Studebaker (13)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 2R / 3R I | 1948 bis 1954 |  | nein | nein |  |  |  |  |
| Avanti I | 1962 bis 1963 |  | nein | nein |  |  |  |  |
| Champ I | 1960 bis 1964 |  | nein | nein |  |  |  |  |
| Champion II | 1946 bis 1958 |  | nein | nein |  |  |  |  |
| Commander II | 1947 bis 1958 |  | nein | nein |  |  |  |  |
| GT Hawk I | 1962 bis 1963 |  | nein | nein |  |  |  |  |
| Golden Hawk I | 1956 bis 1958 |  | nein | nein |  |  |  |  |
| Lark I | 1959 bis 1966 |  | nein | nein |  |  |  |  |
| President II | 1955 bis 1958 |  | nein | nein |  |  |  |  |
| Scotsman I | 1957 bis 1958 |  | nein | nein |  |  |  |  |
| Silver Hawk I | 1957 bis 1961 |  | nein | nein |  |  |  |  |
| Transtar E | 1955 bis 1960 |  | nein | nein |  |  |  |  |
| Wagonaire I | 1963 bis 1966 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Stutz (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Blackhawk I | 1971 bis 1987 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Subaru (97)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Leone III | 1984 bis 1994 | ja | teils | nein |  |  |  |  |
| Justy KAD | 1984 bis 1994 | ja | nein | nein |  |  |  |  |
| Justy II | 1996 bis 2003 | nein | teils | nein | nein |  | ja | nein |
| Justy III | 2003 bis 2007 | ja | nein | nein | nein |  | ja | nein |
| Justy IV | 2007 bis 2011 | ja | ja | nein | nein | ja | ja | nein |
| SVX CXW | 1991 bis 1997 | ja | ja | nein | nein |  | ja | nein |
| Legacy BC | 1989 bis 1994 | ja | nein | nein |  |  |  |  |
| Legacy BD | 1994 bis 1999 | ja | nein | nein | ja |  | ja | nein |
| Legacy BE | 1998 bis 2003 | ja | teils | nein | ja |  | ja | teils |
| Legacy BL | 2003 bis 2009 | ja | teils | nein | ja | ja | ja | teils |
| Legacy BM | 2009 bis 2014 | ja | teils | nein | ja | ja | ja | teils |
| Legacy BN | 2014 bis 2020 | ja | nein | nein | ja | ja | ja | teils |
| Legacy BW | ab 2019 | ja | nein | nein | teils | ja | ja | teils |
| Outback BG | 1994 bis 1999 | ja | nein | nein | ja |  | ja | nein |
| Outback BH | 1998 bis 2003 | ja | nein | nein | ja |  | ja | teils |
| Outback BP | 2003 bis 2009 | ja | nein | nein | ja | ja | ja | teils |
| Outback BR | 2009 bis 2014 | ja | nein | nein | ja | ja | ja | teils |
| Outback BS | 2014 bis 2020 | ja | ja | nein | ja | ja | ja | teils |
| Outback BT | 2019 bis 2025 | ja | ja | nein | ja | ja | ja | teils |
| Impreza GC | 1992 bis 2000 | ja | teils | nein | ja |  | ja | nein |
| Impreza GD | 2000 bis 2007 | ja | teils | nein | ja |  | ja | teils |
| Impreza GE | 2007 bis 2011 | ja | ja | nein | ja | ja | ja | teils |
| Impreza GJ | 2011 bis 2016 | ja | nein | nein | ja | ja | ja | teils |
| Impreza GK | 2016 bis 2023 | ja | ja | nein | ja | ja | ja | teils |
| Impreza GU | ab 2023 | ja | nein | nein | ja | ja | ja | teils |
| WRX VA | 2014 bis 2021 | ja | teils | nein | ja | ja | ja | teils |
| WRX VB | ab 2021 | ja | nein | nein | ja | ja | ja | teils |
| Forester SF | 1997 bis 2002 | ja | nein | nein | ja |  | ja | teils |
| Forester SG | 2002 bis 2008 | ja | ja | nein | ja | ja | ja | teils |
| Forester SH | 2008 bis 2013 | ja | ja | nein | ja | ja | ja | teils |
| Forester SJ | 2012 bis 2018 | ja | ja | nein | ja | ja | ja | teils |
| Forester SK | 2018 bis 2024 | ja | ja | nein | ja | ja | ja | teils |
| Forester SL | ab 2024 | ja | nein | nein | ja | ja | ja | teils |
| XV GP | 2012 bis 2017 | ja | ja | nein | teils | ja | ja | teils |
| XV GT | 2017 bis 2023 | ja | ja | nein | ja | ja | ja | teils |
| Crosstrek GU | ab 2023 | ja | ja | nein | ja | ja | ja | teils |
| BRZ ZC6 | 2012 bis 2020 | ja | nein | nein | ja | ja | ja | teils |
| BRZ ZD8 | ab 2021 | ja | ja | nein | ja | ja | ja | teils |
| Levorg VM | 2014 bis 2020 | ja | ja | nein | nein | ja | ja | teils |
| Levorg VN | ab 2020 | ja | nein | nein | nein | ja | ja | teils |
| Trezia P120 | 2010 bis 2016 | ja | ja | nein | nein | ja | ja | teils |
| Solterra I | ab 2022 | ja | ja |  | teils | ja | ja | teils |
| E-Outback I | ab 2026 | ja | ja |  | nein | ja | ja | nein |
| Uncharted I | ab 2026 | ja | ja |  | nein | ja | ja | nein |
| Tribeca WX | 2005 bis 2014 | ja | teils | nein | teils | ja | ja | teils |
| Ascent WM | ab 2018 | ja | teils | nein | teils | ja | ja | teils |
| Baja I | 2003 bis 2006 | ja | nein | nein | nein |  | ja | nein |
| Outback BU | ab 2025 | ja | nein | nein | ja | ja | ja | nein |
| BRAT I | 1978 bis 1981 | nein | nein | nein |  |  |  |  |
| BRAT II | 1981 bis 1994 | ja | nein | nein |  |  |  |  |
| Impreza WRX GR | 2007 bis 2014 | ja | nein | nein | nein | ja | ja | nein |
| Leone I | 1971 bis 1979 |  | nein | nein |  |  |  |  |
| Leone II | 1979 bis 1989 | ja | nein | nein |  |  |  |  |
| Libero I | 1983 bis 1994 | ja | nein | nein |  |  |  |  |
| Libero II | 1993 bis 1998 | ja | nein | nein |  |  |  |  |
| Rex I | 1972 bis 1981 | nein | nein | nein |  |  |  |  |
| Rex II | 1981 bis 1986 | ja | nein | nein |  |  |  |  |
| Rex III | 1986 bis 1992 | ja | nein | nein |  |  |  |  |
| Sambar III | 1973 bis 1982 | nein | nein | nein |  |  |  |  |
| Sambar IV | 1982 bis 1990 | nein | nein | nein |  |  |  |  |
| Vivio I | 1992 bis 1998 | ja | teils | nein |  |  |  |  |
| XT I | 1985 bis 1991 | ja | nein | nein |  |  |  |  |
| 1000 A12 | 1966 bis 1969 |  | nein | nein |  |  |  |  |
| 360 K111 | 1958 bis 1971 |  | nein | nein |  |  |  |  |
| 450 K112 | 1960 bis 1966 |  | nein | nein |  |  |  |  |
| Bighorn I | 1988 bis 1992 | nein | nein | nein |  |  |  |  |
| Bighorn II | 1992 bis 1993 | nein | nein | nein |  |  |  |  |
| Chiffon LA600 | 2016 bis 2019 | nein | nein | nein | nein | ja | ja | nein |
| Chiffon LA650 | ab 2019 | nein | nein | nein | nein | ja | ja | nein |
| Dex M401F | 2008 bis 2012 | nein | nein | nein | nein | ja | ja | nein |
| Exiga YA | 2008 bis 2018 | ja | nein | nein | nein | ja | ja | nein |
| FF-1 A14 | 1969 bis 1972 |  | nein | nein |  |  |  |  |
| Justy (Japan) M900 | ab 2016 | nein | nein | nein | nein | ja | ja | nein |
| Leone Van Y10 | 1994 bis 1999 | nein | nein | nein |  |  |  |  |
| Leone Van Y11 | 1999 bis 2001 | nein | nein | nein | nein |  | ja | nein |
| Lucra L455 | 2010 bis 2015 | nein | nein | nein | nein | ja | ja | nein |
| Pleo I | 1998 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| Pleo II | 2010 bis 2018 | nein | nein | nein | nein | ja | ja | nein |
| Pleo Plus LA300 | 2012 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| Pleo Plus LA350 | ab 2017 | nein | nein | nein | nein | ja | ja | nein |
| R-2 K12 | 1969 bis 1973 |  | nein | nein |  |  |  |  |
| R1 RJ | 2005 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| R2 RC | 2003 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| Rex IV | ab 2022 | nein | nein | nein | nein | ja | ja | nein |
| Sambar I | 1961 bis 1966 |  | nein | nein |  |  |  |  |
| Sambar II | 1966 bis 1973 |  | nein | nein |  |  |  |  |
| Sambar V | 1990 bis 1999 | nein | nein | nein |  |  |  |  |
| Sambar VI | 1999 bis 2012 | nein | nein | nein | nein | ja | ja | nein |
| Sambar VII | 2012 bis 2014 | nein | nein | nein | nein | ja | ja | nein |
| Sambar VIII | ab 2014 | nein | nein | nein | nein | ja | ja | nein |
| Sambar Van VII | 2012 bis 2022 | nein | nein | nein | nein | ja | ja | nein |
| Sambar Van VIII | ab 2022 | nein | nein | nein | nein | ja | ja | nein |
| Stella I | 2006 bis 2011 | nein | nein | nein | nein | ja | ja | nein |
| Stella II | 2011 bis 2014 | nein | nein | nein | nein | ja | ja | nein |
| Stella III | 2014 bis 2023 | nein | nein | nein | nein | ja | ja | nein |
| Stella IV | ab 2025 | nein | nein | nein | nein | ja | ja | nein |
| Traviq XM | 2001 bis 2005 | nein | nein | nein | nein |  | ja | nein |

</details>

<details><summary>Sunbeam (8)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Alpine Mark I and III | 1953 bis 1955 |  | nein | nein |  |  |  |  |
| Alpine Series I to V | 1959 bis 1968 |  | nein | nein |  |  |  |  |
| Alpine Fastback | 1969 bis 1975 |  | nein | nein |  |  |  |  |
| Tiger Mark I and II | 1964 bis 1967 |  | nein | nein |  |  |  |  |
| Rapier Series I to V | 1955 bis 1967 |  | nein | nein |  |  |  |  |
| Rapier Fastback | 1967 bis 1976 |  | nein | nein |  |  |  |  |
| Sunbeam-Talbot 90 I to III | 1948 bis 1957 |  | nein | nein |  |  |  |  |
| Imp Sport and Stiletto I | 1966 bis 1976 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Superformance (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| MKIII I | ab 1996 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Sussita (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Carmel I | 1962 bis 1964 |  | nein | nein |  |  |  |  |
| Sussita I | 1960 bis 1966 |  | nein | nein |  |  |  |  |
| Sussita 12 II | 1964 bis 1970 |  | nein | nein |  |  |  |  |
| Sussita 13/60 III | 1970 bis 1975 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Suzuki (168)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| SJ SJ410 | 1981 bis 1998 | ja | teils | nein |  |  |  |  |
| Alto SS80 | 1984 bis 1994 | ja | nein | nein |  |  |  |  |
| Alto HA11 | 1994 bis 2002 | ja | teils | nein | nein |  | ja | nein |
| Alto RF410 | 2002 bis 2008 | ja | nein | nein | nein | nein | ja | nein |
| Alto GF | 2009 bis 2014 | ja | ja | nein | nein | nein | ja | teils |
| Swift SA | 1983 bis 1989 | ja | nein | nein |  |  |  |  |
| Swift AA | 1989 bis 2003 | ja | teils | nein | ja |  | ja | nein |
| Swift RS | 2004 bis 2010 | ja | ja | nein | ja | nein | ja | teils |
| Swift FZ | 2010 bis 2017 | ja | ja | nein | ja | nein | ja | teils |
| Swift AZ | 2017 bis 2024 | ja | ja | nein | ja | nein | ja | teils |
| Swift AZH | ab 2024 | ja | ja | nein | ja | nein | ja | teils |
| Vitara ET | 1988 bis 1998 | ja | nein | nein | ja |  | ja | nein |
| Grand Vitara FT | 1998 bis 2005 | ja | nein | nein | nein |  | ja | nein |
| Grand Vitara JT | 2005 bis 2015 | ja | nein | nein | teils | nein | ja | teils |
| Vitara LY | ab 2015 | ja | ja | nein | ja | nein | ja | teils |
| e Vitara I | ab 2025 | ja | ja |  | nein | nein | ja | teils |
| X-90 LB | 1995 bis 1998 | ja | ja | nein | nein |  | ja | nein |
| Jimny JB43 | 1998 bis 2018 | ja | ja | nein | ja | nein | ja | nein |
| Jimny JB74 | ab 2018 | ja | ja | nein | ja | nein | ja | teils |
| Baleno EG | 1995 bis 2002 | ja | teils | nein | nein |  | ja | nein |
| Baleno EW | 2016 bis 2019 | ja | ja | nein | ja | nein | ja | teils |
| Liana ER | 2001 bis 2007 | ja | teils | nein | nein |  | ja | nein |
| Ignis FH | 2000 bis 2008 | ja | nein | nein | nein | nein | ja | nein |
| Ignis MF | ab 2016 | ja | ja | nein | nein | nein | ja | teils |
| Wagon R+ MM | 1997 bis 2008 | ja | teils | nein | nein | nein | ja | nein |
| Splash EX | 2008 bis 2014 | ja | ja | nein | ja | nein | ja | teils |
| SX4 EY | 2006 bis 2014 | ja | ja | nein | ja | nein | ja | teils |
| SX4 S-Cross JY | 2013 bis 2021 | ja | nein | nein | nein | nein | ja | teils |
| S-Cross JY2 | ab 2021 | ja | ja | nein | nein | nein | ja | teils |
| Celerio LF | 2014 bis 2020 | ja | ja | nein | nein | nein | ja | teils |
| Kizashi RE | 2009 bis 2016 | ja | ja | nein | nein | nein | ja | teils |
| Cappuccino EA11R | 1991 bis 1998 | nein | ja | nein | nein |  | ja | nein |
| Across AXAP54 | 2020 bis 2026 | ja | ja | nein | nein | nein | ja | teils |
| Across II | ab 2026 | nein | nein | nein | nein | nein | ja | nein |
| Swace ZWE211 | ab 2020 | ja | ja | nein | nein | nein | ja | teils |
| Fronx I | ab 2023 | ja | nein | nein | nein | nein | ja | nein |
| APV GD | 2004 bis 2015 | ja | nein | nein | nein | nein | ja | nein |
| Forenza JD5 | 2004 bis 2008 | ja | nein | nein | nein | nein | ja | nein |
| Reno JD6 | 2005 bis 2008 | ja | nein | nein | nein | nein | ja | nein |
| Verona VJ | 2004 bis 2006 | ja | nein | nein | nein |  | ja | nein |
| XL7 DA | 2007 bis 2009 | ja | nein | nein | nein | nein | ja | nein |
| Equator AD | 2009 bis 2012 | ja | nein | nein | nein | nein | ja | nein |
| Suzulight SS | 1955 bis 1959 |  | nein | nein |  |  |  |  |
| Suzulight TL | 1959 bis 1969 |  | nein | nein |  |  |  |  |
| Fronte TLA | 1962 bis 1967 |  | nein | nein |  |  |  |  |
| Fronte LC10 | 1967 bis 1973 |  | nein | nein |  |  |  |  |
| Fronte LC20 | 1973 bis 1976 |  | nein | nein |  |  |  |  |
| Fronte SS10 | 1976 bis 1979 |  | nein | nein |  |  |  |  |
| Fronte SS40S | 1979 bis 1984 | nein | nein | nein |  |  |  |  |
| Fronte CB71S | 1984 bis 1988 | nein | nein | nein |  |  |  |  |
| Fronte CN11S | 1988 bis 1989 | nein | nein | nein |  |  |  |  |
| Fronte 800 C10 | 1965 bis 1965 |  | nein | nein |  |  |  |  |
| Fronte Van LS10 | 1969 bis 1973 |  | nein | nein |  |  |  |  |
| Fronte Van LS30 | 1973 bis 1979 |  | nein | nein |  |  |  |  |
| Carry FB | 1961 bis 1965 |  | nein | nein |  |  |  |  |
| Carry L20 | 1965 bis 1966 |  | nein | nein |  |  |  |  |
| Carry L30 | 1966 bis 1969 |  | nein | nein |  |  |  |  |
| Carry L40 | 1969 bis 1972 |  | nein | nein |  |  |  |  |
| Carry L50 | 1972 bis 1976 |  | nein | nein |  |  |  |  |
| Carry ST10 | 1976 bis 1979 |  | nein | nein |  |  |  |  |
| Carry ST30T | 1979 bis 1985 | nein | nein | nein |  |  |  |  |
| Carry DA71T | 1985 bis 1991 | nein | nein | nein |  |  |  |  |
| Carry DC51T | 1991 bis 1999 | nein | nein | nein |  |  |  |  |
| Carry DA16T | ab 2013 | nein | nein | nein | nein | nein | ja | nein |
| Carry Van FBD | 1964 bis 1966 |  | nein | nein |  |  |  |  |
| Carry Van L20V | 1966 bis 1968 |  | nein | nein |  |  |  |  |
| Carry Van L30V | 1968 bis 1969 |  | nein | nein |  |  |  |  |
| Carry Van L40V | 1969 bis 1972 |  | nein | nein |  |  |  |  |
| Carry Van L50V | 1972 bis 1976 |  | nein | nein |  |  |  |  |
| Carry Van ST20V | 1976 bis 1979 |  | nein | nein |  |  |  |  |
| Every ST30V | 1979 bis 1985 | nein | nein | nein |  |  |  |  |
| Every DA71V | 1985 bis 1991 | nein | nein | nein |  |  |  |  |
| Every DE51V | 1991 bis 1999 | nein | nein | nein |  |  |  |  |
| Every DA52V | 1999 bis 2005 | nein | nein | nein | nein |  | ja | nein |
| Every DA64V | 2005 bis 2015 | nein | nein | nein | nein | nein | ja | nein |
| Every DA17V | ab 2015 | nein | nein | nein | nein | nein | ja | nein |
| Every Plus DA32W | 1999 bis 2002 | nein | nein | nein | nein |  | ja | nein |
| e Every S781Z | ab 2026 | nein | nein |  | nein | nein | ja | nein |
| Alto SS30V | 1979 bis 1984 | nein | nein | nein |  |  |  |  |
| Alto (Japan) CA71V | 1984 bis 1988 | nein | nein | nein |  |  |  |  |
| Alto (Japan) CL11V | 1988 bis 1994 | nein | nein | nein |  |  |  |  |
| Alto (Japan) HA11S | 1994 bis 1998 | nein | nein | nein |  |  |  |  |
| Alto (Japan) HA12S | 1998 bis 2004 | nein | nein | nein | nein |  | ja | nein |
| Alto (Japan) HA24S | 2004 bis 2009 | nein | nein | nein | nein | nein | ja | nein |
| Alto (Japan) HA25S | 2009 bis 2014 | nein | nein | nein | nein | nein | ja | nein |
| Alto HA36S | 2014 bis 2021 | nein | nein | nein | nein | nein | ja | nein |
| Alto HA37S | ab 2021 | nein | nein | nein | nein | nein | ja | nein |
| Lapin HE21S | 2002 bis 2008 | nein | nein | nein | nein | nein | ja | nein |
| Lapin HE22S | 2008 bis 2015 | nein | nein | nein | nein | nein | ja | nein |
| Lapin HE33S | ab 2015 | nein | nein | nein | nein | nein | ja | nein |
| Mighty Boy SS40T | 1983 bis 1988 | nein | nein | nein |  |  |  |  |
| Cervo SS20 | 1977 bis 1982 | nein | nein | nein |  |  |  |  |
| Cervo SS40 | 1982 bis 1988 | nein | nein | nein |  |  |  |  |
| Cervo CG72V | 1988 bis 1990 | nein | nein | nein |  |  |  |  |
| Cervo CN22S | 1990 bis 1998 | nein | nein | nein |  |  |  |  |
| Cervo HG21S | 2006 bis 2009 | nein | nein | nein | nein | nein | ja | nein |
| Cara PG6SS | 1993 bis 1993 | nein | nein | nein |  |  |  |  |
| Hustler MR31S | 2014 bis 2019 | nein | nein | nein | nein | nein | ja | nein |
| Hustler MR52S | ab 2019 | nein | nein | nein | nein | nein | ja | nein |
| Xbee MN71S | 2017 bis 2023 | nein | nein | nein | nein | nein | ja | nein |
| Jimny LJ10 | 1970 bis 1976 |  | nein | nein |  |  |  |  |
| Jimny SJ10 | 1976 bis 1981 | nein | nein | nein |  |  |  |  |
| Jimny SJ20 | 1977 bis 1982 | nein | nein | nein |  |  |  |  |
| Jimny SJ30 | 1981 bis 1995 | nein | nein | nein |  |  |  |  |
| Jimny JA22W | 1995 bis 1998 | nein | nein | nein |  |  |  |  |
| Jimny (Japan) JB23W | 1998 bis 2018 | nein | nein | nein | nein | nein | ja | nein |
| Jimny (Japan) JB64W | ab 2018 | nein | nein | nein | nein | nein | ja | nein |
| Jimny 5-door JC74W | ab 2023 | nein | nein | nein | nein | nein | ja | nein |
| Kei HN22S | 1998 bis 2009 | nein | nein | nein | nein | nein | ja | nein |
| Twin EC22S | 2003 bis 2005 | nein | nein | nein | nein |  | ja | nein |
| MR Wagon MF21S | 2001 bis 2006 | nein | nein | nein | nein |  | ja | nein |
| MR Wagon MF22S | 2006 bis 2011 | nein | nein | nein | nein | nein | ja | nein |
| MR Wagon MF33S | 2011 bis 2015 | nein | nein | nein | nein | nein | ja | nein |
| Palette MK21S | 2008 bis 2013 | nein | nein | nein | nein | nein | ja | nein |
| Spacia MK32S | 2013 bis 2017 | nein | nein | nein | nein | nein | ja | nein |
| Spacia MK53S | 2017 bis 2023 | nein | nein | nein | nein | nein | ja | nein |
| Spacia MK94S | ab 2023 | nein | nein | nein | nein | nein | ja | nein |
| Spacia Base MK33V | ab 2022 | nein | nein | nein | nein | nein | ja | nein |
| Wagon R (Japan) CT21S | 1993 bis 1998 | nein | nein | nein |  |  |  |  |
| Wagon R (Japan) MC21S | 1998 bis 2003 | nein | nein | nein | nein |  | ja | nein |
| Wagon R (Japan) MH21S | 2003 bis 2008 | nein | nein | nein | nein | nein | ja | nein |
| Wagon R MH23S | 2008 bis 2012 | nein | nein | nein | nein | nein | ja | nein |
| Wagon R MH34S | 2012 bis 2017 | nein | nein | nein | nein | nein | ja | nein |
| Wagon R MH55S | ab 2017 | nein | nein | nein | nein | nein | ja | nein |
| Wagon R Smile MX81S | ab 2021 | nein | nein | nein | nein | nein | ja | nein |
| Solio MA34S | 2000 bis 2010 | nein | nein | nein | nein | nein | ja | nein |
| Solio MA15S | 2011 bis 2015 | nein | nein | nein | nein | nein | ja | nein |
| Solio MA36S | 2015 bis 2020 | nein | nein | nein | nein | nein | ja | nein |
| Solio MA37S | 2020 bis 2023 | nein | nein | nein | nein | nein | ja | nein |
| Solio MAD7S | ab 2024 | nein | nein | nein | nein | nein | ja | nein |
| Landy C25 | 2007 bis 2010 | nein | nein | nein | nein | nein | ja | nein |
| Landy C26 | 2010 bis 2016 | nein | nein | nein | nein | nein | ja | nein |
| Landy C27 | 2016 bis 2022 | nein | nein | nein | nein | nein | ja | nein |
| Landy R90 | ab 2022 | nein | nein | nein | nein | nein | ja | nein |
| 800 (India) I | 1983 bis 2014 | nein | nein | nein | nein | nein | ja | nein |
| Omni (India) I | 1984 bis 2019 | nein | nein | nein | nein | nein | ja | nein |
| Gypsy (India) I | 1985 bis 2018 | nein | nein | nein | nein | nein | ja | nein |
| Cultus Sedan SF413 | 1989 bis 2005 | nein | nein | nein | nein |  | ja | nein |
| Zen (India) I | 1993 bis 2006 | nein | nein | nein | nein |  | ja | nein |
| Zen Estilo (India) I | 2006 bis 2012 | nein | nein | nein | nein | nein | ja | nein |
| Alto (India) I | 2000 bis 2012 | nein | nein | nein | nein | nein | ja | nein |
| Alto (India) 800 | 2012 bis 2022 | nein | nein | nein | nein | nein | ja | nein |
| Alto (India) K10 | 2010 bis 2022 | nein | nein | nein | nein | nein | ja | nein |
| Alto (India) III | ab 2022 | nein | nein | nein | nein | nein | ja | nein |
| Wagon R (India) I | ab 1999 | nein | nein | nein | nein | nein | ja | nein |
| Ritz (India) I | 2009 bis 2012 | nein | nein | nein | nein | nein | ja | nein |
| Dzire I | 2008 bis 2012 | nein | nein | nein | nein | nein | ja | nein |
| Dzire II | 2012 bis 2017 | nein | nein | nein | nein | nein | ja | nein |
| Dzire III | 2017 bis 2024 | nein | nein | nein | nein | nein | ja | nein |
| Dzire IV | ab 2024 | nein | nein | nein | nein | nein | ja | nein |
| Eeco I | ab 2010 | nein | nein | nein | nein | nein | ja | nein |
| Ertiga I | 2012 bis 2018 | nein | nein | nein | nein | nein | ja | nein |
| Ertiga II | ab 2018 | nein | nein | nein | nein | nein | ja | nein |
| XL6 I | ab 2019 | nein | nein | nein | nein | nein | ja | nein |
| Ciaz I | 2014 bis 2025 | nein | nein | nein | nein | nein | ja | nein |
| Celerio III | ab 2021 | nein | nein | nein | nein | nein | ja | nein |
| Brezza I | 2016 bis 2022 | nein | nein | nein | nein | nein | ja | nein |
| Brezza II | ab 2022 | nein | nein | nein | nein | nein | ja | nein |
| S-Presso I | ab 2019 | nein | nein | nein | nein | nein | ja | nein |
| Grand Vitara 2022 | ab 2022 | nein | nein | nein | ja | nein | ja | nein |
| Invicto I | ab 2023 | nein | nein | nein | nein | nein | ja | nein |
| Victoris I | ab 2025 | nein | nein | nein | nein | nein | ja | nein |
| Super Carry (India) I | ab 2017 | nein | nein | nein | nein | nein | ja | nein |
| Super Carry (Export) ED | 1989 bis 1997 | nein | nein | nein |  |  |  |  |
| Super Carry (Export) FD | 1999 bis 2006 | ja | nein | nein | nein |  | ja | nein |
| Mehran CA71 | 1989 bis 2018 | nein | nein | nein | nein | nein | ja | nein |
| Alto (Pakistan) 660 | ab 2019 | nein | nein | nein | nein | nein | ja | nein |
| Fun I | 2003 bis 2011 | nein | nein | nein | nein | nein | ja | nein |

</details>

<details><summary>SWM (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| G01 I | ab 2018 | nein | nein | nein | nein | nein | nein | nein |
| G05 I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| Tiger I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| X3 I | 2018 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| X7 I | 2016 bis 2021 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>TAC (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Stark I | ab 2009 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Talbot (10)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Horizon I | 1977 bis 1987 | nein | ja | nein |  |  |  |  |
| Samba I | 1981 bis 1986 | nein | teils | nein |  |  |  |  |
| Solara I | 1980 bis 1986 | nein | teils | nein |  |  |  |  |
| Avenger I | 1979 bis 1981 | nein | nein | nein |  |  |  |  |
| Sunbeam I | 1979 bis 1981 | nein | nein | nein |  |  |  |  |
| Alpine C6 | 1979 bis 1986 | nein | nein | nein |  |  |  |  |
| Tagora C9 | 1980 bis 1983 | nein | nein | nein |  |  |  |  |
| Murena I | 1980 bis 1983 | nein | nein | nein |  |  |  |  |
| 1100 I | 1979 bis 1985 | nein | nein | nein |  |  |  |  |
| Express I | 1981 bis 1993 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Tarpan (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 233 to 239 I | 1973 bis 1991 | nein | nein | nein |  |  |  |  |
| Honker I | 1988 bis 2016 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Tata (29)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Tiago I | ab 2016 | nein | ja | nein | nein | nein | nein | teils |
| Nexon I | ab 2017 | nein | ja | nein | nein | nein | nein | teils |
| Harrier I | ab 2019 | nein | nein | nein | nein | nein | nein | teils |
| Safari II | ab 2021 | nein | ja | nein | nein | nein | nein | teils |
| Punch I | ab 2021 | nein | ja | nein | nein | nein | nein | teils |
| Curvv I | ab 2024 | nein | nein | nein | nein | nein | nein | teils |
| Indica I | 1998 bis 2008 | nein | nein | nein | nein | nein | nein | nein |
| Indica II | 2008 bis 2015 | nein | nein | nein | nein | nein | nein | nein |
| Indigo I | 2002 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| Indigo Manza I | 2009 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Sumo I | 1994 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Sumo Grande I | 2008 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Safari I | 1998 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Sierra I | 1991 bis 2003 | nein | nein | nein |  |  |  |  |
| Sierra II | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Estate I | 1992 bis 2000 | nein | nein | nein |  |  |  |  |
| Telcoline I | 1988 bis 2008 | nein | nein | nein | nein | nein | nein | nein |
| Xenon I | ab 2006 | nein | nein | nein | nein | nein | nein | nein |
| Nano I | 2008 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| Aria I | 2010 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Zest I | 2014 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Bolt I | 2014 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Tigor I | ab 2017 | nein | nein | nein | nein | nein | nein | nein |
| Hexa I | 2016 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Altroz I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| Ace I | ab 2005 | nein | nein | nein | nein | nein | nein | nein |
| Magic I | ab 2007 | nein | nein | nein | nein | nein | nein | nein |
| Venture I | 2010 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| Winger I | ab 2007 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Tatra (8)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 107 I | 1946 bis 1947 |  | nein | nein |  |  |  |  |
| 57 I | 1931 bis 1949 |  | nein | nein |  |  |  |  |
| 600 I | 1948 bis 1952 |  | nein | nein |  |  |  |  |
| 603 I and II | 1956 bis 1975 |  | nein | nein |  |  |  |  |
| 613 I | 1974 bis 1996 | nein | nein | nein |  |  |  |  |
| 700 I | 1996 bis 1999 | nein | nein | nein | nein |  | nein | nein |
| 87 I | 1937 bis 1950 |  | nein | nein |  |  |  |  |
| Beta I | 1996 bis 1999 | nein | nein | nein | nein |  | nein | nein |

</details>

<details><summary>Tazzari (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Opensky I | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| Zero I | 2010 bis 2011 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>TD Cars (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| TD2000 I | 2000 bis 2019 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Teilhol (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Tangara I | 1987 bis 1990 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Tempo (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Land Rover 80 and 86 | 1952 bis 1955 |  | nein | nein |  |  |  |  |
| Matador I | 1949 bis 1967 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Tesla (12)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Roadster I | 2008 bis 2012 | ja | ja |  |  |  |  |  |
| Model S I | 2012 bis 2021 | ja | ja |  |  |  |  |  |
| Model X I | 2015 bis 2021 | ja | ja |  |  |  |  |  |
| Model 3 I | 2017 bis 2023 | ja | ja |  |  |  |  |  |
| Model Y I | 2020 bis 2025 | ja | ja |  |  |  |  |  |
| Cybertruck I | ab 2023 | ja | ja |  |  |  |  |  |
| Cybercab I | ab 2026 | ja | nein |  |  |  |  |  |
| Model 3 Highland | ab 2024 | ja | ja |  |  |  |  |  |
| Model Y Juniper | ab 2025 | ja | nein |  |  |  |  |  |
| Model S 2021 | 2022 bis 2026 | ja | ja |  |  |  |  |  |
| Model X 2021 | 2022 bis 2026 | ja | ja |  |  |  |  |  |
| Model Y L I | ab 2025 | ja | nein |  |  |  |  |  |

</details>

<details><summary>Thai Rung (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Adventure Master I | 2002 bis 2012 | nein | nein | nein | nein | nein | nein | nein |
| Allroader I | 2007 bis 2012 | nein | nein | nein | nein | nein | nein | nein |
| Grand Adventure I | 1997 bis 2002 | nein | nein | nein | nein |  | nein | nein |

</details>

<details><summary>Think (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| City A266 | 2000 bis 2002 | nein | nein |  | nein |  | nein | nein |
| City II | 2007 bis 2012 | nein | teils |  | nein | nein | nein | nein |

</details>

<details><summary>Tiger (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Eight I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| Nine I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Six I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Timor (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| S515 I | 1996 bis 2000 | nein | nein | nein | nein |  | nein | nein |

</details>

<details><summary>Tofaş (6)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Doğan I and II | 1981 bis 2002 | nein | nein | nein |  |  |  |  |
| Kartal I and II | 1981 bis 2002 | nein | nein | nein |  |  |  |  |
| Murat 124 I | 1971 bis 1977 |  | nein | nein |  |  |  |  |
| Serçe I | 1984 bis 1994 | nein | nein | nein |  |  |  |  |
| Şahin I | 1977 bis 1988 | nein | nein | nein |  |  |  |  |
| Şahin II | 1988 bis 2010 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Togg (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| T10F I | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| T10X I | ab 2022 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Tommykaira (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| ZZ I | 1996 bis 2000 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Toyota (376)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Corolla E70 | 1979 bis 1983 | nein | nein | nein |  |  |  |  |
| Corolla E80 | 1983 bis 1987 | nein | nein | nein |  |  |  |  |
| Corolla E90 | 1987 bis 1992 | nein | nein | nein |  |  |  |  |
| Corolla E100 | 1991 bis 1997 | ja | nein | nein | ja |  | ja | nein |
| Corolla E110 | 1995 bis 2002 | ja | teils | nein | ja |  | ja | teils |
| Corolla E120 | 2000 bis 2007 | ja | ja | ja | ja |  | ja | ja |
| Corolla E140 | 2006 bis 2013 | ja | teils | nein | ja | ja | ja | ja |
| Corolla E170 | 2013 bis 2019 | ja | ja | nein | ja | ja | ja | ja |
| Corolla E210 | ab 2018 | ja | nein | nein | ja | ja | ja | ja |
| Corolla Verso AR10 | 2001 bis 2009 | ja | nein | nein | nein | ja | ja | teils |
| Verso AR20 | 2009 bis 2018 | ja | ja | nein | nein | ja | ja | teils |
| Verso-S I | 2011 bis 2016 | ja | ja | nein | nein | ja | ja | nein |
| Auris E150 | 2006 bis 2012 | ja | ja | ja | ja | ja | ja | ja |
| Auris E180 | 2012 bis 2018 | ja | ja | nein | ja | ja | ja | ja |
| Starlet P80 | 1989 bis 1996 | nein | nein | nein |  |  |  |  |
| Starlet P90 | 1996 bis 1999 | ja | teils | nein | nein |  | ja | nein |
| Yaris XP10 | 1999 bis 2005 | ja | teils | nein | ja |  | ja | ja |
| Yaris XP90 | 2005 bis 2011 | ja | nein | ja | ja | ja | ja | ja |
| Yaris XP130 | 2011 bis 2020 | ja | ja | nein | ja | ja | ja | ja |
| Yaris XP210 | ab 2020 | ja | ja | nein | ja | ja | ja | ja |
| Yaris Cross XP210 | ab 2021 | ja | ja | nein | ja | ja | ja | teils |
| Aygo AB10 | 2005 bis 2014 | ja | ja | nein | ja | ja | ja | ja |
| Aygo AB40 | 2014 bis 2022 | ja | ja | nein | ja | ja | ja | ja |
| Aygo X AB70 | ab 2022 | ja | ja | nein | nein | ja | ja | teils |
| iQ AJ10 | 2008 bis 2015 | ja | ja | nein | nein | ja | ja | teils |
| Urban Cruiser XP110 | 2008 bis 2014 | ja | ja | nein | nein | ja | ja | teils |
| Urban Cruiser II | ab 2026 | ja | ja |  | nein | ja | ja | nein |
| Carina E | 1992 bis 1997 | ja | nein | nein | nein |  | ja | nein |
| Avensis T220 | 1997 bis 2003 | ja | teils | nein | nein |  | ja | teils |
| Avensis T250 | 2003 bis 2009 | ja | nein | nein | nein | ja | ja | teils |
| Avensis T270 | 2009 bis 2018 | ja | ja | nein | nein | ja | ja | teils |
| Camry XV10 | 1991 bis 1996 | ja | nein | nein |  |  |  |  |
| Camry XV20 | 1996 bis 2001 | ja | teils | nein | ja |  | ja | teils |
| Camry XV30 | 2001 bis 2006 | ja | nein | nein | ja |  | ja | teils |
| Camry XV40 | 2006 bis 2011 | ja | nein | nein | ja | ja | ja | teils |
| Camry XV50 | 2011 bis 2017 | ja | nein | nein | ja | ja | ja | teils |
| Camry XV70 | 2017 bis 2024 | ja | ja | nein | ja | ja | ja | teils |
| Camry XV80 | ab 2024 | ja | nein | nein | ja | ja | ja | teils |
| Celica T160 | 1985 bis 1989 | nein | nein | nein |  |  |  |  |
| Celica T180 | 1989 bis 1993 | nein | nein | nein |  |  |  |  |
| Celica T200 | 1993 bis 1999 | ja | nein | nein | nein |  | ja | nein |
| Celica T230 | 1999 bis 2006 | ja | teils | nein | nein |  | ja | teils |
| Supra A70 | 1986 bis 1993 | nein | ja | nein |  |  |  |  |
| Supra A80 | 1993 bis 2002 | nein | ja | nein | nein |  | ja | nein |
| Supra A90 | ab 2019 | ja | ja | nein | ja | ja | ja | teils |
| MR2 W10 | 1984 bis 1989 | nein | nein | nein |  |  |  |  |
| MR2 W20 | 1989 bis 1999 | nein | teils | nein | nein |  | ja | nein |
| MR2 W30 | 1999 bis 2007 | ja | teils | nein | nein |  | ja | teils |
| GT86 ZN6 | 2012 bis 2021 | ja | ja | nein | ja | ja | ja | teils |
| GR86 ZN8 | ab 2021 | ja | ja | nein | ja | ja | ja | teils |
| RAV4 XA10 | 1994 bis 2000 | ja | teils | nein | ja |  | ja | nein |
| RAV4 XA20 | 2000 bis 2005 | ja | nein | nein | ja |  | ja | ja |
| RAV4 XA30 | 2005 bis 2012 | ja | ja | nein | ja | ja | ja | ja |
| RAV4 XA40 | 2012 bis 2018 | ja | ja | nein | ja | ja | ja | ja |
| RAV4 XA50 | 2018 bis 2025 | ja | ja | nein | ja | ja | ja | ja |
| RAV4 XA60 | ab 2025 | ja | nein | nein | ja | ja | ja | teils |
| C-HR AX10 | 2016 bis 2023 | ja | ja | nein | ja | ja | ja | ja |
| C-HR AX20 | ab 2023 | ja | ja | nein | ja | ja | ja | teils |
| Prius XW10 | 1997 bis 2003 | ja | teils | nein | ja |  | ja | teils |
| Prius XW20 | 2003 bis 2009 | ja | ja | nein | ja | ja | ja | teils |
| Prius XW30 | 2009 bis 2015 | ja | ja | nein | ja | ja | ja | ja |
| Prius XW50 | 2015 bis 2022 | ja | ja | nein | ja | ja | ja | ja |
| Prius XW60 | ab 2022 | ja | ja | nein | ja | ja | ja | teils |
| Prius+ ZVW40 | 2011 bis 2021 | ja | ja | nein | teils | ja | ja | teils |
| Previa XR10 | 1990 bis 2000 | ja | nein | nein | nein |  | ja | nein |
| Previa XR30 | 2000 bis 2006 | ja | nein | nein | nein |  | ja | teils |
| Picnic XM10 | 1996 bis 2001 | ja | ja | nein | nein |  | ja | nein |
| Land Cruiser J70 | ab 1984 | ja | nein | nein | ja | ja | ja | nein |
| Land Cruiser J80 | 1990 bis 1997 | ja | teils | nein | ja |  | ja | nein |
| Land Cruiser J100 | 1998 bis 2007 | ja | teils | nein | ja |  | ja | teils |
| Land Cruiser J200 | 2007 bis 2021 | ja | teils | nein | ja | ja | ja | teils |
| Land Cruiser J300 | ab 2021 | ja | teils | nein | ja | ja | ja | teils |
| Land Cruiser Prado J90 | 1996 bis 2002 | ja | nein | nein | nein |  | ja | nein |
| Land Cruiser Prado J120 | 2002 bis 2009 | ja | nein | nein | nein | ja | ja | teils |
| Land Cruiser Prado J150 | 2009 bis 2023 | ja | nein | nein | nein | ja | ja | teils |
| Land Cruiser J250 | ab 2023 | ja | nein | nein | ja | ja | ja | teils |
| Hilux N80 | 1988 bis 1997 | ja | nein | nein | ja |  | ja | nein |
| Hilux N140 | 1997 bis 2005 | ja | nein | nein | ja |  | ja | nein |
| Hilux AN10 | 2004 bis 2015 | ja | ja | nein | ja | ja | ja | teils |
| Hilux AN120 | 2015 bis 2026 | ja | ja | nein | ja | ja | ja | teils |
| Hilux IX | ab 2026 | ja | nein | nein | ja | ja | ja | nein |
| Proace I | 2013 bis 2016 | ja | ja | nein | nein | ja | ja | nein |
| Proace II | ab 2016 | ja | ja | nein | nein | ja | ja | nein |
| Mirai JPD10 | 2014 bis 2020 | ja | ja |  | ja | ja | ja | teils |
| Mirai JPD20 | ab 2020 | ja | ja |  | ja | ja | ja | teils |
| bZ4X EA10 | ab 2022 | ja | ja |  | ja | ja | ja | teils |
| C-HR+ I | ab 2026 | nein | ja |  | nein | ja | ja | nein |
| bZ4X Touring I | ab 2026 | ja | ja |  | nein | ja | ja | nein |
| Tacoma N140 | 1995 bis 2004 | ja | nein | nein | ja |  | ja | nein |
| Tacoma N220 | 2004 bis 2015 | ja | nein | nein | ja | ja | ja | teils |
| Tacoma N300 | 2015 bis 2023 | ja | nein | nein | ja | ja | ja | teils |
| Tacoma N400 | ab 2023 | ja | nein | nein | ja | ja | ja | teils |
| Tundra XK30 | 1999 bis 2006 | ja | nein | nein | ja |  | ja | teils |
| Tundra XK50 | 2007 bis 2021 | ja | nein | nein | ja | ja | ja | teils |
| Tundra XK70 | ab 2021 | ja | nein | nein | ja | ja | ja | teils |
| Sienna XL10 | 1997 bis 2003 | ja | nein | nein | teils |  | ja | teils |
| Sienna XL20 | 2003 bis 2010 | ja | nein | nein | ja | ja | ja | teils |
| Sienna XL30 | 2010 bis 2020 | ja | nein | nein | ja | ja | ja | teils |
| Sienna XL40 | ab 2020 | ja | nein | nein | ja | ja | ja | teils |
| 4Runner N180 | 1995 bis 2002 | ja | nein | nein | ja |  | ja | teils |
| 4Runner N210 | 2002 bis 2009 | ja | nein | nein | ja | ja | ja | teils |
| 4Runner N280 | 2009 bis 2024 | ja | nein | nein | ja | ja | ja | teils |
| 4Runner N500 | ab 2024 | ja | nein | nein | ja | ja | ja | teils |
| Sequoia XK30 | 2000 bis 2007 | ja | nein | nein | ja |  | ja | teils |
| Sequoia XK60 | 2007 bis 2022 | ja | nein | nein | ja | ja | ja | teils |
| Sequoia XK80 | ab 2022 | ja | nein | nein | ja | ja | ja | teils |
| Highlander XU20 | 2000 bis 2007 | ja | nein | nein | teils |  | ja | teils |
| Highlander XU40 | 2007 bis 2013 | ja | ja | nein | ja | ja | ja | teils |
| Highlander XU50 | 2013 bis 2019 | ja | nein | nein | ja | ja | ja | teils |
| Highlander XU70 | ab 2019 | ja | ja | nein | ja | ja | ja | teils |
| FJ Cruiser XJ10 | 2006 bis 2014 | ja | ja | nein | ja | ja | ja | teils |
| Venza AV10 | 2008 bis 2015 | ja | nein | nein | teils | ja | ja | teils |
| Matrix E130 | 2002 bis 2008 | ja | nein | nein | teils | ja | ja | teils |
| Matrix E140 | 2008 bis 2013 | ja | nein | nein | ja | ja | ja | teils |
| Avalon XX20 | 1999 bis 2004 | ja | nein | nein | ja |  | ja | teils |
| Avalon XX30 | 2004 bis 2012 | ja | nein | nein | ja | ja | ja | teils |
| Avalon XX50 | 2018 bis 2022 | ja | nein | nein | ja | ja | ja | teils |
| Venza II | 2021 bis 2024 | ja | nein | nein | ja | ja | ja | nein |
| Corolla Cross I | ab 2022 | ja | ja | nein | ja | ja | ja | nein |
| Crown XVI | ab 2023 | ja | nein | nein | ja | ja | ja | nein |
| Crown Signia I | ab 2025 | ja | ja | nein | nein | ja | ja | nein |
| Grand Highlander I | ab 2024 | ja | ja | nein | ja | ja | ja | nein |
| Yaris iA I | 2017 bis 2018 | ja | nein | nein | ja | ja | ja | nein |
| Avensis Verso XM20 | 2001 bis 2009 | ja | nein | nein | nein | ja | ja | nein |
| T100 I | 1993 bis 1998 | ja | nein | nein | nein |  | ja | nein |
| Avalon XX10 | 1995 bis 1999 | ja | nein | nein | ja |  | ja | nein |
| Avalon XX40 | 2013 bis 2018 | ja | nein | nein | ja | ja | ja | nein |
| Camry Solara I | 1999 bis 2003 | ja | nein | nein | nein |  | ja | nein |
| Camry Solara II | 2004 bis 2008 | ja | nein | nein | nein | ja | ja | nein |
| Hiace H10 | 1967 bis 1977 |  | nein | nein |  |  |  |  |
| Hiace H20 | 1977 bis 1985 | nein | nein | nein |  |  |  |  |
| Hiace H50 | 1982 bis 2007 | nein | nein | nein | teils |  | ja | nein |
| Hiace H100 | 1989 bis 2004 | ja | nein | nein | teils |  | ja | nein |
| Hiace XH10 | 1995 bis 2012 | ja | nein | nein | teils | ja | ja | nein |
| Hiace H200 | ab 2004 | ja | nein | nein | ja | ja | ja | nein |
| Hiace H300 | ab 2019 | ja | nein | nein | ja | ja | ja | nein |
| Innova AN40 | 2004 bis 2016 | nein | nein | nein | nein | ja | ja | nein |
| Innova AN140 | ab 2015 | nein | nein | nein | nein | ja | ja | nein |
| Innova AG10 | ab 2022 | nein | nein | nein | nein | ja | ja | nein |
| Kijang F10 | 1976 bis 1981 | nein | nein | nein |  |  |  |  |
| Kijang F20 | 1981 bis 1986 | nein | nein | nein |  |  |  |  |
| Kijang F40 | 1986 bis 2005 | nein | nein | nein |  |  |  |  |
| Kijang F60 | 1996 bis 2007 | nein | nein | nein | nein |  | ja | nein |
| Avanza F600 | 2003 bis 2011 | nein | nein | nein | nein | ja | ja | nein |
| Avanza F650 | 2011 bis 2023 | nein | nein | nein | teils | ja | ja | nein |
| Avanza W100 | ab 2021 | nein | nein | nein | ja | ja | ja | nein |
| Rush J200 | 2006 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| Rush F800 | ab 2017 | nein | nein | nein | nein | ja | ja | nein |
| Cami J100 | 1999 bis 2006 | nein | nein | nein | nein |  | ja | nein |
| Calya B400 | ab 2016 | nein | nein | nein | nein | ja | ja | nein |
| Agya B100 | 2013 bis 2023 | nein | nein | nein | nein | ja | ja | nein |
| Agya A350 | ab 2023 | nein | nein | nein | nein | ja | ja | nein |
| Raize A200 | ab 2019 | nein | nein | nein | nein | ja | ja | nein |
| Roomy M900 | ab 2016 | nein | nein | nein | nein | ja | ja | nein |
| Passo AC10 | 2004 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| Passo AC30 | 2010 bis 2016 | nein | nein | nein | nein | ja | ja | nein |
| Passo M700 | 2016 bis 2023 | nein | nein | nein | nein | ja | ja | nein |
| Passo Sette M502 | 2008 bis 2012 | nein | nein | nein | nein | ja | ja | nein |
| Duet M100 | 1998 bis 2005 | nein | nein | nein | nein |  | ja | nein |
| Vios XP40 | 2002 bis 2014 | nein | nein | nein | teils | ja | ja | nein |
| Vios AC100 | ab 2022 | nein | nein | nein | teils | ja | ja | nein |
| Vios XP90 | 2005 bis 2016 | nein | nein | nein | teils | ja | ja | nein |
| Vios XP150 | ab 2013 | nein | nein | nein | teils | ja | ja | nein |
| Yaris XP150 | ab 2013 | ja | nein | nein | ja | ja | ja | nein |
| Yaris Cross AC200 | ab 2023 | nein | nein | nein | ja | ja | ja | nein |
| Platz XP10 | 1999 bis 2012 | nein | nein | nein | nein | ja | ja | nein |
| Etios AK10 | 2010 bis 2023 | nein | nein | nein | nein | ja | ja | nein |
| Hilux Champ AN110 | ab 2023 | nein | nein | nein | nein | ja | ja | nein |
| Hilux N10 | 1968 bis 1972 |  | nein | nein |  |  |  |  |
| Hilux N20 | 1972 bis 1978 |  | nein | nein |  |  |  |  |
| Hilux N30 | 1978 bis 1988 | ja | nein | nein |  |  |  |  |
| Hilux N50 | 1983 bis 1998 | ja | nein | nein |  |  |  |  |
| Corolla E10 | 1966 bis 1970 |  | nein | nein |  |  |  |  |
| Corolla E20 | 1970 bis 1978 |  | nein | nein |  |  |  |  |
| Corolla E30 | 1974 bis 1981 | nein | nein | nein |  |  |  |  |
| Corolla E160 | 2012 bis 2025 | nein | nein | nein | ja | ja | ja | nein |
| Corolla Rumion E150 | 2007 bis 2015 | nein | nein | nein | nein | ja | ja | nein |
| Corolla Spacio E110 | 1997 bis 2001 | nein | nein | nein | nein |  | ja | nein |
| Corolla Spacio E120 | 2001 bis 2007 | nein | nein | nein | nein |  | ja | nein |
| Sprinter Carib AL25 | 1982 bis 1987 | nein | nein | nein |  |  |  |  |
| Sprinter Carib AE95 | 1987 bis 1995 | nein | nein | nein |  |  |  |  |
| Sprinter Carib E110 | 1995 bis 2002 | nein | nein | nein |  |  |  |  |
| Sprinter Marino E100 | 1992 bis 1998 | nein | nein | nein |  |  |  |  |
| Tercel L10 | 1978 bis 1982 | nein | nein | nein |  |  |  |  |
| Tercel L20 | 1982 bis 1988 | nein | nein | nein |  |  |  |  |
| Tercel L30 | 1986 bis 1990 | nein | nein | nein |  |  |  |  |
| Tercel L40 | 1990 bis 1994 | nein | nein | nein |  |  |  |  |
| Tercel L50 | 1994 bis 2003 | nein | nein | nein | nein |  | ja | nein |
| Paseo L40 | 1991 bis 1995 | nein | nein | nein |  |  |  |  |
| Paseo L50 | 1995 bis 1999 | nein | teils | nein | nein |  | ja | nein |
| Ist XP60 | 2002 bis 2007 | nein | nein | nein | nein |  | ja | nein |
| Ist XP110 | 2007 bis 2016 | nein | nein | nein | nein | ja | ja | nein |
| bB XP30 | 2000 bis 2005 | nein | nein | nein | nein |  | ja | nein |
| bB QNC20 | 2005 bis 2016 | nein | nein | nein | nein | ja | ja | nein |
| WiLL Vi NCP19 | 2000 bis 2001 | nein | nein | nein | nein |  | ja | nein |
| WiLL VS E12 | 2001 bis 2004 | nein | nein | nein | nein |  | ja | nein |
| WiLL Cypha NCP7 | 2002 bis 2005 | nein | nein | nein | nein |  | ja | nein |
| Raum XZ10 | 1997 bis 2003 | nein | nein | nein | nein |  | ja | nein |
| Raum XZ20 | 2003 bis 2011 | nein | nein | nein | nein | ja | ja | nein |
| Porte AP10 | 2004 bis 2012 | nein | nein | nein | nein | ja | ja | nein |
| Porte XP140 | 2012 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| Ractis XP100 | 2005 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| Ractis XP120 | 2010 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| Probox XP50 | 2002 bis 2014 | nein | nein | nein | nein | ja | ja | nein |
| Probox XP160 | ab 2014 | nein | nein | nein | nein | ja | ja | nein |
| Sienta XP80 | 2003 bis 2015 | nein | nein | nein | nein | ja | ja | nein |
| Sienta XP170 | 2015 bis 2025 | nein | nein | nein | nein | ja | ja | nein |
| Sienta XP210 | ab 2022 | nein | nein | nein | nein | ja | ja | nein |
| Isis ZGM10 | 2004 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| Wish AE10 | 2003 bis 2009 | nein | nein | nein | nein | ja | ja | nein |
| Wish AE20 | 2009 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| Gaia XM10 | 1998 bis 2004 | nein | nein | nein | nein |  | ja | nein |
| Nadia XN10 | 1998 bis 2003 | nein | nein | nein | nein |  | ja | nein |
| Opa XT10 | 2000 bis 2005 | nein | nein | nein | nein |  | ja | nein |
| Caldina T190 | 1992 bis 2002 | nein | nein | nein |  |  |  |  |
| Caldina T210 | 1997 bis 2002 | nein | nein | nein | nein |  | ja | nein |
| Caldina T240 | 2002 bis 2007 | nein | nein | nein | nein |  | ja | nein |
| Premio T240 | 2001 bis 2007 | nein | nein | nein | ja |  | ja | nein |
| Premio T260 | 2007 bis 2021 | nein | nein | nein | ja | ja | ja | nein |
| Corona T10 | 1957 bis 1960 |  | nein | nein |  |  |  |  |
| Corona T20 | 1960 bis 1964 |  | nein | nein |  |  |  |  |
| Corona T40 | 1964 bis 1970 |  | nein | nein |  |  |  |  |
| Corona T80 | 1970 bis 1973 |  | nein | nein |  |  |  |  |
| Corona T100 | 1973 bis 1979 |  | nein | nein |  |  |  |  |
| Corona T130 | 1978 bis 1983 | nein | nein | nein |  |  |  |  |
| Corona T140 | 1982 bis 1998 | nein | nein | nein |  |  |  |  |
| Corona T150 | 1983 bis 1987 | nein | nein | nein |  |  |  |  |
| Corona T170 | 1987 bis 1995 | nein | nein | nein |  |  |  |  |
| Corona T190 | 1992 bis 1997 | nein | nein | nein |  |  |  |  |
| Corona T210 | 1996 bis 2001 | nein | nein | nein | nein |  | ja | nein |
| Corona EXiV T180 | 1989 bis 1993 | nein | nein | nein |  |  |  |  |
| Corona EXiV T200 | 1993 bis 1998 | nein | nein | nein |  |  |  |  |
| Carina A10 | 1970 bis 1977 |  | nein | nein |  |  |  |  |
| Carina A40 | 1977 bis 1981 | nein | nein | nein |  |  |  |  |
| Carina A60 | 1981 bis 1988 | nein | nein | nein |  |  |  |  |
| Carina T150 | 1984 bis 1988 | nein | nein | nein |  |  |  |  |
| Carina T170 | 1988 bis 1992 | nein | nein | nein |  |  |  |  |
| Carina T210 | 1996 bis 2001 | nein | nein | nein | nein |  | ja | nein |
| Carina II T150 | 1984 bis 1988 | nein | nein | nein |  |  |  |  |
| Carina II T170 | 1988 bis 1992 | nein | nein | nein |  |  |  |  |
| Carina ED T160 | 1985 bis 1989 | nein | nein | nein |  |  |  |  |
| Carina ED T180 | 1989 bis 1993 | nein | nein | nein |  |  |  |  |
| Carina ED T200 | 1993 bis 1998 | nein | nein | nein |  |  |  |  |
| Curren T200 | 1994 bis 1998 | nein | nein | nein |  |  |  |  |
| Camry A40 | 1979 bis 1982 | nein | nein | nein |  |  |  |  |
| Camry V10 | 1982 bis 1986 | nein | nein | nein |  |  |  |  |
| Camry V20 | 1986 bis 1992 | nein | nein | nein |  |  |  |  |
| Camry V30 | 1990 bis 1994 | nein | nein | nein |  |  |  |  |
| Camry V40 | 1994 bis 1998 | nein | nein | nein |  |  |  |  |
| Vista V50 | 1998 bis 2003 | nein | nein | nein | nein |  | ja | nein |
| Aurion XV50 | 2012 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| Aurion XV40 | 2006 bis 2012 | ja | nein | nein | nein | ja | ja | nein |
| Crown S10 | 1955 bis 1962 |  | nein | nein |  |  |  |  |
| Crown S40 | 1962 bis 1967 |  | nein | nein |  |  |  |  |
| Crown S50 | 1967 bis 1971 |  | nein | nein |  |  |  |  |
| Crown S60 | 1971 bis 1974 |  | nein | nein |  |  |  |  |
| Crown S80 | 1974 bis 1979 |  | nein | nein |  |  |  |  |
| Crown S110 | 1979 bis 1983 | nein | nein | nein |  |  |  |  |
| Crown S120 | 1983 bis 1987 | nein | nein | nein |  |  |  |  |
| Crown S130 | 1987 bis 2000 | nein | nein | nein |  |  |  |  |
| Crown S140 | 1991 bis 1995 | nein | nein | nein |  |  |  |  |
| Crown S150 | 1995 bis 2001 | nein | nein | nein |  |  |  |  |
| Crown S170 | 1999 bis 2007 | nein | nein | nein | teils |  | ja | nein |
| Crown S180 | 2003 bis 2009 | nein | nein | nein | teils | ja | ja | nein |
| Crown S200 | 2008 bis 2015 | nein | nein | nein | ja | ja | ja | nein |
| Crown S210 | 2012 bis 2020 | nein | nein | nein | ja | ja | ja | nein |
| Crown S220 | 2018 bis 2022 | nein | nein | nein | ja | ja | ja | nein |
| Crown Sport S236 | ab 2023 | nein | nein | nein | nein | ja | ja | nein |
| Crown Sedan S230 | ab 2023 | nein | nein | nein | nein | ja | ja | nein |
| Crown Majesta S140 | 1991 bis 1995 | nein | nein | nein |  |  |  |  |
| Crown Majesta S150 | 1995 bis 1999 | nein | nein | nein |  |  |  |  |
| Crown Majesta S170 | 1999 bis 2004 | nein | nein | nein | nein |  | ja | nein |
| Crown Majesta S180 | 2004 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| Crown Majesta S200 | 2009 bis 2015 | nein | nein | nein | nein | ja | ja | nein |
| Crown Majesta S210 | 2013 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| Comfort XS10 | 1995 bis 2018 | nein | nein | nein |  |  |  |  |
| JPN Taxi NTP10 | ab 2017 | nein | nein | nein | nein | ja | ja | nein |
| Century G20 | 1967 bis 1997 | nein | nein | nein |  |  |  |  |
| Century G50 | 1997 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| Century G60 | ab 2018 | nein | nein | nein | nein | ja | ja | nein |
| Century SUV G70 | ab 2023 | nein | nein | nein | nein | ja | ja | nein |
| Mark II T60 | 1968 bis 1974 |  | nein | nein |  |  |  |  |
| Mark II X10 | 1972 bis 1976 |  | nein | nein |  |  |  |  |
| Mark II X30 | 1976 bis 1980 |  | nein | nein |  |  |  |  |
| Mark II X60 | 1980 bis 1984 | nein | nein | nein |  |  |  |  |
| Mark II X70 | 1984 bis 1997 | nein | nein | nein |  |  |  |  |
| Mark II X80 | 1988 bis 1995 | nein | nein | nein |  |  |  |  |
| Mark II X90 | 1992 bis 1996 | nein | nein | nein |  |  |  |  |
| Mark II X100 | 1996 bis 2000 | nein | nein | nein | nein |  | ja | nein |
| Mark II X110 | 2000 bis 2007 | nein | nein | nein | nein |  | ja | nein |
| Mark X X120 | 2004 bis 2010 | nein | nein | nein | nein | ja | ja | nein |
| Mark X X130 | 2009 bis 2019 | nein | nein | nein | nein | ja | ja | nein |
| Mark X ZiO NA10 | 2007 bis 2013 | nein | nein | nein | nein | ja | ja | nein |
| Progrès XG10 | 1998 bis 2007 | nein | nein | nein | nein |  | ja | nein |
| Brevis XG10 | 2001 bis 2007 | nein | nein | nein | nein |  | ja | nein |
| Altezza XE10 | 1998 bis 2005 | nein | nein | nein | nein |  | ja | nein |
| Aristo S140 | 1991 bis 1997 | nein | nein | nein |  |  |  |  |
| Aristo S160 | 1997 bis 2005 | nein | nein | nein | nein |  | ja | nein |
| Celsior XF10 | 1989 bis 1994 | nein | nein | nein |  |  |  |  |
| Celsior XF20 | 1994 bis 2000 | nein | nein | nein |  |  |  |  |
| Celsior XF30 | 2000 bis 2006 | nein | nein | nein | nein |  | ja | nein |
| Harrier XU10 | 1997 bis 2003 | nein | nein | nein | nein |  | ja | nein |
| Harrier XU30 | 2003 bis 2013 | nein | nein | nein | nein | ja | ja | nein |
| Harrier XU60 | 2013 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| Harrier XU80 | ab 2020 | nein | nein | nein | nein | ja | ja | nein |
| Voltz E130 | 2002 bis 2004 | nein | nein | nein | nein |  | ja | nein |
| Cavalier III | 1995 bis 2000 | nein | nein | nein |  |  |  |  |
| Soarer Z10 | 1981 bis 1985 | nein | nein | nein |  |  |  |  |
| Soarer Z20 | 1986 bis 1991 | nein | nein | nein |  |  |  |  |
| Soarer Z30 | 1991 bis 2001 | nein | nein | nein |  |  |  |  |
| Soarer Z40 | 2001 bis 2005 | nein | nein | nein | nein |  | ja | nein |
| Alphard AH10 | 2002 bis 2008 | nein | nein | nein | nein | ja | ja | nein |
| Alphard AH20 | 2008 bis 2015 | nein | nein | nein | nein | ja | ja | nein |
| Alphard AH30 | 2015 bis 2023 | nein | nein | nein | nein | ja | ja | nein |
| Alphard AH40 | ab 2023 | nein | nein | nein | nein | ja | ja | nein |
| Noah R60 | 2001 bis 2007 | nein | nein | nein | nein |  | ja | nein |
| Noah R70 | 2007 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| Noah R80 | 2014 bis 2021 | nein | nein | nein | nein | ja | ja | nein |
| Noah R90 | ab 2022 | nein | nein | nein | nein | ja | ja | nein |
| LiteAce M10 | 1970 bis 1979 |  | nein | nein |  |  |  |  |
| LiteAce M20 | 1979 bis 1986 | nein | nein | nein |  |  |  |  |
| LiteAce M30 | 1985 bis 2007 | nein | nein | nein |  |  |  |  |
| LiteAce R10 | 1976 bis 1982 | nein | nein | nein |  |  |  |  |
| LiteAce R20 | 1982 bis 1996 | nein | nein | nein |  |  |  |  |
| LiteAce R40 | 1996 bis 2007 | nein | nein | nein | nein |  | ja | nein |
| LiteAce S400 | ab 2008 | nein | nein | nein | nein | ja | ja | nein |
| Coaster U10 | 1969 bis 1982 | nein | nein | nein |  |  |  |  |
| Coaster B20 | 1982 bis 1993 | nein | nein | nein |  |  |  |  |
| Coaster B40 | 1993 bis 2016 | nein | nein | nein |  |  |  |  |
| Coaster B60 | ab 2016 | nein | nein | nein | nein | ja | ja | nein |
| Publica P10 | 1961 bis 1966 |  | nein | nein |  |  |  |  |
| Publica P20 | 1966 bis 1971 |  | nein | nein |  |  |  |  |
| Publica P30 | 1969 bis 1988 | nein | nein | nein |  |  |  |  |
| Sports 800 UP15 | 1965 bis 1969 |  | nein | nein |  |  |  |  |
| 2000GT F10 | 1967 bis 1970 |  | nein | nein |  |  |  |  |
| Starlet P40 | 1973 bis 1978 |  | nein | nein |  |  |  |  |
| Starlet P60 | 1978 bis 1984 | nein | nein | nein |  |  |  |  |
| Starlet P70 | 1984 bis 1989 | nein | nein | nein |  |  |  |  |
| Celica A20 | 1970 bis 1977 |  | nein | nein |  |  |  |  |
| Celica A40 | 1977 bis 1981 | nein | nein | nein |  |  |  |  |
| Celica A60 | 1981 bis 1985 | nein | nein | nein |  |  |  |  |
| Supra A40 | 1978 bis 1981 | nein | nein | nein |  |  |  |  |
| Supra A60 | 1981 bis 1985 | nein | nein | nein |  |  |  |  |
| Sera EXY10 | 1990 bis 1995 | nein | nein | nein |  |  |  |  |
| Mega Cruiser BXD20 | 1995 bis 2001 | nein | nein | nein |  |  |  |  |
| Blizzard LD10 | 1980 bis 1984 | nein | nein | nein |  |  |  |  |
| Blizzard LD20 | 1984 bis 1990 | nein | nein | nein |  |  |  |  |
| Land Cruiser J20 | 1955 bis 1968 |  | nein | nein |  |  |  |  |
| Land Cruiser J40 | 1960 bis 2001 | nein | nein | nein |  |  |  |  |
| Land Cruiser J50 | 1967 bis 1980 |  | nein | nein |  |  |  |  |
| Land Cruiser J60 | 1980 bis 1992 | nein | nein | nein |  |  |  |  |
| Land Cruiser FJ J240 | ab 2026 | nein | nein | nein | nein | ja | ja | nein |
| Stout K40 | 1960 bis 1978 |  | nein | nein |  |  |  |  |
| Stout K110 | 1978 bis 2000 | nein | nein | nein |  |  |  |  |
| Sai AZK10 | 2009 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| C+pod RMV12 | 2021 bis 2024 | nein | nein |  | nein | ja | ja | nein |
| bZ3 EA10 | ab 2023 | nein | nein |  | nein | ja | ja | nein |
| bZ3X EG10 | ab 2025 | nein | nein |  | nein | ja | ja | nein |
| bZ5 EA11 | ab 2025 | nein | nein |  | nein | ja | ja | nein |
| bZ7 EP10 | ab 2026 | nein | nein |  | nein | ja | ja | nein |
| Glanza WB1 | 2019 bis 2022 | nein | nein | nein | nein | ja | ja | nein |
| Glanza WB2 | ab 2022 | nein | nein | nein | nein | ja | ja | nein |
| Rumion NC | ab 2021 | nein | nein | nein | nein | ja | ja | nein |
| Urban Cruiser YF | 2020 bis 2022 | nein | nein | nein | nein | ja | ja | nein |
| Urban Cruiser Hyryder YM | ab 2022 | nein | nein | nein | nein | ja | ja | nein |
| Urban Cruiser Taisor WDB3S | ab 2024 | nein | nein | nein | nein | ja | ja | nein |
| Belta AVB | 2021 bis 2025 | nein | nein | nein | nein | ja | ja | nein |
| Yaris Verso XP20 | 1999 bis 2005 | nein | nein | nein | nein |  | ja | nein |
| 4Runner N60 | 1983 bis 1989 | nein | nein | nein |  |  |  |  |
| 4Runner N120 | 1989 bis 1995 | nein | nein | nein |  |  |  |  |
| Deliboy XC10 | 1989 bis 1995 | nein | nein | nein |  |  |  |  |
| Fortuner AN50 | 2004 bis 2015 | nein | nein | nein | teils | ja | ja | nein |
| Fortuner AN150 | ab 2015 | ja | nein | nein | ja | ja | ja | nein |
| Aqua NHP10 | 2011 bis 2021 | ja | nein | nein | ja | ja | ja | nein |
| Aqua XP210 | ab 2021 | nein | nein | nein | ja | ja | ja | nein |
| Previa XR50 | 2006 bis 2019 | ja | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Trabant (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 601 P601 | 1964 bis 1990 | nein | ja | nein |  |  |  |  |
| 1.1 P1.1 | 1989 bis 1991 | nein | teils | nein |  |  |  |  |

</details>

<details><summary>Tramontana (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Tramontana I | ab 2007 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Trekka (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Trekka I | 1966 bis 1972 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Triumph (27)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Super 7 I | 1930 bis 1934 |  | nein | nein |  |  |  |  |
| Super 9 I | 1931 bis 1933 |  | nein | nein |  |  |  |  |
| Gloria I | 1933 bis 1938 |  | nein | nein |  |  |  |  |
| Dolomite I | 1934 bis 1940 |  | nein | nein |  |  |  |  |
| Renown I | 1946 bis 1954 |  | nein | nein |  |  |  |  |
| Roadster I | 1946 bis 1949 |  | nein | nein |  |  |  |  |
| Mayflower I | 1949 bis 1953 |  | nein | nein |  |  |  |  |
| TR2 I | 1953 bis 1955 |  | nein | nein |  |  |  |  |
| TR3 I | 1955 bis 1962 |  | nein | nein |  |  |  |  |
| Italia I | 1959 bis 1962 |  | nein | nein |  |  |  |  |
| TR4 I | 1961 bis 1965 |  | nein | nein |  |  |  |  |
| TR4A I | 1965 bis 1967 |  | nein | nein |  |  |  |  |
| TR5 I | 1967 bis 1968 |  | nein | nein |  |  |  |  |
| TR6 I | 1968 bis 1976 |  | nein | nein |  |  |  |  |
| TR7 I | 1974 bis 1981 | nein | nein | nein |  |  |  |  |
| TR8 I | 1978 bis 1981 | nein | nein | nein |  |  |  |  |
| Herald I | 1959 bis 1971 |  | nein | nein |  |  |  |  |
| Vitesse I | 1962 bis 1971 |  | nein | nein |  |  |  |  |
| Spitfire I | 1962 bis 1980 |  | nein | nein |  |  |  |  |
| GT6 I | 1966 bis 1973 |  | nein | nein |  |  |  |  |
| 2000 I | 1963 bis 1977 |  | nein | nein |  |  |  |  |
| 1300 I | 1965 bis 1970 |  | nein | nein |  |  |  |  |
| 1500 I | 1970 bis 1976 |  | nein | nein |  |  |  |  |
| Toledo I | 1970 bis 1976 |  | nein | nein |  |  |  |  |
| Dolomite II | 1972 bis 1980 |  | nein | nein |  |  |  |  |
| Stag I | 1970 bis 1977 |  | nein | nein |  |  |  |  |
| Acclaim I | 1981 bis 1984 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Troller (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Pantanal I | 2006 bis 2008 | nein | nein | nein | nein | nein | nein | nein |
| RF Sport I | 1996 bis 2001 | nein | nein | nein |  |  |  |  |
| T4 I | 2001 bis 2014 | nein | nein | nein | nein | nein | nein | nein |
| T4 II | 2014 bis 2021 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Tucker (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 48 I | 1947 bis 1948 |  | nein | nein |  |  |  |  |

</details>

<details><summary>TVR (19)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Grantura I | 1958 bis 1967 |  | nein | nein |  |  |  |  |
| Vixen I | 1967 bis 1973 |  | nein | nein |  |  |  |  |
| Tuscan I | 1967 bis 1971 |  | nein | nein |  |  |  |  |
| M Series I | 1972 bis 1979 |  | nein | nein |  |  |  |  |
| Tasmin I | 1980 bis 1987 | nein | nein | nein |  |  |  |  |
| 350i I | 1983 bis 1989 | nein | nein | nein |  |  |  |  |
| 390SE I | 1984 bis 1989 | nein | nein | nein |  |  |  |  |
| 420 SEAC I | 1986 bis 1988 | nein | nein | nein |  |  |  |  |
| S I | 1987 bis 1994 | nein | nein | nein |  |  |  |  |
| 400SE I | 1988 bis 1991 | nein | nein | nein |  |  |  |  |
| 450 SEAC I | 1988 bis 1989 | nein | nein | nein |  |  |  |  |
| Griffith I | 1991 bis 2002 | ja | nein | nein |  |  |  |  |
| Chimaera I | 1992 bis 2003 | ja | nein | nein |  |  |  |  |
| Cerbera I | 1996 bis 2006 | ja | nein | nein |  |  |  |  |
| Tuscan II | 1999 bis 2006 | ja | nein | nein |  |  |  |  |
| Typhon I | 2000 bis 2006 | nein | nein | nein |  |  |  |  |
| Tamora I | 2002 bis 2006 | nein | nein | nein |  |  |  |  |
| T350 I | 2002 bis 2006 | ja | nein | nein |  |  |  |  |
| Sagaris I | 2005 bis 2006 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Twike (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Twike III I | ab 1995 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>UMM (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Alter I and II | 1985 bis 1996 | nein | nein | nein |  |  |  |  |
| Alter 2000 I | 2000 bis 2004 | nein | nein | nein | nein |  | nein | nein |
| Cournil I | 1977 bis 1985 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Unilli (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| AX-50 I | 2002 bis 2015 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>VAM (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| American I | 1975 bis 1983 | nein | nein | nein |  |  |  |  |
| Classic I | 1972 bis 1976 |  | nein | nein |  |  |  |  |
| Lerma I | 1981 bis 1983 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Vanderhall (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Carmel I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| Laguna I | ab 2016 | nein | nein | nein | nein | nein | nein | nein |
| Venice I | ab 2017 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Vauxhall (35)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Cadet VY | 1930 bis 1933 |  | nein | nein |  |  |  |  |
| Eighty T | 1930 bis 1933 |  | nein | nein |  |  |  |  |
| Light Six AS | 1933 bis 1935 |  | nein | nein |  |  |  |  |
| Light Six D | 1935 bis 1938 |  | nein | nein |  |  |  |  |
| Big Six BX | 1934 bis 1936 |  | nein | nein |  |  |  |  |
| 25 G | 1937 bis 1940 |  | nein | nein |  |  |  |  |
| 10-4 H | 1937 bis 1947 |  | nein | nein |  |  |  |  |
| 12-4 I | 1939 bis 1946 |  | nein | nein |  |  |  |  |
| 14-6 J | 1939 bis 1948 |  | nein | nein |  |  |  |  |
| Wyvern LIX | 1948 bis 1951 |  | nein | nein |  |  |  |  |
| Wyvern E | 1951 bis 1957 |  | nein | nein |  |  |  |  |
| Velox L | 1948 bis 1951 |  | nein | nein |  |  |  |  |
| Velox E | 1951 bis 1957 |  | nein | nein |  |  |  |  |
| Velox PA | 1957 bis 1962 |  | nein | nein |  |  |  |  |
| Velox PB | 1962 bis 1965 |  | nein | nein |  |  |  |  |
| Cresta E | 1954 bis 1957 |  | nein | nein |  |  |  |  |
| Cresta PA | 1957 bis 1962 |  | nein | nein |  |  |  |  |
| Cresta PB | 1962 bis 1965 |  | nein | nein |  |  |  |  |
| Cresta PC | 1965 bis 1972 |  | nein | nein |  |  |  |  |
| Viscount PC | 1966 bis 1972 |  | nein | nein |  |  |  |  |
| Victor F | 1957 bis 1961 |  | nein | nein |  |  |  |  |
| Victor FB | 1961 bis 1964 |  | nein | nein |  |  |  |  |
| Victor FC | 1963 bis 1967 |  | nein | nein |  |  |  |  |
| Victor FD | 1967 bis 1972 |  | nein | nein |  |  |  |  |
| Victor FE | 1972 bis 1978 |  | nein | nein |  |  |  |  |
| Ventora FD | 1968 bis 1972 |  | nein | nein |  |  |  |  |
| Ventora FE | 1972 bis 1976 |  | nein | nein |  |  |  |  |
| Viva HA | 1963 bis 1966 |  | nein | nein |  |  |  |  |
| Viva HB | 1966 bis 1970 |  | nein | nein |  |  |  |  |
| Viva HC | 1970 bis 1979 |  | nein | nein |  |  |  |  |
| Firenza HC | 1970 bis 1975 |  | nein | nein |  |  |  |  |
| Magnum HC | 1973 bis 1978 |  | nein | nein |  |  |  |  |
| Chevette I | 1975 bis 1984 | nein | nein | nein |  |  |  |  |
| Monaro I | 2004 bis 2006 | nein | nein | nein | nein |  | nein | nein |
| VXR8 I | 2007 bis 2017 | nein | nein | nein | nein | ja | nein | nein |

</details>

<details><summary>Vector (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| M12 I | 1995 bis 1999 | nein | nein | nein | nein |  | nein | nein |
| W8 I | 1989 bis 1993 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Vemag (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Belcar I | 1958 bis 1967 |  | nein | nein |  |  |  |  |
| Candango I | 1958 bis 1963 |  | nein | nein |  |  |  |  |
| Vemaguet I | 1958 bis 1967 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Vencer (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Sarthe I | 2015 bis 2015 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Venturi (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 400 GT I | 1994 bis 1997 | nein | nein | nein |  |  |  |  |
| Atlantique I | 1991 bis 2000 | nein | nein | nein |  |  |  |  |
| Fétish I | 2004 bis 2015 | nein | nein |  | nein | nein | nein | nein |
| MVS Coupé I | 1987 bis 1996 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Venucia (13)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| D50 I | 2012 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| D60 I | ab 2017 | nein | nein | nein | nein | nein | nein | nein |
| M50V I | 2016 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| R30 I | 2014 bis 2017 | nein | nein | nein | nein | nein | nein | nein |
| R50 I | 2012 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| T60 I | ab 2018 | nein | nein | nein | nein | nein | nein | nein |
| T70 I | 2014 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| T90 I | 2016 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| V-Online I | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| VX6 I | ab 2023 | nein | nein |  | nein | nein | nein | nein |
| Xing I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| e30 I | 2014 bis 2017 | nein | nein |  | nein | nein | nein | nein |
| e30 II | 2019 bis 2023 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Vespa (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 400 I | 1957 bis 1961 |  | nein | nein |  |  |  |  |

</details>

<details><summary>VinFast (13)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Fadil I | 2019 bis 2022 | nein | nein | nein | nein | nein | nein | teils |
| Lux A2.0 I | 2019 bis 2022 | nein | teils | nein | nein | nein | nein | teils |
| Lux SA2.0 I | 2019 bis 2022 | nein | teils | nein | nein | nein | nein | teils |
| VF e34 I | 2021 bis 2023 | nein | nein |  | nein | nein | nein | teils |
| VF 8 I | ab 2022 | nein | ja |  | nein | nein | nein | teils |
| VF 9 I | ab 2023 | nein | nein |  | nein | nein | nein | teils |
| VF 6 I | ab 2023 | nein | ja |  | nein | nein | nein | teils |
| VF 3 I | ab 2024 | nein | nein |  | nein | nein | nein | teils |
| VF 7 I | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| EC Van I | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| VF 2 I | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| VF 5 I | ab 2023 | nein | nein |  | nein | nein | nein | nein |
| VF MPV 7 I | ab 2025 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Volga (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| GAZ-21 I | 1956 bis 1970 |  | nein | nein |  |  |  |  |
| GAZ-24 I | 1970 bis 1992 | nein | nein | nein |  |  |  |  |
| GAZ-3102 I | 1982 bis 2009 | nein | nein | nein | nein | nein | nein | nein |
| GAZ-3110 I | 1997 bis 2009 | nein | nein | nein | nein | nein | nein | nein |
| Siber I | 2008 bis 2010 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Volkswagen (204)</summary>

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
| Beetle II | 2011 bis 2019 | ja | ja | nein | ja | ja | ja | teils |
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
| Amarok II | ab 2022 | ja | ja | nein | ja | ja | ja | teils |
| ID. Polo I | ab 2026 | ja | ja |  | nein | ja | ja | nein |
| ID. Cross I | ab 2026 | ja | ja |  | nein | ja | ja | nein |
| Virtus I | ab 2018 | nein | nein | nein | ja | ja | ja | nein |
| 1500 I | 1982 bis 1991 | nein | nein | nein |  |  |  |  |
| Apollo I | 1989 bis 1992 | nein | nein | nein |  |  |  |  |
| Brasília I | 1973 bis 1982 | nein | nein | nein |  |  |  |  |
| Carat I | 1987 bis 1991 | nein | nein | nein |  |  |  |  |
| Citi Golf I | 1984 bis 2009 | nein | nein | nein |  |  |  |  |
| Corsar I | 1984 bis 1988 | nein | nein | nein |  |  |  |  |
| Gacel I | 1983 bis 1993 | nein | nein | nein |  |  |  |  |
| Gol G1 | 1980 bis 1996 | nein | nein | nein |  |  |  |  |
| Gol G2 to G4 | 1994 bis 2015 | nein | nein | nein | nein | ja | ja | nein |
| Gol G5 to G8 | 2008 bis 2023 | nein | nein | nein | nein | ja | ja | nein |
| Logus I | 1993 bis 1997 | nein | nein | nein |  |  |  |  |
| Parati I | 1982 bis 2012 | nein | nein | nein | nein | ja | ja | nein |
| Pointer I | 1993 bis 1996 | nein | nein | nein |  |  |  |  |
| Polo Vivo II | ab 2018 | nein | nein | nein | nein | ja | ja | nein |
| SP2 I | 1972 bis 1975 |  | nein | nein |  |  |  |  |
| Santana Quantum I | 1985 bis 2003 | nein | nein | nein |  |  |  |  |
| Saveiro G1 to G4 | 1982 bis 2009 | nein | nein | nein |  |  |  |  |
| Saveiro G5 and later | ab 2009 | nein | nein | nein | nein | ja | ja | nein |
| Senda I | 1991 bis 1997 | nein | nein | nein |  |  |  |  |
| SpaceFox I | 2006 bis 2019 | nein | nein | nein | nein | ja | ja | nein |
| Tera I | ab 2025 | nein | nein | nein | nein | ja | ja | nein |
| Voyage I | 1981 bis 1996 | nein | nein | nein |  |  |  |  |
| Voyage II | 2008 bis 2023 | nein | nein | nein | nein | ja | ja | nein |
| 1600 (Brazil) I | 1968 bis 1975 |  | nein | nein |  |  |  |  |
| Fox (Brazil) I | 2003 bis 2021 | nein | nein | nein | nein | ja | ja | nein |
| Kombi (Brazil) T1 and T2 | 1950 bis 2013 | nein | nein | nein | nein | ja | ja | nein |
| Santana (Brazil) I | 1984 bis 2006 | nein | nein | nein |  |  |  |  |
| Kübelwagen Typ 82 | 1940 bis 1945 |  | nein | nein |  |  |  |  |
| Schwimmwagen Typ 166 | 1942 bis 1944 |  | nein | nein |  |  |  |  |
| Kommandeurswagen Typ 87 | 1941 bis 1946 |  | nein | nein |  |  |  |  |
| Hebmüller Cabriolet Typ 14A | 1949 bis 1953 |  | nein | nein |  |  |  |  |
| Transporter T1 | 1950 bis 1967 |  | nein | nein |  |  |  |  |
| Transporter T2 | 1967 bis 1979 |  | nein | nein |  |  |  |  |
| Karmann Ghia Typ 14 | 1955 bis 1974 |  | nein | nein |  |  |  |  |
| Karmann Ghia Typ 34 I | 1961 bis 1969 |  | nein | nein |  |  |  |  |
| Karmann Ghia TC Typ 145 | 1972 bis 1975 |  | nein | nein |  |  |  |  |
| 1500/1600 Typ 3 | 1961 bis 1973 |  | nein | nein |  |  |  |  |
| 411/412 Typ 4 | 1968 bis 1974 |  | nein | nein |  |  |  |  |
| K70 I | 1970 bis 1975 |  | nein | nein |  |  |  |  |
| 181 Typ 181 | 1968 bis 1983 | nein | nein | nein |  |  |  |  |
| Fridolin Typ 147 | 1964 bis 1974 |  | nein | nein |  |  |  |  |
| Hormiga EA489 | 1976 bis 1979 |  | nein | nein |  |  |  |  |
| Country Buggy I | 1967 bis 1980 |  | nein | nein |  |  |  |  |
| Iltis Typ 183 | 1978 bis 1988 | nein | nein | nein |  |  |  |  |
| Passat B1 | 1973 bis 1981 | nein | nein | nein |  |  |  |  |
| Derby I | 1977 bis 1984 | nein | nein | nein |  |  |  |  |
| Taro I | 1989 bis 1997 | nein | nein | nein |  |  |  |  |
| Golf Variant IV | 1999 bis 2006 | nein | nein | nein | nein |  | ja | nein |
| Golf Variant V | 2007 bis 2009 | nein | nein | nein | nein | ja | ja | nein |
| Golf Variant VII | 2013 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| Golf Variant VIII | ab 2020 | nein | nein | nein | nein | ja | ja | nein |
| XL1 I | 2013 bis 2016 | nein | nein | nein | nein | ja | ja | nein |
| Fox (North America) I | 1987 bis 1993 | nein | nein | nein |  |  |  |  |
| Polo Playa I | 1996 bis 2002 | nein | nein | nein |  |  |  |  |
| Santana 2000 I | 1995 bis 2004 | nein | nein | nein |  |  |  |  |
| ID. Tiguan I | ab 2026 | nein | nein |  | nein | ja | ja | nein |
| Transporter (South Africa) T3 | 1992 bis 2002 | nein | nein | nein |  |  |  |  |
| Bora (Mexico) IV | 2005 bis 2015 | nein | nein | nein | nein | ja | ja | nein |
| Golf (Brazil) IV | 1999 bis 2014 | nein | nein | nein | nein | ja | ja | nein |
| Polo (Brazil) IV | 2002 bis 2014 | nein | nein | nein | nein | ja | ja | nein |
| Polo Classic (Argentina) III | 1997 bis 2009 | nein | nein | nein | nein | ja | ja | nein |
| Fox (South Africa) I | 1982 bis 1999 | nein | nein | nein |  |  |  |  |
| Caddy (South Africa) I | 1981 bis 2007 | nein | nein | nein |  |  |  |  |
| Polo Vivo I | 2010 bis 2017 | nein | nein | nein | nein | ja | ja | nein |
| Polo Sedan A05 | 2010 bis 2022 | nein | nein | nein | nein | ja | ja | nein |
| Ameo I | 2016 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| Taigun I | ab 2021 | nein | nein | nein | nein | ja | ja | nein |
| Santana (China) B2 | 1983 bis 2013 | nein | nein | nein | nein | ja | ja | nein |
| Santana 3000 I | 2004 bis 2008 | nein | nein | nein | nein | ja | ja | nein |
| Santana Vista I | 2008 bis 2013 | nein | nein | nein | nein | ja | ja | nein |
| Santana (China) A05 | 2012 bis 2022 | nein | nein | nein | nein | ja | ja | nein |
| Jetta (China) II | 1991 bis 2013 | nein | nein | nein | nein | ja | ja | nein |
| Jetta (China) NF | 2013 bis 2020 | nein | nein | nein | nein | ja | ja | nein |
| Bora (China) II | 2008 bis 2015 | nein | nein | nein | nein | ja | ja | nein |
| Bora (China) III | 2015 bis 2022 | nein | nein | nein | nein | ja | ja | nein |
| Bora (China) IV | 2018 bis 2026 | nein | nein | nein | nein | ja | ja | nein |
| Lavida I | 2008 bis 2012 | nein | nein | nein | nein | ja | ja | nein |
| Lavida II | 2012 bis 2023 | nein | nein | nein | nein | ja | ja | nein |
| Lavida III | ab 2018 | nein | nein | nein | nein | ja | ja | nein |
| Lavida Pro IV | ab 2025 | nein | nein | nein | nein | ja | ja | nein |
| Sagitar L I | ab 2025 | nein | nein | nein | nein | ja | ja | nein |
| Sagitar S I | ab 2026 | nein | nein | nein | nein | ja | ja | nein |
| Lamando I | 2014 bis 2022 | nein | nein | nein | nein | ja | ja | nein |
| Lamando II | ab 2022 | nein | nein | nein | nein | ja | ja | nein |
| Passat Lingyu I | 2005 bis 2011 | nein | nein | nein | nein | ja | ja | nein |
| Passat (China) NMS | 2011 bis 2019 | nein | nein | nein | nein | ja | ja | nein |
| Passat (China) II | ab 2019 | nein | nein | nein | nein | ja | ja | nein |
| Passat Pro I | ab 2024 | nein | nein | nein | nein | ja | ja | nein |
| Magotan B9 | ab 2024 | nein | nein | nein | nein | ja | ja | nein |
| Phideon I | 2016 bis 2023 | nein | nein | nein | nein | ja | ja | nein |
| Tharu I | ab 2018 | nein | nein | nein | nein | ja | ja | nein |
| Tayron (China) I | ab 2018 | nein | nein | nein | nein | ja | ja | nein |
| Tavendor I | ab 2022 | nein | nein | nein | nein | ja | ja | nein |
| Talagon I | ab 2021 | nein | nein | nein | nein | ja | ja | nein |
| Viloran I | ab 2020 | nein | nein | nein | nein | ja | ja | nein |
| Atlas II | ab 2025 | nein | nein | nein | ja | ja | ja | nein |
| ID.6 I | 2021 bis 2026 | nein | nein |  | nein | ja | ja | nein |
| ID. Unyx 06 I | ab 2024 | nein | nein |  | nein | ja | ja | nein |
| ID. Unyx 07 I | ab 2026 | nein | nein |  | nein | ja | ja | nein |
| ID. Unyx 08 I | ab 2026 | nein | nein |  | nein | ja | ja | nein |
| ID. Unyx 09 I | ab 2026 | nein | nein |  | nein | ja | ja | nein |
| ID. Aura T6 I | ab 2026 | nein | nein |  | nein | ja | ja | nein |
| ID. Aura L5 I | ab 2026 | nein | nein |  | nein | ja | ja | nein |
| ID. Era 5S I | ab 2026 | nein | nein | nein | nein | ja | ja | nein |
| ID. Era 5X I | ab 2026 | nein | nein |  | nein | ja | ja | nein |
| ID. Era 8X I | ab 2026 | nein | nein | nein | nein | ja | ja | nein |
| ID. Era 9X I | ab 2026 | nein | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Volvo (66)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 240 I | 1974 bis 1993 | ja | teils | nein |  |  |  |  |
| 340 I | 1976 bis 1991 | ja | teils | nein |  |  |  |  |
| 740 I | 1984 bis 1992 | ja | teils | nein |  |  |  |  |
| 760 I | 1982 bis 1990 | ja | teils | nein |  |  |  |  |
| 940 I | 1990 bis 1998 | ja | nein | nein | nein |  | ja | nein |
| 480 I | 1986 bis 1995 | ja | ja | nein |  |  |  |  |
| 440 I | 1988 bis 1996 | ja | ja | nein |  |  |  |  |
| 850 I | 1991 bis 1997 | ja | teils | nein | nein |  | ja | nein |
| S40 I | 1995 bis 2004 | ja | teils | nein | ja |  | ja | nein |
| S70 I | 1996 bis 2000 | ja | ja | nein | nein |  | ja | nein |
| S80 I | 1998 bis 2006 | ja | ja | nein | nein |  | ja | nein |
| V70 II | 2000 bis 2007 | ja | ja | nein | nein |  | ja | nein |
| S60 I | 2000 bis 2009 | ja | ja | nein | ja | ja | ja | nein |
| C70 II | 2006 bis 2013 | ja | ja | nein | nein | ja | ja | nein |
| S40 II | 2004 bis 2012 | ja | teils | nein | ja | ja | ja | nein |
| C30 I | 2006 bis 2013 | ja | ja | nein | nein | ja | ja | nein |
| XC90 I | 2002 bis 2014 | ja | ja | nein | ja | ja | ja | nein |
| XC90 II | ab 2015 | ja | ja | nein | teils | ja | ja | nein |
| XC60 I | 2008 bis 2017 | ja | ja | nein | ja | ja | ja | ja |
| XC60 II | ab 2017 | ja | ja | nein | ja | ja | ja | ja |
| S80 II | 2006 bis 2016 | ja | ja | nein | teils | ja | ja | nein |
| V70 III | 2007 bis 2016 | ja | ja | nein | nein | ja | ja | ja |
| S60 II | 2010 bis 2018 | ja | ja | nein | ja | ja | ja | ja |
| V40 II | 2012 bis 2019 | ja | ja | nein | ja | ja | ja | ja |
| S90 II | ab 2016 | ja | ja | nein | teils | ja | ja | nein |
| S60 III | ab 2018 | ja | ja | nein | teils | ja | ja | nein |
| XC40 I | ab 2017 | ja | ja | nein | ja | ja | ja | nein |
| EX30 I | ab 2023 | ja | ja |  | nein | ja | ja | nein |
| EX90 I | ab 2024 | ja | ja |  | nein | ja | ja | nein |
| ES90 I | ab 2025 | ja | ja |  | nein | ja | ja | teils |
| EX60 I | ab 2026 | ja | ja |  | nein | ja | ja | nein |
| TR670 I | 1930 bis 1937 |  | nein | nein |  |  |  |  |
| PV36 Carioca | 1935 bis 1938 |  | nein | nein |  |  |  |  |
| PV51 I | 1936 bis 1945 |  | nein | nein |  |  |  |  |
| PV800 I | 1938 bis 1958 |  | nein | nein |  |  |  |  |
| TP21 I | 1953 bis 1958 |  | nein | nein |  |  |  |  |
| PV60 I | 1946 bis 1950 |  | nein | nein |  |  |  |  |
| PV444 I | 1944 bis 1958 |  | nein | nein |  |  |  |  |
| PV544 I | 1958 bis 1966 |  | nein | nein |  |  |  |  |
| Duett I | 1953 bis 1969 |  | nein | nein |  |  |  |  |
| P1900 I | 1956 bis 1957 |  | nein | nein |  |  |  |  |
| Amazon I | 1956 bis 1970 |  | nein | nein |  |  |  |  |
| P1800 I | 1961 bis 1973 |  | nein | nein |  |  |  |  |
| 140 I | 1966 bis 1974 |  | nein | nein |  |  |  |  |
| 164 I | 1968 bis 1975 |  | nein | nein |  |  |  |  |
| 66 I | 1975 bis 1980 |  | nein | nein |  |  |  |  |
| 260 I | 1974 bis 1985 | ja | nein | nein |  |  |  |  |
| 262C I | 1977 bis 1981 | ja | nein | nein |  |  |  |  |
| L3314 I | 1959 bis 1967 |  | nein | nein |  |  |  |  |
| C202 I | 1977 bis 1981 | nein | nein | nein |  |  |  |  |
| C303 I | 1974 bis 1984 | nein | nein | nein |  |  |  |  |
| 780 I | 1986 bis 1990 | ja | nein | nein |  |  |  |  |
| 960 I | 1990 bis 1998 | ja | nein | nein | nein |  | ja | nein |
| V40 I | 1995 bis 2004 | ja | teils | nein | nein |  | ja | nein |
| V70 I | 1996 bis 2000 | ja | ja | nein | nein |  | ja | nein |
| C70 I | 1996 bis 2005 | ja | ja | nein | nein |  | ja | nein |
| XC70 I | 2000 bis 2007 | ja | ja | nein | nein |  | ja | nein |
| XC70 II | 2007 bis 2016 | ja | ja | nein | nein | ja | ja | nein |
| V50 I | 2004 bis 2012 | ja | ja | nein | ja | ja | ja | nein |
| V60 I | 2010 bis 2018 | ja | ja | nein | ja | ja | ja | nein |
| V60 II | ab 2018 | ja | ja | nein | ja | ja | ja | nein |
| V90 II | 2016 bis 2025 | ja | ja | nein | nein | ja | ja | nein |
| C40 I | ab 2021 | ja | ja |  | nein | ja | ja | nein |
| EM90 I | ab 2024 | nein | nein |  | nein | ja | ja | nein |
| XC70 (China) III | ab 2025 | nein | nein | nein | nein | ja | ja | nein |
| XC Classic (China) I | 2014 bis 2016 | nein | nein | nein | nein | ja | ja | nein |

</details>

<details><summary>Voyah (7)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Free I | ab 2021 | ja | ja | nein | nein | nein | nein | teils |
| Dreamer I | ab 2022 | ja | teils | nein | nein | nein | nein | teils |
| Courage I | ab 2024 | nein | ja |  | nein | nein | nein | teils |
| Free II | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Passion I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| Passion S I | ab 2026 | nein | nein |  | nein | nein | nein | nein |
| Taishan I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>VPG (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| MV-1 I | 2011 bis 2016 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>VUHL (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 05 I | 2015 bis 2020 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>W Motors (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Fenyr SuperSport I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| Lykan HyperSport I | 2013 bis 2018 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Wallyscar (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 216 I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| 619 I | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| Iris I | ab 2017 | nein | nein | nein | nein | nein | nein | nein |
| Izis I | 2008 bis 2014 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Wartburg (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 353 353 | 1966 bis 1988 | nein | teils | nein |  |  |  |  |
| 1.3 1.3 | 1988 bis 1991 | nein | ja | nein |  |  |  |  |

</details>

<details><summary>Weltmeister (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| E5 I | 2021 bis 2022 | nein | nein |  | nein | nein | nein | nein |
| EX5 I | 2018 bis 2022 | ja | nein |  | nein | nein | nein | nein |
| EX6 I | 2019 bis 2022 | ja | nein |  | nein | nein | nein | nein |
| M7 I | 2022 bis 2022 | nein | nein |  | nein | nein | nein | nein |
| W6 I | 2021 bis 2022 | ja | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Wheego (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| LiFe I | 2011 bis 2013 | nein | nein |  | nein | nein | nein | nein |
| Whip I | 2011 bis 2013 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Wiesmann (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| GT MF4 I | 2007 bis 2012 | nein | nein | nein | nein | nein | nein | nein |
| GT MF5 I | 2009 bis 2010 | nein | nein | nein | nein | nein | nein | nein |
| Roadster MF3 I | 1993 bis 2011 | nein | nein | nein | nein | nein | nein | nein |
| Roadster MF4 I | 2009 bis 2013 | nein | nein | nein | nein | nein | nein | nein |
| Roadster MF5 I | 2007 bis 2013 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Willys (10)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| MB I | 1941 bis 1945 |  | nein | nein |  |  |  |  |
| CJ-2A I | 1945 bis 1949 |  | nein | nein |  |  |  |  |
| CJ-3A I | 1949 bis 1953 |  | nein | nein |  |  |  |  |
| CJ-3B I | 1953 bis 1968 |  | nein | nein |  |  |  |  |
| Jeep Station Wagon I | 1946 bis 1964 |  | nein | nein |  |  |  |  |
| Jeep Truck I | 1947 bis 1965 |  | nein | nein |  |  |  |  |
| Jeepster VJ | 1948 bis 1950 |  | nein | nein |  |  |  |  |
| Aero (Brazil) I | 1960 bis 1971 |  | nein | nein |  |  |  |  |
| Interlagos I | 1962 bis 1966 |  | nein | nein |  |  |  |  |
| Rural (Brazil) I | 1958 bis 1977 |  | nein | nein |  |  |  |  |

</details>

<details><summary>Wuling (40)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Hongguang Mini EV I | ab 2020 | nein | ja |  | nein | nein | nein | teils |
| Air EV I | ab 2022 | nein | ja |  | nein | nein | nein | teils |
| Bingo I | ab 2023 | nein | nein |  | nein | nein | nein | teils |
| Asta I | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| Bingo Plus I | ab 2024 | nein | nein |  | nein | nein | nein | nein |
| Binguo I | ab 2023 | nein | nein |  | nein | nein | nein | nein |
| Binguo Pro I | ab 2026 | nein | nein |  | nein | nein | nein | nein |
| Binguo S I | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| E10 EV I | 2023 bis 2025 | nein | nein |  | nein | nein | nein | nein |
| EV80 I | ab 2018 | nein | nein |  | nein | nein | nein | nein |
| Hongguang I | ab 2010 | nein | nein | nein | nein | nein | nein | nein |
| Hongguang II | ab 2018 | nein | nein | nein | nein | nein | nein | nein |
| Hongguang III | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| Hongguang Mini EV II | ab 2024 | nein | nein |  | nein | nein | nein | nein |
| Hongguang Plus I | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| Hongguang S1 I | ab 2015 | nein | nein | nein | nein | nein | nein | nein |
| Hongguang S3 I | ab 2017 | nein | nein | nein | nein | nein | nein | nein |
| Hongguang V I | 2015 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| Hongguang V II | ab 2019 | nein | nein | nein | nein | nein | nein | nein |
| Jiachen I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| Nebula I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Starlight I | ab 2023 | nein | nein | nein | nein | nein | nein | nein |
| Starlight 560 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Starlight 730 I | ab 2025 | nein | nein | nein | nein | nein | nein | nein |
| Starlight L I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Starlight M I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Starlight S I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |
| Rongguang EV I | 2022 bis 2023 | ja | nein |  | nein | nein | nein | nein |
| Sunshine I | ab 2002 | nein | nein | nein | nein | nein | nein | nein |
| Sunshine II | 2010 bis 2022 | nein | nein | nein | nein | nein | nein | nein |
| Sunshine III | 2015 bis 2020 | nein | nein | nein | nein | nein | nein | nein |
| Sunshine IV | ab 2025 | nein | nein |  | nein | nein | nein | nein |
| Victory I | ab 2020 | nein | nein | nein | nein | nein | nein | nein |
| Xingchi I | ab 2022 | nein | nein | nein | nein | nein | nein | nein |
| Yangguang I | ab 2024 | nein | nein |  | nein | nein | nein | nein |
| Yangguang L I | ab 2026 | nein | nein |  | nein | nein | nein | nein |
| Yangguang Pro I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| Zhengcheng I | 2014 bis 2018 | nein | nein | nein | nein | nein | nein | nein |
| Zhengcheng II | ab 2021 | nein | nein | nein | nein | nein | nein | nein |
| Zhengtu I | 2021 bis 2025 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>XEV (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Yoyo I | ab 2022 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Xiaomi (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| SU7 I | ab 2024 | ja | ja |  | nein | nein | nein | teils |
| YU7 I | ab 2025 | ja | ja |  | nein | nein | nein | teils |
| SkyNomad N70 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| SkyNomad N90 I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Xpeng (14)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| G3 I | 2018 bis 2023 | nein | teils |  | nein | nein | nein | teils |
| P7 I | ab 2020 | ja | ja |  | nein | nein | nein | teils |
| P5 I | ab 2021 | nein | ja |  | nein | nein | nein | teils |
| G9 I | ab 2022 | ja | ja |  | nein | nein | nein | teils |
| G6 I | ab 2023 | ja | ja |  | nein | nein | nein | teils |
| X9 I | ab 2023 | ja | ja |  | nein | nein | nein | teils |
| Mona M03 I | ab 2024 | nein | ja |  | nein | nein | nein | teils |
| P7+ I | ab 2024 | ja | ja |  | nein | nein | nein | teils |
| G7 I | ab 2025 | nein | nein |  | nein | nein | nein | teils |
| L03 I | ab 2026 | ja | ja |  | nein | nein | nein | nein |
| G9L I | ab 2026 | nein | ja | nein | nein | nein | nein | nein |
| GX I | ab 2026 | nein | nein | nein | nein | nein | nein | nein |
| L05 I | ab 2026 | nein | ja | nein | nein | nein | nein | nein |
| P7 II | ab 2025 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Yangwang (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| U7 I | ab 2025 | ja | nein | nein | nein | nein | nein | nein |
| U8 I | ab 2023 | ja | nein | nein | nein | nein | nein | nein |
| U9 I | ab 2024 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Yema (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| T60 I | 2019 bis 2023 | nein | nein | nein | nein | nein | nein | nein |
| T70 I | 2015 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| T80 I | 2017 bis 2020 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>YES! (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Roadster I | 2001 bis 2006 | nein | nein | nein | nein |  | nein | nein |
| Roadster II | 2006 bis 2009 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Youngman (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Lotus L5 I | 2010 bis 2015 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Yuanhang (4)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| H8 I | 2023 bis 2024 | nein | nein |  | nein | nein | nein | nein |
| H9 I | 2024 bis 2024 | nein | nein |  | nein | nein | nein | nein |
| Y6 I | 2023 bis 2024 | nein | nein |  | nein | nein | nein | nein |
| Y7 I | 2023 bis 2024 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Yudo (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Yuntu I | ab 2023 | ja | nein |  | nein | nein | nein | nein |
| π1 I | 2018 bis 2023 | nein | nein |  | nein | nein | nein | nein |
| π3 I | 2018 bis 2022 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Yugo (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Koral I | 1980 bis 2008 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Yulon (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Feeling 101/102 | 1986 bis 1995 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Yutong (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Tianjun I | ab 2024 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Zacua (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| MX2 I | ab 2018 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Zap (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Xebra I | 2006 bis 2009 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Zastava (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 10 I | 2006 bis 2008 | nein | nein | nein | nein | nein | nein | nein |
| 1300 I | 1962 bis 1979 |  | nein | nein |  |  |  |  |
| 750 I | 1955 bis 1985 | nein | nein | nein |  |  |  |  |
| Florida I | 1987 bis 2008 | nein | nein | nein | nein | nein | nein | nein |
| Skala I | 1971 bis 2008 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Zedriv (3)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| GC1 I | 2020 bis 2022 | nein | nein |  | nein | nein | nein | nein |
| GC2 I | 2020 bis 2020 | nein | nein |  | nein | nein | nein | nein |
| GX5 I | 2020 bis 2020 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Zeekr (8)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 001 I | ab 2021 | ja | ja |  | nein | nein | nein | teils |
| 009 I | ab 2022 | ja | teils |  | nein | nein | nein | teils |
| X I | ab 2023 | ja | ja |  | nein | nein | nein | teils |
| 7X I | ab 2024 | ja | ja |  | nein | nein | nein | teils |
| 7GT I | ab 2026 | nein | ja |  | nein | nein | nein | nein |
| 8X I | ab 2026 | ja | nein | nein | nein | nein | nein | nein |
| 9X I | ab 2025 | ja | nein | nein | nein | nein | nein | nein |
| Mix I | ab 2024 | ja | nein |  | nein | nein | nein | nein |

</details>

<details><summary>ZENN (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| ZENN I | 2006 bis 2010 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Zenvo (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| ST1 I | 2009 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| TS1 GT I | 2016 bis 2025 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Zhidou (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| D2 I | 2014 bis 2020 | nein | nein |  | nein | nein | nein | nein |
| Rainbow I | ab 2024 | nein | nein |  | nein | nein | nein | nein |

</details>

<details><summary>Zimmer (2)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Golden Spirit I | 1980 bis 1988 | nein | nein | nein |  |  |  |  |
| Quicksilver I | 1986 bis 1988 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Zinoro (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 60H I | 2017 bis 2020 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Zotye (17)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| 2008 I | 2005 bis 2016 | nein | nein | nein | nein | nein | nein | nein |
| Domy X5 I | 2015 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Domy X7 I | 2016 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| E200 I | 2016 bis 2021 | nein | nein |  | nein | nein | nein | nein |
| E30 I | 2016 bis 2021 | nein | nein |  | nein | nein | nein | nein |
| SR7 I | 2015 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| SR9 I | 2016 bis 2019 | nein | nein | nein | nein | nein | nein | nein |
| T300 I | 2016 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| T500 I | 2017 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| T600 I | ab 2013 | nein | nein | nein | nein | nein | nein | nein |
| T700 I | 2017 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| T800 I | 2018 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Traum Meet3 I | 2018 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Traum S70 I | 2017 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Traum SEEK5 I | 2018 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Z100 I | 2013 bis 2019 | ja | nein | nein | nein | nein | nein | nein |
| Z300 I | 2012 bis 2017 | nein | nein | nein | nein | nein | nein | nein |

</details>

<details><summary>Żuk (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| A 03 to A 18 I | 1959 bis 1998 | nein | nein | nein |  |  |  |  |

</details>

<details><summary>Zündapp (1)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Janus I | 1957 bis 1958 |  | nein | nein |  |  |  |  |

</details>

<details><summary>ZX Auto (5)</summary>

| Baureihe | Baujahre | Baureihe aus der VIN | Maße | Motorcodes | OBDb-Werte | Steuergeräte | Herstellercodes | OBD-Buchse |
|---|---|---|---|---|---|---|---|---|
| Admiral I | 2000 bis 2010 | ja | nein | nein | nein | nein | nein | nein |
| C3 Urban Ark I | 2013 bis 2021 | nein | nein | nein | nein | nein | nein | nein |
| Grand Tiger I | ab 2012 | nein | nein | nein | nein | nein | nein | nein |
| Landmark I | 2006 bis 2013 | ja | nein | nein | nein | nein | nein | nein |
| Terralord I | ab 2016 | nein | nein | nein | nein | nein | nein | nein |

</details>
