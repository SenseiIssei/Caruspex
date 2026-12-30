<!-- en: 9e3b9051 -->
# Adaptadores e sistemas

## O que funciona onde

| Adaptador | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 ou OBDLink por USB | sim | sim | sim | sim, com cabo OTG | não |
| Bluetooth LE | sim | sim | sim | sim | sim |
| Bluetooth clássico | sim | sim | só se o macOS oferecer uma porta serial | sim | não |
| Wi-Fi | sim | sim | sim | sim | sim |
| Cabo KKL (K-Line) | sim | sim | sim | só leitura, com cabo OTG | não |
| Cabo K+DCAN (K-Line) | sim | sim | sim | não | não |
| Cabo ENET (BMW, Mini), DoIP | sim | sim | sim | não | não |
| Adaptador ENET com Wi-Fi próprio | sim | sim | sim | sim | sim |
| SLCAN e GVRET por USB | sim | sim | sim | não | não |
| SLCAN e GVRET por Wi-Fi | sim | sim | sim | sim | sim |
| Adaptadores USB candleLight (CANable, CANtact) | sim, sem driver | como SocketCAN | sim, sem driver | não | não |
| SocketCAN | não | sim | não | não | não |
| J2534 PassThru | sim | não | não | não | não |
| Adaptador OpenDIAG (USB ou Bluetooth LE) | sim | sim | sim | sim, com cabo OTG | só Bluetooth LE |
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
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN, GVRET e candleLight](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## Os adaptadores CAN escutam primeiro

No começo, os adaptadores SLCAN, GVRET e candleLight só escutam. O Caruspex adota a taxa de bits que ouve no barramento e não
envia nada antes de conhecê-la. Isso vale também para caminhões.

- Quando o barramento está em silêncio, a busca automática não envia nada e avisa. O botão **Ligar a 500 kbit/s** então
  pergunta ao carro na taxa de quase todos os carros.
- J2534, PCAN, Kvaser e SocketCAN não conseguem fazer isso aqui. Eles abrem na taxa de bits que você escolheu.

## WiCAN e WiCAN PRO

Por Wi-Fi, o WiCAN PRO funciona como vem: entre na rede dele e deixe o endereço no Caruspex como está. No WiCAN, o protocolo
nas configurações dele tem de ser `elm327`.

O Bluetooth LE vem desligado nos dois quando são novos, e exige mais passos:

1. Ligue o Bluetooth nas configurações do adaptador. O WiCAN PRO exige uma senha própria de seis dígitos.
2. No WiCAN PRO, adicione ali também uma conexão entre o chip OBD e o Bluetooth.
3. Ao conectar, seu aparelho pede os seis dígitos. Sem eles, o adaptador não responde. Um WiCAN PRO só aceita um aparelho novo
   por cinco minutos depois que o Bluetooth foi ligado ou o botão dele foi apertado.

No iPhone e no computador, o Caruspex espera até 30 segundos por esses dígitos. Os passos vêm do
[manual do fabricante](https://docs.meatpi.com/). Eu não testei com um WiCAN de verdade.

## Limites conhecidos

- **OBDLink MX+ em um iPhone**: somente com a versão do TestFlight e ainda não testado com um de verdade, veja [Celulares e tablets](Phones-and-tablets.md#iphone-and-ipad).
- **OBDLink LX em um iPhone**: não é possível. Ele usa Bluetooth clássico, que a Apple só libera para adaptadores aprovados.
- **K+DCAN**: somente o modo K-Line, não o D-CAN.
- **CAN FD**: somente por SocketCAN, J2534 e candleLight.
- **candleLight, GVRET e ENET por Wi-Fi**: testados só com aparelhos simulados, não com reais.
- **Cabo KKL num telefone Android**: ainda não testado num telefone nem num carro, por isso só lê.
- **J2534**: testado com um driver simulado, ainda não com um aparelho de verdade.
- **OBDLink**: um passou no teste do adaptador. Pedidos agrupados e as redes extras ainda não foram confirmados em um carro.
- **Vários programas ao mesmo tempo**: um adaptador atende só um. Feche outros programas de diagnóstico e apps de celular.
