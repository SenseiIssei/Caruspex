<!-- en: de5d4a3d -->
# Pemecahan masalah

Coba [mobil demo](Demo-car.md) dulu. Kalau jalan, Caruspex baik-baik saja dan masalahnya ada di antara komputer dan mobil.

## Daftar periksa cepat

1. Apakah kontak **menyala**? Kalau tidak, kebanyakan unit kontrol tidur.
2. Apakah adaptor sudah tertancap penuh? Apakah lampunya menyala?
3. Apakah program diagnosis lain atau aplikasi ponsel sedang memakai adaptor? Tutup.
4. Cabut adaptor, tunggu sepuluh detik, colokkan lagi.
5. Coba urutan protokol yang lain di [pengaturan](Settings.md#connection-and-measuring).

## Adaptor tidak ditemukan

### Tidak ada port yang muncul

- Sebagian kabel hanya untuk mengisi daya. Coba kabel lain.
- Windows: buka Pengelola Perangkat. Di bawah **Port (COM & LPT)** adaptor seharusnya muncul. Kalau ada di *Perangkat lain*,
  drivernya belum terpasang. FTDI dan CH340 biasanya terpasang sendiri; untuk CP210x dan PL2303 ambil dari pembuat chipnya.
- Linux: penggunamu harus ada di grup `dialout`, lihat [Instalasi](Installation.md#linux).

### Bluetooth

- Adaptor Bluetooth LE tidak dipasangkan di sistem, hanya dicari di Caruspex. OBDLink CX dan
  [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) meminta pairing saat kamu menyambungkan.
- Adaptor tersambung tetapi tidak menjawab: tutup aplikasi OBD lain. Di Android hapus pairing-nya, colokkan lagi adaptornya, dan pasangkan sekali lagi.
- Adaptor klasik dipasangkan dulu di sistem, PIN biasanya `1234` atau `0000`.
- Satu adaptor hanya berbicara dengan satu perangkat. Matikan Bluetooth di ponsel yang memakainya sebelumnya.
- iPhone: pasangkan dulu OBDLink MX+ di pengaturan iPhone, adaptor ini perlu versi dari TestFlight. Adaptor lain dengan Bluetooth klasik, seperti OBDLink LX, tidak bisa jalan, lihat
  [Ponsel dan tablet](Phones-and-tablets.md#iphone-and-ipad).

### Wi-Fi

- Sambungkan dulu ke jaringan adaptor. "Tidak ada internet" itu normal di sana.
- Kebanyakan memakai `192.168.0.10:35000`. Kalau dibiarkan seperti itu, Caruspex juga mencoba alamat lain yang dikenal, tetapi hanya di jaringan tempat perangkatmu berada. Kalau alamat adaptormu lain, ketik sendiri.
- iPhone: izinkan akses ke jaringan lokal. Android: tetap di jaringan itu meskipun tidak ada internet.

## Adaptor menjawab, mobil tidak

- Kontak menyala? Lalu hidupkan mesin sekali: sebagian mobil baru menjawab saat itu.
- Apakah mobilnya punya OBD-II? Lihat [Kendaraan dan cakupan](Vehicles-and-coverage.md).
- Adaptor tiruan mungkin tidak punya protokol mobilmu. Halaman **Adaptor** dalam mode profesional mengujinya.
- VW, Audi, Seat, dan Skoda sebelum sekitar 2004 sering memerlukan [kabel KKL](Older-VW-and-BMW-cars.md).
- Apakah sekring soket diagnosis atau pemantik rokok putus? Kalau begitu lampu adaptor juga tidak menyala.

## Stik CAN mengatakan bus diam

- Apakah kontak sudah dinyalakan? Mobil yang tidur tidak mengirim apa pun.
- Banyak mobil yang lebih baru tidak mengatakan apa pun di soket sampai ditanya. Tekan **Sambungkan dengan 500 kbit/s**.
- Kalau kamu memilih satu bit rate dan mobil berjalan di bit rate yang lain, Caruspex tidak mengirim apa pun dan menyebutkan yang benar.

## Koneksi terputus-putus

- Lewat Bluetooth dan Wi-Fi, Caruspex mencoba menyambung lagi sendiri, setiap menit setelah empat percobaan pertama. Ada tombol untuk menghentikannya.
- USB: tanpa hub, coba kabel lain. Bluetooth dan Wi-Fi: dekatkan komputer.
- Naikkan **Kesabaran terhadap adaptor** di pengaturan untuk tiruan yang lambat.
- Saat kontak dimatikan, banyak mobil mengakhiri percakapan. Itu normal. Caruspex lalu bertanya makin jarang dan berhenti setelah 15 menit.

## Kabel jaringan tidak menemukan apa pun

- Setelah dicolokkan, tunggu sampai satu menit sampai komputer punya alamat yang diawali `169.254`.
- Firewall mungkin memblokir pencarian. Ketik alamat mobilnya, atau izinkan Caruspex di jaringan lokal.

## Nilai langsung lambat atau tidak ada

- Centang lebih sedikit nilai. Mobil dengan K-line hanya sanggup beberapa per detik.
- Mobil yang menentukan nilai apa yang diberikannya. Yang tidak ada di daftar, memang tidak disediakannya.

## Sistem menolak menjalankannya

Windows dan macOS memberi peringatan karena paketnya tidak punya sertifikat berbayar. Apa yang harus diklik ada di
[Instalasi](Installation.md#windows).

## Tidak ada yang membantu

Buat rekaman dan [laporkan masalahnya](Reporting-a-problem.md).
