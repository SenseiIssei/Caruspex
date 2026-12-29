<!-- en: 92619711 -->
# Programas de IA

Um programa de IA no seu computador pode ler o carro por meio do Caruspex. Você pergunta com as suas palavras, por exemplo "O
que há de errado com o meu carro?", a IA escolhe a consulta e o Caruspex faz a leitura. Isso funciona com todo programa que fala
o *Model Context Protocol* (MCP).

**Até agora isso só foi testado com o carro de demonstração, com gravações e com adaptadores simulados, não num carro de verdade.**

## Antes de começar

- **As respostas vão para a IA que você escolheu**, na maioria dos programas para os servidores do fabricante dela. Por isso o
  VIN é encurtado e os números de série ficam de fora. A garagem nunca é lida.
- **Só com o carro estacionado**, nunca enquanto dirige.
- **Uma IA pode errar.** O Caruspex diz o que foi medido. O que a IA faz disso é por conta dela. Um código de falha nomeia um
  circuito, não a peça a comprar.

## Como configurar

1. Você precisa da [ferramenta de linha de comando](Command-line.md) `caruspex_cli`. O instalador do Windows já a traz.
2. Cadastre-a no seu programa de IA como servidor local: o caminho completo do `caruspex_cli` como comando e `mcp` como
   argumento. A entrada exata para cada programa está em [docs/mcp.md](../mcp.md#setting-it-up).
3. Experimente sem carro: peça à IA que se conecte ao carro de demonstração.

O programa de IA inicia o Caruspex sozinho e o encerra depois. Nenhuma porta de rede é aberta.

## O que a IA pode fazer

| Ela pode | Precisa do carro |
|---|---|
| explicar um código de falha, achar um modelo e sua tomada, listar os adaptadores | não |
| ler falhas, valores ao vivo, prontidão, as centrais e a verificação geral | sim |
| apagar falhas do motor e do câmbio, só se você permitiu na partida | sim |

Não há codificação, nem teste de atuadores, nem comando digitado à mão. Essas ferramentas não existem ali.

## Deixar que ela leia junto com o app

Quando o Caruspex está aberto e conectado, a IA pode usar essa conexão, também com adaptadores Bluetooth LE, que ela não
consegue abrir sozinha. Ligue isso nas [configurações](Settings.md), em **A IA acompanha**. Termina quando você fecha o Caruspex.

- Ali a IA só pode ler. Por esse caminho não é possível apagar.
- O que você clica vem primeiro. Você pode minimizar o Caruspex ou trabalhar em outra janela, a IA continua lendo.
- Em um carro sem VIN, o modelo que você escolheu no Caruspex vale para a IA também.
- A barra de título mostra que está ligado e o que está sendo lido. **O que a IA leu** lista os últimos pedidos.

## Permitir que ela apague falhas

Sem o argumento `--allow-clear` e uma pasta, a IA não consegue apagar nada. Com ele, o Caruspex primeiro salva os códigos nessa
pasta. Depois o seu programa de IA mostra uma pergunta do Caruspex com os códigos. Só o seu sim ali vale, e só uma vez. Leia
antes [o que o apagamento faz](Faults-and-what-to-do.md#clearing-faults).

## Bom saber

- Um adaptador atende um programa por vez. Desconecte o app antes, ou deixe a IA acompanhar.
- Um adaptador Wi-Fi em um endereço diferente de `192.168.0.10:35000` precisa ser permitido com `--wifi`.
- **Toyota 4Runner de 2003 e 2004:** acrescente `--no-can`, veja
  [Protocolos](Protocols.md#a-car-that-must-not-be-asked-over-can).
- Todos os argumentos e a ajuda com problemas estão em [docs/mcp.md](../mcp.md).
