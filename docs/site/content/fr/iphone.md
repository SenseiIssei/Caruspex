# Caruspex sur iPhone et iPad

L'app est gratuite et en test avec TestFlight d'Apple. Elle n'est pas encore dans l'App Store.

[Rejoindre sur TestFlight](https://testflight.apple.com/join/R3R5avF2)

## Comment l'obtenir

1. Installez [TestFlight](https://apps.apple.com/app/testflight/id899247664), l'app gratuite d'Apple. Caruspex a besoin d'iOS 15 ou plus récent.
2. Ouvrez [l'invitation](https://testflight.apple.com/join/R3R5avF2) sur le même appareil et installez Caruspex depuis cette page.
3. Lancez Caruspex. La voiture de démo intégrée fonctionne sans adaptateur.

Les nouvelles versions arrivent par TestFlight. Chaque version de test fonctionne 90 jours.

## Quels adaptateurs conviennent

| Fonctionne | Ne fonctionne pas |
|---|---|
| Bluetooth LE, par exemple Vgate iCar Pro BLE, OBDLink CX, Veepeak BLE | Bluetooth classique : prises bon marché avec code PIN, OBDLink LX |
| Adaptateurs Wi-Fi | Câbles USB, KKL et réseau |
| OBDLink MX+, pas encore essayé avec un vrai, voir plus bas | |

iOS demande une fois l'accès au Bluetooth et une fois l'accès au réseau local. Selon l'adaptateur, Caruspex a besoin de l'un des deux.

N'associez pas l'adaptateur dans les réglages d'iOS, Caruspex le trouve tout seul. Seuls l'OBDLink CX et le WiCAN demandent une association.

L'exception est l'**OBDLink MX+** : associez-le d'abord dans les réglages de l'iPhone, sous Bluetooth, puis lancez la recherche dans Caruspex. La version de TestFlight peut l'utiliser, mais personne ne l'a encore essayée avec un vrai MX+. Les forks et les versions que vous compilez vous-même ne peuvent pas l'utiliser : il faudrait le demander vous-même à OBDLink.

Jusqu'ici, l'app s'est connectée à une seule vraie voiture avec un iPhone, en Bluetooth LE. Un [rapport de test](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) aide tout le monde, même quand quelque chose ne marche pas.
