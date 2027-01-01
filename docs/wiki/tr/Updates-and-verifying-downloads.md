<!-- en: b0cf326a -->
# Güncellemeler ve indirmeleri doğrulama

## Uygulamada güncellemeler

Caruspex güncelleme arayıp arayamayacağını **bir kez** sorar. Yalnızca evet derseniz GitHub'a en yeni sürümü sorar:
açılışta ve çalıştığı sürece altı saatte bir. Bununla birlikte sizin veya aracınız hakkında hiçbir şey gönderilmez.
Fikrinizi istediğiniz zaman [ayarlardan](Settings.md#window-and-language) değiştirebilirsiniz.

Yeni bir sürüm başlık çubuğunda bir düğmeyi yakar ve sizi asla bölmez.

| Paket | Nasıl güncellenir |
|---|---|
| Windows, AppImage, macOS | uygulamada tek tıkla, ya da açarsanız kendiliğinden |
| .deb | uygulama daha yeni bir sürüm olduğunu gösterir ve sürümler sayfasını açar |
| Android | uygulama yeni bir sürüm olduğunu gösterir ve tarayıcı APK'yı indirir; yüklemek için dosyayı açın |
| iPhone test sürümü | uygulama bunu gösterir ve TestFlight'ı açar |

Bir güncelleme yalnızca imzası **uygulamaya gömülü iki açık anahtardan** biriyle eşleşirse kurulur: sürüm anahtarı ya da
ilki kaybolursa diye çevrimdışı saklanan yedek anahtar. Kendi derlediğiniz bir kopya asla güncelleme aramaz.

Düzeltmeler yalnızca en yeni sürüme gelir. Eski sürümler için ayrı düzeltme yoktur.

## Bir indirmeyi elle doğrulama

Her sürümde paketlerin yanında şu dosyalar bulunur:

| Dosya | Nedir |
|---|---|
| `SHA256SUMS` | her dosyanın sağlama toplamı |
| `Caruspex-<version>-provenance.sigstore.json` | GitHub'ın, dosyaların nasıl derlendiğine dair imzalı kaydı; APK'nın `-provenance-android` ekli ayrı bir kaydı vardır |
| `Caruspex-<version>-sbom-<platform>.cdx.json` | yazılım malzeme listesi: sürümüyle her kütüphane |
| `*.sig` | güncelleyicinin kontrol ettiği imzalar |

### Sağlama toplamı

Linux'ta, dosyalar tek bir klasördeyken:

```bash
sha256sum --ignore-missing -c SHA256SUMS
```

Windows ve macOS'ta sonucu `SHA256SUMS` içindeki satırla karşılaştırın:

```powershell
Get-FileHash Caruspex-<version>-windows-x64-setup.exe
```

```bash
shasum -a 256 Caruspex-<version>-macos.dmg
```

### Dosya nerede derlendi

[GitHub CLI](https://cli.github.com/) ile bir dosyanın bu deponun sürüm iş akışı tarafından derlendiğini
doğrulayabilirsiniz:

```bash
gh attestation verify Caruspex-<version>-windows-x64-setup.exe --repo SenseiIssei/Caruspex
```

### Android sertifikası

Uygulamanın her sürümü aynı anahtarla imzalanır. `apksigner verify --print-certs <file>.apk` komutu sertifikanın şu
SHA-256 değerini göstermelidir:

```
f7774789aeefa7ee8c827cbb050f4111583653a527d667c339ed7f4df0579570
```

Bir güncelleme imzasının `minisign` ile nasıl kontrol edileceği ve çevrimdışı doğrulama
[SECURITY.md](../../SECURITY.md#checking-a-download) dosyasında anlatılır.
