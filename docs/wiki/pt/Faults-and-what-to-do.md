<!-- en: 018936df -->
# Falhas e o que fazer

## A memória de falhas

A página **Memória de falhas** lê o que as centrais guardaram e explica em palavras simples.

<img src="../screenshot-faults.png" alt="Memória de falhas com explicações" width="800">

Para cada código você vê:

- se ele está **armazenado**, **pendente** ou é **permanente**, e qual central o relatou,
- quão urgente é, igual em todas as páginas. A falha mais urgente fica no topo e já aberta,
- causas comuns, o que você mesmo pode verificar e uma faixa de custo aproximada,
- onde a peça fica no carro.

| Tipo | Significado |
|---|---|
| Pendente | Visto uma vez, ainda não confirmado. A luz de advertência continua apagada. |
| Armazenado | Confirmado. A luz do motor geralmente está acesa. |
| Permanente | Não pode ser apagado manualmente. O carro o remove depois de ver por conta própria que a falha sumiu. |

Alguns carros, por exemplo da Ford, também listam todo código cujo teste só ainda não foi executado. Esses não são falhas, então o Caruspex
os deixa de fora.

Em freios, direção, airbag e ABS, o Caruspex não promete que você pode continuar dirigindo. Um código de falha não tem como saber isso.

Códigos do fabricante, como P1xxx, significam coisas diferentes em cada marca. O Caruspex usa o significado da marca que ele
detectou. Quando só uma fonte dá o significado, ele avisa.

## O que fazer?

Esta página separa tudo o que o Caruspex encontrou em três níveis:

| Nível | Significado |
|---|---|
| **Parar já** | Não continue dirigindo, desligue o motor, peça ajuda. |
| **Logo para a oficina** | Você pode continuar dirigindo, mas mande ver nas próximas semanas. |
| **Pode esperar** | Até a próxima revisão, ou se resolve sozinho. |

Cada item diz o porquê, quanto pode custar e o que falar na oficina. A tomada de diagnóstico não consegue dizer se a luz do motor
está *piscando* ou se uma luz de advertência vermelha está acesa, por isso há duas caixas perguntando isso a você.

<img src="../screenshot-todo.png" alt="O que fazer, separado em três níveis" width="800">

> Um código de falha indica um sintoma, nem sempre a peça quebrada. Freios, airbags e direção são coisa para mãos treinadas.

## Apagando falhas

O Caruspex pergunta antes de apagar e lê a memória de novo depois.

- **Apagar não é consertar.** Uma falha cuja causa continua lá volta a aparecer.
- Isso também zera os **monitores de prontidão**. Até o carro completar vários percursos, uma inspeção de emissões pode reprovar.
- O freeze frame, que mostra o momento em que a falha apareceu, é perdido. Salve um [relatório](Reports-and-recordings.md) antes.
- **Apagar de forma persistente** tenta várias vezes. O número de tentativas está nas configurações.

Uma central individual só pode ser apagada quando a última busca a encontrou, veja [Centrais](Control-units.md).

### O reparo está segurando?

Depois de apagar, a garagem lembra os códigos. Após cada leitura, a página de falhas diz o que aconteceu com eles: voltaram,
ainda não foram testados ou até agora não voltaram. Ela também pergunta **O que era no final?** Você escolhe a peça, e a
resposta fica com o carro. Se o código voltar, você vê o que foi da última vez. Se quiser, compartilhe a resposta: só saem o
código, o tipo de carro, a peça e a sua frase. Quando bastante gente tiver contado, o Caruspex mostra o que um código
costumava ser.

## Caminhões

Em caminhões e ônibus, o Caruspex lê as falhas ativas e as anteriores por SAE J1939, com as luzes que as acompanham.

## O léxico

O **Léxico de códigos de falha** no modo Profissional explica códigos sem precisar de um carro. Busque por código ou por palavra,
por exemplo `P0301` ou "sonda lambda", e filtre por marca. Os códigos genéricos também estão no
[site](https://senseiissei.github.io/Caruspex/en/dtc/index.html), uma página para cada um.

## Salvando a lista

A lista pode ser salva como CSV, e tudo junto como um [relatório](Reports-and-recordings.md).
