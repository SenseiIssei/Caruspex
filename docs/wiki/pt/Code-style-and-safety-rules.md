<!-- en: e91fa862 -->
# Estilo de código e regras de segurança

## Regras de segurança

Valem para tudo o que conversa com um carro e não estão em discussão em um pull request.

- **Ler é o padrão.** Conectar, fazer busca e ler nunca mudam nada no carro.
- **O que faz o carro fazer algo pergunta antes**, em palavras simples, e nunca começa sozinho.
- **Fale comigo antes** sobre codificação e gravação de valores de adaptação. Sem isso, nenhum pull request para essas coisas.
- **Nunca** reprogramação, escrita na memória ou codificação de freios ou direção.
- **Nunca** nada sobre imobilizador, chaves, quilometragem, dados de airbag e de colisão, tacógrafos ou desativação do
  controle de emissões, nem escondido nem para testes.
- **Nunca** contornar o acesso protegido, nem coletar ou adivinhar códigos de acesso.
- **Respeite a temporização.** As pausas de que as centrais de verdade precisam ficam.
- **Dados privados continuam privados.** Nenhum VIN, local ou nome sai do aparelho sem uma ação do usuário.

## Regras da casa

- Pull requests pequenos: uma correção ou um recurso.
- Comentários explicam o *porquê*, não o que a próxima linha faz.
- Palavras simples na interface. Ela fala com um dono de carro, não com um engenheiro.
- Diga honestamente o que foi testado e o que não foi.
- Nada de travessões longos (U+2014 e U+2013) em código, comentários e textos.
- Nada de código de projetos GPL ou sem licença clara.
- Uma dependência nova precisa de uma licença permissiva. Depois rode `python tools/gen_notices.py`.

## Rust e TypeScript

- `cargo fmt`, e nenhum aviso do `clippy`.
- Erros são `Result<T, String>` com uma mensagem que o usuário consiga ler.
- `unsafe` só onde o sistema operacional exige, nos módulos que já o têm.
- Um parser nunca pode entrar em pânico, seja qual for a resposta do carro.
- Actions em workflows são fixadas por commit, com a versão em um comentário.

Mais em [CONTRIBUTING.md](../../CONTRIBUTING.md#house-rules) e [crates/README.md](../../crates/README.md).
