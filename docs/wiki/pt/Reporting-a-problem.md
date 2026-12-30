<!-- en: c2b7611d -->
# Comunicando um problema

## O jeito fácil

Aperte **Comunicar um problema** na barra de título ou nas configurações. O Caruspex cria um relatório no seu aparelho e mostra o
**texto exato** antes que qualquer coisa aconteça com ele. Acrescente uma frase, se quiser, e escolha:

| Caminho | Quem vê o quê |
|---|---|
| **Relatar no GitHub** | o relatório é público, com o nome da sua conta |
| **Enviar por e-mail** | só eu o recebo, com o seu endereço de e-mail |
| **Enviar de forma anónima** | só eu o recebo, sem o seu nome; o servidor vê o seu endereço IP e não o guarda |

Você também pode copiá-lo ou salvá-lo. Se o servidor não estiver acessível, o relatório espera no seu aparelho e sai mais tarde. Um relatório longo vai compactado, como uma única palavra longa no final. Se mesmo assim for longo demais, o Caruspex o copia e diz onde colá-lo.

| No relatório | Nunca no relatório |
|---|---|
| versão, sistema, idioma | os últimos sete caracteres do VIN |
| a mensagem de erro | números de série e o número do imobilizador |
| tipo de adaptador e o protocolo | endereços e o nome do adaptador |
| marca, modelo e ano do carro | suas notas na garagem |
| os últimos pedidos ao carro com as respostas | sua pasta pessoal |
| as últimas páginas e botões, e o que o programa estava fazendo | o que você digitou em qualquer outro lugar |

## Faltam centralinas ou não liga

Carrega em **Verificar o carro todo**. O botão está junto ao erro quando a ligação falha, na página inicial quando não foram encontradas centralinas, na janela para comunicar um problema e nas definições. Liga a ignição, fica parado e espera alguns minutos. O Caruspex só lê: o adaptador, o carro, cada valor uma vez, as avarias e cada centralina.

No fim há **um ficheiro** com tudo o que o adaptador e o carro disseram, com tempos. Podes ver tudo antes; o que nunca está num relatório também não está lá. **Enviar o ficheiro** envia-o para o meu servidor e mostra um número que podes indicar no GitHub. Se não funcionar: **Guardar e abrir o e-mail** guarda o ficheiro, mostra-o na pasta e abre um e-mail para mim: arrasta o ficheiro para lá. Não o publiques no GitHub, onde todos o podem ler.

## Qual caminho

| O quê | Onde |
|---|---|
| algo não funciona | [relato de erro](https://github.com/SenseiIssei/Caruspex/issues/new?template=bug-report.yml) |
| funciona, ou não funciona, no meu carro | [relatório de teste](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) |
| sinto falta de algo | [pedido de recurso](https://github.com/SenseiIssei/Caruspex/issues/new?template=feature-request.yml) |
| tenho uma dúvida | [discussões](https://github.com/SenseiIssei/Caruspex/discussions/new?category=questions-and-help) |
| uma falha de segurança | em particular, veja [Segurança](Security.md) |
| uma pergunta, ou sem conta no GitHub | e-mail para [dev@senseiissei.dev](mailto:dev@senseiissei.dev) |

Pode ser em alemão ou em inglês.

## O que mais ajuda

1. A versão do Caruspex e do seu sistema.
2. Marca, modelo, ano e motor do carro.
3. O adaptador, com o nome impresso nele.
4. O que você fez, o que esperava e o que aconteceu.
5. Uma [gravação](Reports-and-recordings.md#recordings) feita com **Compartilhar gravação**.

**Tudo no GitHub é público.** Não publique seu VIN completo, sua placa nem seu nome.

Eu cuido do Caruspex sozinho, no meu tempo livre. Leio todos os relatos, mas não posso prometer quando vou chegar neles.
