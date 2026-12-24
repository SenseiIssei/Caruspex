# SLCAN (Lawicel)

SLCAN, CAN çubukları için seri port üzerinden çalışan basit bir metin protokolüdür: slcan yazılımlı CANable, USBtin, Lawicel CANUSB ve birçok ev yapımı cihaz. Windows, Linux ve macOS'ta çalışır.

## Bağlanma

1. Çubuğu bilgisayara, bir kabloyla da OBD soketine bağlayın: CAN high pin 6'ya, CAN low pin 14'e, şase pin 4 ve 5'e.
2. **Bağlan** sayfasında **CAN arayüzü** seçin. SLCAN çubukları otomatik port aramasıyla bulunur ve listede görünür.
3. Bit hızını seçin (CAN üzerinden OBD için 500 kbit/s) ve bağlanın. Çubuk önce dinler ve veri yolunda duyduğu hızı kullanır.

## Neler çalışır

Her ham CAN arayüzünde olduğu gibi: OBD, UDS üzerinden her kontrol ünitesi, kontrol ünitelerinin paralel aranması, VW TP 2.0 ve yayınlanan değerleri dinleme. SLCAN üzerinden CAN FD mümkün değildir.

## İpuçları

- candleLight yazılımlı bir CANable'ın seri bağlantı noktası yoktur. Windows ve macOS'ta listede kendi adıyla yer alır ve sürücü gerektirmez, Linux'ta [SocketCAN](socketcan.md) arayüzü olarak görünür.
- GVRET kullanan kartlar (Macchina M2 ve A0, ESP32RET) USB üzerinden aynı şekilde çalışır. Wi-Fi için **Wi-Fi üzerinden CAN arayüzü** seçin, bu telefonda da çalışır.
- candleLight ve GVRET şimdiye kadar yalnızca benzetilmiş cihazlarla denendi, gerçek bir cihazla değil.
- Çubuğun OBD soketinde sonlandırma direncine ihtiyacı yoktur, aracın kendi direnci vardır.

## Komut satırı

```
caruspex_cli read --can slcan:COM5@500000
caruspex_cli read --can slcan:/dev/ttyACM0@500000
caruspex_cli read --can gsusb:@500000
caruspex_cli read --can net:192.168.4.1:23@500000
```
