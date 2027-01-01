<!-- en: b0cf326a -->
# Pembaruan dan verifikasi unduhan

## Pembaruan di aplikasi

Caruspex bertanya **sekali** apakah boleh mencari pembaruan. Hanya setelah dijawab ya, ia menanyakan versi terbaru ke GitHub, saat
start dan setiap enam jam selama berjalan. Tidak ada apa pun tentang dirimu atau mobilmu yang dikirim bersamanya. Kamu bisa berubah pikiran kapan saja
di [pengaturan](Settings.md#window-and-language).

Versi baru menyalakan sebuah tombol di bilah judul dan tidak pernah menyelamu.

| Paket | Cara memperbarui |
|---|---|
| Windows, AppImage, macOS | satu klik di aplikasi, atau sendiri kalau kamu menyalakannya |
| .deb | aplikasi menunjukkan bahwa ada versi lebih baru dan membuka halaman rilis |
| Android | aplikasi menunjukkan bahwa ada versi baru dan browser mengunduh APK; buka untuk memasangnya |
| Versi uji iPhone | aplikasi menunjukkannya dan membuka TestFlight |

Pembaruan hanya dipasang kalau tanda tangannya cocok dengan salah satu dari **dua kunci publik yang tertanam di aplikasi**: kunci rilis, atau
kunci cadangan yang disimpan offline kalau-kalau yang pertama hilang. Salinan yang kamu bangun sendiri tidak pernah mencari pembaruan.

Hanya rilis terbaru yang mendapat perbaikan. Tidak ada perbaikan terpisah untuk versi lama.

## Memeriksa unduhan secara manual

Setiap rilis menyertakan berkas-berkas ini di samping paketnya:

| Berkas | Apa itu |
|---|---|
| `SHA256SUMS` | checksum setiap berkas |
| `Caruspex-<version>-provenance.sigstore.json` | catatan bertanda tangan dari GitHub tentang cara berkas dibangun; APK punya sendiri dengan `-provenance-android` |
| `Caruspex-<version>-sbom-<platform>.cdx.json` | software bill of materials: setiap pustaka beserta versinya |
| `*.sig` | tanda tangan yang diperiksa pembaru |

### Checksum

Di Linux, dengan berkas-berkasnya dalam satu folder:

```bash
sha256sum --ignore-missing -c SHA256SUMS
```

Di Windows dan macOS, bandingkan hasilnya dengan baris di `SHA256SUMS`:

```powershell
Get-FileHash Caruspex-<version>-windows-x64-setup.exe
```

```bash
shasum -a 256 Caruspex-<version>-macos.dmg
```

### Di mana berkasnya dibangun

Dengan [GitHub CLI](https://cli.github.com/) kamu bisa memeriksa bahwa sebuah berkas dibangun oleh workflow rilis
repositori ini:

```bash
gh attestation verify Caruspex-<version>-windows-x64-setup.exe --repo SenseiIssei/Caruspex
```

### Sertifikat Android

Setiap versi aplikasi ditandatangani dengan kunci yang sama. `apksigner verify --print-certs <file>.apk` harus menampilkan SHA-256
sertifikat ini:

```
f7774789aeefa7ee8c827cbb050f4111583653a527d667c339ed7f4df0579570
```

Cara memeriksa tanda tangan pembaruan dengan `minisign` dan cara memverifikasi secara offline ada di
[SECURITY.md](../../SECURITY.md#checking-a-download).
