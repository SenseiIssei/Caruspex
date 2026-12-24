<!-- en: 210e3d1b -->
# Compilar e testar

O guia completo é o [CONTRIBUTING.md](../../CONTRIBUTING.md). Esta página ajuda você a começar.

## Do que você precisa

- Rust {{rust}} ou mais novo, com `rustfmt` e `clippy`
- Node 26 com npm
- Python 3.12 para as ferramentas (somente a biblioteca padrão); no Windows escreva `py -I` em vez de `python`
- Linux: `sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config`
- Windows: o runtime WebView2, que o Windows 10 e 11 já têm

## Primeira compilação

```bash
git clone https://github.com/SenseiIssei/Caruspex.git
cd Caruspex
npm --prefix app ci
npm --prefix app run build
cargo run -p caruspex-app -- --demo
```

A interface é embutida no app, então compile-a antes do primeiro comando `cargo` e depois de mudanças em `app/src`.

## Enquanto você trabalha

| Comando | O que você obtém |
|---|---|
| `npm --prefix app run dev:app` | o app com recarga automática |
| `npm --prefix app run dev` | só a interface no navegador, em `http://localhost:5287/?demo` |
| `cargo run -p caruspex-cli -- read --demo` | a ferramenta de linha de comando com o carro de demonstração |
| `python tools/mock_elm327.py --can` | um adaptador simulado em `127.0.0.1:35000` |

Use uma garagem separada para testes, para que a sua continue limpa: defina `CARUSPEX_GARAGE` para um arquivo ou
`CARUSPEX_PROFILE_DIR` para uma pasta.

## Testes

Nenhum teste precisa de um carro ou de um adaptador.

```bash
cargo test --workspace
npm --prefix app test
```

Tudo o que um pull request precisa passar roda com um único comando, offline:

```bash
bash tools/check_all.sh
```

Ele continua depois de uma falha e lista todas no final. A CI roda o mesmo no Windows, Linux e macOS e gera os pacotes.

## Seu pull request

1. Uma correção ou um recurso, contra a `main`.
2. Diga o que mudou, por quê e como você testou: carro de demonstração, gravação ou um carro de verdade.
3. Siga o [estilo de código e as regras de segurança](Code-style-and-safety-rules.md).
4. Sua contribuição é publicada sob a licença MIT.
