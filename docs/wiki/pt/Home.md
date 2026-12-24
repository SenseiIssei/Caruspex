<!-- en: 842b7778 -->
# Caruspex

**O Caruspex lê o que o seu carro guardou e explica em palavras simples.** É um programa de diagnóstico gratuito para carros,
motos e caminhões: conecte um adaptador na tomada de diagnóstico, estabeleça a conexão e veja as falhas, o que elas
significam, quão urgentes são e o que fazer em seguida. Ele roda no Windows, Linux, macOS e Android, fala 18 idiomas e
funciona sem conta, sem anúncios e sem internet. Um app para iPhone está em teste.

Esta wiki descreve a versão **{{version}}**.

<img src="../screenshot-overview.png" alt="Página inicial do Caruspex com o carro de demonstração" width="800">

## Para quem é

- **Donos de carro** que querem saber o que uma luz de advertência significa antes de ir até a oficina.
- **Quem vai comprar um carro usado** e quer ver o que há por trás de uma memória de falhas recém-apagada.
- **Mecânicos por hobby** que precisam de valores ao vivo, de todas as centrais e dos blocos de medição de carros mais antigos do grupo Volkswagen.
- **Desenvolvedores** que querem um núcleo de diagnóstico aberto em Rust, uma ferramenta de linha de comando ou dados livres sobre carros.

## Por onde começar

| Eu quero ... | Página |
|---|---|
| instalar o programa | [Instalação](Installation.md) |
| saber qual adaptador comprar | [Escolhendo um adaptador](Choosing-an-adapter.md) |
| conectar no meu carro pela primeira vez | [Primeira conexão](First-connection.md) |
| dar uma olhada sem ter um carro | [Carro de demonstração](Demo-car.md) |
| entender um código de falha | [Falhas e o que fazer](Faults-and-what-to-do.md) |
| saber se o meu carro é atendido | [Veículos e cobertura](Vehicles-and-coverage.md) |
| resolver uma conexão que não funciona | [Solução de problemas](Troubleshooting.md) |
| usar em um script | [Linha de comando](Command-line.md) |
| compilar ou modificar o programa | [Compilar e testar](Building-and-testing.md) |

## Tudo o que há nesta wiki

{{map}}

## Leia isto primeiro

- **Até agora, só poucos carros de verdade foram testados.** A maior parte do Caruspex é testada com centrais simuladas.
  A lista honesta está em [Carros testados](Tested-cars.md), e um relatório do seu carro ajuda muito.
- **O Caruspex quase só lê.** O que ele pode mudar em um carro, e o que ele nunca faz, está em
  [Segurança e limites](Safety-and-limits.md).
- **Nunca mexa nele enquanto dirige.** Prepare tudo com o carro estacionado.

## Outros lugares

- [Baixe a versão mais recente](https://github.com/SenseiIssei/Caruspex/releases/latest)
- [Site de documentação](https://senseiissei.github.io/Caruspex/en/index.html) em 18 idiomas
- [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html), um protótipo para Chrome e Edge que não precisa de instalação
- [Banco de códigos de falha](https://senseiissei.github.io/Caruspex/en/dtc/index.html), uma página por código genérico
- Dúvidas: [pergunte nas discussões](https://github.com/SenseiIssei/Caruspex/discussions/new?category=questions-and-help) ou escreva para [dev@senseiissei.dev](mailto:dev@senseiissei.dev)
