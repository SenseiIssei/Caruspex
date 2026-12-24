<!-- en: 54cb7eb3 -->
# Protokoły

Do korzystania z Caruspex ta strona nie jest potrzebna: program sam znajduje protokół. Jest dla ciekawych i dla trudnych przypadków.

| Protokół | Używany przez | Jak mówi nim Caruspex |
|---|---|---|
| OBD-II przez CAN (ISO 15765-4) | prawie wszystkie auta od 2008 | dowolny adapter |
| ISO 9141-2, ISO 14230-4 (linia K) | wiele aut europejskich i azjatyckich przed 2008 | ELM327, OBDLink |
| SAE J1850 PWM i VPW | starsze Fordy i auta GM | ELM327, OBDLink |
| UDS (ISO 14229) | sterowniki nowoczesnych aut | każda droga CAN, ENET, DoIP |
| KWP1281 | koncern VW, około 1990 do 2004 | kabel KKL |
| KWP2000 (ISO 14230) | koncern VW i inni, około 2000 do 2008 | kabel KKL |
| VW TP 2.0 | koncern VW przez CAN, około 2004 do 2012 | ELM327, OBDLink, interfejs CAN |
| DS2, BMW-FAST | BMW serii E | kabel K+DCAN w położeniu K-line |
| HSFZ | BMW i Mini od serii F | kabel ENET |
| DoIP (ISO 13400) | wiele aut od około 2016 | kabel sieciowy |
| SAE J1939 | ciężarówki i autobusy | ELM327 z tym protokołem, interfejs CAN |

## Dlaczego niektóre są wolne

Linia K przesyła około 10 000 bitów na sekundę, CAN 500 000. KWP1281 czeka nawet na odpowiedź po każdym pojedynczym bajcie. To
wina auta, nie adaptera.

## Auto, którego nie wolno pytać przez CAN

W Toyocie 4Runner z 2003 lub 2004 roku nawet próba przez CAN może zakłócić kontrolę stabilności. W aplikacji najpierw wybierz auto na
stronie **Połącz**, wtedy Caruspex pomija CAN. W wierszu poleceń zawsze używaj dla niego `--no-can`.

Jak protokoły są zbudowane w kodzie, opisuje strona [Architektura](Architecture.md).
