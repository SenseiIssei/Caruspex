<!-- en: db23fa71 -->
# Arquitetura

O Caruspex é um workspace Cargo em Rust com um app Tauri por cima. A interface é React e TypeScript na web view do sistema. O mapa
completo está em [docs/ARCHITECTURE.md](../ARCHITECTURE.md); esta é a visão geral.

```mermaid
flowchart TD
  page["Página<br/>app/src"] -- comando --> tauri["Comando Tauri"]
  tauri -- tarefa --> worker["Thread de trabalho"]
  worker --> protocol["Protocolo"]
  protocol --> transport["Transporte"]
  transport --> adapter["Adaptador"]
  adapter --> car["Carro"]
  worker -- eventos --> page
```

## A ideia

- **Uma única thread é dona da conexão.** O worker faz um trabalho depois do outro. A interface nunca fica esperando o carro.
- **Tudo se parece com um ELM327.** Cabos de rede, interfaces CAN, o carro de demonstração e as gravações terminam em algo que
  responde como um ELM327. Os protocolos acima não se importam com o que há embaixo.
- **Não é preciso um carro.** O carro de demonstração e as gravações são transportes comuns, então todos os testes rodam sem hardware.

## Os crates

| Crate | O que contém |
|---|---|
| `caruspex-link` | os caminhos até um adaptador: serial, TCP, Bluetooth, K-Line, o driver ELM327 |
| `caruspex-net` | ENET, DoIP e interfaces CAN puras com protocolo de transporte próprio |
| `caruspex-j2534` | drivers J2534 e o auxiliar para os de 32 bits |
| `caruspex-protocols` | OBD-II, UDS, KWP1281, KWP2000, TP 2.0, K-Line da BMW, J1939 |
| `caruspex-data` | códigos de falha, PIDs, endereços de centrais |
| `caruspex-vehicles` | VIN, catálogo de veículos, tomadas, dimensões, recalls |
| `caruspex-record` | gravações, reprodução, pacotes de valores do fabricante, relatos de problemas |
| `caruspex-analysis`, `caruspex-advice` | verificação de saúde, verificação de carro usado, teste de bateria; o que fazer |
| `caruspex-demo` | o carro e o caminhão de demonstração |
| `caruspex-tune` | o simulador de tuning, sem nenhum caminho até um carro |
| `caruspex-pdf` | um pequeno gerador de PDF |
| `caruspex-i18n` | os 20 idiomas |
| `caruspex-mcp`, `caruspex-local` | o servidor para programas de IA, e a ligação entre ele e o app aberto |
| `caruspex-cli`, `caruspex-dtc`, `caruspex-web` | ferramenta de linha de comando, consulta de códigos, versão para navegador |
| `app/src-tauri` | o app: janela, worker, configurações, garagem, atualizador |

As convenções do código Rust estão em [crates/README.md](../../crates/README.md).

## Acompanhando um clique

"Ler a memória de falhas" vai de `FaultsPage.tsx`, passando pelo comando `read_faults` em `commands.rs`, como um trabalho para o
worker, e de lá por `caruspex_protocols::Obd2` e o driver ELM327 até o adaptador. A resposta volta como o evento `faults`. Todo
comando e evento é declarado em `app/src/api/contract.ts`. Em um navegador comum, um backend simulado toma o lugar do Rust.

## Pequeno e rápido

Números medidos, o benchmark e os testes de proteção estão em [docs/performance.md](../performance.md).
