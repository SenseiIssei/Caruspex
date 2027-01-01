<!-- en: 080778ad -->
# Memilih adaptor

Adaptor adalah colokan di antara soket diagnosis mobil dan komputer atau ponselmu. Mana yang cocok tergantung pada
**mobil** dan **perangkat** yang ingin kamu pakai.

## Jawaban singkatnya

| Mobilmu | Yang cocok |
|---|---|
| Hampir semua mobil: di Eropa bensin sejak 2001 dan diesel sejak 2004, di AS sejak 1996, [Jepang, Tiongkok, dan Korea](Vehicles-and-coverage.md#japan-china-and-korea) beberapa tahun kemudian | adaptor **ELM327** lewat USB, Bluetooth, atau Wi-Fi, atau **OBDLink** |
| VW, Audi, Seat, dan Skoda dari sekitar 1990 sampai 2004 | **kabel KKL** (VAG 409.1), paling baik dengan chip FTDI: menjangkau semua unit kontrol |
| BMW dan Mini mulai seri F (sekitar 2008) | adaptor ELM327, atau **kabel ENET** untuk semua unit kontrol |
| BMW seri E, untuk unit kontrol lewat K-line | **kabel K+DCAN** pada posisi K-line, lihat [Mobil VW dan BMW lama](Older-VW-and-BMW-cars.md) |
| Truk dan bus | adaptor yang mengenal SAE J1939, atau antarmuka CAN mentah |

| Perangkatmu | Yang jalan |
|---|---|
| Windows | semua yang ada di halaman ini |
| Linux, macOS | semua kecuali J2534; di macOS utamakan USB, Wi-Fi, atau Bluetooth LE |
| Android | Wi-Fi, Bluetooth klasik, Bluetooth LE, dan adaptor USB lewat kabel OTG; kabel KKL lewat adaptor OTG hanya untuk membaca (baru di 0.36, belum dicoba di mobil), antarmuka CAN dan ENET hanya lewat Wi-Fi |
| iPhone, iPad | **hanya adaptor Bluetooth LE dan Wi-Fi**, juga antarmuka CAN dan ENET lewat Wi-Fi, dan OBDLink MX+ |

Tabel lengkapnya ada di [Adaptor dan sistem](Adapters-and-systems.md).

## ELM327: USB, Bluetooth, atau Wi-Fi?

- **USB** paling andal: tanpa pemasangan (pairing) dan tanpa radio. Pilihan pertama untuk laptop.
- **Bluetooth LE** tidak perlu pairing dan merupakan satu-satunya Bluetooth yang dibuka iPhone untuk semua aplikasi.
- **Bluetooth klasik** adalah yang dimiliki kebanyakan colokan murah. Dipasangkan sekali dengan PIN, biasanya `1234` atau `0000`.
- **Wi-Fi** jalan di mana saja tanpa driver, tetapi perangkatmu tidak punya internet selama tersambung ke jaringan adaptor.

## Hati-hati dengan tiruan

Banyak adaptor murah mengaku versi 1.5 atau 2.1, tetapi hanya mengenal perintah dari versi yang jauh lebih lama. Sering kali itu cukup
untuk mesin. Kalau ada yang aneh, halaman **Adaptor** dalam mode profesional menguji apa yang sebenarnya bisa dilakukan adaptormu: ia
membandingkan apa yang *dilaporkan* adaptor dengan bagaimana ia *berperilaku*. Caruspex tidak pernah menulis apa pun ke adaptor.

<img src="../screenshot-adapter.png" alt="Tes adaptor yang membandingkan versi yang dilaporkan dengan versi sebenarnya" width="700">

## Kapan OBDLink layak dibeli

Adaptor OBDLink punya chip STN yang mengenal semua yang bisa dilakukan ELM327 dan lebih banyak lagi. Dengannya Caruspex meminta sampai 24 nilai langsung
sekaligus, bukan 6, dan beberapa model menjangkau jaringan bodi tambahan milik Ford (MS-CAN) dan General Motors (SW-CAN).

> Di iPhone, versi dari TestFlight bisa memakai **OBDLink MX+**, tetapi belum dicoba dengan yang asli. **OBDLink LX tidak jalan dengan iPhone di Caruspex**, karena memakai Bluetooth klasik. OBDLink CX memakai Bluetooth LE.

## Yang tidak jalan

- Antarmuka "HEX-USB" dengan firmware sendiri: tidak meneruskan K-line.
- Mode D-CAN pada kabel K+DCAN. Caruspex hanya memakai mode K-line dari kabel ini.

Berikutnya: [Koneksi pertama](First-connection.md).
