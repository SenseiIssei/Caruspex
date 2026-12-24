<!-- en: 46830762 -->
# Adaptor dan sistem

## Apa yang jalan di mana

| Adaptor | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 atau OBDLink lewat USB | ya | ya | ya | ya, dengan kabel OTG | tidak |
| Bluetooth LE | ya | ya | ya | ya | ya |
| Bluetooth klasik | ya | ya | hanya jika macOS menyediakan port serial | ya | tidak |
| Wi-Fi | ya | ya | ya | ya | ya |
| Kabel KKL dan K+DCAN (K-line) | ya | ya | ya | tidak | tidak |
| Kabel ENET (BMW, Mini), DoIP | ya | ya | ya | tidak | tidak |
| Stik SLCAN | ya | ya | ya | tidak | tidak |
| SocketCAN | tidak | ya | tidak | tidak | tidak |
| J2534 PassThru | ya | tidak | tidak | tidak | tidak |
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
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## Batasan yang diketahui

- **OBDLink MX+ dan LX di iPhone**: tidak bisa. Keduanya memakai Bluetooth klasik, yang oleh Apple hanya dibuka untuk pembuat yang disetujui.
- **K+DCAN**: hanya mode K-line, bukan D-CAN.
- **CAN FD**: hanya lewat SocketCAN dan J2534.
- **J2534**: diuji dengan driver simulasi, belum dengan perangkat asli.
- **OBDLink**: satu sudah lulus tes adaptor. Permintaan yang digabung dan jaringan tambahan belum dipastikan di mobil.
- **Beberapa program sekaligus**: satu adaptor hanya melayani satu. Tutup program diagnosis lain dan aplikasi ponsel.
