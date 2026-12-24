<!-- en: 9d8f9f58 -->
# Carros VW e BMW antigos

Estas páginas são para carros anteriores ao diagnóstico por CAN. Elas ficam no modo Profissional, em **Carros antigos (K-Line)**, e
usam um cabo com chip serial em vez de um ELM327. Funcionam no computador, não no celular.

## VW, Audi, Seat e Skoda com um cabo KKL

Um cabo KKL (VAG 409.1) alcança todas as centrais de carros de cerca de 1990 a 2004. O Caruspex fala KWP1281 e KWP2000 e descobre
sozinho qual deles a central usa.

| Página | O que faz |
|---|---|
| Primeiro teste no carro | testa o cabo e o carro passo a passo, só lê, o melhor lugar para começar |
| Centrais via KKL | busca, falhas, blocos de medição |
| Corpo de borboleta | ajuste básico da borboleta |
| Adaptação e testes de saídas | lê canais de adaptação, executa o teste de saídas |

### Preparando o cabo

1. Se puder, pegue um cabo com chip FTDI original. Os clones mais baratos perdem bytes.
2. No Windows, ajuste o **temporizador de latência** da porta para 1 ms: Gerenciador de Dispositivos, Portas, seu cabo, Configurações de Porta, Avançado.
3. Ligue direto no computador, sem hub USB, e feche outros programas de diagnóstico.
4. Teste sem o carro: `caruspex_cli kklcheck --port COM3`

### O que é limitado, e por quê

- **Ajuste básico** da borboleta: somente por KWP1281, somente no motor, somente os blocos 060 e 098. Por KWP2000 e
  TP 2.0 ele está fechado, porque não há um jeito seguro documentado. Por favor, não o use por esses protocolos em versões anteriores à 0.32.
- **Teste de saídas**: somente no motor (01), ar-condicionado (08) e central elétrica (09). Ele movimenta peças de verdade, por isso
  fica fechado para airbag, freios, direção e todo o resto.
- **Canais de adaptação** são somente leitura. Um valor errado no canal errado pode inutilizar um carro.

Tudo o que movimenta uma peça pergunta antes. Estacione o carro, motor desligado, mãos fora do compartimento do motor.

## BMW série E pela K-Line

Com um **cabo K+DCAN** na posição K-Line, a página **BMW pela K-Line** consulta as centrais dos E36 a E90 até cerca de março de
2007 por DS2, KWP2000 e BMW-FAST. Uma busca leva cerca de meio minuto.

- São mostradas as centrais com sua identificação e falhas. A BMW não publica textos para esses códigos, então a maioria são só números.
- É possível apagar depois de uma pergunta. Codificação, adaptação e testes de saídas não existem aqui.
- A posição D-CAN do cabo não é suportada.

> Esta parte só foi testada em carros simulados até agora, não em um BMW de verdade. Um [relatório](Reporting-a-problem.md) ajuda.

Para BMW e Mini a partir da série F, use um cabo ENET ou um ELM327, veja [Centrais](Control-units.md).

Mais sobre os cabos: [KKL](https://senseiissei.github.io/Caruspex/en/kkl.html),
[K+DCAN](https://senseiissei.github.io/Caruspex/en/kdcan.html), [ENET](https://senseiissei.github.io/Caruspex/en/enet.html).
