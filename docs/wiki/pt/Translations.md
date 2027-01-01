<!-- en: 0da638ac -->
# Traduções

O Caruspex fala 20 idiomas: alemão, árabe, hebraico, chinês (simplificado e tradicional), coreano, espanhol, francês, hindi, holandês, indonésio, inglês, italiano,
japonês, polonês, português, russo, tcheco, turco e ucraniano. Se um texto soar errado no seu, por favor me avise. Não é preciso
ser desenvolvedor.

## Corrigindo um texto

1. Encontre-o em `translations/<code>/`. O original em inglês com o mesmo id está em `translations/source/`.
2. Textos mais novos da interface ficam em `app/src/i18n/new-texts/`, com todos os idiomas de um texto juntos.
3. Mude somente o texto, não o id, e abra um pull request. Ou [abra uma issue](Reporting-a-problem.md) com o texto antigo e o
   texto melhor.

O chinês tradicional não tem pasta: ele é gerado na compilação a partir dos textos simplificados, com os pares de palavras de
`translations/zh-Hant.txt`. Se uma palavra estiver errada, corrija o par nesse arquivo.

## Regras

- Mantenha marcadores como `%1` e `%n`, quebras de linha, códigos de falha e nomes como OBD, ELM327 ou UDS.
- Use as palavras que um mecânico do seu país usaria, de forma simples e amigável.
- Nada de travessões longos. Use vírgula, dois-pontos ou um hífen simples.

O guia completo é o [TRANSLATING.md](../../translations/TRANSLATING.md).

## Para desenvolvedores

Alemão e inglês são escritos no código, `l("German", "English")` em Rust. O texto em inglês é a chave, então mudá-lo descarta as
traduções dele.

```bash
python tools/i18n_rust.py              # quais textos estão faltando
python tools/i18n_rust.py --strict     # falha enquanto algum idioma estiver sem um texto
```

## Site e wiki

O site está em `docs/site/content/<code>/`, esta wiki em `docs/wiki/<code>/`, veja
[Editando esta wiki](Editing-this-wiki.md). Um idioma novo mexe em muitos lugares, então abra uma issue primeiro.
