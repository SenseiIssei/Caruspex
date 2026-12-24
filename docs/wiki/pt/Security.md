<!-- en: 1dedbbbb -->
# Segurança

## Comunicando uma falha de segurança

Por favor, **não** em uma issue pública. Use o [formulário privado](https://github.com/SenseiIssei/Caruspex/security/advisories/new)
no GitHub. Só eu o vejo. Pode ser em alemão ou em inglês. O que escrever e o que acontece depois está na
[política de segurança](../../SECURITY.md).

Fraquezas de carros ou de adaptadores são assunto dos fabricantes deles.

## O que protege você

- Atualizações só são instaladas com uma assinatura válida de uma de duas chaves.
- O programa não abre nenhuma porta para a rede e não executa código de arquivos nem da internet.
- Pedidos próprios e comandos digitados passam por uma lista que só deixa passar leitura.
- Cada release pode ser [conferido](Updates-and-verifying-downloads.md#checking-a-download-by-hand).
- As dependências são conferidas com listas públicas de falhas conhecidas sempre que mudam e toda semana.

## O que você pode fazer

- Baixe somente da [página de releases](https://github.com/SenseiIssei/Caruspex/releases).
- Abra gravações, listas de valores e modelos 3D somente de pessoas em quem você confia.
- Desconecte o adaptador quando terminar. Muitos ficam abertos para qualquer um por perto.
- Mantenha o Caruspex atualizado. Só a versão mais nova recebe correções.

## O Cyber Resilience Act

O Caruspex é software livre, não monetizado e feito por uma pessoa física. Na minha leitura dessa lei da União Europeia, ele não é,
portanto, um produto colocado no mercado, e as obrigações dela não se aplicam. Mesmo assim, sigo muitas delas. Não há marcação CE
nem promessa de suporte. Isto não é aconselhamento jurídico.

| Documento | O que há nele |
|---|---|
| [Escopo](../cra/scope.md) | por que a lei não se aplica hoje |
| [Avaliação de riscos](../cra/risk-assessment.md) | o que pode dar errado e o que é feito a respeito |
| [Requisitos](../cra/requirements.md) | cada requisito e onde ele está no código |
| [Suporte](../cra/support.md) | o que esperar, e o que não esperar |
| [Informações ao usuário](../cra/user-information.md) | as informações que a lei pede |
| [Plano de emergência](../cra/incident.md) | os passos quando algo acontece |
