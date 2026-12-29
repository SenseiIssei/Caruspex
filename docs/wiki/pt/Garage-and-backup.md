<!-- en: 3c0b36cc -->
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
