<!-- en: 7be16d1a -->
# Processo de release

Só eu, o mantenedor, faço releases. Esta página mostra como, para que você saiba de onde vêm os pacotes.

1. `bash tools/release.sh <version>` prepara um branch: versão, lista de mudanças em alemão e inglês, todas as verificações, pacotes,
   um teste rápido e novas capturas de tela. Não publica nada.
2. O branch vira um pull request como qualquer outro.
3. Depois do merge, eu envio a tag `v<version>`. Só uma tag inicia o release.
4. A CI gera os pacotes no Windows, Linux e macOS, instala cada um e o inicia.
5. O job de release espera a auditoria das dependências e os sanitizers. Ele confere a versão, assina os pacotes de atualização e
   publica tudo com somas de verificação, comprovação de origem da compilação e listas de materiais.
6. O app Android é assinado em um job próprio. O app de iPhone vai para o TestFlight.

Pull requests e forks nunca veem uma chave de assinatura.

## O que os usuários ganham com isso

- O atualizador só aceita pacotes assinados com uma das duas chaves embutidas no app.
- Qualquer pessoa pode conferir um arquivo, veja [Atualizações e verificação de downloads](Updates-and-verifying-downloads.md).

As listas de mudanças de todas as versões estão em [changelog](../../changelog), a lista de verificação está em
[docs/cra/release-checklist.md](../cra/release-checklist.md).
