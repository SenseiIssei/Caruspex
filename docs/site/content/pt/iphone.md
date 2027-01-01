# Caruspex no iPhone e no iPad

O aplicativo é gratuito e está em teste pelo TestFlight da Apple. Ainda não está na App Store.

[Participar no TestFlight](https://testflight.apple.com/join/R3R5avF2)

## Como instalar

1. Instale o [TestFlight](https://apps.apple.com/app/testflight/id899247664), o aplicativo gratuito da Apple. O Caruspex precisa do iOS 15 ou mais novo.
2. Abra [o convite](https://testflight.apple.com/join/R3R5avF2) no mesmo aparelho e instale o Caruspex por ali.
3. Abra o Caruspex. O carro de demonstração incluído funciona sem adaptador.

As versões novas chegam pelo TestFlight. Cada versão de teste funciona por 90 dias.

## Quais adaptadores servem

| Funciona | Não funciona |
|---|---|
| Bluetooth LE, por exemplo Vgate iCar Pro BLE, OBDLink CX, Veepeak BLE | Bluetooth clássico: conectores baratos com PIN, OBDLink LX |
| Adaptadores Wi-Fi | Cabos USB, KKL e de rede |
| OBDLink MX+, ainda não testado com um de verdade, veja abaixo | |

O iOS pergunta uma vez pelo Bluetooth e uma vez pela rede local. Dependendo do adaptador, o Caruspex precisa de um dos dois.

Não emparelhe o adaptador nos ajustes do iOS, o Caruspex o encontra sozinho. Só o OBDLink CX e o WiCAN pedem emparelhamento.

A exceção é o **OBDLink MX+**: faça primeiro o pareamento nos ajustes do iPhone, em Bluetooth, e depois procure por ele no Caruspex. A versão do TestFlight pode usá-lo, mas ninguém testou ainda com um MX+ de verdade. Forks e versões que você mesmo compila não podem usá-lo: para isso você teria que pedir à OBDLink.

Até agora o aplicativo se conectou a um carro real com um iPhone, por Bluetooth LE. Um [relatório de teste](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) ajuda todo mundo, mesmo quando algo não funciona.
