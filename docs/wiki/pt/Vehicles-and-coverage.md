<!-- en: 5168727b -->
# Veículos e cobertura

## A resposta curta

- **Dados do motor e falhas** funcionam em todo carro com OBD-II ou EOBD: nos EUA a partir de 1996, na Europa gasolina a partir de
  2001 e diesel a partir de 2004. Para outros países, veja [Japão, China e Coreia](#japan-china-and-korea).
- **Todas as centrais** dependem da marca e do ano, veja [Centrais](Control-units.md#which-way-reaches-what).
- **Carros antigos** do grupo VW a partir de cerca de 1990 funcionam com um cabo KKL.
- **Motos** a partir da Euro 5 funcionam com um cabo adaptador para o conector delas, **caminhões e ônibus** por SAE J1939.
- Carros sem tomada de diagnóstico também estão no catálogo, e o Caruspex avisa que não há o que conectar.

A página **Veículos** no modo Profissional informa, para cada modelo, qual tomada ele tem, onde ela fica e qual caminho funciona.
Ela também verifica um VIN.

<img src="../screenshot-vehicles.png" alt="Catálogo de veículos" width="800">

## Japão, China e Coreia

| Fabricado para | Diagnóstico padrão para dados do motor e falhas |
|---|---|
| Japão | Modelos novos desde outubro de 2008, modelos antigos ainda em produção e importados desde setembro de 2010. Lá se chama J-OBD II e usa a mesma tomada e os mesmos protocolos. |
| China | Obrigatório desde 2008, para todos os carros a gasolina vendidos desde meados de 2009. |
| Coreia | Carros a gasolina em etapas a partir de 2005 e todos eles a partir de 2007, como o ministério do meio ambiente planejou em 2004. |

- **Carros mais antigos** podem ter a mesma tomada e mesmo assim não responder. Tentar não custa nada: a leitura não muda nada no carro.
- **Carros fabricados para o Japão** têm um número de chassi como `NHP10-1234567` em vez de um VIN com 17 caracteres. A verificação do VIN na
  página **Veículos** conhece muitos deles e informa a marca e o modelo. O ano do modelo não está no número.
- **Carros elétricos** não são obrigados a fornecer valores padrão. O que funciona com eles está em
  [Bateria e carros elétricos](Battery-and-electric-cars.md).
- **A inspeção oficial** usa os próprios aparelhos, no Japão desde outubro de 2024 também por esta tomada. O Caruspex não a substitui.
  A [verificação de saúde](Health-check.md) mostra antes se há falhas armazenadas. Tire o seu adaptador antes da inspeção.
- Até agora ninguém relatou um teste com um carro fabricado para um desses países. O seu
  [relatório de teste](Tested-cars.md#add-your-car) seria o primeiro.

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

[docs/coverage.md](../coverage.md) é uma lista em inglês para mantenedores que o `tools/coverage.py` escreve sozinho. Ela mostra para
qual parcela das gerações existe cada coisa: modelo a partir do VIN, dimensões, códigos de motor, valores do fabricante, centrais,
códigos do fabricante e tomada. As colunas *weighted* (ponderadas) contam cada geração conforme a frequência com que ela está nas
ruas, então um carro comum pesa mais que um raro. Abaixo há uma lista de lacunas, as mais úteis primeiro.

## Falta algo ou algo está errado?

Me avise com um [relatório](Reporting-a-problem.md), ou acrescente você mesmo:
[Adicionando dados e adaptadores](Adding-data-and-adapters.md).
