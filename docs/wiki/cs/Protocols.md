<!-- en: 54cb7eb3 -->
# Protokoly

K používání Caruspexu tuto stránku nepotřebujete: protokol si najde sám. Je pro zvědavé a pro těžké případy.

| Protokol | Kde se používá | Jak jím Caruspex mluví |
|---|---|---|
| OBD-II přes CAN (ISO 15765-4) | téměř všechna auta od roku 2008 | jakýkoli adaptér |
| ISO 9141-2, ISO 14230-4 (K-linka) | mnoho evropských a asijských aut před rokem 2008 | ELM327, OBDLink |
| SAE J1850 PWM a VPW | starší vozy Ford a GM | ELM327, OBDLink |
| UDS (ISO 14229) | řídicí jednotky moderních aut | jakákoli cesta přes CAN, ENET, DoIP |
| KWP1281 | koncern VW, přibližně 1990 až 2004 | kabel KKL |
| KWP2000 (ISO 14230) | koncern VW a další, přibližně 2000 až 2008 | kabel KKL |
| VW TP 2.0 | koncern VW přes CAN, přibližně 2004 až 2012 | ELM327, OBDLink, CAN rozhraní |
| DS2, BMW-FAST | BMW řady E | kabel K+DCAN v poloze K-linka |
| HSFZ | BMW a Mini od řady F | kabel ENET |
| DoIP (ISO 13400) | mnoho aut přibližně od roku 2016 | síťový kabel |
| SAE J1939 | nákladní vozy a autobusy | ELM327 s tímto protokolem, CAN rozhraní |

## Proč jsou některé pomalé

K-linka posílá asi 10 000 bitů za sekundu, CAN 500 000. KWP1281 dokonce čeká na odpověď na každý jednotlivý bajt.
To je autem, ne adaptérem.

## Auto, kterého se přes CAN ptát nesmíte

U Toyoty 4Runner z roku 2003 nebo 2004 může i pouhý pokus přes CAN rozhodit stabilizaci jízdy. V aplikaci nejdřív
vyberte auto na stránce **Připojit**, pak Caruspex CAN vynechá. Na příkazovém řádku pro něj vždy použijte `--no-can`.

Jak jsou protokoly postavené v kódu, popisuje stránka [Architektura](Architecture.md).
