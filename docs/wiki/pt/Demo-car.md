<!-- en: 78ec6ef8 -->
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
