<!-- en: f85ff12c -->
# Slovníček

Slovníček má i aplikace, pod **Znalosti**.

## Závady

| Pojem | Význam |
|---|---|
| DTC | *Diagnostic trouble code* (diagnostický chybový kód): kód závady, například P0301. První písmeno značí oblast: P pohon, C podvozek, B karoserie, U síť. |
| Předběžná závada | Zaznamenaná jednou a zatím nepotvrzená. Kontrolka ještě nesvítí. |
| Trvalá závada | Nelze ji smazat ručně. Auto ji odstraní, až jeho vlastní test znovu projde. |
| MIL | *Malfunction indicator lamp* (kontrolka poruchy): kontrolka motoru. |
| Freeze frame | Zmrazený snímek: hodnoty v okamžiku, kdy se závada objevila. |
| Testy připravenosti | Autotesty emisních dílů. Po smazání začínají znovu a potřebují trochu jízdy. |
| Jízdní cyklus | Jízda, při které auto může své autotesty dokončit. |
| Režim 06 | Výsledky vlastních testů součástí auta s mezemi. |
| Vynechávání zapalování | Směs ve válci neshořela. Blikající kontrolka motoru na to upozorňuje, protože to může zničit katalyzátor. |

## Hodnoty

| Pojem | Význam |
|---|---|
| PID | *Parameter ID* (číslo parametru): číslo živé hodnoty, například 0C pro otáčky motoru. |
| STFT, LTFT | Krátkodobá a dlouhodobá korekce směsi (*fuel trim*): o kolik procent motor upravuje směs. |
| Lambda | Poměr vzduchu a paliva. 1 je pro benzínový motor ideál. |
| SOC | *State of charge* (stav nabití) baterie. |
| SOH | *State of health* (stav zdraví): kolik z původní kapacity baterie zbývá podle odhadu auta. |

## Auto a sítě

| Pojem | Význam |
|---|---|
| ECU | *Electronic control unit* (elektronická řídicí jednotka): jeden z mnoha malých počítačů v autě. |
| VIN | *Vehicle identification number* (identifikační číslo vozidla), 17 znaků. |
| OBD-II, EOBD | Diagnostický standard, který musí dodržet každé novější auto, a jeho evropská verze. |
| CAN | Síť, která propojuje řídicí jednotky. |
| CAN FD | Rychlejší CAN s delšími zprávami. |
| K-linka | Pomalý jediný vodič pro diagnostiku ve starších autech. |
| Brána (gateway) | Řídicí jednotka mezi diagnostickou zásuvkou a ostatními sítěmi. |
| UDS | *Unified Diagnostic Services* (jednotné diagnostické služby): jazyk moderních řídicích jednotek. |
| KWP1281, KWP2000 | Starší diagnostické jazyky, hlavně koncernu VW. |
| J1939 | Síťový standard nákladních vozů a autobusů. |
| DoIP | Diagnostika přes síťový kabel. |

## Adaptéry

| Pojem | Význam |
|---|---|
| ELM327 | Čip, případně jeho četné kopie, ve většině levných adaptérů. |
| STN | Čip v adaptérech OBDLink, který rozumí víc než ELM327. |
| Kabel KKL | Kabel USB s přímým vedením na K-linku, také zvaný VAG 409.1. |
| Kabel ENET | Síťový kabel pro BMW a Mini. |
| J2534, PassThru | Standard ovladačů profesionálních rozhraní ve Windows. |
| Bluetooth LE | *Low Energy* (nízká spotřeba): novější Bluetooth bez párování a jediný, který iPhone otevírá každé aplikaci. |

## Servis

| Pojem | Význam |
|---|---|
| Základní nastavení | Řídicí jednotka se naučí koncové polohy dílu, například škrticí klapky. |
| Adaptace | Uložená korekční hodnota v řídicí jednotce. Tato verze Caruspexu ji jen čte. |
| Test akčních členů | Řídicí jednotka postupně hýbe svými díly, abyste je mohli slyšet nebo vidět. |
| Kódování, flashování | Změna nastavení nebo programu řídicí jednotky. Tato verze kódovat neumí a flashovat Caruspex nebude nikdy. |
