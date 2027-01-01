<!-- en: 080778ad -->
# Escolhendo um adaptador

O adaptador é o plugue que fica entre a tomada de diagnóstico do carro e o seu computador ou celular. Qual serve depende do
**carro** e do **aparelho** que você quer usar.

## A resposta curta

| Seu carro | O que serve |
|---|---|
| Quase qualquer carro: gasolina a partir de 2001 e diesel a partir de 2004 na Europa, a partir de 1996 nos EUA, [Japão, China e Coreia](Vehicles-and-coverage.md#japan-china-and-korea) alguns anos depois | um adaptador **ELM327** por USB, Bluetooth ou Wi-Fi, ou um **OBDLink** |
| VW, Audi, Seat e Skoda de cerca de 1990 a 2004 | um **cabo KKL** (VAG 409.1), de preferência com chip FTDI: ele alcança todas as centrais |
| BMW e Mini a partir da série F (cerca de 2008) | um adaptador ELM327, ou um **cabo ENET** para todas as centrais |
| BMW série E, para as centrais pela K-Line | um **cabo K+DCAN** na posição K-Line, veja [Carros VW e BMW antigos](Older-VW-and-BMW-cars.md) |
| Caminhões e ônibus | um adaptador que conheça SAE J1939, ou uma interface CAN pura |

| Seu aparelho | O que funciona |
|---|---|
| Windows | tudo desta página |
| Linux, macOS | tudo, menos J2534; no macOS prefira USB, Wi-Fi ou Bluetooth LE |
| Android | Wi-Fi, Bluetooth clássico, Bluetooth LE e adaptadores USB com cabo OTG; cabos KKL com adaptador OTG só para leitura (novo na 0.36, ainda não testado num carro), interfaces CAN e ENET só por Wi-Fi |
| iPhone, iPad | **somente adaptadores Bluetooth LE e Wi-Fi**, também interfaces CAN e ENET por Wi-Fi, e o OBDLink MX+ |

A tabela completa está em [Adaptadores e sistemas](Adapters-and-systems.md).

## ELM327: USB, Bluetooth ou Wi-Fi?

- **USB** é o mais confiável: sem pareamento e sem rádio. Primeira escolha para um notebook.
- **Bluetooth LE** não precisa de pareamento e é o único Bluetooth que o iPhone libera para qualquer app.
- **Bluetooth clássico** é o que a maioria dos plugues baratos tem. Ele é pareado uma vez com um PIN, geralmente `1234` ou `0000`.
- **Wi-Fi** funciona em qualquer lugar sem driver, mas o aparelho fica sem internet enquanto está na rede do adaptador.

## Cuidado com os clones

Muitos adaptadores baratos dizem ser versão 1.5 ou 2.1, mas só conhecem os comandos de uma bem mais antiga. Muitas vezes isso
basta para o motor. Quando algo estranho acontece, a página **Adaptador** no modo Profissional testa o que o seu consegue fazer de
verdade: ela compara o que o adaptador *informa* com o modo como ele *se comporta*. O Caruspex nunca grava nada no adaptador.

<img src="../screenshot-adapter.png" alt="Teste do adaptador comparando a versão informada com a real" width="700">

## Quando um OBDLink vale a pena

Os adaptadores OBDLink têm um chip STN que sabe tudo o que um ELM327 faz e mais. Com ele, o Caruspex pede até 24 valores ao vivo
de uma vez em vez de 6, e alguns modelos alcançam as redes extras de carroceria da Ford (MS-CAN) e da General Motors (SW-CAN).

> Em um iPhone, a versão do TestFlight pode usar o **OBDLink MX+**, mas isso ainda não foi testado com um de verdade. O **OBDLink LX não funciona com um iPhone no Caruspex**, porque usa Bluetooth clássico. O OBDLink CX usa Bluetooth LE.

## O que não funciona

- Interfaces "HEX-USB" com firmware próprio: elas não deixam a K-Line passar.
- O modo D-CAN dos cabos K+DCAN. O Caruspex usa apenas o modo K-Line desses cabos.

A seguir: [Primeira conexão](First-connection.md).
