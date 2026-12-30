# Caruspex di iPhone dan iPad

Aplikasi ini gratis dan sedang diuji lewat TestFlight dari Apple. Aplikasi ini belum ada di App Store.

[Ikut lewat TestFlight](https://testflight.apple.com/join/R3R5avF2)

## Cara mendapatkannya

1. Pasang [TestFlight](https://apps.apple.com/app/testflight/id899247664), aplikasi gratis dari Apple. Caruspex memerlukan iOS 15 atau yang lebih baru.
2. Buka [undangan](https://testflight.apple.com/join/R3R5avF2) di perangkat yang sama dan pasang Caruspex dari sana.
3. Jalankan Caruspex. Mobil demo bawaan berjalan tanpa adaptor.

Versi baru datang lewat TestFlight. Setiap versi uji berjalan selama 90 hari.

## Adaptor yang bisa dipakai

| Bisa | Tidak bisa |
|---|---|
| Bluetooth LE, misalnya Vgate iCar Pro BLE, OBDLink CX, Veepeak BLE | Bluetooth klasik: colokan murah dengan PIN, OBDLink LX |
| Adaptor Wi-Fi | Kabel USB, KKL, dan jaringan |
| OBDLink MX+, belum dicoba dengan yang asli, lihat di bawah | |

iOS bertanya sekali untuk Bluetooth dan sekali untuk jaringan lokal. Tergantung adaptornya, Caruspex memerlukan salah satunya.

Jangan pasangkan adaptor di pengaturan iOS, Caruspex menemukannya sendiri. Hanya OBDLink CX dan WiCAN yang meminta pemasangan.

Pengecualiannya adalah **OBDLink MX+**: pasangkan dulu di pengaturan iPhone pada bagian Bluetooth, lalu cari di Caruspex. Versi dari TestFlight bisa memakainya, tetapi belum ada yang mencobanya dengan MX+ sungguhan. Fork dan versi yang dibangun sendiri tidak bisa memakainya, untuk itu harus bertanya sendiri ke OBDLink.

Sejauh ini aplikasi ini sudah terhubung ke satu mobil sungguhan dari iPhone, lewat Bluetooth LE. [Laporan uji](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) membantu semua orang, juga saat ada yang tidak berfungsi.
