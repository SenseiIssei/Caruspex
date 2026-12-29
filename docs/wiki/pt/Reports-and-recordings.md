<!-- en: beef3d2d -->
# Relatórios e gravações

## Relatório de diagnóstico

O relatório coloca no papel o veículo, a verificação de saúde, as falhas, a prontidão, o freeze frame e os testes de componentes,
para você ou para a oficina.

- No app: pela garagem enquanto o carro está conectado, ou no final de uma verificação. No computador é um PDF; no celular, uma
  página HTML que qualquer navegador consegue mostrar e imprimir.
- Pelo terminal: `caruspex_cli report --port COM5 report.pdf`
- Um código QR pode passar uma versão curta para outro celular. Do VIN mostra só marca, modelo e ano.

O relatório contém o VIN, porque a oficina precisa dele. Dê uma olhada antes de passar adiante.

## Relatório de teste

**Ler tudo** na página inicial termina com **Criar relatório de teste**. Ele é destinado ao projeto e deixa de fora o VIN e a
placa. Primeiro você vê o texto e decide se quer copiar, salvar, enviar por e-mail ou publicar.

## Gravações

Uma gravação contém cada comando e cada resposta de uma sessão. Ela ajuda a encontrar um erro no Caruspex sem o seu carro.

1. Abra o registro embaixo e aperte **Gravar**.
2. Faça o que você quer gravar e depois **Parar gravação**.
3. **Compartilhar gravação** faz uma cópia para os outros e mostra o que continua nela.

| Removido da cópia | Continua nela |
|---|---|
| os últimos dígitos do VIN, porta e endereço do adaptador, a hora do dia, números de série e códigos de oficina | pedidos e respostas, tipo de adaptador, protocolo, data |

Uma gravação pode ser reproduzida na página **Conectar** ou com `--replay <file>`, no app e na linha de comando.

## O log

O log mostra o que o Caruspex e o carro dizem um ao outro. O VIN, os números de série e os endereços ficam escondidos ali, então uma
captura de tela não os entrega. **Copiar** leva o texto inteiro, por exemplo para uma pergunta no GitHub, e deixa de fora
o nome do adaptador também. Do VIN ficam no máximo o fabricante, o modelo e o ano.

Um arquivo de log, que você pode ligar nas [configurações](Settings.md), guarda tudo. Não o publique.

## Valores em CSV

**Valores ao vivo** salva arquivos CSV, e `caruspex_cli log` também. **Comparar viagens** lê os dois.
