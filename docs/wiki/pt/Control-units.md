<!-- en: 8d2e8137 -->
# Centrais

Um carro tem muitos computadores pequenos. Um leitor simples só consulta o motor. A página **Todas as centrais** (modo
Profissional) consulta todas as que consegue alcançar: ABS, airbag, painel de instrumentos, ar-condicionado e mais.

<img src="../screenshot-ecus.png" alt="Lista de centrais com suas falhas" width="800">

## Uma busca

1. Conecte com a ignição ligada e abra **Todas as centrais**.
2. Inicie a busca. Ela só lê.
3. Cada central mostra nome, número da peça, versão do software e falhas com o tipo de defeito, como um curto-circuito.

O Caruspex usa a lista de endereços da marca detectada. Você também pode buscar em todos os endereços usuais, o que demora mais.
Toda busca completa é guardada na [garagem](Garage-and-backup.md) e comparada com a anterior.

## Bom saber

- **Uma central que não responde** pode simplesmente não estar instalada, ou está dormindo. Algumas centrais ficam caladas por cerca de cinco segundos
  depois de uma pergunta feita a todas as centrais. Se faltar uma que deveria estar lá, o Caruspex espera e pergunta a ela mais uma vez.
- **Tempo de resposta e silêncio**: quando uma central só respondeu depois de ser consultada de novo, os detalhes dela podem
  mostrar por quanto tempo ficou calada e com que rapidez responde, incluindo o tempo que o adaptador leva. Esse silêncio não é
  uma falha.
- **Uma central que se recusa** aparece como "não pode ser lida", nunca como "sem falhas". O resultado cita as centrais que não puderam ser lidas.
- **Quando a conexão cai** durante uma busca, as centrais que vinham depois aparecem como "não perguntada", e não como "não instalada".
- Em **carros sem CAN**, um ELM327 muitas vezes só alcança o motor. Falhas do motor, valores ao vivo e prontidão continuam funcionando aí.
- **Alarme**: alguns carros podem disparar o alarme quando certa central é consultada. O Caruspex deixa essa central de fora e
  avisa. Ela só é consultada quando você aperta **Consultar mesmo assim**.
- **Redes extras**: com um adaptador OBDLink compatível, as centrais de carroceria da Ford (MS-CAN) e da General Motors (SW-CAN)
  também podem ser consultadas.
- **Apagar** funciona por central e só nas centrais que a última busca encontrou. O Caruspex pergunta antes.

## Qual caminho alcança o quê

| Carro | Caminho |
|---|---|
| maioria dos carros a partir de cerca de 2008 | ELM327 ou OBDLink por CAN (UDS) |
| VW, Audi, Seat, Skoda, cerca de 2004 a 2012 | VW TP 2.0 por um adaptador ou uma interface CAN |
| VW, Audi, Seat, Skoda, cerca de 1990 a 2004 | OBDLink, cabo KKL, veja [Carros VW e BMW antigos](Older-VW-and-BMW-cars.md) |
| BMW e Mini a partir da série F | cabo ENET ou ELM327 |
| carros com DoIP, a partir de cerca de 2016 | cabo de rede; as listas de endereços ainda são curtas |
| caminhões e ônibus | SAE J1939 |

{{units}} centrais em {{unit-families}} famílias de marcas são conhecidas por nome e endereço. Alguns carros mais novos não deixam
ninguém além das ferramentas do próprio fabricante passar pelo gateway. O Caruspex não tenta contornar isso.
