<!-- en: 9e3b9051 -->
# Adaptor dan sistem

## Apa yang jalan di mana

| Adaptor | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 atau OBDLink lewat USB | ya | ya | ya | ya, dengan kabel OTG | tidak |
| Bluetooth LE | ya | ya | ya | ya | ya |
| Bluetooth klasik | ya | ya | hanya jika macOS menyediakan port serial | ya | tidak |
| Wi-Fi | ya | ya | ya | ya | ya |
| Kabel KKL (K-line) | ya | ya | ya | hanya membaca, dengan kabel OTG | tidak |
| Kabel K+DCAN (K-line) | ya | ya | ya | tidak | tidak |
| Kabel ENET (BMW, Mini), DoIP | ya | ya | ya | tidak | tidak |
| Adaptor ENET dengan Wi-Fi sendiri | ya | ya | ya | ya | ya |
| SLCAN dan GVRET lewat USB | ya | ya | ya | tidak | tidak |
| SLCAN dan GVRET lewat Wi-Fi | ya | ya | ya | ya | ya |
| Stik candleLight (CANable, CANtact) | ya, tanpa driver | sebagai SocketCAN | ya, tanpa driver | tidak | tidak |
| SocketCAN | tidak | ya | tidak | tidak | tidak |
| J2534 PassThru | ya | tidak | tidak | tidak | tidak |
| Adaptor OpenDIAG (USB atau Bluetooth LE) | ya | ya | ya | ya, dengan kabel OTG | hanya Bluetooth LE |
| PEAK PCAN, Kvaser dengan driver dari pembuatnya | ya | sebagai SocketCAN | tidak | tidak | tidak |

"Ya" berarti Caruspex mendukungnya. Apa yang benar-benar sudah dicoba dengan mobil ada di [Mobil yang sudah diuji](Tested-cars.md).

## Apa yang bisa dilakukan masing-masing

| Adaptor | Mesin (OBD-II) | Semua unit kontrol | Mobil lama grup VW | Kecepatan |
|---|---|---|---|---|
| ELM327 | ya | kebanyakan mobil mulai sekitar 2008 | tidak | lumayan |
| OBDLink (chip STN) | ya | ya, sebagian juga menjangkau jaringan bodi Ford dan GM | tidak | bagus |
| Kabel KKL | tidak | grup VW sekitar 1990 sampai 2004 | ya | lambat, seperti mobilnya |
| ENET, DoIP | ya | ya | tidak | sangat bagus |
| Antarmuka CAN | ya | ya, juga VW TP 2.0 | hanya lewat J2534 | sangat bagus |

## Menyiapkan tiap jenis

Situs web punya satu halaman untuk tiap jenis, berisi driver, tips, dan masalah yang sering muncul:

- [ELM327 lewat USB](https://senseiissei.github.io/Caruspex/en/elm327-usb.html), [lewat Bluetooth](https://senseiissei.github.io/Caruspex/en/elm327-bluetooth.html), [lewat Wi-Fi](https://senseiissei.github.io/Caruspex/en/elm327-wifi.html)
- [OBDLink dan chip STN](https://senseiissei.github.io/Caruspex/en/obdlink-stn.html)
- [Kabel KKL](https://senseiissei.github.io/Caruspex/en/kkl.html), [kabel K+DCAN](https://senseiissei.github.io/Caruspex/en/kdcan.html)
- [ENET](https://senseiissei.github.io/Caruspex/en/enet.html), [DoIP](https://senseiissei.github.io/Caruspex/en/doip.html)
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN, GVRET, dan candleLight](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## Stik CAN mendengarkan dulu

Stik SLCAN, GVRET, dan candleLight pada awalnya hanya mendengarkan. Caruspex memakai bit rate yang didengarnya di bus dan tidak mengirim apa pun sebelum mengetahuinya. Ini juga berlaku untuk truk.

- Kalau bus diam, pencarian otomatis tidak mengirim apa pun dan memberitahukannya. Setelah itu tombol **Sambungkan dengan 500 kbit/s** bertanya ke mobil dengan kecepatan yang dipakai hampir semua mobil.
- J2534, PCAN, Kvaser, dan SocketCAN tidak bisa melakukan ini di sini. Mereka terbuka dengan bit rate yang kamu pilih.

## WiCAN dan WiCAN PRO

Lewat Wi-Fi, WiCAN PRO langsung jalan apa adanya: sambungkan ke jaringannya dan biarkan alamat di Caruspex seperti semula. Pada WiCAN, protokol di pengaturannya sendiri harus `elm327`.

Bluetooth LE mati pada keduanya saat masih baru, dan butuh langkah lebih banyak:

1. Nyalakan Bluetooth di pengaturan adaptor. WiCAN PRO meminta passkey buatanmu sendiri dengan enam angka.
2. Pada WiCAN PRO, tambahkan juga di sana koneksi antara chip OBD dan Bluetooth.
3. Saat kamu menyambungkan, perangkatmu meminta keenam angka itu. Tanpa angka itu adaptor tidak menjawab. WiCAN PRO hanya menerima perangkat baru selama lima menit setelah Bluetooth dinyalakan atau tombolnya ditekan.

Di iPhone dan di komputer, Caruspex menunggu angka tersebut hingga 30 detik. Langkah-langkahnya berasal dari [manual pembuatnya](https://docs.meatpi.com/). Saya belum mencobanya dengan WiCAN asli.

## Batasan yang diketahui

- **OBDLink MX+ di iPhone**: hanya dengan versi dari TestFlight dan belum dicoba dengan yang asli, lihat [Ponsel dan tablet](Phones-and-tablets.md#iphone-and-ipad).
- **OBDLink LX di iPhone**: tidak bisa. Adaptor ini memakai Bluetooth klasik, yang oleh Apple hanya dibuka untuk adaptor yang disetujui.
- **K+DCAN**: hanya mode K-line, bukan D-CAN.
- **CAN FD**: hanya lewat SocketCAN, J2534, dan candleLight.
- **candleLight, GVRET, dan ENET lewat Wi-Fi**: hanya dicoba dengan perangkat simulasi, belum dengan yang asli.
- **Kabel KKL di ponsel Android**: belum dicoba di ponsel atau mobil, jadi hanya membaca.
- **J2534**: diuji dengan driver simulasi, belum dengan perangkat asli.
- **OBDLink**: satu sudah lulus tes adaptor. Permintaan yang digabung dan jaringan tambahan belum dipastikan di mobil.
- **Beberapa program sekaligus**: satu adaptor hanya melayani satu. Tutup program diagnosis lain dan aplikasi ponsel.
