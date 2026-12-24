<!-- en: c82049dd -->
# Falhas e o que fazer

## A memória de falhas

A página **Memória de falhas** lê o que as centrais guardaram e explica em palavras simples.

<img src="../screenshot-faults.png" alt="Memória de falhas com explicações" width="800">

Para cada código você vê:

- se ele está **armazenado**, **pendente** ou é **permanente**, e qual central o relatou,
- um semáforo e a resposta à primeira pergunta: *posso continuar dirigindo?*
- causas comuns, o que você mesmo pode verificar e uma faixa de custo aproximada,
- onde a peça fica no carro.

| Tipo | Significado |
|---|---|
| Pendente | Visto uma vez, ainda não confirmado. A luz de advertência continua apagada. |
| Armazenado | Confirmado. A luz do motor geralmente está acesa. |
| Permanente | Não pode ser apagado manualmente. O carro o remove depois de ver por conta própria que a falha sumiu. |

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

## Caminhões

Em caminhões e ônibus, o Caruspex lê as falhas ativas e as anteriores por SAE J1939, com as luzes que as acompanham.

## O léxico

O **Léxico de códigos de falha** no modo Profissional explica códigos sem precisar de um carro. Busque por código ou por palavra,
por exemplo `P0301` ou "sonda lambda", e filtre por marca. Os códigos genéricos também estão no
[site](https://senseiissei.github.io/Caruspex/en/dtc/index.html), uma página para cada um.

## Salvando a lista

A lista pode ser salva como CSV, e tudo junto como um [relatório](Reports-and-recordings.md).
