<!-- en: de5d4a3d -->
# Solução de problemas

Primeiro experimente o [carro de demonstração](Demo-car.md). Se ele funcionar, o Caruspex está bem e o problema está entre o
computador e o carro.

## A verificação rápida

1. A ignição está **ligada**? Com ela desligada, a maioria das centrais fica dormindo.
2. O adaptador está encaixado até o fim? A luz dele acende?
3. Outro programa de diagnóstico ou um app de celular está usando o adaptador? Feche-o.
4. Desconecte o adaptador, espere dez segundos, conecte de novo.
5. Tente a outra ordem de protocolos nas [configurações](Settings.md#connection-and-measuring).

## O adaptador não é encontrado

### Nenhuma porta aparece

- Alguns cabos só carregam. Tente outro.
- Windows: abra o Gerenciador de Dispositivos. Em **Portas (COM e LPT)** o adaptador deve aparecer. Se estiver em *Outros
  dispositivos*, falta o driver. FTDI e CH340 geralmente vêm sozinhos; para CP210x e PL2303, pegue no site do fabricante do chip.
- Linux: seu usuário precisa estar no grupo `dialout`, veja [Instalação](Installation.md#linux).

### Bluetooth

- Adaptadores Bluetooth LE não são pareados no sistema, apenas procurados no Caruspex. O OBDLink CX e o
  [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) pedem pareamento quando você conecta.
- O adaptador conecta mas não responde: feche outros aplicativos OBD. No Android, remova o pareamento, conecte o adaptador de novo e
  faça o pareamento outra vez.
- Adaptadores clássicos são pareados primeiro no sistema; o PIN geralmente é `1234` ou `0000`.
- Um adaptador só conversa com um aparelho. Desligue o Bluetooth do celular que o usou antes.
- iPhone: pareie primeiro o OBDLink MX+ nos ajustes do iPhone, ele precisa da versão do TestFlight. Outros adaptadores com Bluetooth clássico, como o OBDLink LX, não têm como funcionar, veja
  [Celulares e tablets](Phones-and-tablets.md#iphone-and-ipad).

### Wi-Fi

- Primeiro entre na rede do adaptador. "Sem internet" é normal ali.
- A maioria usa `192.168.0.10:35000`. Se você deixar assim, o Caruspex também tenta outros endereços conhecidos, mas só na rede
  em que o seu aparelho está. Se o seu tiver outro, digite-o.
- iPhone: permita o acesso à rede local. Android: continue na rede mesmo sem internet.

## O adaptador responde, o carro não

- Ignição ligada? Então dê partida no motor uma vez: alguns carros só respondem assim.
- É mesmo um carro com OBD-II? Veja [Veículos e cobertura](Vehicles-and-coverage.md).
- Um clone pode não ter o protocolo do seu carro. A página **Adaptador** no modo Profissional testa isso.
- VW, Audi, Seat e Skoda de antes de cerca de 2004 muitas vezes precisam de um [cabo KKL](Older-VW-and-BMW-cars.md).
- O fusível da tomada de diagnóstico ou do acendedor de cigarros está queimado? Nesse caso o adaptador também não acende.

## Um adaptador CAN diz que o barramento está em silêncio

- A ignição está ligada? Um carro dormindo não envia nada.
- Muitos carros mais novos não dizem nada na tomada até serem perguntados. Toque em **Ligar a 500 kbit/s**.
- Se você escolheu uma taxa de bits e o carro roda na outra, o Caruspex não envia nada e indica a correta.

## A conexão cai

- Por Bluetooth e Wi-Fi, o Caruspex tenta se reconectar sozinho, a cada minuto depois das quatro primeiras tentativas. Um botão
  encerra isso.
- USB: sem hub, outro cabo. Bluetooth e Wi-Fi: aproxime o computador.
- Aumente a **Paciência com o adaptador** nas configurações para um clone lento.
- Quando a ignição é desligada, muitos carros encerram a conversa. Isso é normal. O Caruspex então pergunta cada vez menos e
  para depois de 15 minutos.

## Um cabo de rede não encontra nada

- Depois de conectar, espere até um minuto até o computador ter um endereço que comece com `169.254`.
- Um firewall pode bloquear a busca. Digite o endereço do carro, ou libere o Caruspex na rede local.

## Valores ao vivo lentos ou faltando

- Marque menos valores. Carros na K-Line só dão conta de alguns por segundo.
- O carro decide quais valores fornece. Se um valor não está na lista, é porque o carro não o oferece.

## O sistema recusa a abertura

O Windows e o macOS avisam porque os pacotes não têm certificado pago. Onde clicar está em
[Instalação](Installation.md#windows).

## Nada resolve

Faça uma gravação e [comunique o problema](Reporting-a-problem.md).
