<!-- en: 080778ad -->
# Wybór adaptera

Adapter to wtyczka między gniazdem diagnostycznym auta a twoim komputerem lub telefonem. Który pasuje, zależy od
**auta** i od **urządzenia**, którego chcesz używać.

## Krótka odpowiedź

| Twoje auto | Co pasuje |
|---|---|
| Prawie każde auto: w Europie benzynowe od 2001 i diesle od 2004 roku, w USA od 1996, [Japonia, Chiny i Korea](Vehicles-and-coverage.md#japan-china-and-korea) kilka lat później | adapter **ELM327** na USB, Bluetooth lub Wi-Fi albo **OBDLink** |
| VW, Audi, Seat i Skoda z lat około 1990 do 2004 | **kabel KKL** (VAG 409.1), najlepiej z układem FTDI: dociera do każdego sterownika |
| BMW i Mini od serii F (około 2008) | adapter ELM327 albo **kabel ENET**, żeby dotrzeć do każdego sterownika |
| BMW serii E, sterowniki przez linię K | **kabel K+DCAN** w położeniu K-line, zobacz [Starsze auta VW i BMW](Older-VW-and-BMW-cars.md) |
| Ciężarówki i autobusy | adapter znający SAE J1939 albo surowy interfejs CAN |

| Twoje urządzenie | Co działa |
|---|---|
| Windows | wszystko z tej strony |
| Linux, macOS | wszystko oprócz J2534; na macOS lepiej USB, Wi-Fi lub Bluetooth LE |
| Android | Wi-Fi, klasyczny Bluetooth, Bluetooth LE i adaptery USB na kablu OTG; kable KKL przez adapter OTG tylko do odczytu (nowość w 0.36, jeszcze niesprawdzone w aucie), interfejsy CAN i ENET tylko przez Wi-Fi |
| iPhone, iPad | **tylko adaptery Bluetooth LE i Wi-Fi**, także interfejsy CAN i ENET przez Wi-Fi, a także OBDLink MX+ |

Pełna tabela jest na stronie [Adaptery i systemy](Adapters-and-systems.md).

## ELM327: USB, Bluetooth czy Wi-Fi?

- **USB** jest najpewniejsze: bez parowania i bez radia. Pierwszy wybór do laptopa.
- **Bluetooth LE** nie wymaga parowania i to jedyny Bluetooth, który iPhone udostępnia każdej aplikacji.
- **Klasyczny Bluetooth** ma większość tanich wtyczek. Paruje się go raz kodem PIN, zwykle `1234` albo `0000`.
- **Wi-Fi** działa wszędzie bez sterownika, ale urządzenie nie ma internetu, gdy jest w sieci adaptera.

## Uwaga na klony

Wiele tanich adapterów podaje, że to wersja 1.5 albo 2.1, a zna tylko polecenia znacznie starszej. Do silnika to często
wystarcza. Gdy dzieje się coś dziwnego, strona **Adapter** w trybie profesjonalnym sprawdza, co twój naprawdę potrafi:
porównuje to, co adapter *podaje*, z tym, jak się *zachowuje*. Caruspex nigdy niczego nie zapisuje w adapterze.

<img src="../screenshot-adapter.png" alt="Test adaptera porównujący podaną wersję z rzeczywistą" width="700">

## Kiedy warto kupić OBDLink

Adaptery OBDLink mają układ STN, który umie wszystko to co ELM327 i więcej. Caruspex pyta nim o nawet 24 wartości na żywo naraz
zamiast 6, a niektóre modele docierają do dodatkowych sieci nadwozia Forda (MS-CAN) i General Motors (SW-CAN).

> Na iPhonie wersja z TestFlight może używać **OBDLink MX+**, ale nie sprawdzono tego jeszcze z prawdziwym. **OBDLink LX nie działa z iPhone'em w Caruspexie**, bo używa klasycznego Bluetooth. OBDLink CX używa Bluetooth LE.

## Co nie działa

- Interfejsy "HEX-USB" z własnym oprogramowaniem: nie przepuszczają linii K.
- Tryb D-CAN kabli K+DCAN. Caruspex używa w tych kablach tylko trybu linii K.

Dalej: [Pierwsze połączenie](First-connection.md).
