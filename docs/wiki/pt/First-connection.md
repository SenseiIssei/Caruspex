<!-- en: 3b5147e8 -->
# Primeira conexão

Você precisa do carro, de um [adaptador](Choosing-an-adapter.md) e de uns cinco minutos. Sem carro por perto? Use o
[carro de demonstração](Demo-car.md).

## Passo a passo

1. **Encontre a tomada.** Ela fica ao alcance do motorista, geralmente embaixo do painel, perto da coluna de direção. O assistente
   de configuração mostra um desenho; para {{sockets}} gerações de modelos ele conhece o local exato. O desenho mostra sempre um carro com o
   volante do lado esquerdo. Se o seu for do lado direito, procure desse lado.
2. **Conecte o adaptador.**
3. **Ligue a ignição.** O motor pode estar funcionando, mas não precisa.
4. No Caruspex, abra **Conectar** e aperte **Procurar adaptadores**. O Caruspex lista o que encontrou no USB e no Bluetooth.
5. **Clique no seu adaptador.** O Caruspex tenta os protocolos do carro um após o outro.

<img src="../screenshot-connect.png" alt="A página Conectar" width="700">

Na primeira vez que o programa abre, um assistente guia você pelos mesmos passos. Dá para pular qualquer um deles, e o assistente
pode ser aberto de novo pelas configurações e pela página Conectar.

## Conforme o tipo de adaptador

| Adaptador | O que fazer |
|---|---|
| USB | Ligue no computador; deixe a porta no automático. |
| Bluetooth LE | Procure e escolha. Sem pareamento, com duas exceções: o OBDLink CX só aceita um aparelho novo nos primeiros cinco minutos depois de ser conectado, e o [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) pede seis dígitos. |
| Bluetooth clássico | No computador, pareie antes nas configurações do sistema; o PIN geralmente é `1234` ou `0000`. No iPhone, isso só funciona com o OBDLink MX+, veja [Celulares e tablets](Phones-and-tablets.md#iphone-and-ipad). |
| Wi-Fi | Primeiro entre na rede do adaptador. A maioria usa o endereço `192.168.0.10` e a porta `35000`, que já vêm preenchidos. Deixe como está, assim o Caruspex também tenta outros endereços conhecidos nessa rede. |
| ENET ou DoIP | Conecte o cabo, espere até um minuto por um endereço automático, escolha **Cabo de rede** e deixe o campo vazio. |
| ENET com Wi-Fi próprio | Entre na rede dele. No telefone escolha **ENET por Wi-Fi**, no computador **Cabo de rede**. No iPhone, digite o endereço do carro. |
| Interface CAN | Escolha **Interface CAN**, selecione o dispositivo e 500 kbit/s. [Alguns adaptadores](Adapters-and-systems.md#can-sticks-listen-first) escutam primeiro e adotam a taxa de bits do carro. |
| Interface CAN com Wi-Fi | Entre na rede dela, escolha **Interface CAN por Wi-Fi** e confira o endereço. A maioria usa `192.168.4.1:23`. |
| Cabo KKL | Tem páginas próprias no modo Profissional, veja [Carros VW e BMW antigos](Older-VW-and-BMW-cars.md). |

Se o Caruspex não conhece o nome de um dispositivo Bluetooth, ele pergunta se é o seu adaptador OBD. Diga que sim só se for o que está
na tomada. Lâmpadas e impressoras por perto também podem aparecer na lista.

## O que acontece depois de conectar

O Caruspex lê o VIN e diz qual carro é. Quando vários modelos se encaixam, ele pergunta. O carro ganha sua entrada na
[garagem](Garage-and-backup.md), também [sem VIN](Garage-and-backup.md#cars-without-a-vin), e o Caruspex lembra o adaptador, a porta e o protocolo, então da próxima vez é mais rápido.

Depois aperte **Ler tudo** na página inicial. Ele lê o carro, as falhas e cada central, uma por vez. Só lê, não muda nada.
Se uma etapa não recebe resposta, depois de um tempo ele passa para a próxima. No final você pode criar um relatório de teste, que deixa de fora o VIN e a placa.

## Bons próximos passos

- [Falhas e o que fazer](Faults-and-what-to-do.md)
- [Verificação de saúde](Health-check.md)
- [Como se orientar no app](Finding-your-way-around.md)

## Se não conectar

O Caruspex mostra uma pequena lista de verificação com o que já descobriu. Os motivos mais comuns são a ignição desligada, um
driver USB faltando e outro programa que está ocupando o adaptador. Mais em [Solução de problemas](Troubleshooting.md).
