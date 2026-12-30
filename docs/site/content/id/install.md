# Instalasi

Setiap rilis ada di [halaman rilis di GitHub](https://github.com/SenseiIssei/Caruspex/releases/latest). Paketnya belum ditandatangani, jadi Windows dan macOS akan bertanya sekali sebelum pertama kali dijalankan.

GitHub tidak selalu bisa diakses dari Tiongkok daratan. Kalau unduhan terputus, coba lagi nanti atau lewat jaringan lain. Tidak ada salinan resmi di tempat lain.

## Windows 10 dan 11

| File | Isinya |
|---|---|
| `Caruspex-<version>-windows-x64-setup.exe` | Penginstal. Tidak butuh hak admin, bisa menaruh alat baris perintah `caruspex_cli` di jalur pencarian, dan hanya memasang runtime WebView2 kalau belum ada. |
| `Caruspex-<version>-windows-x64.zip` | Portabel: ekstrak lalu jalankan `caruspex.exe`. |

Saat pertama kali dijalankan, Windows SmartScreen mungkin bilang aplikasinya tidak dikenal: klik "More info", lalu "Run anyway".

Adaptor USB butuh driver untuk chip USB-nya. Windows 10 dan 11 biasanya menemukannya sendiri; kalau tidak, lihat [ELM327 lewat USB](elm327-usb.md).

## macOS 13 dan yang lebih baru (Apple Silicon)

Unduh `Caruspex-<version>-macos.dmg`, buka, lalu seret Caruspex ke Applications. Aplikasi belum dinotarisasi, jadi macOS menolak pembukaan pertama. Buka Pengaturan Sistem, Privasi & Keamanan, lalu klik "Tetap Buka" di bagian bawah. Ini hanya perlu sekali.

## Linux (x86_64)

| File | Isinya |
|---|---|
| `Caruspex-<version>-linux-x86_64.AppImage` | Jalan di hampir semua distribusi: jadikan bisa dieksekusi dengan `chmod +x` lalu jalankan. Ia juga memperbarui dirinya sendiri. |
| `Caruspex-<version>-linux-amd64.deb` | Untuk Debian dan Ubuntu: `sudo apt install ./Caruspex-<version>-linux-amd64.deb` |

Untuk memakai adaptor serial tanpa `sudo`, tambahkan dirimu ke grup `dialout` sekali, lalu keluar dan masuk lagi:

```
sudo usermod -aG dialout $USER
```

## Android 7 dan yang lebih baru

`Caruspex-<version>-android-arm64.apk`: Untuk ponsel dan tablet dengan prosesor ARM 64-bit, yaitu hampir semuanya. Buka berkas dan izinkan peramban sekali untuk memasang aplikasi tidak dikenal. Android bertanya karena aplikasi ini tidak berasal dari Play Store.

## iPhone dan iPad

Aplikasi iPhone sedang diuji lewat [TestFlight](iphone.md) dan belum ada di App Store.

## Hanya alat baris perintah

Untuk skrip dan server ada `caruspex_cli` tanpa antarmuka, untuk Windows, Linux, dan macOS. `caruspex_cli help` menampilkan daftar perintahnya.

`caruspex_cli report` menulis laporan diagnosis sebagai berkas PDF, tanpa aplikasi dan lewat setiap koneksi yang dikenal perintah lainnya (`--demo`, `--port`, `--tcp`, `--enet`, `--can`, `--replay`):

```
caruspex_cli report --demo report.pdf
caruspex_cli report --port COM5 --lang de report.pdf
```

Laporan bisa dibuat dalam bahasa Jerman, Inggris, Spanyol, Prancis, Portugis, Italia, Belanda, dan Indonesia (`--lang`). Untuk bahasa lain, laporan keluar dalam bahasa Inggris, karena huruf bahasa itu tidak ada di fon bawaan setiap penampil PDF.

`caruspex_cli log` menulis nilai langsung sebagai CSV, satu baris per detik atau sesering yang ditentukan `--every`. Setiap baris langsung disimpan, jadi berhenti dengan Ctrl+C tidak menghilangkan apa pun. Tanpa nama berkas, baris-barisnya masuk ke keluaran standar, untuk program lain:

```
caruspex_cli log --port COM5 drive.csv
caruspex_cli log --demo --pids 0C,0D,05 --every 500 --seconds 60
```

## Pembaruan

Pada setiap pemasangan, Caruspex bertanya satu kali apakah perlu mencari pembaruan. Hanya setelah dijawab ya, Caruspex bertanya ke GitHub apakah ada versi yang lebih baru, dan tidak lebih dari itu. Versi baru hanya dipasang kalau tanda tangannya cocok dengan salah satu dari dua kunci yang tertanam di aplikasi. Pemeriksaan dan pemasangan otomatis bisa diubah kapan saja di pengaturan.

## Pengelola paket

Paket untuk Homebrew, Flathub, dan Snap sedang disiapkan. Sampai paket itu terbit, file di atas adalah cara memasang Caruspex.
