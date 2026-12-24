<!-- en: ad612b92 -->
# Garagem e backup

Cada carro que o Caruspex já viu ganha uma entrada na **Garagem**, reconhecido pelo VIN. Tudo fica no seu aparelho.

## O que um carro tem

| Aba | O que há nela |
|---|---|
| Histórico | cada verificação com nota, falhas e hodômetro; um aviso quando o hodômetro diminuiu |
| Serviço | o que vence quando, por distância ou tempo |
| Viagens | as viagens do computador de bordo |
| Registro de abastecimentos | abastecimentos; dois de tanque cheio dão o consumo real |
| Buscas | as últimas buscas de todas as centrais e o que mudou entre elas |
| Testes de componentes | quão perto os testes do próprio carro chegam dos limites ao longo do tempo |
| Nota | o que você quiser lembrar |

Carros antigos sem VIN na central não podem ser reconhecidos de novo.

## Backup

1. **Fazer backup da garagem** salva tudo em um único arquivo JSON.
2. **Carregar backup** adiciona os carros desse arquivo. Não apaga nada.

Esse também é o jeito de levar sua garagem para outro computador. O arquivo contém os VINs completos e suas notas, então não o
publique.

**Remover** apaga um carro com o histórico dele. Isso não pode ser desfeito.

## Onde estão os arquivos

**Abrir local de armazenamento** nas configurações abre a pasta. A garagem é um único arquivo, `garage.json`. Se ele não puder ser
aberto, porque um programa de backup o está segurando, por exemplo, o Caruspex avisa e tenta de novo. Se estiver danificado, o
arquivo antigo é mantido.
