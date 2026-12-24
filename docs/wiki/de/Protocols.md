<!-- en: 54cb7eb3 -->
# Protokolle

Um Caruspex zu benutzen, brauchst du diese Seite nicht: Es findet das Protokoll selbst. Sie ist für Neugierige und für
schwierige Fälle.

| Protokoll | Verwendet von | Wie Caruspex es spricht |
|---|---|---|
| OBD-II über CAN (ISO 15765-4) | fast alle Autos ab 2008 | jeder Adapter |
| ISO 9141-2, ISO 14230-4 (K-Leitung) | viele europäische und asiatische Autos vor 2008 | ELM327, OBDLink |
| SAE J1850 PWM und VPW | ältere Ford und GM | ELM327, OBDLink |
| UDS (ISO 14229) | Steuergeräte moderner Autos | jeder CAN-Weg, ENET, DoIP |
| KWP1281 | VW-Konzern, etwa 1990 bis 2004 | KKL-Kabel |
| KWP2000 (ISO 14230) | VW-Konzern und andere, etwa 2000 bis 2008 | KKL-Kabel |
| VW TP 2.0 | VW-Konzern über CAN, etwa 2004 bis 2012 | ELM327, OBDLink, CAN-Interface |
| DS2, BMW-FAST | BMW E-Reihe | K+DCAN-Kabel in K-Line-Stellung |
| HSFZ | BMW und Mini ab der F-Baureihe | ENET-Kabel |
| DoIP (ISO 13400) | viele Autos ab etwa 2016 | Netzwerkkabel |
| SAE J1939 | Lastwagen und Busse | ELM327 mit diesem Protokoll, CAN-Interface |

## Warum manche langsam sind

Die K-Leitung schickt etwa 10.000 Bit pro Sekunde, CAN 500.000. KWP1281 wartet sogar auf eine Antwort auf jedes einzelne
Byte. Das liegt am Auto, nicht am Adapter.

## Ein Auto, das nicht über CAN gefragt werden darf

Bei einem Toyota 4Runner von 2003 oder 2004 kann schon ein Versuch über CAN die Stabilitätskontrolle durcheinanderbringen.
Wähle in der App zuerst das Auto auf der Seite **Verbinden**, dann lässt Caruspex CAN weg. In der Kommandozeile nimmst du
dafür immer `--no-can`.

Wie die Protokolle im Code aufgebaut sind, steht unter [Architektur](Architecture.md).
