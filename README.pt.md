# Caruspex

<!-- languages -->
[English](README.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · **Português** · [Italiano](README.it.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [Türkçe](README.tr.md) · [العربية](README.ar.md) · [中文](README.zh.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [हिन्दी](README.hi.md) · [Bahasa Indonesia](README.id.md)
<!-- /languages -->

[![Build](https://github.com/SenseiIssei/Caruspex/actions/workflows/build.yml/badge.svg)](https://github.com/SenseiIssei/Caruspex/actions/workflows/build.yml)
![Rust](https://img.shields.io/badge/Rust-2024-orange)
![Tauri 2](https://img.shields.io/badge/Tauri-2-24c8db)
![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux%20%7C%20macOS%20%7C%20Android-lightgrey)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)

Diagnóstico de veículos de código aberto para Windows, Linux, macOS e Android, escrito em Rust com uma interface Tauri 2.
Um cabo ou adaptador, um aplicativo: ler e apagar códigos de falha, acompanhar dados de sensores ao vivo,
verificar a prontidão para as emissões e conversar com as centrais da VW/Audi no nível do byte por um cabo K-Line.

![Visão geral com indicadores ao vivo](docs/screenshot-overview.png)

<!-- start -->
## Começar em três passos

**1. Um adaptador para a tomada de diagnóstico**

| Seu carro | O que serve |
|---|---|
| Quase qualquer carro: gasolina desde 2001, diesel desde 2004, nos EUA desde 1996 | Um [adaptador ELM327](https://senseiissei.github.io/Caruspex/pt/elm327-bluetooth.html) por USB, Bluetooth ou Wi-Fi, ou um [OBDLink](https://senseiissei.github.io/Caruspex/pt/obdlink-stn.html) |
| VW, Audi, Seat e Skoda de cerca de 1990 a 2004 | Um [cabo KKL](https://senseiissei.github.io/Caruspex/pt/kkl.html) (VAG 409.1), de preferência com chip FTDI: alcança todas as centrais |
| BMW e Mini a partir da série F | Um adaptador ELM327 ou um [cabo ENET](https://senseiissei.github.io/Caruspex/pt/enet.html) |

Ainda sem adaptador? O carro de demonstração embutido mostra tudo sem ele. Todos os outros cabos estão em [adaptadores e interfaces](https://senseiissei.github.io/Caruspex/pt/interfaces.html).

**2. Baixar, grátis e sem conta**

[Windows](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) · [macOS (Apple Silicon)](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) · [Linux AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) · [Debian, Ubuntu](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) · [Android](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) · [iPhone, iPad (TestFlight)](https://testflight.apple.com/join/R3R5avF2) · [todos os arquivos](https://github.com/SenseiIssei/Caruspex/releases/latest)

Os pacotes ainda não são assinados, por isso o sistema pergunta uma vez. Windows: "Mais informações" e depois "Executar assim mesmo". macOS: após a primeira tentativa, Ajustes do Sistema, Privacidade e Segurança, "Abrir Mesmo Assim". Android: abra o arquivo e permita uma vez que o navegador instale apps desconhecidos. O Android pergunta porque o aplicativo não vem da Play Store.

**3. Conectar, ligar a ignição, "Procurar adaptadores"**

O Caruspex mostra o que encontrou e um clique conecta. Ele lê; só apaga falhas ou move uma peça depois de perguntar a você. O aplicativo para iPhone está em teste pelo [TestFlight](https://testflight.apple.com/join/R3R5avF2) e ainda não está na App Store. Até agora ele foi testado em poucos carros reais, por isso um [relato de teste](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) ajuda a todos.
<!-- /start -->

<!-- docs -->
**Documentação:** [instalação, primeiros passos, cada adaptador e interface, privacidade, perguntas frequentes](https://senseiissei.github.io/Caruspex/pt/index.html), nos 18 idiomas.

**Wiki:** [todas as páginas da aplicação, todos os adaptadores, a linha de comandos e como o Caruspex é feito](https://github.com/SenseiIssei/Caruspex/wiki/Home-pt).

**Sem instalar:** o [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html?lang=pt) lê e apaga códigos de falha no Chrome ou Edge (protótipo), e a [base de dados de códigos de falha](https://senseiissei.github.io/Caruspex/pt/dtc/index.html) explica mais de 3.400 códigos genéricos, cada um na sua própria página.
<!-- /docs -->

<!-- contrib -->
**Contribuir:** código, traduções e relatórios de teste são bem-vindos, veja [CONTRIBUTING.md](CONTRIBUTING.md) (em inglês). Perguntas, ideias e experiências com o seu carro ficam em [Discussions](https://github.com/SenseiIssei/Caruspex/discussions).
<!-- /contrib -->

<!-- ask -->
**Uma pergunta ou um problema?** Escreva um e-mail para [dev@senseiissei.dev](mailto:dev@senseiissei.dev) ou publique no [GitHub](https://github.com/SenseiIssei/Caruspex/issues/new/choose), os dois servem. No GitHub todos podem ler. Não inclua o número do chassi nem outros dados privados se não quiser compartilhá-los.
<!-- /ask -->

O nome vem do *haruspex*, o adivinho romano que lia presságios nas entranhas. O Caruspex lê as do carro.

O aplicativo fala 20 idiomas, tanto a interface quanto cada texto dos códigos de falha: inglês, alemão, espanhol,
francês, português, italiano, holandês, polonês, tcheco, russo, ucraniano, turco, árabe (da direita para a esquerda), hebraico, chinês (simplificado e tradicional),
japonês, coreano, hindi e indonésio. Ele segue o idioma do sistema, pode ser trocado nas configurações ou
forçado a cada execução com `--language fr` e assim por diante. Como as traduções são feitas e conferidas está em
[translations/TRANSLATING.md](translations/TRANSLATING.md).

## Funções

### Conhece o carro
- Depois de conectar, o Caruspex lê o VIN e diz qual é o carro: marca, modelo, geração, ano do modelo.
- Um catálogo de mais de 8.800 gerações de modelos de 583 marcas, de 1980 até hoje, incluindo marcas que não existem mais.
- Para cada geração: qual conector de diagnóstico, onde fica, qual protocolo e se OBD-II, um cabo KKL ou só as ferramentas do próprio fabricante funcionam.
- Um verificador de VIN para qualquer VIN: fabricante, país, ano do modelo, dígito verificador, código do modelo.
- Uma garagem que reconhece cada carro pelo VIN e guarda o histórico de suas verificações e leituras do odômetro.

![Veículos](docs/screenshot-vehicles.png)

### Verificação de saúde com um botão
- Lê a memória de falhas, os monitores de prontidão e os testes de componentes e depois acompanha a mistura, as temperaturas, os sensores de oxigênio e a tensão de carga por meio minuto.
- Uma nota de 0 a 100 em que cada ponto perdido é explicado em palavras simples, com o próximo passo.
- Pronto para o teste de emissões? Qual monitor ainda está aberto e como dirigir para concluí-lo.
- Um relatório de inspeção em PDF, para imprimir ou levar à oficina.

![Verificação de saúde](docs/screenshot-health.png)

### Memória de falhas
- Códigos armazenados, pendentes e permanentes; com várias centrais, cada código mostra quem o reportou (motor, caixa de câmbio).
- Cerca de 9.400 códigos padrão (P, C, B, U) mais códigos de fabricante para VAG, Ford, GM, Toyota, Honda, Nissan, Hyundai/Kia, Subaru e outros. Um código P1 é lido do jeito que a marca detectada o entende.
- Um semáforo por código e a pergunta que todo mundo faz primeiro: posso continuar dirigindo?
- Causas comuns, coisas que você mesmo pode verificar e uma faixa de custo aproximada.
- O carro em visão transparente mostra onde fica a peça afetada.
- Apagamento com um aviso claro e releitura automática; exportação em CSV.
- Depois de um reparo, ele pergunta o que era no final. A resposta fica com o carro, e você pode compartilhá-la.

![Memória de falhas](docs/screenshot-faults.png)

### O que devo fazer agora?
- Uma página que organiza tudo o que o Caruspex encontrou em três passos: parar já, logo para a oficina, pode esperar.
- Cada ponto com uma frase simples explicando o porquê, uma faixa de custo aproximada e uma nota para mostrar na oficina (código, central, área, causas comuns).
- O OBD não consegue ver se a luz do motor está piscando ou se há um aviso vermelho aceso: duas caixas de seleção perguntam isso, e uma luz piscando com falhas de ignição move o ponto para "parar já".

![O que devo fazer agora?](docs/screenshot-todo.png)

### Verificar um carro usado
- Para a visita antes da compra: o VIN do carro confere com os documentos e com o catálogo, a quilometragem coincide entre as centrais, as falhas foram apagadas pouco antes (distância e tempo desde o apagamento)?
- Monitores de prontidão, falhas armazenadas, a verificação de saúde e, em carros elétricos, o estado da bateria.
- Um semáforo, as perguntas para o vendedor e um PDF para a compra.

![Verificar um carro usado](docs/screenshot-used-car.png)

### Vista de raio X em 3D
- O carro conectado como um modelo de vidro que você pode girar: motor ou motores, câmbio, tanque ou bateria de alta tensão, escapamento, radiador, a bateria de 12 V e a tomada OBD, dispostos conforme a carroceria e a tração do carro detectado.
- Cada central encontrada na varredura fica onde normalmente está, ligada por suas linhas de dados (CAN do trem de força e de conforto); enquanto o Caruspex lê, pequenos pacotes viajam até a central consultada.
- As falhas iluminam sua área e deixam a central responsável vermelha, os valores ao vivo ficam na peça a que pertencem e "Verificar o carro" leva a câmera a cada achado. As camadas podem ser desligadas uma a uma.
- Dimensões típicas para a carroceria e a época, não uma réplica do modelo exato: os dados de projeto e os esquemas elétricos dos fabricantes não são de livre acesso.

![Vista de raio X](docs/screenshot-xray.png)

![Carros e motos do catálogo na vista de raio X](docs/xray-cars.png)

### Valores ao vivo
- Todos os valores do modo 01 da SAE J1979 até o PID C4: 145 PIDs com mais de 300 leituras, agrupadas e pesquisáveis.
- Odômetro, marcha, temperatura do óleo, consumo de combustível, torque, pressão do turbo, temperaturas de escape, filtro de partículas, AdBlue, NOx e bateria híbrida, conforme o carro informar.
- Gráfico contínuo e gravação em CSV.

![Valores ao vivo](docs/screenshot-live.png)

### Medir
- Computador de bordo: consumo ao vivo e médio, custo, CO2, distância e uma nota de condução suave, mesmo para carros sem computador de bordo próprio.
- Desempenho: 0 a 100 km/h, 80 a 120, quarto de milha e distância de frenagem a partir do sinal de velocidade (somente em vias fechadas).
- Bateria e alternador: tensão em repouso, queda na partida, tensão de carga com e sem carga, guiado em quatro passos.

### Inspeção
- Monitores de prontidão em palavras simples, quadro congelado, VIN.
- Monitoramento de componentes do modo 06 com valor e limites, contagem de falhas de ignição por cilindro.
- Nomes das centrais, IDs de calibração e somas de verificação do modo 09, por central.
- Terminal ELM327 bruto.

### Verificação do adaptador
- ELM327 original ou clone? Ele pede os comandos de cada versão, mede o tempo de resposta e diz com honestidade o que se conclui disso.
- Reconhece OBDLink e outros adaptadores STN.
- Nunca grava nada no adaptador.

![Verificação do adaptador](docs/screenshot-adapter.png)

### Todos os cabos, todos os caminhos para dentro do carro
O Caruspex descobre sozinho o que está conectado e o que o carro fala.

| Interface | Exemplos | Como |
|---|---|---|
| ELM327 por USB, Bluetooth, Bluetooth LE, Wi-Fi | ELM327 barato, Vgate, vLinker, Veepeak | porta serial, pareado ou BLE direto, TCP |
| Chips STN | OBDLink SX, EX, MX+, CX | como ELM327, com temporização mais rápida |
| SAE J2534 PassThru | Tactrix OpenPort 2.0, Mongoose, VCX Nano, Scanmatik, Godiag, VAS 5054A em modo J2534 | o driver de 64 bits do fabricante, CAN com ISO-TP feito pelo Caruspex |
| SLCAN / Lawicel | CANable, USBtin, CANUSB | porta serial, encontrada pela busca automática de portas |
| candleLight (Windows, macOS) | CANable, CANtact | diretamente por USB, sem instalar driver |
| GVRET | Macchina M2 e A0, ESP32RET | porta serial ou Wi-Fi, este também no telefone |
| SocketCAN (Linux) | PEAK PCAN-USB, Kvaser, CANable com candleLight, placas CAN para Raspberry Pi | can0 e similares |
| Cabo KKL (VAG 409.1) | cabos FTDI ou CP2102 | K-Line, KWP1281 e KWP2000 |
| Cabo ENET | BMW e Mini a partir da série F | HSFZ sobre Ethernet |
| Cabo DoIP | muitos carros a partir de 2016 aproximadamente | ISO 13400 sobre Ethernet |

Em todas elas funcionam as mesmas funções: OBD-II e OBD sobre UDS, todas as centrais sobre UDS, endereçamento
BMW, escuta de valores de broadcast (Tesla), gravação e reprodução.

candleLight, GVRET e CAN por Wi-Fi só foram testados até agora com dispositivos simulados, não com dispositivos reais.

![Conectar](docs/screenshot-connect.png)

### Todas as centrais por CAN (UDS)
- Com um ELM327 comum, o Caruspex pergunta a cada central, uma por uma: motor, caixa de câmbio, ABS, airbag, painel de instrumentos, climatização e mais, na maioria dos carros a partir de 2008 aproximadamente.
- Memória de falhas por central com o tipo de defeito (curto-circuito, circuito aberto, implausível ...), número da peça, versão de software e de hardware.
- Listas de endereços para VAG, BMW e Mini, Ford, Mazda, GM, Toyota, Nissan, Hyundai/Kia, Renault e PSA; para todo o resto, uma varredura pelos endereços usuais.
- BMW e Mini a partir da série F com o endereçamento estendido próprio da BMW sobre 6F1, além de uma varredura por todos os 160 endereços de diagnóstico; códigos de falha no formato da BMW como o ISTA os mostra (p. ex. 480A10).
- Apagamento por central, com um aviso.

![Todas as centrais](docs/screenshot-ecus.png)

### VW e Audi por um cabo KKL (KWP1281 e KWP2000)
- Adaptação do corpo de borboleta: o ajuste básico de verdade no bloco de medição 060 ou 098 (somente por KWP1281; por KWP2000 e TP 2.0 está bloqueado por enquanto, porque não há um método seguro documentado).
- Varredura de todas as centrais, incluindo ABS, airbag, painel de instrumentos e conforto, com um relatório imprimível.
- Canais de adaptação e testes de saídas, de propósito somente leitura.

### Valores do fabricante e personalizados
- Baterias de carros elétricos: estado de saúde, carga, tensões das células com dispersão, temperaturas, para Hyundai Kona e Ioniq, Kia e-Niro, Renault Zoe, Nissan Leaf e Tesla Model 3 e Y (escutando o barramento CAN); cada valor com uma fonte documentada.
- Valores do fabricante para cerca de 640 veículos a mais, do projeto [OBDb](https://github.com/OBDb) (bateria, pressão dos pneus, óleo, odômetro e mais), oferecidos automaticamente para o carro detectado; cada equação é conferida com o decodificador do próprio OBDb.
- Carregue seus próprios valores no formato CSV do Torque, muito difundido, com um avaliador completo das equações do Torque.

![Bateria e carregamento](docs/screenshot-battery.png)

### Gravar e reproduzir
- Grave uma sessão com o carro em um arquivo e reproduza-a depois sem o carro, útil para localizar problemas.

### Sem carro nem adaptador
- Um carro de demonstração integrado: ele anda, esquenta, tem algumas falhas armazenadas e fala como um ELM327 de verdade por CAN.
- Um léxico offline de todos os códigos, filtrável por marca.

### Aparência e uso
- Uma interface nova no estilo do Odysync: calma, escura, com transições suaves.
- Conexão passo a passo com uma busca automática em todas as portas e, quando falha, uma lista de verificação curta para esse tipo de conexão (driver, pareamento, ignição, taxa de bits, adaptadores clones) com o que o Caruspex já descobriu.
- Modo iniciante e profissional: quem está começando vê as páginas do dia a dia; as ferramentas de oficina (KKL, adaptação, comandos brutos, endereços) aparecem no modo profissional.
- 20 idiomas; as configurações valem imediatamente.
- Avisa quando há uma versão nova: ao iniciar, pergunta ao GitHub pela versão mais recente e nada mais (nenhum dado
  sobre você ou o carro); pode ser desligado nas configurações.

## Veículos compatíveis

Qualquer veículo com OBD-II ou EOBD: na Europa, carros a gasolina a partir de 2001 e diesel a partir de 2004; nos EUA, a partir de 1996. VW, Audi, Seat e Skoda mais antigos, a partir de 1990 aproximadamente, funcionam pelo cabo KKL. A página Veículos diz qual caminho funciona para um determinado carro.

| Época | Barramento | Exemplos |
|---|---|---|
| até 1995 aproximadamente | específico do fabricante | VAG com KKL pelos conectores 2x2, nos demais só ferramentas de oficina |
| de 1996 a 2003 aproximadamente | K-Line (ISO 9141-2, KWP2000) | Audi A2, VW Golf IV, Toyota, Renault |
| a partir de 2004 aproximadamente | CAN (ISO 15765-4) | Audi A4 B7, VW Golf V, carros japoneses modernos |
| EUA até 2005 aproximadamente | SAE J1850 PWM e VPW | Ford, Chevrolet |
| carros mais novos | OBD sobre UDS (SAE J1979-2) | obrigatório nos EUA a partir do ano-modelo 2027, já presente em alguns carros recentes; detectado e traduzido automaticamente |
| BMW e Mini a partir da série F | ENET (HSFZ sobre Ethernet) ou D-CAN com endereçamento 6F1 | todas as centrais |
| muitos carros a partir de 2016 aproximadamente | DoIP (ISO 13400) com um cabo DoIP | OBD sobre Ethernet, encontrado automaticamente |
| Tesla Model 3 e Y | sem OBD: quadros CAN de broadcast | bateria, células, temperaturas, velocidade, odômetro por escuta (cabo adaptador na parte traseira do console central, não no conector de diagnóstico) |

Carros totalmente elétricos não precisam oferecer dados de emissões OBD-II. Alguns respondem em parte mesmo assim; para carros que não respondem mas têm tráfego no barramento, o Caruspex conecta para escutar e lê o que os pacotes integrados conhecem (por enquanto Tesla Model 3 e Y).

## Adaptadores compatíveis

- Qualquer adaptador compatível com **ELM327**: USB, Bluetooth clássico (diretamente por RFCOMM no Windows e no Linux depois de pareado, ou pela sua porta COM), **Bluetooth LE**
  (Vgate iCar Pro BLE, vLinker, OBDLink CX, Veepeak BLE e outros adaptadores com os serviços GATT usuais; encontrados por uma
  busca, sem pareamento) ou Wi-Fi por TCP
- Um **cabo ENET** (OBD para RJ45) para BMW e Mini a partir da série F: o Caruspex encontra o carro na rede
  (HSFZ, portas 6811 e 6801) e lê todas as centrais por Ethernet, sem chip adaptador no meio. O computador
  precisa de um endereço automático (169.254.x.x), que Windows, macOS e Linux atribuem sozinhos quando nenhum DHCP responde.
  Aqui também o Caruspex apenas lê; codificação e gravação de firmware ficam com o E-Sys, o ISTA ou as ferramentas de tuning.
- Qualquer **cabo KKL (VAG 409.1)**. Cabos baseados em FTDI ou CP2102 são muito mais confiáveis na K-Line do que os
  clones mais baratos; para KWP1281 recomenda-se um FTDI FT232RL original.
  Também num celular Android com adaptador OTG, só para leitura (novo na 0.36, ainda não testado num carro).
- O **adaptador OpenDIAG** de código aberto (ESP32-S3): ELM327 por USB e Bluetooth LE, e o seu driver J2534. Firmware em [opendiag-firmware](https://github.com/maximus64/opendiag-firmware), placa em [opendiag-hardware](https://github.com/maximus64/opendiag-hardware). Testado em carros por USB e Bluetooth LE, ainda não por J2534.

Interfaces proprietárias como Delphi DS150E, Autocom ou VAS 5054A não são compatíveis, elas não falam ELM327.

| Função | ELM327 | KKL 409.1 |
|---|---|---|
| Ler e apagar falhas do motor | sim | sim |
| Valores ao vivo, quadro congelado, prontidão | sim | sim |
| ABS, airbag, painel de instrumentos, conforto | por CAN, desde cerca de 2008 | sim |
| Blocos de medição do fabricante | **não** | sim |
| **Adaptação do corpo de borboleta** | **não** | sim |

Isso é um limite do hardware, não do software: o KWP1281 é um protocolo de blocos em que cada byte é
confirmado pelo outro lado. O firmware do ELM327 só trata pares completos de requisição e resposta.
Um cabo KKL repassa a K-Line crua, então o Caruspex pode falar o protocolo por conta própria.

### Dois protocolos VAG, detectados automaticamente

| Protocolo | Típico de | Ajustes básicos |
|---|---|---|
| KWP1281 (protocolo de blocos) | motores 1.4 MPI | comando próprio (bloco 0x28) |
| KWP2000 (ISO 14230) | 1.6 FSI com Bosch MED | bloqueado por enquanto, sem método seguro documentado |

Os canais de adaptação e os testes de saídas estão implementados por enquanto no caminho KWP1281; no KWP2000 o
aplicativo avisa em vez de falhar em silêncio.

VW, Audi, Seat e Skoda de cerca de 2004 a 2012 usam VW TP 2.0 por CAN. O aplicativo acessa todas as centrais desses carros por uma interface CAN direta (J2534, SLCAN, SocketCAN, PCAN, Kvaser). O programa de linha de comando (`caruspex_cli tp20`) também faz isso com um adaptador ELM327 ou STN, somente leitura. Até agora isso foi testado com centrais simuladas, não em um carro.

## Destaques

- **Duas pilhas de diagnóstico completas**: OBD-II/EOBD padrão com qualquer adaptador ELM327, e diagnóstico
  do fabricante da VW/Audi (KWP1281 e KWP2000) por um cabo KKL K-Line direto.
- **Protocolos implementados do zero**: o KWP1281 confirma cada byte com o seu complemento de um,
  algo que o firmware do ELM327 não consegue fazer. O Caruspex controla a K-Line por conta própria, incluindo o endereço de
  despertar a 5 baud, que é gerado bit a bit alternando o sinal de break da porta serial com temporização baseada em prazos, de modo que
  a oscilação do escalonador do sistema operacional não se acumula ao longo dos dez bits.
- **Detecção automática do protocolo**: depois do despertar, os dois bytes de chave da central dizem se ela fala
  KWP1281 ou KWP2000 (ISO 14230); o Caruspex muda de acordo.
- **Workspace Rust modular**: um crate por área (ligações com o adaptador, protocolos, rede e CAN, veículos, dados,
  gravações, análise, carro de demonstração, ferramenta de linha de comando) e o aplicativo Tauri por cima. O núcleo não sabe nada
  da interface, então o aplicativo e a ferramenta de linha de comando rodam exatamente o mesmo código.
- **Testado sem carro**: centrais simuladas (`crates/caruspex-protocols/tests/common/`) reproduzem o
  handshake byte a byte, gateways falsos fazem o papel de ENET e DoIP, um driver J2534 falso cobre o caminho PassThru
  e um simulador de ELM327 em Python permite execuções completas do aplicativo.
- **Um único conjunto de traduções**: o núcleo e a interface compartilham os mesmos arquivos de tradução em
  `translations/<code>/`, em 20 idiomas. O núcleo procura seus textos pelo texto em inglês, a interface monta
  seus catálogos a partir dos mesmos arquivos.
- **Reconhece qualquer carro**: um decodificador de VIN com 1.280 códigos de fabricante e um catálogo de mais de 8.800
  gerações de modelos desde 1980 dizem qual carro está conectado e o que funciona com ele.
- **Carro de demonstração integrado**: um ELM327 no próprio processo com um motor e uma caixa de câmbio em CAN, para experimentar tudo
  sem hardware.
- **Dados gerados, não digitados à mão**: cerca de 16.000 códigos de falha, muitos deles calculados a partir de famílias de códigos regulares
  (por cilindro, por banco, por sensor de oxigênio) com `tools/gen_dtc.py`.

## Tecnologia

| Área | Tecnologia |
|---|---|
| Linguagem | Rust (edição 2024) |
| Interface | Tauri 2 com React 19 e TypeScript, compilada com Vite |
| Bibliotecas | `serialport` (portas seriais), `btleplug` (Bluetooth LE), `libloading` (drivers J2534) |
| Localização | Um único conjunto de arquivos JSON em `translations/` para núcleo e interface, 20 idiomas |
| Compilação | Workspace do Cargo, npm para a interface |
| Testes | `cargo test` contra centrais simuladas, gateways falsos e um driver J2534 falso |
| Ferramentas | Python 3 (geradores de código e tabelas, verificações de tradução, simulador de ELM327) |
| Plataformas | Windows 10 e 11, Linux, macOS, Android |

<!-- tested -->
## Testado com

O que realmente foi experimentado com o Caruspex até agora, listado com honestidade. Todo o resto foi feito segundo as normas e testado com centrais simuladas, gateways falsos e drivers falsos, mas ainda não num carro real.

| Carro | Interface | Funciona | Em aberto | Versão, relatório |
| --- | --- | --- | --- | --- |
| Acura TL II, 2000, V6 | ELM327 v1.5, Bluetooth | valores ao vivo, prontidão e falhas por OBD (o carro não informa o VIN) | alterado na 0.34.1, ainda não confirmado no carro | 0.34.0, [#414](https://github.com/SenseiIssei/Caruspex/issues/414) |
| Audi A4 B7, 2007, 2.0 TDI | OBDLink EX, USB | • VIN, prontidão e falhas por OBD<br>• falhas lidas: motor, ABS, airbag, ar-condicionado, painel de instrumentos, imobilizador, sistema de conforto | testado com uma compilação própria do autor do relatório, ainda não com uma versão publicada | 0.40.0, [#615](https://github.com/SenseiIssei/Caruspex/issues/615) |
| Audi A4 B8, 2010, 2.0 TDI (CAHB) | OBD-Diag AGV4000B v1.3 | VIN, prontidão e falhas por OBD | centrais individuais | 0.29.0, [#137](https://github.com/SenseiIssei/Caruspex/issues/137) |
| Audi A6 C5 Avant, 2001, 1.8T (AWT) | Cabo KKL, VAG 409.1, FTDI FT232R | • falhas lidas: motor, ABS, airbag, painel de instrumentos<br>• responde: imobilizador<br>• blocos de medição | • não encontrado: ar-condicionado<br>• alterado na 0.30.0, ainda não confirmado no carro | 0.29.0, [#69](https://github.com/SenseiIssei/Caruspex/issues/69) |
| Audi TT 8N, 1.8T (BAM) | Cabo KKL, FTDI FT232R | • falhas lidas: motor, ABS, airbag, painel de instrumentos<br>• responde: imobilizador<br>• blocos de medição | • só responde às vezes: ABS<br>• não encontrado: ar-condicionado<br>• alterado na 0.30.0, ainda não confirmado no carro | 0.29.0 ([a2aaf94d](https://github.com/SenseiIssei/Caruspex/commit/a2aaf94d)), [#72](https://github.com/SenseiIssei/Caruspex/issues/72), [#110](https://github.com/SenseiIssei/Caruspex/issues/110), [#133](https://github.com/SenseiIssei/Caruspex/issues/133), com registro |
| BMW i4 G26 | Cabo de rede ENET | • 28 centrais com suas falhas<br>• bateria de alta tensão e hodômetro | valores OBD por este cabo | 0.28.0 ([84e3c5b5](https://github.com/SenseiIssei/Caruspex/commit/84e3c5b5)), [#117](https://github.com/SenseiIssei/Caruspex/issues/117), [#119](https://github.com/SenseiIssei/Caruspex/issues/119), com registro |
| Fiat Doblo, 2013, 1.6 Multijet | Vgate iCar Pro 2S, Bluetooth | valores ao vivo, prontidão e falhas por OBD (o carro não informa o VIN) | centrais individuais | 0.34.0, [#427](https://github.com/SenseiIssei/Caruspex/issues/427) |
| Ford E-350, 1999, V10 | ELM327 v1.5, Bluetooth | valores ao vivo, prontidão e falhas por OBD (o carro não informa o VIN) |  | 0.34.0, [#366](https://github.com/SenseiIssei/Caruspex/issues/366) |
| Ford F-150, 2017, 2.7 EcoBoost | OBDLink MX+, Bluetooth | • VIN, prontidão e falhas por OBD<br>• 15 centrais com suas falhas |  | 0.41.0, [#713](https://github.com/SenseiIssei/Caruspex/issues/713) |
| Opel Combo E, 2020 | OpenDIAG, USB and Bluetooth LE | • VIN, prontidão e falhas por OBD<br>• falhas lidas: motor, ABS | só responde às vezes: ABS | 0.41.0, [#690](https://github.com/SenseiIssei/Caruspex/issues/690), [#692](https://github.com/SenseiIssei/Caruspex/issues/692) |
| Opel Zafira B, 2012 | OpenDIAG, USB and Bluetooth LE | VIN, prontidão e falhas por OBD | centrais individuais | 0.41.0, [#687](https://github.com/SenseiIssei/Caruspex/issues/687), [#689](https://github.com/SenseiIssei/Caruspex/issues/689) |
| VW Golf IV, 2001, 1.6 (AZD) | Cabo KKL, VAG 409.1, CH340 | • falhas lidas: motor, ABS, airbag, ar-condicionado, painel de instrumentos, sistema de conforto<br>• falhas apagadas: motor, ABS, airbag, ar-condicionado, sistema de conforto | • só responde às vezes: airbag, ar-condicionado<br>• testado com uma compilação própria do autor do relatório, ainda não com uma versão publicada | 0.39.0, [#605](https://github.com/SenseiIssei/Caruspex/issues/605) |
| nenhum, teste do adaptador sem carro | OBDLink com o chip STN2232 | chip, firmware e comandos reconhecidos |  |  |
|  | todos os outros adaptadores e interfaces |  | ainda não testados num carro real |  |

Experimentou o Caruspex no seu carro? Envie um [relatório de teste](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml): cada relatório entra nesta lista, por marca e interface.
<!-- /tested -->

<!-- help -->
## Como você pode ajudar

O Caruspex é um projeto pessoal em que trabalho no meu tempo livre. Algumas coisas eu não consigo fazer sozinho, e cada uma delas ajuda todos os usuários:

- **Experimente no seu carro.** Fora o carro de demonstração, quase tudo até agora só foi testado com centrais simuladas. Um breve [relatório de teste](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) com o carro, o adaptador e o que funcionou ou falhou é a ajuda mais útil de todas. Preciso principalmente de:
  - carros com K-Line, como os do grupo VW até cerca de 2005 ou os BMW da série E, com um cabo KKL ou OBDLink;
  - carros a diesel do grupo VW: se a central do motor permite a sessão de diagnóstico estendida para os valores de fuligem, em marcha lenta e rodando;
  - carros mais novos com DoIP (VW MEB, Volvo, Mercedes com MBUX): a lista de centrais que uma varredura encontra;
  - carros elétricos, sobretudo Tesla Model S e X, BYD, Xpeng e NIO.
- **Compartilhe uma gravação.** Grave uma sessão no aplicativo e use **Compartilhar gravação**: isso remove os dados pessoais e mostra o que fica antes que qualquer coisa saia do seu computador. As gravações mostram exatamente como um carro responde e me permitem dar suporte a ele sem tê-lo aqui.
- **Me indique fontes livres.** Códigos de falha de fabricante (por exemplo da BMW, Opel, Renault, PSA e Volvo), a posição exata da tomada OBD e sinais para mais carros só entram a partir de fontes que podem ser usadas livremente (CC0, CC BY, CC BY-SA, MIT ou domínio público). Se você conhece alguma, abra uma issue com o link. Também ajuda me dizer onde fica a tomada no seu próprio carro.
- **Melhore uma tradução.** O Caruspex fala 20 idiomas, e a maioria ainda não foi revisada por nenhum falante nativo. Se algo soar estranho no seu idioma, [translations/TRANSLATING.md](translations/TRANSLATING.md) mostra como corrigir.
- **Código.** Pull requests são bem-vindos, veja [CONTRIBUTING.md](CONTRIBUTING.md).
- **Pague-me um café.** O Caruspex é gratuito e vai continuar assim. Se ele lhe poupou uma ida à oficina, pode apoiá-lo no [GitHub Sponsors](https://github.com/sponsors/SenseiIssei), no [PayPal](https://paypal.me/DevMercySF) ou no [Ko-fi](https://ko-fi.com/senseiissei).

[![Sponsors](https://senseiissei.github.io/Caruspex/sponsors.svg)](https://github.com/sponsors/SenseiIssei)
<!-- /help -->

## Download

Pacotes prontos estão na [página de versões](https://github.com/SenseiIssei/Caruspex/releases):

| Sistema | Arquivo | Observações |
|---|---|---|
| Windows 10 e 11, 64 bits | `Caruspex-<version>-windows-x64-setup.exe` | Instala sem direitos de administrador e pode colocar `caruspex_cli` no caminho de busca. Atualiza uma 0.8 já instalada no lugar e instala o ambiente WebView2 só se ele estiver faltando |
| Windows 10 e 11, 64 bits | `Caruspex-<version>-windows-x64.zip` | Portátil, descompacte e inicie. Precisa do ambiente WebView2, que o Windows 10 e 11 já têm |
| macOS 13 e mais novo, Apple Silicon | `Caruspex-<version>-macos.dmg` | Arraste o aplicativo para Aplicativos |
| Linux, x86_64 | `Caruspex-<version>-linux-x86_64.AppImage` | `chmod +x` e inicie |
| Debian e Ubuntu, 64 bits | `Caruspex-<version>-linux-amd64.deb` | Instale com `sudo apt install ./Caruspex-<version>-linux-amd64.deb` |
| Android 8 e mais novo (ARM, 64-bit) | `Caruspex-<version>-android-arm64.apk` | Abra o arquivo e permita uma vez que o navegador instale apps desconhecidos. O Android pergunta porque o aplicativo não vem da Play Store. |
| Somente a ferramenta de linha de comando | `caruspex_cli-<version>-windows-x64.zip`, `caruspex_cli-<version>-linux-x86_64.tar.gz`, `caruspex_cli-<version>-macos.tar.gz` | Para scripts e servidores, sem interface |

Os pacotes ainda não são assinados, por isso o sistema pergunta uma vez. Windows: "Mais informações" e depois "Executar assim mesmo". macOS: após a primeira tentativa, Ajustes do Sistema, Privacidade e Segurança, "Abrir Mesmo Assim".

## Compilação

Requisitos: a toolchain estável do Rust (edição 2024, Rust 1.94 ou mais novo), Node 26 com npm e Python 3 para
os geradores e as verificações de tradução. No Linux, os pacotes do sistema de que a interface e as ligações com o adaptador precisam
(nomes do Debian e do Ubuntu):

```bash
sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config
```

O Windows precisa das ferramentas de C++ do Visual Studio (carga de trabalho "Desenvolvimento para desktop com C++" das [Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)) e do ambiente WebView2 (parte do Windows 10 e 11); o macOS, das ferramentas de linha de comando do Xcode (`xcode-select --install`).

Instale uma vez as dependências da interface e depois compile a ferramenta de linha de comando e o aplicativo:

```bash
npm --prefix app ci
```

```bash
cargo build --release -p caruspex-cli
```

```bash
npm --prefix app run tauri -- build
```

`npm --prefix app run dev:app` inicia o aplicativo com recarga ao vivo enquanto você trabalha nele. A
interface sozinha, sem a janela do Tauri, roda em um navegador comum com o carro de demonstração integrado:

```bash
npm --prefix app run dev
```

Abra `http://localhost:5287/?demo` para conectar ao carro de demonstração na hora. `?lang=de` escolhe um idioma e
`?theme=light` o tema claro, por exemplo `?demo&lang=de&theme=light`. Sem o shell do Tauri não há
acesso ao adaptador, então a versão de navegador só conhece o carro de demonstração.

### Permissões da porta serial no Linux

Para acessar o adaptador sem `sudo`:

```bash
sudo usermod -aG dialout $USER
```

Depois saia da sessão e entre de novo.

## Saídas da compilação

| Saída | Descrição |
|---|---|
| `target/release/caruspex` / `caruspex.exe` | O aplicativo com a interface Tauri (`tauri build` também grava os instaladores e pacotes em `target/release/bundle/`) |
| `target/release/caruspex_cli` / `caruspex_cli.exe` | Ferramenta de linha de comando automatizável sobre o mesmo núcleo, veja [Ferramenta de linha de comando](#ferramenta-de-linha-de-comando) |

### Pacotes e versões

`bash tools/package.sh` monta em `dist/` os pacotes do sistema atual: o instalador e dois zips no
Windows (o instalador precisa do [Inno Setup 6](https://jrsoftware.org/isinfo.php)), o dmg e o arquivo da linha de comando
no macOS, o AppImage, o `.deb` e o arquivo da linha de comando no Linux. Depois `bash tools/smoke_test.sh` os instala ou
abre como um usuário faria, inicia os dois programas e os remove de novo. A CI faz as duas coisas a cada execução.

Uma versão sai de uma tag. `bash tools/release.sh <version>` a prepara em uma branch própria sem enviar nada:
ele define a versão em `Cargo.toml` e `app/package.json`, cria `changelog/<version>.md` (alemão e inglês),
executa as verificações, os testes, os pacotes e o teste de fumaça, e atualiza as capturas de tela do README (`tools/screenshots.sh de` e
`tools/screenshots.sh en`). Depois que o pull request é mesclado, crie a tag `v<version>` e envie a tag. A CI compila os
três sistemas e publica a versão com os pacotes e a lista de mudanças.

A CI (`.github/workflows/build.yml`) executa primeiro a formatação, a verificação das tabelas geradas, a verificação das traduções, a
compilação da interface e o clippy no Linux, e depois testa, empacota e faz o teste de fumaça no Windows, Linux e macOS.
Um segundo workflow (`.github/workflows/data-check.yml`) procura uma vez por mês novos códigos VIN, veículos e arquivos DBC
na origem e abre uma issue com as novidades.

## Testes

```bash
cargo test --workspace
```

Cerca de 2.000 testes rodam em poucos minutos, todos sem carro. Eles cobrem o analisador de respostas do ELM327, a decodificação
de códigos de falha, a conversão de PIDs, os perfis de veículos e o decodificador de VIN, os serviços OBD-II e UDS contra o carro de demonstração,
sessões completas de KWP1281 e KWP2000 contra centrais simuladas, ENET (HSFZ) e DoIP contra gateways falsos,
SLCAN e o caminho J2534 contra um driver falso, gravações e reprodução, e a análise (verificação de saúde, teste de bateria,
computador de bordo, cronômetro de desempenho). Os testes da linha de comando executam o `caruspex_cli` compilado e comparam a saída com
os arquivos de referência em `crates/caruspex-cli/tests/golden/`, que guardam o que a versão antiga em C++ imprimia para os mesmos
comandos, de modo que qualquer diferença em relação à ferramenta antiga aparece.

As verificações que a CI executa além dos testes:

```bash
cargo fmt --all --check
```

```bash
cargo clippy --workspace --all-targets -- -D warnings
```

```bash
python tools/i18n_rust.py --strict
```

```bash
npm --prefix app run build
```

As duas primeiras são a formatação e os avisos do linter. `tools/i18n_rust.py --strict` falha quando um texto do núcleo está faltando nos
arquivos de tradução ou uma tradução está faltando em um dos 20 idiomas; a compilação da interface confere os próprios
textos do mesmo jeito quando `I18N_STRICT=1` está definido. Execute `python tools/gen_dtc.py`, `gen_vehicles.py`, `gen_ecus.py` e
`gen_pids.py` para atualizar as tabelas geradas; a CI falha se elas diferirem do que está versionado.

## Experimente sem carro

O jeito mais rápido é o carro de demonstração integrado: escolha "Carro de demonstração" na página Conectar, ou inicie com

```bash
target/release/caruspex --demo --language en
```

`caruspex --help` lista todas as opções do aplicativo: `--tcp`, `--port`, `--bluetooth`, `--enet`, `--can`,
`--replay`, `--report`, `--language`, `--theme`, `--page`, `--shot` e `--size`.

O simulador em Python faz o papel do motor do Audi A2 na K-Line ou, com `--can`, de um carro CAN com motor
e caixa de câmbio (cabeçalhos, ISO-TP, modos 06 e 09 por central):

```bash
python tools/mock_elm327.py --can
```

Depois conecte o aplicativo (no Windows o binário é `target/release/caruspex.exe`):

```bash
target/release/caruspex --tcp 127.0.0.1:35000 --language en
```

A ferramenta de linha de comando também funciona contra o simulador:

```bash
target/release/caruspex_cli read --tcp 127.0.0.1:35000
```

### Ferramenta de linha de comando

`caruspex_cli <command>` com `--demo`, `--tcp HOST[:PORT]`, `--port NAME [--baud N]`, `--enet HOST|auto`,
`--can SPEC` ou `--replay FILE`:

| Comando | O que faz |
|---|---|
| `read` | Luz de aviso, prontidão e códigos de falha, com o significado para a marca quando o VIN a revela |
| `vin` | VIN, o que ele diz (fabricante, país, ano do modelo, dígito verificador) e o carro correspondente do catálogo |
| `freeze` | Todos os quadros congelados, um por falha armazenada |
| `lifetime` | Distância, combustível e tempo de funcionamento do motor desde que o carro era novo, como os carros novos na UE precisam informar desde 2021. Não confirmado: o formato da resposta só foi verificado em um carro |
| `health` | Verificação de saúde: falhas, prontidão, modo 06 e uma série ao vivo (`--seconds N`, 15 por padrão) |
| `probe` | Teste do adaptador: o que o ELM327 realmente é, quais comandos conhece, tempos de ida e volta |
| `uds` | UDS por CAN: identificação e memória de falhas de cada central (`--ids A,B,...` para seus próprios endereços) |
| `custom` | Valores do fabricante e personalizados de um pacote integrado (`--pack NAME`) ou de um CSV do Torque (`--csv FILE`), uma vez |
| `log` | Valores ao vivo em CSV, linha por linha, em um arquivo ou na saída padrão (`--pids 0C,0D`, `--every MS`, `--seconds N`), usando tão pouca memória depois de um dia quanto depois de um minuto |
| `pids` | Os valores ao vivo que o carro oferece (modo 01) em CSV, ou em JSON com `--json`. O CSV não contém o VIN |
| `live`, `info`, `clear`, `ecus`, `ports`, `kklcheck` | Valores ao vivo, VIN e primeiro quadro congelado, apagamento, tudo por central, portas seriais, autoteste do cabo KKL |
| `enet`, `interfaces` | Procura carros BMW e Mini e carros DoIP na rede; lista as interfaces CAN deste computador (drivers J2534, SocketCAN) |
| `mcp` | Servidor MCP: programas de IA como Claude Desktop, Claude Code, VS Code ou Cursor leem o carro através do Caruspex, veja [docs/mcp.md](docs/mcp.md) |
| `version`, `help` | Versão do programa, a lista completa de comandos e opções |

`--json` imprime `read`, `clear`, `live`, `vin`, `health`, `probe`, `freeze`, `info`, `ecus`, `uds` e `custom` como JSON para scripts, `--record FILE`
salva a sessão inteira com o adaptador para `--replay`, `--fast-timing` coloca o adaptador em
temporização adaptativa agressiva, `-v` registra cada comando do adaptador (no stderr junto com `--json`). `caruspex_cli help` lista tudo.
`--no-can` mantém um Toyota 4Runner de 2003 ou 2004 fora do CAN (até uma tentativa pode desajustar o controle de estabilidade).

```bash
target/release/caruspex_cli health --demo --json > health.json
```

As capturas de tela desta página vêm do carro de demonstração, tiradas pelo próprio aplicativo:
`--demo --page faults --shot shot.png --size 1440x920` abre uma página, salva uma imagem da janela depois de alguns
segundos e sai (`tools/screenshots.sh` tira o conjunto completo).

## Estrutura do projeto

```
crates/caruspex-i18n/       Idiomas: alemão e inglês no código, os outros 17 vindos de translations/
crates/caruspex-vehicles/   Decodificador de VIN e catálogo de veículos (marcas, modelos, gerações, conectores, barramentos)
crates/caruspex-data/       Códigos de falha, PIDs, endereços de centrais, mapeamento de código para componente
crates/caruspex-link/       Caminhos até o adaptador (serial, TCP, Bluetooth LE), driver ELM327, verificação do adaptador
crates/caruspex-protocols/  OBD-II, UDS, KWP2000 e KWP1281 (K-Line, byte a byte)
crates/caruspex-net/        BMW ENET (HSFZ), DoIP, SLCAN, GVRET, candleLight, SocketCAN, J2534 PassThru
crates/caruspex-record/     Gravações e reprodução, valores personalizados (CSV do Torque, pacotes de PIDs), gravador de JSON
crates/caruspex-analysis/   Verificação de saúde, guia do ciclo de condução, computador de bordo, cronômetro de desempenho, teste de bateria
crates/caruspex-demo/       O carro de demonstração integrado: um ELM327 com centrais simuladas
crates/caruspex-local/      O canal local pelo qual o aplicativo empresta sua conexão ao caruspex_cli mcp
crates/caruspex-mcp/        O servidor MCP para programas de IA (caruspex_cli mcp)
crates/caruspex-cli/        A ferramenta de linha de comando, com seus testes de arquivos de referência
app/src/                    A interface: React 19 e TypeScript (páginas, estrutura, estado, relatório, i18n)
app/src-tauri/              O aplicativo Tauri: janela, comandos, verificação de atualização, opções de linha de comando
translations/               Arquivos de tradução compartilhados para núcleo e interface, 20 idiomas
data/                       O catálogo de veículos como CSV mantido à mão, fontes de centrais e PIDs
tools/                      Geradores, verificações de tradução, empacotamento, scripts de versão e capturas, simulador de ELM327
docs/                       Capturas de tela do README
packaging/                  Script do instalador do Windows, arquivo desktop do Linux, Info.plist do macOS
changelog/                  Notas de versão por versão, alemão e inglês
```

O banco de dados de códigos de falha é gerado: `tools/gen_dtc.py` expande as famílias regulares de códigos EOBD e as
listas selecionadas em `tools/dtc/` para `crates/caruspex-data/src/generated/*.rs`. Execute-o de novo depois de mudar os dados:

```bash
python tools/gen_dtc.py
```

O catálogo de veículos funciona do mesmo jeito: edite os arquivos CSV em `data/vehicles/` e depois execute

```bash
python tools/gen_vehicles.py
```

Endereços de centrais e pacotes de PIDs têm `tools/gen_ecus.py` e `tools/gen_pids.py`. As traduções estão descritas
em [translations/TRANSLATING.md](translations/TRANSLATING.md); depois de adicionar um texto no código,
`python tools/i18n_rust.py` lista o que ainda falta traduzir.

## Uma observação sobre apagar códigos

O modo 04 do OBD apaga a memória de falhas, o quadro congelado e os monitores de prontidão. Logo depois, o
carro será reprovado em um teste de emissões até concluir vários ciclos de condução completos, e um código cuja causa
ainda existe voltará depois de um trajeto curto. Apagar não é consertar.

<!-- people -->
## Colaboradores

Código, dados e traduções de:

<a href="https://github.com/SenseiIssei"><img src="https://github.com/SenseiIssei.png?size=96" width="48" height="48" alt="SenseiIssei" title="SenseiIssei"></a>
<a href="https://github.com/lkusinski"><img src="https://github.com/lkusinski.png?size=96" width="48" height="48" alt="lkusinski" title="lkusinski"></a>
<a href="https://github.com/davidelang"><img src="https://github.com/davidelang.png?size=96" width="48" height="48" alt="davidelang" title="davidelang"></a>
<a href="https://github.com/a0548499477"><img src="https://github.com/a0548499477.png?size=96" width="48" height="48" alt="a0548499477" title="a0548499477"></a>
<a href="https://github.com/iceyy-y"><img src="https://github.com/iceyy-y.png?size=96" width="48" height="48" alt="iceyy-y" title="iceyy-y"></a>
<a href="https://github.com/mhdwasi"><img src="https://github.com/mhdwasi.png?size=96" width="48" height="48" alt="mhdwasi" title="mhdwasi"></a>
<a href="https://github.com/matt2005"><img src="https://github.com/matt2005.png?size=96" width="48" height="48" alt="matt2005" title="matt2005"></a>
<a href="https://github.com/peter9811"><img src="https://github.com/peter9811.png?size=96" width="48" height="48" alt="peter9811" title="peter9811"></a>
<a href="https://github.com/MauroKinjuk"><img src="https://github.com/MauroKinjuk.png?size=96" width="48" height="48" alt="MauroKinjuk" title="MauroKinjuk"></a>
<a href="https://github.com/janokary"><img src="https://github.com/janokary.png?size=96" width="48" height="48" alt="janokary" title="janokary"></a>
<a href="https://github.com/pgibertini"><img src="https://github.com/pgibertini.png?size=96" width="48" height="48" alt="pgibertini" title="pgibertini"></a>

[SenseiIssei](https://github.com/SenseiIssei) · [lkusinski](https://github.com/lkusinski) · [davidelang](https://github.com/davidelang) · [a0548499477](https://github.com/a0548499477) · [iceyy-y](https://github.com/iceyy-y) · [mhdwasi](https://github.com/mhdwasi) · [matt2005](https://github.com/matt2005) · [peter9811](https://github.com/peter9811) · [MauroKinjuk](https://github.com/MauroKinjuk) · [janokary](https://github.com/janokary) · [pgibertini](https://github.com/pgibertini)

Relatos de carros e computadores reais que levaram a uma correção: [harrifi](https://github.com/harrifi), [FranzBranntvino](https://github.com/FranzBranntvino), [rb9b45n62s-spec](https://github.com/rb9b45n62s-spec), [San0M](https://github.com/San0M), [tolgakurtuluss](https://github.com/tolgakurtuluss), [xiaolong100](https://github.com/xiaolong100), [Frosty-Teh-Snowman](https://github.com/Frosty-Teh-Snowman), [pgibertini](https://github.com/pgibertini)
<!-- /people -->

<!-- legal -->
## Segurança e responsabilidade

O Caruspex é um projeto livre de hobby e vem sem qualquer garantia, como diz a [licença MIT](LICENSE). Usa-o por sua conta e risco.

- Nunca o utilize durante a condução. Configure-o com o carro parado; um passageiro pode acompanhar os valores ao vivo.
- Apagar falhas, testes de atuadores e ajustes básicos fazem o carro fazer algo. O Caruspex pergunta antes de cada um; faça-os só com o carro parado e imobilizado, e só em veículos em que pode trabalhar.
- O Caruspex não substitui uma oficina. Um código de falha indica um sintoma, nem sempre a causa. Travões, airbags, direção e tudo o que importa para a segurança devem ficar em mãos qualificadas.
- Apagar não é reparar. Falhas apagadas e monitores de prontidão repostos podem fazer falhar uma inspeção de emissões ou periódica.
- O Caruspex não altera a quilometragem, o imobilizador, as chaves, o controlo de emissões nem o tacógrafo, e o projeto não aceita contribuições que o façam. Manipular conta-quilómetros, o controlo de emissões ou tacógrafos é ilegal em muitos países.

## Marcas

Os nomes de fabricantes de veículos, modelos, adaptadores, programas e normas (por exemplo Volkswagen, Audi, BMW, Mercedes-Benz, Tesla, OBDLink, ELM327, VCDS ou ISTA) são marcas dos seus respetivos titulares. Aparecem apenas para dizer com que carros, adaptadores e interfaces o Caruspex funciona. O Caruspex é um projeto independente e não está ligado, aprovado nem patrocinado por nenhum fabricante de veículos, fabricante de adaptadores ou fornecedor de software. A aplicação e este repositório não usam logótipos destas empresas.

## Licença e créditos

O código está sob a licença MIT, veja [LICENSE](LICENSE). As bibliotecas dos programas e as suas licenças estão em [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md); a aplicação mostra-as nas definições. Dados incluídos nos programas:

- Valores de fabricante para cerca de 640 veículos, convertidos do [OBDb](https://github.com/OBDb), sob CC BY-SA 4.0 como o OBDb: separados do código em [data/obdb](data/obdb) com a licença e a lista de fontes ([ATTRIBUTION.md](data/obdb/ATTRIBUTION.md)).
- Definições de sinais CAN do [opendbc](https://github.com/commaai/opendbc) (comma.ai) e do [model3dbc](https://github.com/joshwardell/model3dbc), licença MIT ([data/opendbc](data/opendbc), [data/tesla](data/tesla)).
- Valores de bateria do Hyundai Ioniq e Kona, do Kia e-Niro, do Nissan Leaf e do Renault Zoe segundo o OBDb (CC BY-SA 4.0, como estes pacotes), o [Open Vehicle Monitoring System](https://github.com/openvehicles/Open-Vehicle-Monitoring-System-3) e o [evDash](https://github.com/nickn17/evDash) (ambos MIT): [data/pids](data/pids) ([ATTRIBUTION.md](data/pids/ATTRIBUTION.md)).
- Códigos de motor de artigos da Wikipédia, CC BY-SA 4.0 ([data/engines](data/engines), com artigo e revisão em cada linha).
- Códigos de fabricante do VIN verificados no [NHTSA vPIC](https://vpic.nhtsa.dot.gov) (domínio público) e no [Wikidata](https://www.wikidata.org) (CC0); os códigos que só a [lista WMI do Wikibooks](https://en.wikibooks.org/wiki/Vehicle_Identification_Numbers_%28VIN_codes%29/World_Manufacturer_Identifier_%28WMI%29) tem estão sob CC BY-SA 4.0 e ficam à parte em [data/wmi](data/wmi). Os modelos segundo o VIN vêm de contagens nos registos abertos de veículos da Nova Zelândia (NZTA Waka Kotahi), da Finlândia (Traficom), da Ucrânia (Ministério da Administração Interna) e de Espanha (DGT), CC BY; os números de chassis de carros para o Japão vêm também das listas do Ministério dos Transportes japonês [MLIT](https://www.mlit.go.jp/jidosha/), editadas, Public Data License 1.0.
- Dimensões dos veículos do [Wikidata](https://www.wikidata.org) / [RDW Open Data](https://opendata.rdw.nl), CC0.
- Nomes chineses, japoneses e coreanos das marcas e dos modelos do [Wikidata](https://www.wikidata.org), CC0; caracteres tradicionais e simplificados da [base de dados Unihan](https://www.unicode.org/reports/tr38/), Unicode License V3.
- Fontes sob a SIL Open Font License 1.1: JetBrains Mono ([OFL.txt](resources/fonts/OFL.txt)), Inter ([OFL-Inter.txt](resources/fonts/OFL-Inter.txt)), Plus Jakarta Sans ([OFL-PlusJakartaSans.txt](resources/fonts/OFL-PlusJakartaSans.txt)).
<!-- /legal -->
