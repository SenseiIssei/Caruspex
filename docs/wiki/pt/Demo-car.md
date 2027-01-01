<!-- en: cf380211 -->
# Carro de demonstração

O carro de demonstração vem dentro do Caruspex. É um adaptador simulado com um carro simulado por trás, para que todas as páginas
possam ser testadas sem carro, sem adaptador e sem internet.

## Como iniciar

- No app: **Conectar**, depois **Carro de demonstração**.
- Pelo terminal: `caruspex --demo`, ou com a ferramenta de linha de comando `caruspex_cli read --demo`.

## O que ele simula

- Um carro moderno a gasolina em CAN que dá partida, esquenta em marcha lenta e depois repete um percurso: acelerar, rodar em velocidade constante, frear, parar.
- Uma central do motor e uma do câmbio com falhas armazenadas e pendentes, freeze frame, monitores de prontidão e testes de componentes.
- ABS, airbag, painel de instrumentos e ar-condicionado, que só respondem por UDS, como em um carro de verdade.
- Apagamento: as falhas somem e os monitores de prontidão começam do zero, igual na realidade.
- Um caminhão com cinco centrais em SAE J1939.
- Para as páginas KKL e BMW há carros simulados na lista de portas: um Audi A2, um BMW E46 e um BMW E60.

O carro é inventado. Suas falhas e valores não dizem nada sobre nenhum modelo real.

## Para desenvolvedores

| Opção | O que faz |
|---|---|
| `CARUSPEX_DEMO_ADAPTER=obdlink-mx` ou `obdlink-ex` | o adaptador de demonstração responde como um OBDLink com suas redes extras |
| `CARUSPEX_DEMO_UNPLUG=<seconds>` | puxa o cabo depois desse tempo, para ver como é uma conexão perdida |

Uma sessão real pode ser reproduzida do mesmo jeito, veja [gravações](Reports-and-recordings.md#recordings).

## O relógio do carro de demonstração

Iniciada com `--demo-clock`, a aplicação executa o carro de demonstração ou uma gravação num relógio que pode
controlar. Sem a opção, a aplicação funciona como antes. Uma instância iniciada assim não oferece adaptadores reais nem
ligações de rede.

```bash
caruspex --demo-clock
caruspex --demo-clock --demo-vehicle j1850-vpw@7 --demo-rate 2
caruspex --demo-clock --replay drive.jsonl --replay-pacing realtime
```

O veículo ou a gravação é escolhido com `--demo-vehicle`, `--demo`, `--demo-pack` ou `--replay`, ou num ficheiro de
configuração de início indicado com `--demo-config`. Só esse é oferecido na página **Ligar**. Fica na memória ao
desligar, por isso ligar de novo continua a mesma execução no tempo atual.

A barra de título mostra o tempo de execução. Abre o painel de controlo do tempo, que pausa o relógio enquanto está
aberto. O painel mostra a predefinição e as definições de tempo e oferece:

- a velocidade: um campo numérico, os botões 0.25, 0.5, 1, 2 e 10, e **O mais rápido possível**;
- **Pausar** e **Retomar**;
- avanço rápido de um número de segundos ou até um tempo de execução, que executa cada evento pelo caminho;
- saltar um número de segundos, que avança sem executar os eventos pelo meio e distorce a simulação.

| Opção | O que faz |
|---|---|
| `--demo-rate <r>` ou `--demo-rate max` | a velocidade inicial, ou o mais rápido possível |
| `--demo-preset <name>` | uma de `realistic`, `measure`, `deterministic`, `detailed-instant`, `collapsed`, `sequencing-only` |
| `--demo-sim-latency none\|grouped\|per-item` | como o simulador marca o tempo das suas respostas |
| `--demo-app-processing real\|encoded\|zero` | tempo medido, fixo ou nenhum para o processamento na aplicação |
| `--demo-idle paced\|skip` | esperar o tempo de inatividade, ou passar diretamente ao evento seguinte |
| `--demo-start-date <date>` | a data do tempo de execução 0 |
| `--demo-script <file>` | executar comandos do ambiente de teste em tempos de execução dados |
| `--demo-record-costs <file>` | escrever num ficheiro os tempos de processamento medidos, com processamento real |
| `--demo-log-scheduling` | escrever o registo de agendamento do simulador |
| `--demo-debug-clock-events` | apenas para depurar o relógio da aplicação: enviar todos os eventos do relógio. Muito ruidoso e gera muitos dados; desativado por predefinição |
| `--replay-pacing realtime\|fast` | a reprodução inicial de uma gravação |

A ferramenta de linha de comandos executa os mesmos scripts do ambiente de testes com `caruspex_cli log --demo-clock --demo-script <file>` e regista os custos com `--demo-record-costs <file>`. Não tem janela e rejeita comandos de script que controlam o painel de controlo do tempo. Se um comando do script falhar, a ferramenta de linha de comandos termina com um erro.

Normalmente, a aplicação não envia eventos `demo_clock`. A interface lê o estado atual do relógio cinco vezes por
segundo. Use `--demo-debug-clock-events`, ou `"debug_clock_events": true` no ficheiro de configuração de arranque
de `--demo-config`, apenas para descobrir porque o relógio funciona mal. Este modo de depuração é muito ruidoso e
gera muitos dados. Está desativado por predefinição. A ferramenta de linha de comandos aceita o mesmo campo de
configuração, mas não escreve eventos do relógio.

Durante a reprodução de uma gravação, o mesmo painel mostra o número da passagem. A reprodução em tempo real corre à
velocidade 1, a rápida o mais rápido possível, e pode escolher-se qualquer outra velocidade. A gravação não define o
relógio: as suas respostas são agendadas no tempo de execução, e quando uma passagem termina começa a seguinte.

## Pacotes de veículo

Em vez do carro integrado, a demonstração pode carregar um pacote de veículo. É um arquivo JSON que descreve um carro:
protocolo, centrais, valores, VIN e falhas. Ele é feito para quem testa o Caruspex ou desenvolve em cima dele.

Na página **Conectar**, escolha o carro de demonstração e depois o pacote na lista logo abaixo. O campo **Semente** aceita um número ou `random`.
A mesma semente repete uma execução.

| Pacote integrado | O que é |
|---|---|
| `j1850-pwm-no-vin` | J1850 PWM, sem VIN, nível de combustível só pela requisição própria do fabricante |
| `j1850-vpw` | J1850 VPW com VIN e nível de combustível |
| `iso9141-no-vin` | ISO 9141-2, sem VIN, só alguns poucos valores |
| `can29-two-units` | CAN de 29 bits, duas centrais respondem à mesma requisição |
| `kwp-fast` | KWP2000 com inicialização rápida |
| `multi-ecu-legacy` | J1850 VPW, as respostas de duas centrais colidem |
| `refuel-and-disconnect` | o tanque é abastecido e a conexão cai, em um momento fixo |
| `intermittent-faults` | falhas e silêncios que acontecem por acaso |
| `wrong-fuel-sender` | CAN, um sensor de combustível que marca 75 % com um nível real de 50 %, com oscilação, e o consumo em 015E |

### Iniciar um pacote sem a página

| Linha de comando | Aplicativo | O que faz |
|---|---|---|
| `--demo-pack <id or path>` | `CARUSPEX_DEMO_PACK=<id or path>` | carrega um pacote integrado ou um arquivo |
| `--demo-seed <number or random>` | `CARUSPEX_DEMO_SEED=<number or random>` | define a semente |
| `--accept-pack-problems` | `CARUSPEX_DEMO_PACK_ACCEPT_PROBLEMS=1` | conserta pequenos erros no pacote e os lista |

### Um pacote a partir da sua própria gravação

`caruspex_cli pack-from-recording <recording> -o <pack.json>` transforma uma [gravação](Reports-and-recordings.md#recordings) em um
pacote que responde como o carro gravado.

- O VIN, os números de série, os códigos de oficina e os endereços são trocados por outros inventados. Com `--include-vin` eles permanecem.
- O resumo mostra cada valor trocado ao lado do original. Não compartilhe com ninguém.
- Um arquivo que já existe só é substituído com `--force`. A gravação nunca é alterada.

### Escrever um pacote

- Os **valores** podem ser fixos, seguir o percurso integrado, ou ser uma rampa, uma curva, degraus, uma sequência ou ruído. Uma `sequence` avança
  cada vez que é lida; com `repeat` em false ela fica no último valor.
- Os **eventos** acontecem em um momento fixo (`at_s`), depois de um número de requisições (`at_request`) ou por acaso (`chance_per_request`,
  `rate_per_minute`, limitados por `cooldown_s`, `max_times`, `after_s` e `before_s`). Eles derrubam a conexão, calam uma
  central ou mudam as falhas dela.
- **Colisões**: `collision` faz uma resposta chegar como `data_error`, `garbled` ou `duplicate`.
- **Depois de uma queda** causada por um evento, conectar de novo continua a mesma execução. Se você mesmo desconectar ou escolher outro
  pacote ou outra semente, ela começa de novo.
- **Repetir uma execução**: eventos que seguem o tempo podem cair em outra requisição em um computador mais lento.
- **Limites**: um arquivo tem no máximo 1 MB. Campos desconhecidos, valores que se referem uns aos outros em círculo e cadeias de mais de 16
  valores são recusados. Cada erro é indicado com o lugar onde está, por exemplo `signals.fuel.then[1].clamp`.
