<!-- en: bf9a6848 -->
# Móviles y tabletas

La app del móvil es el mismo programa que en el ordenador, con un diseño para pantallas pequeñas. La app de Android ha leído algunos coches reales
por Bluetooth, consulta [Coches probados](Tested-cars.md). La app de iPhone se ha conectado hasta ahora a **un solo coche real**, por Bluetooth LE. Así que
cada informe ayuda.

## Android

Necesita Android 7 o posterior en un aparato ARM de 64 bits. Instálala como se describe en [Instalación](Installation.md#android).

| Funciona | No funciona |
|---|---|
| Wi-Fi, Bluetooth clásico, Bluetooth LE | interfaces CAN en la toma USB |
| adaptadores USB con un cable OTG (FTDI, CH340, CP210x, PL2303) | cables de red (ENET, DoIP) |
| cables KKL con un adaptador OTG, solo para leer (nuevo en 0.36, aún sin probar en un coche) | cables K+DCAN para BMW |
| interfaces CAN (SLCAN, GVRET) y adaptadores ENET con su propio Wi-Fi | medir en segundo plano, con dos excepciones, ver más abajo |
| coche de demostración y grabaciones | |

- **Permiso**: Android 12 y posteriores piden acceso a los *dispositivos cercanos*. Sin él no se puede llegar a ningún adaptador Bluetooth.
  Si lo denegaste, concédelo en los ajustes de Android de la app.
- **Ubicación**: hasta Android 11, el sistema solo muestra dispositivos Bluetooth nuevos cuando la app puede usar la ubicación y la
  ubicación está activada. Caruspex no lee dónde estás. Los adaptadores ya emparejados funcionan sin ella.
- **Los adaptadores Wi-Fi** no tienen internet. Si Android pregunta si quieres seguir conectado, di que sí.
- **En segundo plano**: un [ordenador de a bordo](Live-values.md#more-measuring-pages) iniciado y la
  [calibración](Garage-and-backup.md#calibration) siguen cuando cambias a otra app o apagas la pantalla. Lo indica una
  notificación silenciosa. Todas las demás páginas se detienen. **Seguir funcionando en segundo plano** en los ajustes desactiva esto.
- **Archivos**: las grabaciones y los registros están en la carpeta de documentos propia de la app. Los informes son páginas HTML.
- **Actualizaciones**: la app avisa de que hay una versión nueva y el navegador descarga la APK; ábrela para instalarla.

Las interfaces CAN y ENET por Wi-Fi hasta ahora solo se han probado con aparatos simulados, tanto en Android como en el iPhone.

## iPhone y iPad

La app está en pruebas mediante [TestFlight](https://testflight.apple.com/join/R3R5avF2) y **todavía no está en la App Store**.

| Funciona | No funciona |
|---|---|
| adaptadores Bluetooth LE, por ejemplo Vgate iCar Pro BLE, vLinker con LE, OBDLink CX, Veepeak BLE, Kingbolen Ediag Elite (este confirmado en un coche) | Bluetooth clásico: adaptadores baratos con PIN, **OBDLink LX** |
| adaptadores Wi-Fi | USB, cables KKL y de red, interfaces CAN con cable |
| interfaces CAN (SLCAN, GVRET) y adaptadores ENET con su propio Wi-Fi | |
| coche de demostración y grabaciones | |
| OBDLink MX+, aún no probado con uno real, ver abajo | |

- iOS pregunta una vez por el **Bluetooth** y otra por la **red local**. Se necesitan ambos, según el adaptador.
- **ENET por Wi-Fi**: escribe la dirección del coche. En un iPhone, una app no puede buscarlo en la red.
- No emparejes el adaptador en los ajustes de iOS. Los adaptadores Bluetooth LE se encuentran dentro de la app. El OBDLink CX y el
  [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) piden emparejamiento al conectar.
- La excepción es el **OBDLink MX+**: empareja primero el adaptador en los ajustes del iPhone, en Bluetooth, y después búscalo en Caruspex. La versión de TestFlight puede usarlo, pero nadie lo ha probado todavía con un MX+ real. Los forks y las versiones que compiles tú no pueden usarlo: para eso tendrías que preguntar tú a OBDLink.
- Los archivos están en la app Archivos, en "En mi iPhone", "Caruspex".

## Ayudar con una prueba

Hay una hoja de prueba de cinco minutos para [Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes) y para
[iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes).
