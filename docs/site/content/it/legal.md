# Sicurezza, marchi e licenze

## Sicurezza e responsabilità

Caruspex è un progetto amatoriale libero e viene fornito senza alcuna garanzia, come dice la [licenza MIT](https://github.com/SenseiIssei/Caruspex/blob/main/LICENSE). Lo usi a tuo rischio.

- Non usarlo mai durante la guida. Preparalo a veicolo fermo; un passeggero può tenere d'occhio i valori in tempo reale.
- La cancellazione dei guasti, i test degli attuatori e le impostazioni di base fanno fare qualcosa all'auto. Caruspex chiede prima di ognuno; eseguili solo a veicolo fermo e assicurato, e solo su veicoli su cui puoi intervenire.
- Caruspex non sostituisce un'officina. Un codice di guasto indica un sintomo, non sempre la causa. Freni, airbag, sterzo e tutto ciò che conta per la sicurezza vanno affidati a mani esperte.
- Cancellare non è riparare. Guasti cancellati e monitor di prontezza azzerati possono far fallire un controllo delle emissioni o una revisione.
- Caruspex non modifica il chilometraggio, l'immobilizzatore, le chiavi, il controllo delle emissioni o il tachigrafo, e il progetto non accetta contributi che lo facciano. Manomettere contachilometri, controllo delle emissioni o tachigrafi è illegale in molti paesi.

## Marchi

I nomi di costruttori di veicoli, modelli, adattatori, programmi e norme (per esempio Volkswagen, Audi, BMW, Mercedes-Benz, Tesla, OBDLink, ELM327, VCDS o ISTA) sono marchi dei rispettivi titolari. Compaiono solo per dire con quali auto, adattatori e interfacce funziona Caruspex. Caruspex è un progetto indipendente e non è affiliato, approvato o sponsorizzato da alcun costruttore di veicoli, produttore di adattatori o fornitore di software. L'app e questo repository non usano loghi di queste aziende.

## Licenza e fonti

Il codice è sotto licenza MIT, vedi [LICENSE](https://github.com/SenseiIssei/Caruspex/blob/main/LICENSE). Le librerie contenute nei programmi e le loro licenze sono elencate in [THIRD_PARTY_NOTICES.md](https://github.com/SenseiIssei/Caruspex/blob/main/THIRD_PARTY_NOTICES.md); l'app le mostra nelle impostazioni. Dati inclusi nei programmi:

- Valori del costruttore per circa 640 veicoli, convertiti da [OBDb](https://github.com/OBDb), sotto CC BY-SA 4.0 come OBDb: separati dal codice in [data/obdb](https://github.com/SenseiIssei/Caruspex/blob/main/data/obdb) con la licenza e l'elenco delle fonti ([ATTRIBUTION.md](https://github.com/SenseiIssei/Caruspex/blob/main/data/obdb/ATTRIBUTION.md)).
- Definizioni dei segnali CAN da [opendbc](https://github.com/commaai/opendbc) (comma.ai) e [model3dbc](https://github.com/joshwardell/model3dbc), licenza MIT ([data/opendbc](https://github.com/SenseiIssei/Caruspex/blob/main/data/opendbc), [data/tesla](https://github.com/SenseiIssei/Caruspex/blob/main/data/tesla)).
- Valori della batteria di Hyundai Ioniq e Kona, Kia e-Niro, Nissan Leaf e Renault Zoe secondo OBDb (CC BY-SA 4.0, come questi pacchetti), l'[Open Vehicle Monitoring System](https://github.com/openvehicles/Open-Vehicle-Monitoring-System-3) ed [evDash](https://github.com/nickn17/evDash) (entrambi MIT): [data/pids](https://github.com/SenseiIssei/Caruspex/blob/main/data/pids) ([ATTRIBUTION.md](https://github.com/SenseiIssei/Caruspex/blob/main/data/pids/ATTRIBUTION.md)).
- Codici motore da articoli di Wikipedia, CC BY-SA 4.0 ([data/engines](https://github.com/SenseiIssei/Caruspex/blob/main/data/engines), con articolo e revisione in ogni riga).
- Codici costruttore del VIN verificati su [NHTSA vPIC](https://vpic.nhtsa.dot.gov) (pubblico dominio) e [Wikidata](https://www.wikidata.org) (CC0); i codici presenti solo nell'[elenco WMI su Wikibooks](https://en.wikibooks.org/wiki/Vehicle_Identification_Numbers_%28VIN_codes%29/World_Manufacturer_Identifier_%28WMI%29) sono sotto CC BY-SA 4.0 e tenuti a parte in [data/wmi](https://github.com/SenseiIssei/Caruspex/blob/main/data/wmi).
- Dimensioni dei veicoli da [Wikidata](https://www.wikidata.org) / [RDW Open Data](https://opendata.rdw.nl), CC0.
- Nomi cinesi, giapponesi e coreani di marche e modelli da [Wikidata](https://www.wikidata.org), CC0; caratteri tradizionali e semplificati dal [database Unihan](https://www.unicode.org/reports/tr38/), Unicode License V3.
- Caratteri sotto la SIL Open Font License 1.1: JetBrains Mono ([OFL.txt](https://github.com/SenseiIssei/Caruspex/blob/main/resources/fonts/OFL.txt)), Inter ([OFL-Inter.txt](https://github.com/SenseiIssei/Caruspex/blob/main/resources/fonts/OFL-Inter.txt)), Plus Jakarta Sans ([OFL-PlusJakartaSans.txt](https://github.com/SenseiIssei/Caruspex/blob/main/resources/fonts/OFL-PlusJakartaSans.txt)).
