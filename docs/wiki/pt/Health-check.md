<!-- en: e7c0706c -->
# Verificação de saúde

Um botão, uma medição rápida e uma nota de 0 a 100. Cada ponto perdido é explicado.

<img src="../screenshot-health.png" alt="Resultado de uma verificação de saúde" width="800">

## Como fazer

1. Conecte e ligue o motor. Com o motor quente o resultado é melhor.
2. Abra **Verificação de saúde**, escolha 15, 30 ou 90 segundos e comece.
3. Leia os achados de cima para baixo: os piores vêm primeiro.

## O que é verificado

Códigos de falha e luz do motor, prontidão, mistura de combustível, sondas lambda, falhas de ignição, arrefecimento e outras
temperaturas, a alimentação de 12 V, os testes de componentes do próprio carro (modo 06) e quanto o carro rodou desde que a
memória foi apagada ou com a luz acesa. Caminhões têm verificações próprias.

O que o carro não respondeu é listado à parte. O resultado nunca afirma saber mais do que o carro disse.

## Como a nota é calculada

Ela começa em 100. Cada observação custa 3 pontos, cada aviso 12, cada achado grave 30. Com um aviso, a nota nunca passa de 84;
com um achado grave, nunca passa de 49, para que um problema grande não se esconda atrás de muitos resultados bons. Se o carro não
responder a nenhuma das verificações, não há nota.

## Cada verificação

Duas páginas no modo Profissional mostram os detalhes:

- **Verificações e emissões**: os monitores de prontidão desde o apagamento e neste percurso, como completar os que estão em aberto
  e o freeze frame. Uma inspeção veicular exige os monitores completos.
- **Monitoramento de componentes**: os resultados dos testes do próprio carro com o valor medido e seus limites, não apenas
  aprovado ou reprovado. Eles ficam guardados na [garagem](Garage-and-backup.md), e a partir do terceiro resultado o Caruspex mostra
  se um valor está caminhando para o limite.

**Verificações e emissões** também tem um campo para comandos do adaptador digitados à mão, como `ATI` ou `0100`. Só é permitido o
que lê ou configura o adaptador.
