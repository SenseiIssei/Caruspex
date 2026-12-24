<!-- en: 13f59ccb -->
# Veículos e cobertura

## A resposta curta

- **Dados do motor e falhas** funcionam em todo carro com OBD-II ou EOBD: nos EUA a partir de 1996, na Europa gasolina a partir de
  2001 e diesel a partir de 2004.
- **Todas as centrais** dependem da marca e do ano, veja [Centrais](Control-units.md#which-way-reaches-what).
- **Carros antigos** do grupo VW a partir de cerca de 1990 funcionam com um cabo KKL.
- **Motos** a partir da Euro 5 funcionam com um cabo adaptador para o conector delas, **caminhões e ônibus** por SAE J1939.
- Carros sem tomada de diagnóstico também estão no catálogo, e o Caruspex avisa que não há o que conectar.

A página **Veículos** no modo Profissional informa, para cada modelo, qual tomada ele tem, onde ela fica e qual caminho funciona.
Ela também verifica um VIN.

<img src="../screenshot-vehicles.png" alt="Catálogo de veículos" width="800">

## Em números

| O quê | Quantos |
|---|---:|
| Marcas | {{brands}} |
| Gerações de modelos | {{generations}} |
| Gerações com o local exato da tomada | {{sockets}} |
| Centrais conhecidas por nome | {{units}} |
| Famílias de marcas dessas centrais | {{unit-families}} |

Os números são contados a partir do código-fonte atual, então podem estar um pouco à frente da versão publicada mais nova.

## Estar no catálogo não é o mesmo que ter sido testado

| Nível | O que significa |
|---|---|
| No catálogo | O Caruspex conhece o modelo, sua tomada e seu protocolo. |
| Dados disponíveis | Há endereços de centrais, códigos do fabricante ou valores do fabricante para ele, de fontes livres. |
| Testado | Alguém testou o Caruspex nesse carro e relatou, veja [Carros testados](Tested-cars.md). |

Grande parte dos dados vem dos Estados Unidos. Um fabricante pode usar um código de forma diferente em um carro para outro mercado.

## Lendo a lista de cobertura

[docs/coverage.md](../coverage.md) é uma lista em alemão para mantenedores que o `tools/coverage.py` escreve sozinho. Ela mostra para
qual parcela das gerações existe cada coisa: modelo a partir do VIN, dimensões, códigos de motor, valores do fabricante, centrais,
códigos do fabricante e tomada. As colunas *weighted* (ponderadas) contam cada geração conforme a frequência com que ela está nas
ruas, então um carro comum pesa mais que um raro. Abaixo há uma lista de lacunas, as mais úteis primeiro.

## Falta algo ou algo está errado?

Me avise com um [relatório](Reporting-a-problem.md), ou acrescente você mesmo:
[Adicionando dados e adaptadores](Adding-data-and-adapters.md).
