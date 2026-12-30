# Caruspex en iPhone y iPad

La app es gratuita y está en pruebas con TestFlight de Apple. Todavía no está en el App Store.

[Unirse en TestFlight](https://testflight.apple.com/join/R3R5avF2)

## Cómo conseguirla

1. Instala [TestFlight](https://apps.apple.com/app/testflight/id899247664), la app gratuita de Apple. Caruspex necesita iOS 15 o posterior.
2. Abre [la invitación](https://testflight.apple.com/join/R3R5avF2) en el mismo dispositivo e instala Caruspex desde ahí.
3. Inicia Caruspex. El coche de demostración incluido funciona sin adaptador.

Las versiones nuevas llegan por TestFlight. Cada versión de prueba funciona 90 días.

## Qué adaptadores sirven

| Funciona | No funciona |
|---|---|
| Bluetooth LE, por ejemplo Vgate iCar Pro BLE, OBDLink CX, Veepeak BLE | Bluetooth clásico: conectores baratos con PIN, OBDLink LX |
| Adaptadores Wi-Fi | Cables USB, KKL y de red |
| OBDLink MX+, aún no probado con uno real, ver abajo | |

iOS pregunta una vez por Bluetooth y otra por la red local. Según el adaptador, Caruspex necesita uno de los dos permisos.

No enlaces el adaptador en los ajustes de iOS, Caruspex lo encuentra solo. Solo el OBDLink CX y el WiCAN piden enlazarse.

La excepción es el **OBDLink MX+**: empareja primero el adaptador en los ajustes del iPhone, en Bluetooth, y después búscalo en Caruspex. La versión de TestFlight puede usarlo, pero nadie lo ha probado todavía con un MX+ real. Los forks y las versiones que compiles tú no pueden usarlo: para eso tendrías que preguntar tú a OBDLink.

Hasta ahora la app se ha conectado a un coche real con un iPhone, por Bluetooth LE. Un [informe de prueba](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) ayuda a todos, también cuando algo no funciona.
