<!-- en: 0dab13ce -->
# Móviles y tabletas

La app del móvil es el mismo programa que en el ordenador, con un diseño para pantallas pequeñas. **Ni la app de Android ni la de
iPhone se han confirmado todavía con un adaptador real en un coche real**, así que cada informe ayuda.

## Android

Necesita Android 7 o posterior en un aparato ARM de 64 bits. Instálala como se describe en [Instalación](Installation.md#android).

| Funciona | No funciona |
|---|---|
| Wi-Fi, Bluetooth clásico, Bluetooth LE | cables KKL e interfaces CAN |
| adaptadores USB con un cable OTG (FTDI, CH340, CP210x, PL2303) | cables de red (ENET, DoIP) |
| coche de demostración y grabaciones | medir en segundo plano |

- **Permiso**: Android 12 y posteriores piden acceso a los *dispositivos cercanos*. Sin él no se puede llegar a ningún adaptador Bluetooth.
  Si lo denegaste, concédelo en los ajustes de Android de la app.
- **Ubicación**: hasta Android 11, el sistema solo muestra dispositivos Bluetooth nuevos cuando la app puede usar la ubicación y la
  ubicación está activada. Caruspex no lee dónde estás. Los adaptadores ya emparejados funcionan sin ella.
- **Los adaptadores Wi-Fi** no tienen internet. Si Android pregunta si quieres seguir conectado, di que sí.
- **Archivos**: las grabaciones y los registros están en la carpeta de documentos propia de la app. Los informes son páginas HTML.
- **Actualizaciones**: la app avisa de que hay una versión nueva y abre la página de versiones.

## iPhone y iPad

La app está en pruebas mediante TestFlight y **todavía no está en la App Store**.

| Funciona | No funciona |
|---|---|
| adaptadores Bluetooth LE, por ejemplo Vgate iCar Pro BLE, vLinker con LE, OBDLink CX, Veepeak BLE | Bluetooth clásico: adaptadores baratos con PIN, **OBDLink MX+ y LX** |
| adaptadores Wi-Fi | USB, cables KKL y de red, interfaces CAN |
| coche de demostración y grabaciones | |

- iOS pregunta una vez por el **Bluetooth** y otra por la **red local**. Se necesitan ambos, según el adaptador.
- No emparejes el adaptador en los ajustes de iOS. Los adaptadores Bluetooth LE se encuentran dentro de la app. Solo el OBDLink CX pide
  emparejamiento.
- Los archivos están en la app Archivos, en "En mi iPhone", "Caruspex".

## Ayudar con una prueba

Hay una hoja de prueba de cinco minutos para [Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes) y para
[iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes).
