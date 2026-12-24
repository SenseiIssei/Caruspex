<!-- en: b4c6cc36 -->
# Segurança e limites

O Caruspex é um projeto de hobby gratuito, sem nenhuma garantia, como diz a [licença MIT](../../LICENSE). Você o usa por sua conta
e risco.

## Regras para você

- **Nunca mexa nele enquanto dirige.** Prepare tudo com o carro estacionado. Um passageiro pode olhar os valores.
- Faça qualquer coisa que faça o carro fazer algo somente com o carro estacionado e travado com segurança, e somente em carros nos
  quais você tem permissão para mexer.
- O Caruspex não substitui uma oficina. Freios, airbags e direção são coisa para mãos treinadas.
- Não mexa no sistema de alta tensão de carros elétricos.

## O que o Caruspex pode mudar em um carro

Todo o resto só lê.

| O quê | Onde | Limites |
|---|---|---|
| Apagar códigos de falha | Memória de falhas, centrais, páginas K-Line | pergunta antes; uma central individual só se a última busca a encontrou |
| Teste de saídas | cabo KKL | pergunta antes; somente motor, ar-condicionado e central elétrica; movimenta peças de verdade |
| Ajuste básico da borboleta | cabo KKL | pergunta antes; somente o motor por KWP1281, somente os blocos 060 e 098 |

A ferramenta de linha de comando só consegue apagar, e faz isso sem perguntar, porque o comando é a decisão.

Comandos digitados à mão e listas de valores próprias só conseguem ler. Alguns valores precisam da sessão de diagnóstico estendida,
que o Caruspex abre somente para lê-los, veja [Valores ao vivo](Live-values.md#values-of-the-maker).

## O que esta versão não faz

Ela não codifica centrais nem grava valores de adaptação.

## O que ele nunca faz

- reprogramar centrais ou gravar na memória delas
- quilometragem, imobilizador, chaves, dados de airbag e de colisão, tacógrafos
- codificar freios ou direção
- desativar o controle de emissões
- contornar o acesso protegido de uma central, coletar ou adivinhar códigos de acesso

Isso não vai mudar, e pull requests que acrescentem isso são fechados. Grande parte é ilegal em muitos países.

## Limites do resultado

- Um código de falha indica um sintoma, nem sempre a causa.
- Os significados podem vir de uma única fonte, e nesse caso o app avisa.
- A maioria dos carros e adaptadores ainda não foi confirmada em um carro de verdade, veja [Carros testados](Tested-cars.md).
- Apagar não é consertar e pode fazer uma inspeção de emissões reprovar por um tempo.
