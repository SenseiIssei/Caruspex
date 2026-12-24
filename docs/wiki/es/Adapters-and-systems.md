<!-- en: 46830762 -->
# Adaptadores y sistemas

## Qué funciona dónde

| Adaptador | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 u OBDLink por USB | sí | sí | sí | sí, con un cable OTG | no |
| Bluetooth LE | sí | sí | sí | sí | sí |
| Bluetooth clásico | sí | sí | solo si macOS ofrece un puerto serie | sí | no |
| Wi-Fi | sí | sí | sí | sí | sí |
| Cable KKL y K+DCAN (línea K) | sí | sí | sí | no | no |
| Cable ENET (BMW, Mini), DoIP | sí | sí | sí | no | no |
| Adaptadores SLCAN | sí | sí | sí | no | no |
| SocketCAN | no | sí | no | no | no |
| J2534 PassThru | sí | no | no | no | no |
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
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## Límites conocidos

- **OBDLink MX+ y LX en un iPhone**: no es posible. Usan Bluetooth clásico, que Apple solo abre a fabricantes autorizados.
- **K+DCAN**: solo el modo línea K, no D-CAN.
- **CAN FD**: solo por SocketCAN y J2534.
- **J2534**: probado contra un controlador simulado, todavía no con un aparato real.
- **OBDLink**: uno ha superado la prueba del adaptador. Las peticiones agrupadas y las redes adicionales todavía no están confirmadas en un coche.
- **Varios programas a la vez**: un adaptador solo atiende a uno. Cierra los demás programas de diagnóstico y apps del móvil.
