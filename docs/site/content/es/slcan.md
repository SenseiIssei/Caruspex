# SLCAN (Lawicel)

SLCAN es un protocolo de texto sencillo por puerto serie para memorias CAN: CANable con el firmware slcan, USBtin, Lawicel CANUSB y muchos dispositivos caseros. Funciona en Windows, Linux y macOS.

## Conectar

1. Conecta la memoria al ordenador y, con un cable, a la toma OBD: CAN high en el pin 6, CAN low en el pin 14, masa en los pines 4 y 5.
2. En la página **Conectar** elige **Interfaz CAN**. Las memorias SLCAN se encuentran con la búsqueda automática de puertos y aparecen en la lista.
3. Elige la velocidad (500 kbit/s para OBD por CAN) y conecta. La memoria primero escucha y toma la velocidad que oye en el bus.

## Qué funciona

Como con cualquier interfaz CAN en bruto: OBD, todas las unidades de control por UDS, la búsqueda en paralelo de unidades de control, VW TP 2.0 y escuchar valores difundidos en el bus. CAN FD no es posible por SLCAN.

## Consejos

- Una CANable con firmware candleLight no tiene puerto serie. En Windows y macOS aparece en la lista con su propio nombre y no necesita controlador; en Linux aparece como interfaz [SocketCAN](socketcan.md).
- Las placas con GVRET (Macchina M2 y A0, ESP32RET) funcionan igual por USB. Por Wi-Fi elige **Interfaz CAN por Wi-Fi**, también desde el móvil.
- Hasta ahora candleLight y GVRET solo se han probado con dispositivos simulados, no con uno real.
- La memoria no necesita resistencia de terminación en la toma OBD, el coche ya tiene la suya.

## Línea de comandos

```
caruspex_cli read --can slcan:COM5@500000
caruspex_cli read --can slcan:/dev/ttyACM0@500000
caruspex_cli read --can gsusb:@500000
caruspex_cli read --can net:192.168.4.1:23@500000
```
