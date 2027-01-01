<!-- en: 93ca5945 -->
# Instalação

Todas as versões estão na [página de releases](https://github.com/SenseiIssei/Caruspex/releases/latest). Os links abaixo sempre
baixam a mais nova. Baixe o Caruspex somente de lá: cópias de outros lugares podem ter sido alteradas.

| Sistema | Arquivo | Observações |
|---|---|---|
| Windows 10 e 11 | [Instalador](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) | não precisa de direitos de administrador |
| macOS 13 e mais novos, Apple Silicon | [Imagem de disco](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) | sem versão para Intel |
| Linux x86_64 | [AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) | roda em quase todas as distribuições |
| Debian, Ubuntu | [Pacote .deb](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) | |
| Android 7 e mais novos | [APK](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) | ARM de 64 bits, ou seja, quase todo celular |
| iPhone, iPad | [TestFlight](https://testflight.apple.com/join/R3R5avF2) | em teste pelo TestFlight, não está na App Store |

Os pacotes de Windows e macOS **não são assinados com um certificado pago**, por isso o sistema pergunta uma vez antes da primeira
execução. Como ter certeza de que um arquivo é o verdadeiro está em
[Atualizações e verificação de downloads](Updates-and-verifying-downloads.md).

Todos os pacotes vêm do GitHub, que nem sempre pode ser acessado a partir da China continental. Se o download for interrompido, tente de novo
mais tarde ou em outra rede. Não existe cópia oficial em nenhum outro lugar. Se você recebeu o arquivo de outra pessoa, verifique antes de abrir.

## Windows

1. Execute o instalador. Ele também pode colocar a ferramenta de linha de comando `caruspex_cli` no caminho de busca, e só
   instala o runtime WebView2 da Microsoft se ele estiver faltando.
2. Se o SmartScreen disser que o app é desconhecido, clique em **Mais informações** e depois em **Executar assim mesmo**.

Na página de releases também há um zip portátil: descompacte e inicie `caruspex.exe`.

Adaptadores USB precisam de um driver para o chip que vai dentro. Em geral o Windows o encontra sozinho. Se nenhuma porta COM aparecer,
veja [Solução de problemas](Troubleshooting.md#no-port-appears).

## macOS

1. Abra a imagem de disco e arraste o Caruspex para **Aplicativos**.
2. A primeira abertura é recusada. Abra **Ajustes do Sistema**, **Privacidade e Segurança**, e clique em **Abrir Mesmo Assim**
   lá embaixo. Isso só é preciso uma vez.

## Linux

O AppImage precisa ser tornado executável; depois ele abre e mais tarde se atualiza sozinho:

```bash
chmod +x Caruspex-linux-x86_64.AppImage
./Caruspex-linux-x86_64.AppImage
```

O pacote .deb é instalado com o `apt`:

```bash
sudo apt install ./Caruspex-linux-amd64.deb
```

Adaptadores seriais pertencem ao grupo `dialout`. Adicione seu usuário uma vez, depois saia da sessão e entre de novo:

```bash
sudo usermod -aG dialout $USER
```

## Android

Abra o APK e permita uma vez que o navegador instale apps desconhecidos. O Android pergunta porque o app não vem da
Play Store. O que funciona no celular e o que não funciona está em [Celulares e tablets](Phones-and-tablets.md).

## iPhone e iPad

O app existe e está em teste pelo [TestFlight](https://testflight.apple.com/join/R3R5avF2) da Apple. Ele **ainda não está na App Store**.
O que ele consegue e não consegue fazer está em [Celulares e tablets](Phones-and-tablets.md#iphone-and-ipad).

## Só a ferramenta de linha de comando

A `caruspex_cli` vem com o instalador do Windows e também como um arquivo compactado próprio para Windows, Linux e macOS na
página de releases. Veja [Linha de comando](Command-line.md).

## Removendo o Caruspex

1. Se quiser que seus dados também sumam, antes aperte **Apagar todos os dados** nas [configurações](Settings.md).
2. Windows: **Configurações**, **Aplicativos**. macOS: arraste o Caruspex para fora de **Aplicativos**. Linux: apague o AppImage ou execute
   `sudo apt remove caruspex`. Celular: apague o app, o que apaga também os dados dele.

Relatórios e gravações que você mesmo salvou ficam onde você os salvou.

## O que ele precisa enquanto roda

Em repouso, todos os processos juntos usam cerca de 220 a 330 MB de memória, a maior parte na web view do sistema, que desenha a
interface. O programa em si usa menos de 10 MB, e o processador fica praticamente parado. Como isso é medido está em
[docs/performance.md](../performance.md).
