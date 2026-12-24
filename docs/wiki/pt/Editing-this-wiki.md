<!-- en: c79a2a32 -->
# Editando esta wiki

Esta wiki é feita a partir da pasta [docs/wiki](../wiki) do repositório. **Não a edite pela interface web**: a próxima atualização
sobrescreveria. Abra um pull request em vez disso, ou [me diga](Reporting-a-problem.md) o que está errado.

## Como uma página é escrita

- O nome do arquivo é o título: `Health-check.md` vira "Health check". A primeira linha o repete como cabeçalho.
- Os links são relativos: `Glossary.md#adapters` para uma página, `../ARCHITECTURE.md` para um documento, `../screenshot-live.png`
  para uma imagem.
- Números que existem em outro lugar não são digitados. Um marcador entre chaves duplas os pega da fonte, veja `FACTS`
  em [tools/wiki.py](../../tools/wiki.py).
- Toda página aparece em `_Sidebar.md`.
- Descreva a versão publicada, só o que é verdade, e diga o que não foi testado.

## Outros idiomas

Cada idioma tem uma pasta com os mesmos nomes de arquivo, por exemplo `docs/wiki/de/Health-check.md`. Suas páginas têm os mesmos
cabeçalhos na mesma ordem, e os links ficam exatamente como na página em inglês, âncoras incluídas. A primeira linha guarda a
impressão digital da página em inglês que foi traduzida:

```bash
python tools/wiki.py --stamp de/Health-check.md
```

Quando a página em inglês mudar depois, a tradução ganha uma nota no topo até alguém atualizá-la.

## Verificando

```bash
python tools/wiki.py --check
python tools/wiki.py --out target/wiki
```

O primeiro comando encontra links quebrados, páginas faltando e nomes errados. O segundo grava as páginas prontas para uma olhada.
Depois do merge, o workflow [wiki.yml](../../.github/workflows/wiki.yml) as copia para cá.
