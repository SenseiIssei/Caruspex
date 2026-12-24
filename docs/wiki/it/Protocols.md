<!-- en: 54cb7eb3 -->
# Protocolli

Questa pagina non ti serve per usare Caruspex: il protocollo lo trova da sé. È per i curiosi e per i casi difficili.

| Protocollo | Usato da | Come lo parla Caruspex |
|---|---|---|
| OBD-II su CAN (ISO 15765-4) | quasi tutte le auto dal 2008 | qualsiasi adattatore |
| ISO 9141-2, ISO 14230-4 (linea K) | molte auto europee e asiatiche precedenti al 2008 | ELM327, OBDLink |
| SAE J1850 PWM e VPW | Ford e GM meno recenti | ELM327, OBDLink |
| UDS (ISO 14229) | centraline delle auto moderne | qualsiasi via CAN, ENET, DoIP |
| KWP1281 | gruppo VW, dal 1990 al 2004 circa | cavo KKL |
| KWP2000 (ISO 14230) | gruppo VW e altri, dal 2000 al 2008 circa | cavo KKL |
| VW TP 2.0 | gruppo VW su CAN, dal 2004 al 2012 circa | ELM327, OBDLink, interfaccia CAN |
| DS2, BMW-FAST | BMW serie E | cavo K+DCAN in posizione linea K |
| HSFZ | BMW e Mini dalla serie F | cavo ENET |
| DoIP (ISO 13400) | molte auto dal 2016 circa | cavo di rete |
| SAE J1939 | camion e autobus | ELM327 con questo protocollo, interfaccia CAN |

## Perché alcuni sono lenti

La linea K trasmette circa 10.000 bit al secondo, il CAN 500.000. KWP1281 aspetta addirittura una risposta a ogni singolo
byte. Dipende dall'auto, non dall'adattatore.

## Un'auto che non va interrogata su CAN

Con una Toyota 4Runner del 2003 o 2004 anche solo un tentativo su CAN può disturbare il controllo della stabilità. Nell'app,
scegli prima l'auto nella pagina **Connetti**, così Caruspex lascia fuori il CAN. Sulla riga di comando usa sempre
`--no-can` per questa auto.

Come sono realizzati i protocolli nel codice è spiegato in [Architettura](Architecture.md).
