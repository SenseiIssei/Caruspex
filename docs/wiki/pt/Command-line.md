<!-- en: 51922ebb -->
# Linha de comando

A `caruspex_cli` faz sem janela o que o app faz com uma: para scripts, servidores e quem gosta de um terminal. Ela vem com o
instalador do Windows e como um arquivo compactado próprio para Windows, Linux e macOS.

## Primeiros exemplos

```bash
# Sem um carro
caruspex_cli read --demo

# Encontre a porta, depois leia falhas e prontidão
caruspex_cli ports
caruspex_cli read --port COM5

# Um adaptador Wi-Fi, e um BMW com cabo de rede
caruspex_cli read --tcp 192.168.0.10
caruspex_cli ecus --enet auto

# Um relatório em PDF, em alemão
caruspex_cli report --port COM5 --lang de report.pdf
```

No Linux uma porta se chama `/dev/ttyUSB0`, no macOS `/dev/cu.usbserial-...`.

## Mais exemplos

```bash
# Valores ao vivo em CSV: rotação, velocidade e líquido de arrefecimento, duas vezes por segundo durante um minuto
caruspex_cli log --port COM5 --pids 0C,0D,05 --every 500 --seconds 60 drive.csv

# Para outros programas
caruspex_cli read --port COM5 --json

# Teste um cabo KKL sem o carro, depois faça a busca em um Volkswagen antigo
caruspex_cli kklcheck --port COM3
caruspex_cli kkl --port COM3
caruspex_cli kkl --port COM3 --address 01 --groups 1,2,3

# Valores do fabricante para um modelo
caruspex_cli custom --pack "obdb:toyota prius 2018"

# Grave uma sessão e reproduza depois
caruspex_cli read --port COM5 --record session.jsonl
caruspex_cli read --replay session.jsonl

# Um caminhão
caruspex_cli j1939 --port COM5
```

## Todos os comandos e opções

Esta é a saída de `caruspex_cli help`:

```text
{{cli-usage}}
```

## Bom saber

- `clear` e `j1939 --clear` apagam a memória de falhas **sem perguntar**, porque o próprio comando é a decisão. Leia antes
  [o que o apagamento faz](Faults-and-what-to-do.md#clearing-faults). Todos os outros comandos só leem.
- `log` nunca sobrescreve um arquivo existente.
- Com `--json` ou CSV na saída padrão, as linhas de `-v` vão para a saída de erros.
- `--did` precisa de `--ids`, e `--groups` precisa de `--address`.

## Códigos de saída

| Código | Significado |
|---|---|
| 0 | tudo funcionou |
| 1 | comando ou opção errada, ou o arquivo do `log` já existe |
| 2 | não foi possível abrir a porta ou a conexão |
| 3 | o adaptador ou a central não responde |
| 4 | o carro não respondeu a esta pergunta |
| 5 | o `log` terminou porque a conexão caiu, ou o relatório não pôde ser gravado |

## Opções do app

O próprio app também tem opções. `caruspex --help` as lista.

| Opção | O que faz |
|---|---|
| `--demo` | conecta ao carro de demonstração |
| `--port <port\|auto>`, `--tcp <host:port>`, `--bluetooth <address\|auto>`, `--enet <address\|auto>`, `--can <spec>` | conecta ao iniciar |
| `--replay <file.jsonl>` | reproduz uma gravação |
| `--report <file>` | grava um relatório depois de conectar e fecha |
| `--page <name>` | abre esta página, por exemplo `faults` ou `live` |
| `--mode <beginner\|pro>`, `--language <code>`, `--theme <dark\|light>` | só para esta execução |
| `--shot <file.png>`, `--size <WxH>` | salva uma imagem da janela e fecha |
