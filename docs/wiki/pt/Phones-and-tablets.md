<!-- en: bf9a6848 -->
# Celulares e tablets

O app de celular é o mesmo programa do computador, com um layout para telas pequenas. O app para Android já leu alguns carros de verdade
por Bluetooth, veja [Carros testados](Tested-cars.md). O app para iPhone se conectou até agora a **um único carro de verdade**, por Bluetooth LE. Então
todo relatório ajuda.

## Android

Precisa de Android 7 ou mais novo em um aparelho ARM de 64 bits. Instale como descrito em [Instalação](Installation.md#android).

| Funciona | Não funciona |
|---|---|
| Wi-Fi, Bluetooth clássico, Bluetooth LE | interfaces CAN na entrada USB |
| adaptadores USB com cabo OTG (FTDI, CH340, CP210x, PL2303) | cabos de rede (ENET, DoIP) |
| cabos KKL com adaptador OTG, só para leitura (novo na 0.36, ainda não testado num carro) | cabos K+DCAN para BMW |
| interfaces CAN (SLCAN, GVRET) e adaptadores ENET com Wi-Fi próprio | medição em segundo plano, com duas exceções, veja abaixo |
| carro de demonstração e gravações | |

- **Permissão**: o Android 12 e mais novos pedem acesso a *dispositivos por perto*. Sem isso, nenhum adaptador Bluetooth pode ser
  alcançado. Se você recusou, permita nas configurações do app no Android.
- **Localização**: até o Android 11, o sistema só mostra novos dispositivos Bluetooth quando o app pode usar a localização e ela
  está ligada. O Caruspex não lê onde você está. Adaptadores já pareados funcionam sem isso.
- **Adaptadores Wi-Fi** não têm internet. Se o Android perguntar se deve continuar conectado, responda sim.
- **Em segundo plano**: um [computador de bordo](Live-values.md#more-measuring-pages) iniciado e a
  [calibração](Garage-and-backup.md#calibration) continuam quando você troca para outro app ou desliga a tela. Uma notificação
  silenciosa mostra isso. Todas as outras páginas param. **Continuar funcionando em segundo plano** nas configurações desliga isso.
- **Arquivos**: gravações e registros ficam na pasta de documentos do próprio app. Os relatórios são páginas HTML.
- **Atualizações**: o app mostra que há uma nova versão e o navegador baixa o APK; abra-o para instalar.

As interfaces CAN e ENET por Wi-Fi até agora só foram testadas com aparelhos simulados, no Android e no iPhone.

## iPhone e iPad

O app está em teste pelo [TestFlight](https://testflight.apple.com/join/R3R5avF2) e **ainda não está na App Store**.

| Funciona | Não funciona |
|---|---|
| adaptadores Bluetooth LE, por exemplo Vgate iCar Pro BLE, vLinker com LE, OBDLink CX, Veepeak BLE, Kingbolen Ediag Elite (este confirmado em um carro) | Bluetooth clássico: plugues baratos com PIN, **OBDLink LX** |
| adaptadores Wi-Fi | cabos USB, KKL e de rede, interfaces CAN com cabo |
| interfaces CAN (SLCAN, GVRET) e adaptadores ENET com Wi-Fi próprio | |
| carro de demonstração e gravações | |
| OBDLink MX+, ainda não testado com um de verdade, veja abaixo | |

- O iOS pede uma vez o **Bluetooth** e uma vez a **rede local**. Os dois são necessários, dependendo do adaptador.
- **ENET por Wi-Fi**: digite o endereço do carro. No iPhone, um app não pode procurá-lo na rede.
- Não pareie o adaptador nos ajustes do iOS. Adaptadores Bluetooth LE são encontrados dentro do app. O OBDLink CX e o
  [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) pedem pareamento quando você conecta.
- A exceção é o **OBDLink MX+**: faça primeiro o pareamento nos ajustes do iPhone, em Bluetooth, e depois procure por ele no Caruspex. A versão do TestFlight pode usá-lo, mas ninguém testou ainda com um MX+ de verdade. Forks e versões que você mesmo compila não podem usá-lo: para isso você teria que pedir à OBDLink.
- Os arquivos ficam no app Arquivos, em "No Meu iPhone", "Caruspex".

## Ajudando com um teste

Há um roteiro de teste de cinco minutos para [Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes) e para
[iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes).
