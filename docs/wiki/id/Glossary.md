<!-- en: f85ff12c -->
# Glosarium

Aplikasinya juga punya glosarium, di bawah **Pengetahuan**.

## Kesalahan

| Kata | Arti |
|---|---|
| DTC | *Diagnostic trouble code* (kode gangguan diagnosis): kode kesalahan seperti P0301. Huruf pertama menunjukkan area: P penggerak, C sasis, B bodi, U jaringan. |
| Kesalahan tertunda | Pernah terlihat sekali dan belum dipastikan. Lampunya masih mati. |
| Kerusakan permanen | Tidak bisa dihapus secara manual. Mobil menghapusnya saat tesnya sendiri sudah lulus lagi. |
| MIL | *Malfunction indicator lamp* (lampu indikator kerusakan): lampu mesin. |
| Freeze frame | Nilai-nilai pada saat kesalahan muncul. |
| Monitor kesiapan | Tes mandiri komponen emisi. Setelah penghapusan, mulai dari awal dan perlu beberapa kali berkendara. |
| Drive cycle | Perjalanan yang memungkinkan mobil menyelesaikan tes mandirinya. |
| Mode 06 | Hasil uji komponen milik mobil sendiri, beserta batasnya. |
| Misfire | Campuran di sebuah silinder tidak terbakar. Lampu mesin yang berkedip memperingatkannya, karena bisa merusak katalis (catalytic converter). |

## Nilai

| Kata | Arti |
|---|---|
| PID | *Parameter ID* (nomor parameter): nomor sebuah nilai langsung, misalnya 0C untuk putaran mesin. |
| STFT, LTFT | *Fuel trim* (koreksi bahan bakar) jangka pendek dan jangka panjang: seberapa besar mesin mengoreksi campurannya, dalam persen. |
| Lambda | Perbandingan udara terhadap bahan bakar. 1 adalah ideal untuk mesin bensin. |
| SOC | *State of charge* (tingkat isi daya) baterai. |
| SOH | *State of health* (kondisi kesehatan): sisa kapasitas asli baterai, menurut perkiraan mobil. |

## Mobil dan jaringan

| Kata | Arti |
|---|---|
| ECU | *Electronic control unit* (unit kontrol elektronik): salah satu dari banyak komputer kecil di mobil. |
| VIN | *Vehicle identification number* (nomor identifikasi kendaraan), 17 karakter. |
| OBD-II, EOBD | Standar diagnosis yang harus dipenuhi setiap mobil yang lebih baru, beserta versi Eropanya. |
| CAN | Jaringan yang menghubungkan unit-unit kontrol. |
| CAN FD | CAN yang lebih cepat dengan pesan lebih panjang. |
| K-line | Satu kabel tunggal yang lambat untuk diagnosis di mobil lama. |
| Gateway | Unit kontrol di antara soket diagnosis dan jaringan lainnya. |
| UDS | *Unified Diagnostic Services* (layanan diagnosis terpadu): bahasa unit kontrol modern. |
| KWP1281, KWP2000 | Bahasa diagnosis yang lebih lama, terutama di grup VW. |
| J1939 | Standar jaringan truk dan bus. |
| DoIP | Diagnosis lewat kabel jaringan. |

## Adaptor

| Kata | Arti |
|---|---|
| ELM327 | Chip, atau banyak tiruannya, di kebanyakan adaptor murah. |
| STN | Chip di adaptor OBDLink, yang memahami lebih banyak daripada ELM327. |
| Kabel KKL | Kabel USB dengan jalur langsung ke K-line, disebut juga VAG 409.1. |
| Kabel ENET | Kabel jaringan untuk BMW dan Mini. |
| J2534, PassThru | Standar untuk driver antarmuka profesional di Windows. |
| Bluetooth LE | *Low Energy* (hemat daya): Bluetooth yang lebih baru tanpa pairing, dan satu-satunya yang dibuka iPhone untuk semua aplikasi. |

## Bengkel

| Kata | Arti |
|---|---|
| Setelan dasar | Unit kontrol mempelajari posisi mentok sebuah komponen, misalnya throttle. |
| Adaptasi | Nilai koreksi yang tersimpan di unit kontrol. Versi Caruspex ini hanya membacanya. |
| Tes output | Unit kontrol menggerakkan komponennya satu per satu, supaya kamu bisa mendengar atau melihatnya. |
| Coding, flashing | Mengubah konfigurasi atau program unit kontrol. Versi ini tidak bisa melakukan coding, dan Caruspex tidak akan pernah melakukan flashing. |
