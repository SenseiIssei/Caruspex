<!-- en: b21ffc04 -->
# Garagem e backup

Cada carro que o Caruspex já viu ganha uma entrada na **Garagem**, geralmente reconhecido pelo VIN. Tudo fica no seu aparelho.

## O que um carro tem

| Aba | O que há nela |
|---|---|
| Histórico | cada verificação com nota, falhas e hodômetro; um aviso quando o hodômetro diminuiu |
| Serviço | o que vence quando, por distância ou tempo; **Para o calendário** salva as datas como arquivo para o seu telefone ou computador |
| Viagens | as viagens do computador de bordo |
| Registro de abastecimentos | abastecimentos; dois de tanque cheio dão o consumo real |
| Buscas | as últimas buscas de todas as centrais e o que mudou entre elas |
| Testes de componentes | quão perto os testes do próprio carro chegam dos limites ao longo do tempo |
| Nota | o que você quiser lembrar, a capacidade do depósito, e o combustível e a cilindrada que o computador de bordo usa |
| Calibração | curvas deste carro e as medições coletadas para elas |

## Carros sem VIN

Muitos carros antigos não informam um VIN. O Caruspex os reconhece por outras coisas, por exemplo o número de série da central
do motor. Se não tiver certeza, ele pergunta.

- **Adicionar carro sem VIN** cria um carro desses à mão.
- **Este adaptador permanece neste veículo** vincula um adaptador a um carro. Isso ajuda quando o carro não informa nada.
- Se era o carro errado, **Não é este veículo: guardar como carro novo** corrige.
- Escolha o modelo na página inicial. Os textos das falhas e os valores extras passam a segui-lo, também da próxima vez.

## Backup

1. **Fazer backup da garagem** salva tudo em um único arquivo JSON.
2. **Carregar backup** adiciona os carros desse arquivo. Não apaga nada, e um carro que está nos dois
   é mesclado. Para um carro que já está na garagem, a capacidade do depósito e a sua origem, o combustível e a cilindrada são restaurados do backup. Se algum destes valores for diferente, o Caruspex mostra as alterações e pergunta antes de os substituir. Cancelar não carrega nada. Se o backup não tiver um valor válido para algum deles, o carro mantém o valor atual e o Caruspex avisa o utilizador.

Esse também é o jeito de levar sua garagem para outro computador. O arquivo contém os VINs completos e suas notas, então não o
publique.

**Remover** apaga um carro com o histórico dele. Isso não pode ser desfeito.

## Onde estão os arquivos

**Abrir local de armazenamento** nas configurações abre a pasta. A garagem é um único arquivo, `garage.json`. Se ele não puder ser
aberto, porque um programa de backup o está segurando, por exemplo, o Caruspex avisa e tenta de novo. Se estiver danificado, ele
não é sobrescrito, e as três últimas cópias são mantidas.

## Calibração

Alguns sensores medem algo relacionado ao valor que você quer ver, e uma curva converte um no outro: a posição da boia do sensor de nível no combustível do depósito, a tensão da bateria na carga restante, ou a tensão de um sensor de temperatura na temperatura. `INTERP(expr:'name')` em uma equação lê essa curva de uma tabela nomeada do carro, cujos pontos, de outra forma, precisam ser digitados à mão em `garage.json`.

A aba **Calibração** de um carro coleta as medições a partir das quais essa curva pode ser determinada. Cada carro pode ter várias curvas, guardadas em `calibration/<car>/<curve>/` ao lado de `garage.json`.

- **Curvas.** Adicione uma curva a partir de um modelo (nível de combustível, carga da bateria, temperatura ou pressão, sensor próprio) e altere suas configurações: o nome da tabela, o sensor do eixo x com sua solicitação, pacote e cabeçalho, a unidade de saída, se a curva sobe ou desce, uma faixa confiável opcional para sensores com zonas mortas, um sensor de fluxo opcional cujas leituras são somadas ao longo do tempo (taxa de combustível ou corrente da bateria), uma capacidade opcional como a capacidade do depósito, e quais modos de registro a curva usa. O modelo de nível de combustível usa a fonte do nível de combustível e a capacidade do depósito do carro. Alterar os sensores de uma curva que já tem medições é recusado, para não misturar dados de sensores diferentes; crie outra curva em vez disso.
- **Coleta de dados.** A coleta durante a condução e a guarda dos valores brutos ficam desativadas até você ativá-las para uma curva. A linha de status diz se dados estão sendo coletados, e a aba mostra quanto do armazenamento de 8 MiB do carro está usado. Quando o armazenamento está cheio, a coleta pausa e a aba oferece eliminar as medições de uma curva.
- **Registro manual.** Passos medidos guiados: inicie uma sessão, espere o valor ficar estável, registre o valor inicial, adicione uma quantidade medida, como os litros da bomba, e registre o próximo valor estável, quantas vezes for preciso. Pontos de referência: espere o valor ficar estável e informe o valor real conhecido. Ambos funcionam com a coleta durante a condução desativada. Eles exigem que o carro selecionado esteja conectado.
- **Dados coletados.** As medições são listadas por tipo: viagens, paradas estabilizadas, passos medidos e pontos de referência. Cada uma pode ser excluída da conta, incluída novamente ou eliminada. Os dados de uma curva podem ser exportados como JSON ou JSONL, o que basta para você mesmo determinar uma curva e digitá-la como tabela.
- **Calcular uma curva.** O cartão **Calcular e usar curva** mostra a tabela em uso e a proposta calculada como uma imagem da curva e, para curvas cuja entrada e saída têm a mesma unidade, também uma imagem do desvio (valor corrigido menos leitura do sensor). O eixo y vai de -35 % a +10 %, e um valor abaixo de 0 significa que o ponteiro marca mais que o valor corrigido. As partes da faixa sem dados são desenhadas tracejadas. O cartão mostra a confiabilidade da proposta como um número de 100 (boa, média ou preliminar), quanto da faixa tem dados e a capacidade estimada quando existe uma. Escolha um método de cálculo entre os que os dados coletados permitem, ou deixe em automático, e toque em **Calcular agora**. **Calcular uma curva ao final de cada viagem** fica desligado até você ligá-lo; então o fim de cada viagem calcula uma nova proposta em segundo plano. Uma proposta nunca muda sozinha a tabela em uso.
- **Usar uma curva.** **Usar esta curva** pergunta uma vez, diz que o recurso é experimental e grava a proposta na tabela da curva na Garagem. Uma tabela que existia antes, por exemplo digitada à mão, é guardada como cópia. **Descartar** descarta a proposta e deixa a tabela em uso como está. **Voltar para a tabela anterior** restaura a cópia guardada, ou **Voltar ao valor bruto do sensor** remove a tabela quando antes não havia nenhuma. Se a tabela foi editada manualmente depois que a curva foi aplicada, o uso de outra proposta, a volta à tabela anterior e a exclusão da curva pedem confirmação antes; se continuar, a tabela editada será mantida na Garagem com um nome como `fuel_level_saved_1`. Excluir uma curva em uso restaura a tabela anterior à curva. Se o salvamento falhar, nada será alterado.
- **O nível de combustível 012F.** Enquanto uma curva de combustível está em uso, o nível de combustível 012F é lido do sensor dessa curva e passa pela tabela em uso, de modo que 012F mostra a parte do tanque cheio. O sensor é o guardado na curva, por exemplo um valor do fabricante, ou o próprio 012F. Os valores guardados para o carro não são alterados. **Usar esta curva** é recusado, e nada é escrito, se um valor é usado como valor padrão para o nível de combustível e lê um valor diferente do sensor da curva; a mensagem indica esse valor. Se um valor assim for definido mais tarde, enquanto a curva está em uso, 012F mostra esse valor em vez da curva, e o cartão **Calcular e usar curva** diz que a curva de combustível em uso não é usada para 012F e porquê. O cartão também o diz se o sensor da curva não pode ser lido como fonte de 012F, está desligado para o carro ou não é lido, se a tabela da curva já não está na Garagem, ou se outra curva de combustível em uso é a que 012F segue. **Voltar para a tabela anterior** (ou **Voltar ao valor bruto do sensor**) restaura a cópia guardada, ou remove a tabela se antes não havia nenhuma, e deixa de usar a curva para 012F. 012F é então lido de novo como antes: do valor usado como seu valor padrão, da fonte de combustível encontrada para o carro, ou do próprio 012F do carro. Uma curva que não é de combustível, como uma curva de bateria, não altera 012F.
- **Cálculo sem o aplicativo.** A ferramenta de linha de comando pode ajustar uma curva a partir de um arquivo exportado sem o aplicativo: `caruspex_cli calibrate export.json`. Ela mostra a tabela ajustada e a pontuação de qualidade de 100. `--method` escolhe o método, `--trusted-min` e `--trusted-max` substituem a faixa confiável, `--json` mostra o resultado como JSON, `--chart file.svg` grava as imagens da curva e do desvio, e `--animate file.html` grava uma animação de como a curva muda conforme as medições são adicionadas. `--reference curve.json` sobrepõe uma curva conhecida nas imagens, apenas no último quadro da animação, a menos que `--reference-all-frames` seja informado.

Durante a condução, o coletor registra a leitura do sensor antes de qualquer curva ser aplicada, guarda segmentos curtos de condução em movimento e, separadamente, paradas em que a leitura se estabilizou. As medições guardadas não têm data, posição nem VIN. Conexões de demonstração e reprodução nunca leem nem gravam os dados de calibração de um carro. **Apagar todos os dados** também remove os dados de calibração.

A coleta funciona em segundo plano no aplicativo sempre que o carro está conectado, independentemente da página aberta. No Android, o Caruspex também inicia um serviço em primeiro plano com uma notificação silenciosa contínua enquanto a coleta está ativa, para continuar coletando ao alternar de aplicativo ou desligar a tela; o serviço para ao desconectar ou desativar a coleta. O Android 13 e versões mais recentes pedem uma vez a permissão de notificação para exibir essa notificação contínua. Um computador de bordo iniciado mantém o serviço em execução da mesma forma, e o serviço continua ativo enquanto a coleta ou o computador de bordo precisarem dele. A configuração **Continuar funcionando em segundo plano** controla o serviço e vem ativada por padrão.
