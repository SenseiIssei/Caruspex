<!-- en: 46830762 -->
# Adaptadores e sistemas

## O que funciona onde

| Adaptador | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 ou OBDLink por USB | sim | sim | sim | sim, com cabo OTG | não |
| Bluetooth LE | sim | sim | sim | sim | sim |
| Bluetooth clássico | sim | sim | só se o macOS oferecer uma porta serial | sim | não |
| Wi-Fi | sim | sim | sim | sim | sim |
| Cabo KKL e K+DCAN (K-Line) | sim | sim | sim | não | não |
| Cabo ENET (BMW, Mini), DoIP | sim | sim | sim | não | não |
| Adaptadores USB SLCAN | sim | sim | sim | não | não |
| SocketCAN | não | sim | não | não | não |
| J2534 PassThru | sim | não | não | não | não |
| PEAK PCAN, Kvaser com o driver do fabricante | sim | como SocketCAN | não | não | não |

"Sim" significa que o Caruspex dá suporte. O que foi realmente testado com um carro está em [Carros testados](Tested-cars.md).

## O que cada um consegue fazer

| Adaptador | Motor (OBD-II) | Todas as centrais | Carros antigos do grupo VW | Velocidade |
|---|---|---|---|---|
| ELM327 | sim | maioria dos carros a partir de cerca de 2008 | não | razoável |
| OBDLink (chip STN) | sim | sim, alguns alcançam também as redes de carroceria da Ford e da GM | não | boa |
| Cabo KKL | não | grupo VW de cerca de 1990 a 2004 | sim | lenta, como o carro |
| ENET, DoIP | sim | sim | não | muito boa |
| Interface CAN | sim | sim, também VW TP 2.0 | só por J2534 | muito boa |

## Configurando cada tipo

O site tem uma página por tipo, com drivers, dicas e problemas típicos:

- [ELM327 por USB](https://senseiissei.github.io/Caruspex/en/elm327-usb.html), [por Bluetooth](https://senseiissei.github.io/Caruspex/en/elm327-bluetooth.html), [por Wi-Fi](https://senseiissei.github.io/Caruspex/en/elm327-wifi.html)
- [OBDLink e chips STN](https://senseiissei.github.io/Caruspex/en/obdlink-stn.html)
- [Cabo KKL](https://senseiissei.github.io/Caruspex/en/kkl.html), [cabo K+DCAN](https://senseiissei.github.io/Caruspex/en/kdcan.html)
- [ENET](https://senseiissei.github.io/Caruspex/en/enet.html), [DoIP](https://senseiissei.github.io/Caruspex/en/doip.html)
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## Limites conhecidos

- **OBDLink MX+ e LX em um iPhone**: não é possível. Eles usam Bluetooth clássico, que a Apple só libera para fabricantes aprovados.
- **K+DCAN**: somente o modo K-Line, não o D-CAN.
- **CAN FD**: somente por SocketCAN e J2534.
- **J2534**: testado com um driver simulado, ainda não com um aparelho de verdade.
- **OBDLink**: um passou no teste do adaptador. Pedidos agrupados e as redes extras ainda não foram confirmados em um carro.
- **Vários programas ao mesmo tempo**: um adaptador atende só um. Feche outros programas de diagnóstico e apps de celular.
