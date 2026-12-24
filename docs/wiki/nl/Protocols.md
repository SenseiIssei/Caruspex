<!-- en: 54cb7eb3 -->
# Protocollen

Je hebt deze pagina niet nodig om Caruspex te gebruiken: het vindt het protocol zelf. Ze is voor de nieuwsgierigen en voor
lastige gevallen.

| Protocol | Gebruikt door | Hoe Caruspex het spreekt |
|---|---|---|
| OBD-II via CAN (ISO 15765-4) | bijna alle auto's vanaf 2008 | elke adapter |
| ISO 9141-2, ISO 14230-4 (K-lijn) | veel Europese en Aziatische auto's van vóór 2008 | ELM327, OBDLink |
| SAE J1850 PWM en VPW | oudere auto's van Ford en GM | ELM327, OBDLink |
| UDS (ISO 14229) | regeleenheden van moderne auto's | elke CAN-weg, ENET, DoIP |
| KWP1281 | VW-groep, ongeveer 1990 tot 2004 | KKL-kabel |
| KWP2000 (ISO 14230) | VW-groep en andere, ongeveer 2000 tot 2008 | KKL-kabel |
| VW TP 2.0 | VW-groep via CAN, ongeveer 2004 tot 2012 | ELM327, OBDLink, CAN-interface |
| DS2, BMW-FAST | BMW E-serie | K+DCAN-kabel in de K-lijnstand |
| HSFZ | BMW en Mini vanaf de F-serie | ENET-kabel |
| DoIP (ISO 13400) | veel auto's vanaf ongeveer 2016 | netwerkkabel |
| SAE J1939 | vrachtwagens en bussen | ELM327 met dit protocol, CAN-interface |

## Waarom sommige traag zijn

De K-lijn verstuurt ongeveer 10.000 bits per seconde, CAN 500.000. KWP1281 wacht zelfs op elke afzonderlijke byte op antwoord.
Dat ligt aan de auto, niet aan de adapter.

## Een auto die niet via CAN bevraagd mag worden

Bij een Toyota 4Runner uit 2003 of 2004 kan zelfs een poging via CAN de stabiliteitsregeling in de war brengen. Kies in de app
eerst de auto op de pagina **Verbinden**, dan laat Caruspex CAN weg. Gebruik er op de opdrachtregel altijd `--no-can` voor.

Hoe de protocollen in de code zijn opgebouwd, staat bij [Architectuur](Architecture.md).
