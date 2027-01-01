<!-- en: 9e3b9051 -->
# Adaptadores y sistemas

## Qué funciona dónde

| Adaptador | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 u OBDLink por USB | sí | sí | sí | sí, con un cable OTG | no |
| Bluetooth LE | sí | sí | sí | sí | sí |
| Bluetooth clásico | sí | sí | solo si macOS ofrece un puerto serie | sí | no |
| Wi-Fi | sí | sí | sí | sí | sí |
| Cable KKL (línea K) | sí | sí | sí | solo lectura, con un cable OTG | no |
| Cable K+DCAN (línea K) | sí | sí | sí | no | no |
| Cable ENET (BMW, Mini), DoIP | sí | sí | sí | no | no |
| Adaptador ENET con su propio Wi-Fi | sí | sí | sí | sí | sí |
| SLCAN y GVRET por USB | sí | sí | sí | no | no |
| SLCAN y GVRET por Wi-Fi | sí | sí | sí | sí | sí |
| Adaptadores candleLight (CANable, CANtact) | sí, sin controlador | como SocketCAN | sí, sin controlador | no | no |
| SocketCAN | no | sí | no | no | no |
| J2534 PassThru | sí | no | no | no | no |
| Adaptador OpenDIAG (USB o Bluetooth LE) | sí | sí | sí | sí, con cable OTG | solo Bluetooth LE |
| PEAK PCAN, Kvaser con el controlador del fabricante | sí | como SocketCAN | no | no | no |

"Sí" significa que Caruspex lo admite. Lo que de verdad se ha probado con un coche está en [Coches probados](Tested-cars.md).

## Qué puede hacer cada uno

| Adaptador | Motor (OBD-II) | Todas las unidades de control | Coches antiguos del grupo VW | Velocidad |
|---|---|---|---|---|
| ELM327 | sí | la mayoría de coches desde 2008 aproximadamente | no | aceptable |
| OBDLink (chip STN) | sí | sí, algunos llegan además a las redes de carrocería de Ford y GM | no | buena |
| Cable KKL | no | grupo VW de 1990 a 2004 aproximadamente | sí | lenta, como el coche |
| ENET, DoIP | sí | sí | no | muy buena |
| Interfaz CAN | sí | sí, también VW TP 2.0 | solo por J2534 | muy buena |

## Cómo configurar cada tipo

El sitio web tiene una página por cada tipo, con controladores, consejos y problemas habituales:

- [ELM327 por USB](https://senseiissei.github.io/Caruspex/en/elm327-usb.html), [por Bluetooth](https://senseiissei.github.io/Caruspex/en/elm327-bluetooth.html), [por Wi-Fi](https://senseiissei.github.io/Caruspex/en/elm327-wifi.html)
- [OBDLink y chips STN](https://senseiissei.github.io/Caruspex/en/obdlink-stn.html)
- [Cable KKL](https://senseiissei.github.io/Caruspex/en/kkl.html), [cable K+DCAN](https://senseiissei.github.io/Caruspex/en/kdcan.html)
- [ENET](https://senseiissei.github.io/Caruspex/en/enet.html), [DoIP](https://senseiissei.github.io/Caruspex/en/doip.html)
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN, GVRET y candleLight](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## Los adaptadores CAN primero escuchan

Al principio, los adaptadores SLCAN, GVRET y candleLight solo escuchan. Caruspex toma la velocidad de bits que oye en el bus y
no envía nada antes de conocerla. Esto vale también para los camiones.

- Cuando el bus está en silencio, la búsqueda automática no envía nada y lo dice. Entonces el botón **Conectar a 500 kbit/s**
  pregunta al coche a la velocidad de casi todos los coches.
- J2534, PCAN, Kvaser y SocketCAN no pueden hacer esto aquí. Se abren con la velocidad de bits que hayas elegido.

## WiCAN y WiCAN PRO

Por Wi-Fi, el WiCAN PRO funciona tal como viene: conéctate a su red y deja la dirección en Caruspex como está. En el WiCAN, el
protocolo de sus propios ajustes tiene que ser `elm327`.

El Bluetooth LE viene desactivado en los dos cuando son nuevos, y requiere más pasos:

1. Activa el Bluetooth en los ajustes del adaptador. El WiCAN PRO exige una clave de acceso propia de seis cifras.
2. En el WiCAN PRO, añade ahí además una conexión entre el chip OBD y el Bluetooth.
3. Al conectar, tu aparato te pide las seis cifras. Sin ellas, el adaptador no responde. Un WiCAN PRO solo acepta un aparato
   nuevo durante los cinco minutos posteriores a activar el Bluetooth o pulsar su botón.

En un iPhone y en un ordenador, Caruspex espera hasta 30 segundos por esas cifras. Los pasos salen del
[manual del fabricante](https://docs.meatpi.com/). No lo he probado con un WiCAN real.

## Límites conocidos

- **OBDLink MX+ en un iPhone**: solo con la versión de TestFlight y aún no probado con uno real, consulta [Móviles y tabletas](Phones-and-tablets.md#iphone-and-ipad).
- **OBDLink LX en un iPhone**: no es posible. Usa Bluetooth clásico, que Apple solo abre a adaptadores autorizados.
- **K+DCAN**: solo el modo línea K, no D-CAN.
- **CAN FD**: solo por SocketCAN, J2534 y candleLight.
- **candleLight, GVRET y ENET por Wi-Fi**: solo probados con aparatos simulados, no con reales.
- **Cable KKL en un teléfono Android**: aún sin probar en un teléfono ni en un coche, por eso solo lee.
- **J2534**: probado contra un controlador simulado, todavía no con un aparato real.
- **OBDLink**: uno ha superado la prueba del adaptador. Las peticiones agrupadas y las redes adicionales todavía no están confirmadas en un coche.
- **Varios programas a la vez**: un adaptador solo atiende a uno. Cierra los demás programas de diagnóstico y apps del móvil.
