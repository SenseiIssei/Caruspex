<!-- en: bf9a6848 -->
# Ponsel dan tablet

Aplikasi ponsel adalah program yang sama seperti di komputer, dengan tata letak untuk layar kecil. Aplikasi Android sudah membaca beberapa mobil asli
lewat Bluetooth, lihat [Mobil yang sudah diuji](Tested-cars.md). Aplikasi iPhone sejauh ini baru tersambung ke **satu mobil asli**, lewat Bluetooth LE. Jadi
setiap laporan sangat membantu.

## Android

Memerlukan Android 8 atau lebih baru pada perangkat ARM 64-bit. Pasang seperti dijelaskan di [Instalasi](Installation.md#android).

| Jalan | Tidak jalan |
|---|---|
| Wi-Fi, Bluetooth klasik, Bluetooth LE | antarmuka CAN di soket USB |
| adaptor USB lewat kabel OTG (FTDI, CH340, CP210x, PL2303) | kabel jaringan (ENET, DoIP) |
| kabel KKL lewat adaptor OTG, hanya untuk membaca (baru di 0.36, belum dicoba di mobil) | kabel K+DCAN untuk BMW |
| antarmuka CAN (SLCAN, GVRET) dan adaptor ENET yang punya Wi-Fi sendiri | mengukur di latar belakang, dengan dua pengecualian, lihat di bawah |
| mobil demo dan rekaman | |

- **Izin**: Android 12 ke atas meminta akses ke *perangkat di sekitar*. Tanpa itu tidak ada adaptor Bluetooth yang bisa dijangkau.
  Kalau kamu menolaknya, izinkan di pengaturan Android untuk aplikasi ini.
- **Lokasi**: sampai Android 11 sistem hanya menampilkan perangkat Bluetooth baru kalau aplikasi boleh memakai lokasi dan
  lokasinya menyala. Caruspex tidak membaca di mana kamu berada. Adaptor yang sudah dipasangkan jalan tanpa itu.
- **Adaptor Wi-Fi** tidak punya internet. Kalau Android bertanya apakah tetap tersambung, jawab ya.
- **Di latar belakang**: [komputer perjalanan](Live-values.md#more-measuring-pages) yang sudah dimulai dan
  [kalibrasi](Garage-and-backup.md#calibration) tetap berjalan saat kamu pindah ke aplikasi lain atau mematikan layar. Sebuah
  notifikasi senyap menunjukkannya. Semua halaman lain berhenti. **Tetap berjalan di latar belakang** di pengaturan bisa mematikan ini.
- **Berkas**: rekaman dan log ada di folder dokumen milik aplikasi. Laporan berupa halaman HTML.
- **Pembaruan**: aplikasi menunjukkan bahwa ada versi baru dan browser mengunduh APK; buka untuk memasangnya.

Antarmuka CAN dan ENET lewat Wi-Fi sejauh ini hanya dicoba dengan perangkat simulasi, baik di Android maupun di iPhone.

## iPhone dan iPad

Aplikasinya sedang diuji lewat [TestFlight](https://testflight.apple.com/join/R3R5avF2) dan **belum ada di App Store**.

| Jalan | Tidak jalan |
|---|---|
| adaptor Bluetooth LE, misalnya Vgate iCar Pro BLE, vLinker dengan LE, OBDLink CX, Veepeak BLE, Kingbolen Ediag Elite (yang ini sudah dipastikan di mobil) | Bluetooth klasik: colokan murah dengan PIN, **OBDLink LX** |
| adaptor Wi-Fi | USB, kabel KKL dan kabel jaringan, antarmuka CAN dengan kabel |
| antarmuka CAN (SLCAN, GVRET) dan adaptor ENET yang punya Wi-Fi sendiri | |
| mobil demo dan rekaman | |
| OBDLink MX+, belum dicoba dengan yang asli, lihat di bawah | |

- iOS bertanya sekali untuk **Bluetooth** dan sekali untuk **jaringan lokal**. Keduanya diperlukan, tergantung adaptornya.
- **ENET lewat Wi-Fi**: ketik alamat mobilnya. Di iPhone, aplikasi tidak boleh mencarinya di jaringan.
- Jangan memasangkan adaptor di pengaturan iOS. Adaptor Bluetooth LE ditemukan di dalam aplikasi. OBDLink CX dan
  [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) meminta pairing saat kamu menyambungkan.
- Pengecualiannya adalah **OBDLink MX+**: pasangkan dulu di pengaturan iPhone pada bagian Bluetooth, lalu cari di Caruspex. Versi dari TestFlight bisa memakainya, tetapi belum ada yang mencobanya dengan MX+ sungguhan. Fork dan versi yang dibangun sendiri tidak bisa memakainya, untuk itu harus bertanya sendiri ke OBDLink.
- Berkas ada di aplikasi File di "Di iPhone Saya", "Caruspex".

## Membantu menguji

Ada lembar uji lima menit untuk [Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes) dan untuk
[iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes).
