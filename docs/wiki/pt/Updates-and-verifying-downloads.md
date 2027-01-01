<!-- en: b0cf326a -->
# Atualizações e verificação de downloads

## Atualizações no app

O Caruspex pergunta **uma vez** se pode procurar atualizações. Só depois de um sim ele pergunta ao GitHub pela versão mais nova, ao
iniciar e a cada seis horas enquanto está rodando. Nada sobre você ou seu carro é enviado junto. Você pode mudar de ideia quando
quiser nas [configurações](Settings.md#window-and-language).

Uma versão nova acende um botão na barra de título e nunca interrompe você.

| Pacote | Como atualiza |
|---|---|
| Windows, AppImage, macOS | com um clique no app, ou sozinho se você ativar isso |
| .deb | o app mostra que existe uma versão mais nova e abre a página de releases |
| Android | o app mostra que há uma nova versão e o navegador baixa o APK; abra-o para instalar |
| versão de teste para iPhone | o app mostra isso e abre o TestFlight |

Uma atualização só é instalada quando a assinatura dela confere com uma das **duas chaves públicas embutidas no app**: a chave de
release, ou uma chave reserva guardada offline para o caso de a primeira se perder. Uma cópia que você mesmo compila nunca procura
atualizações.

Só a versão mais nova recebe correções. Não há correções separadas para versões antigas.

## Verificando um download manualmente

Cada release traz estes arquivos junto com os pacotes:

| Arquivo | O que é |
|---|---|
| `SHA256SUMS` | a soma de verificação de cada arquivo |
| `Caruspex-<version>-provenance.sigstore.json` | o registro assinado pelo GitHub de como os arquivos foram compilados; o APK tem um próprio, com `-provenance-android` |
| `Caruspex-<version>-sbom-<platform>.cdx.json` | a lista de materiais do software: cada biblioteca com sua versão |
| `*.sig` | as assinaturas que o atualizador confere |

### A soma de verificação

No Linux, com os arquivos na mesma pasta:

```bash
sha256sum --ignore-missing -c SHA256SUMS
```

No Windows e no macOS, compare o resultado com a linha em `SHA256SUMS`:

```powershell
Get-FileHash Caruspex-<version>-windows-x64-setup.exe
```

```bash
shasum -a 256 Caruspex-<version>-macos.dmg
```

### Onde o arquivo foi compilado

Com o [GitHub CLI](https://cli.github.com/) você pode conferir que um arquivo foi compilado pelo workflow de release deste
repositório:

```bash
gh attestation verify Caruspex-<version>-windows-x64-setup.exe --repo SenseiIssei/Caruspex
```

### O certificado do Android

Todas as versões do app são assinadas com a mesma chave. O comando `apksigner verify --print-certs <file>.apk` tem que mostrar este
SHA-256 do certificado:

```
f7774789aeefa7ee8c827cbb050f4111583653a527d667c339ed7f4df0579570
```

Como conferir a assinatura de uma atualização com o `minisign` e como verificar offline está em
[SECURITY.md](../../SECURITY.md#checking-a-download).
