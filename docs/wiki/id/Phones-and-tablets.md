<!-- en: 0dab13ce -->
# Ponsel dan tablet

Aplikasi ponsel adalah program yang sama seperti di komputer, dengan tata letak untuk layar kecil. **Baik aplikasi Android maupun iPhone
belum dipastikan jalan dengan adaptor asli di mobil asli**, jadi setiap laporan sangat membantu.

## Android

Memerlukan Android 7 atau lebih baru pada perangkat ARM 64-bit. Pasang seperti dijelaskan di [Instalasi](Installation.md#android).

| Jalan | Tidak jalan |
|---|---|
| Wi-Fi, Bluetooth klasik, Bluetooth LE | kabel KKL dan antarmuka CAN |
| adaptor USB lewat kabel OTG (FTDI, CH340, CP210x, PL2303) | kabel jaringan (ENET, DoIP) |
| mobil demo dan rekaman | mengukur di latar belakang |

- **Izin**: Android 12 ke atas meminta akses ke *perangkat di sekitar*. Tanpa itu tidak ada adaptor Bluetooth yang bisa dijangkau.
  Kalau kamu menolaknya, izinkan di pengaturan Android untuk aplikasi ini.
- **Lokasi**: sampai Android 11 sistem hanya menampilkan perangkat Bluetooth baru kalau aplikasi boleh memakai lokasi dan
  lokasinya menyala. Caruspex tidak membaca di mana kamu berada. Adaptor yang sudah dipasangkan jalan tanpa itu.
- **Adaptor Wi-Fi** tidak punya internet. Kalau Android bertanya apakah tetap tersambung, jawab ya.
- **Berkas**: rekaman dan log ada di folder dokumen milik aplikasi. Laporan berupa halaman HTML.
- **Pembaruan**: aplikasi menunjukkan bahwa ada versi baru dan membuka halaman rilis.

## iPhone dan iPad

Aplikasinya sedang diuji lewat TestFlight dan **belum ada di App Store**.

| Jalan | Tidak jalan |
|---|---|
| adaptor Bluetooth LE, misalnya Vgate iCar Pro BLE, vLinker dengan LE, OBDLink CX, Veepeak BLE | Bluetooth klasik: colokan murah dengan PIN, **OBDLink MX+ dan LX** |
| adaptor Wi-Fi | USB, kabel KKL dan kabel jaringan, antarmuka CAN |
| mobil demo dan rekaman | |

- iOS bertanya sekali untuk **Bluetooth** dan sekali untuk **jaringan lokal**. Keduanya diperlukan, tergantung adaptornya.
- Jangan memasangkan adaptor di pengaturan iOS. Adaptor Bluetooth LE ditemukan di dalam aplikasi. Hanya OBDLink CX yang meminta
  pairing.
- Berkas ada di aplikasi File di "Di iPhone Saya", "Caruspex".

## Membantu menguji

Ada lembar uji lima menit untuk [Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes) dan untuk
[iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes).
