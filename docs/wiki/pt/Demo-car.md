<!-- en: 26a48e48 -->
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
| `random-drive-car` | CAN, um carro cujo percurso e física são aleatórios e escritos como fórmulas |
| `tank-sim-random-van` | J1850 PWM, uma carrinha com depósito e abastecimentos aleatórios e ruído realista; nível de combustível apenas através de 2216C1 |
| `tank-sim-random-van-low-noise` | J1850 PWM, a mesma carrinha com pouco ruído |

### Iniciar um pacote sem a página

| Linha de comando | Aplicativo | O que faz |
|---|---|---|
| `--demo-pack <id or path>` | `CARUSPEX_DEMO_PACK=<id or path>` | carrega um pacote integrado ou um arquivo |
| `--demo-variant <name>` | | aplica uma variante nomeada do pacote (repetível) |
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
- **Notas (`note`)**: cada objeto de um pacote pode ter uma string `"note"`, um comentário para quem lê o pacote. Ela não é guardada, não muda nada enquanto o pacote é executado, não aparece no aplicativo e não é traduzida. Os outros campos desconhecidos continuam a ser indicados.
- Por convenção, os sinais intermediários que não fazem parte do que o carro informa chamam-se `tmp_<parte>_...`, em que `<parte>` indica a parte do pacote a que pertencem, como `tmp_trip_`, `tmp_tank_` ou `tmp_noise_`, e os sinais de cada parte ficam juntos no arquivo. Um sinal intermediário lido por apenas uma fórmula é inserido nessa fórmula quando o pacote é carregado.
- Em `random-drive-car`, `starts` (partidas do motor até agora) e `litres_used` (combustível usado desde o início da execução) estão lá para serem observados durante os testes; nada no pacote os lê.
- **Limites**: um arquivo tem no máximo 1 MB. Campos desconhecidos, valores que se referem uns aos outros em círculo e cadeias de mais de 16
  valores são recusados. Cada erro é indicado com o lugar onde está, por exemplo `signals.fuel.then[1].clamp`.
