<!-- en: 080778ad -->
# Elegir un adaptador

El adaptador es el conector entre la toma de diagnosis del coche y tu ordenador o móvil. Cuál te sirve depende del
**coche** y del **aparato** que quieras usar.

## La respuesta corta

| Tu coche | Qué te sirve |
|---|---|
| Casi cualquier coche: gasolina desde 2001 y diésel desde 2004 en Europa, desde 1996 en EE. UU., [Japón, China y Corea](Vehicles-and-coverage.md#japan-china-and-korea) unos años después | un adaptador **ELM327** por USB, Bluetooth o Wi-Fi, o un **OBDLink** |
| VW, Audi, Seat y Skoda de 1990 a 2004 aproximadamente | un **cable KKL** (VAG 409.1), mejor con chip FTDI: llega a todas las unidades de control |
| BMW y Mini a partir de la serie F (2008 aproximadamente) | un adaptador ELM327, o un **cable ENET** para todas las unidades de control |
| BMW serie E, para las unidades de control por la línea K | un **cable K+DCAN** en posición línea K, consulta [VW y BMW antiguos](Older-VW-and-BMW-cars.md) |
| Camiones y autobuses | un adaptador que entienda SAE J1939, o una interfaz CAN directa |

| Tu aparato | Qué funciona |
|---|---|
| Windows | todo lo de esta página |
| Linux, macOS | todo menos J2534; en macOS es preferible USB, Wi-Fi o Bluetooth LE |
| Android | Wi-Fi, Bluetooth clásico, Bluetooth LE y adaptadores USB con un cable OTG; cables KKL con un adaptador OTG solo para leer (nuevo en 0.36, aún sin probar en un coche), interfaces CAN y ENET solo por Wi-Fi |
| iPhone, iPad | **solo adaptadores Bluetooth LE y Wi-Fi**, también interfaces CAN y ENET por Wi-Fi, y el OBDLink MX+ |

La tabla completa está en [Adaptadores y sistemas](Adapters-and-systems.md).

## ELM327: ¿USB, Bluetooth o Wi-Fi?

- **USB** es lo más fiable: sin emparejamiento y sin radio. La primera opción para un portátil.
- **Bluetooth LE** no necesita emparejamiento y es el único Bluetooth que un iPhone abre a cualquier app.
- **Bluetooth clásico** es el que llevan la mayoría de adaptadores baratos. Se empareja una vez con un PIN, normalmente `1234` o `0000`.
- **Wi-Fi** funciona en todas partes sin controlador, pero el aparato se queda sin internet mientras está en la red del adaptador.

## Cuidado con los clones

Muchos adaptadores baratos dicen ser la versión 1.5 o 2.1, pero solo conocen los comandos de una mucho más antigua. A menudo
basta para el motor. Cuando ocurra algo raro, la página **Adaptador** del modo Profesional prueba de qué es capaz de verdad el tuyo:
compara lo que el adaptador *dice ser* con cómo *se comporta*. Caruspex nunca escribe nada en el adaptador.

<img src="../screenshot-adapter.png" alt="Prueba del adaptador que compara la versión declarada con la real" width="700">

## Cuándo merece la pena un OBDLink

Los adaptadores OBDLink tienen un chip STN que sabe todo lo que sabe un ELM327 y más. Con él, Caruspex pide hasta 24 valores en vivo de
una vez en lugar de 6, y algunos modelos llegan a las redes de carrocería adicionales de Ford (MS-CAN) y General Motors (SW-CAN).

> En un iPhone, la versión de TestFlight puede usar el **OBDLink MX+**, pero aún no se ha probado con uno real. El **OBDLink LX no funciona con un iPhone en Caruspex**, porque usa Bluetooth clásico. El OBDLink CX usa Bluetooth LE.

## Lo que no funciona

- Las interfaces "HEX-USB" con firmware propio: no dejan pasar la línea K.
- El modo D-CAN de los cables K+DCAN. Caruspex usa solo el modo línea K de estos cables.

Siguiente: [Primera conexión](First-connection.md).
