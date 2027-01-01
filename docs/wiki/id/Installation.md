<!-- en: 93ca5945 -->
# Instalasi

Semua versi ada di [halaman rilis](https://github.com/SenseiIssei/Caruspex/releases/latest). Tautan di bawah selalu
mengambil yang terbaru. Unduh Caruspex hanya dari sana: salinan dari tempat lain mungkin sudah diubah.

| Sistem | Berkas | Catatan |
|---|---|---|
| Windows 10 dan 11 | [Penginstal](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) | tidak perlu hak admin |
| macOS 13 ke atas, Apple Silicon | [Disk image](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) | tidak ada versi Intel |
| Linux x86_64 | [AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) | jalan di hampir semua distribusi |
| Debian, Ubuntu | [Paket .deb](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) | |
| Android 7 ke atas | [APK](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) | ARM 64-bit, yaitu hampir semua ponsel |
| iPhone, iPad | [TestFlight](https://testflight.apple.com/join/R3R5avF2) | dalam pengujian lewat TestFlight, belum di App Store |

Paket Windows dan macOS **tidak ditandatangani dengan sertifikat berbayar**, jadi sistem bertanya sekali sebelum dijalankan
pertama kali. Cara memastikan sebuah berkas itu asli ada di
[Pembaruan dan verifikasi unduhan](Updates-and-verifying-downloads.md).

Semua paket berasal dari GitHub, yang tidak selalu bisa diakses dari Tiongkok daratan. Kalau unduhan terputus, coba lagi
nanti atau lewat jaringan lain. Tidak ada salinan resmi di tempat lain. Kalau kamu mendapat file dari orang lain, periksa dulu sebelum membukanya.

## Windows

1. Jalankan penginstalnya. Ia juga bisa menaruh alat baris perintah `caruspex_cli` di path pencarian, dan hanya memasang
   runtime WebView2 dari Microsoft kalau belum ada.
2. Kalau SmartScreen mengatakan aplikasinya tidak dikenal, klik **Info selengkapnya**, lalu **Tetap jalankan**.

Ada juga zip portabel di halaman rilis: ekstrak lalu jalankan `caruspex.exe`.

Adaptor USB memerlukan driver untuk chip di dalamnya. Windows biasanya menemukannya sendiri. Kalau tidak ada port COM yang muncul, lihat
[Pemecahan masalah](Troubleshooting.md#no-port-appears).

## macOS

1. Buka disk image lalu seret Caruspex ke **Aplikasi**.
2. Peluncuran pertama ditolak. Buka **Pengaturan Sistem**, **Privasi & Keamanan**, dan klik **Tetap Buka** di bagian bawah.
   Itu hanya perlu sekali.

## Linux

AppImage harus dibuat bisa dieksekusi, lalu ia bisa dijalankan dan selanjutnya memperbarui dirinya sendiri:

```bash
chmod +x Caruspex-linux-x86_64.AppImage
./Caruspex-linux-x86_64.AppImage
```

Paket .deb dipasang dengan `apt`:

```bash
sudo apt install ./Caruspex-linux-amd64.deb
```

Adaptor serial termasuk dalam grup `dialout`. Tambahkan dirimu sekali, lalu keluar dan masuk lagi:

```bash
sudo usermod -aG dialout $USER
```

## Android

Buka APK-nya dan izinkan sekali peramban kamu memasang aplikasi tak dikenal. Android menanyakannya karena aplikasinya tidak berasal dari
Play Store. Apa yang jalan dan tidak jalan di ponsel ada di [Ponsel dan tablet](Phones-and-tablets.md).

## iPhone dan iPad

Aplikasinya sudah ada dan sedang diuji lewat [TestFlight](https://testflight.apple.com/join/R3R5avF2) milik Apple. Ia **belum ada di App Store**.
Apa yang bisa dan tidak bisa dilakukannya ada di [Ponsel dan tablet](Phones-and-tablets.md#iphone-and-ipad).

## Hanya alat baris perintah

`caruspex_cli` disertakan dalam penginstal Windows dan juga sebagai arsip tersendiri untuk Windows, Linux, dan macOS di halaman
rilis. Lihat [Baris perintah](Command-line.md).

## Menghapus Caruspex

1. Kalau datamu juga mau dihilangkan, tekan dulu **Hapus semua data** di [pengaturan](Settings.md).
2. Windows: **Pengaturan**, **Aplikasi**. macOS: seret Caruspex keluar dari **Aplikasi**. Linux: hapus AppImage atau jalankan
   `sudo apt remove caruspex`. Ponsel: hapus aplikasinya, datanya ikut terhapus.

Laporan dan rekaman yang kamu simpan sendiri tetap ada di tempat kamu menyimpannya.

## Kebutuhan saat berjalan

Saat diam, semua proses bersama-sama memakai sekitar 220 sampai 330 MB memori, sebagian besar oleh web view milik sistem yang menggambar
antarmuka. Programnya sendiri memakai kurang dari 10 MB, dan prosesor praktis menganggur. Cara pengukurannya ada di
[docs/performance.md](../performance.md).
