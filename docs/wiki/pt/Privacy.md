<!-- en: 1b4bbed6 -->
# Privacidade

O Caruspex funciona no seu aparelho. Não há conta, nem nuvem, nem rastreamento.

## O que fica guardado no seu aparelho

| O quê | Quando |
|---|---|
| Configurações | sempre |
| Garagem: VIN, verificações, hodômetro, buscas, viagens, suas notas | depois de conectar um carro |
| Dados de calibração: leituras dos sensores que você escolheu, sem data, local e VIN | só se você ligar para um carro |
| Gravações, arquivos CSV, relatórios | só quando você os salva |
| Arquivo de registro (log) | só se você ativar |
| Relatos de travamento e de problemas | só depois de um travamento ou quando você cria um |

**Abrir local de armazenamento** nas configurações mostra a pasta, **Apagar todos os dados** a esvazia.

## O que passa pela internet

- **A verificação de atualizações**, só depois de você dizer sim. Ela pergunta ao GitHub pela versão mais nova. Como em qualquer
  site, o GitHub vê o seu endereço IP. Nada sobre você ou o carro é enviado.
- A partir da versão 0.42 há mais uma solicitação, e só se você escolher um país para o preço do combustível no computador de bordo. Nesse caso, o Caruspex baixa, no máximo uma vez por dia, um pequeno arquivo com os preços médios de todos os países do site dele, hospedado no GitHub. O país escolhido não é enviado. O GitHub vê o seu endereço IP e a versão do Caruspex.
- **Um relatório de problema ou o ficheiro de uma verificação completa**, só quando você toca em **Enviar de forma anónima** ou **Enviar o ficheiro**. Vai para o meu servidor na Alemanha e lá é apagado no máximo após 30 dias, uma cópia para corrigir o erro no máximo após 180 dias. O servidor vê o seu endereço IP e não o guarda.
- **Nada mais por conta própria.** Botões como *Relatar no GitHub* só abrem o seu navegador.
- **O que era no final?** fica no seu aparelho. Se você tocar em **Compartilhar**, vê o texto primeiro. Depois envia-o de forma anônima para o meu servidor, ou abre o GitHub ou o seu programa de e-mail; esses dois caminhos não são anônimos. Não há VIN nele.
- **[Programas de IA](AI-programs.md)**, só se você configurar um: o Caruspex entrega as respostas a esse programa, e a maioria
  dos programas as envia ao fabricante da IA. O VIN nelas vai encurtado.
- Adaptadores com Wi-Fi e cabos de rede ficam na sua rede local.
- A partir da versão 0.42, a versão para iPhone do TestFlight também pergunta antes de procurar atualizações. Para o TestFlight valem as regras da Apple.

## Antes de passar algo adiante

| Arquivo | Contém |
|---|---|
| Relatório de teste | sem VIN e sem placa |
| Relato de problema | o VIN sem os últimos sete caracteres, sem números de série, sem endereços, mais as páginas e os botões usados |
| Gravação compartilhada | o VIN sem os últimos dígitos, sem a hora do dia |
| Relatório de diagnóstico, backup da garagem, arquivo de registro | **o VIN completo** |

A página de privacidade completa está no [site](https://senseiissei.github.io/Caruspex/en/privacy.html).
