<!-- en: de5d4a3d -->
# Sorun giderme

Önce [demo aracı](Demo-car.md) deneyin. O çalışıyorsa Caruspex'te sorun yoktur, sorun bilgisayar ile araç arasındadır.

## Hızlı kontrol listesi

1. Kontak **açık** mı? Aksi halde çoğu kontrol ünitesi uyur.
2. Adaptör sonuna kadar oturdu mu? Işığı yanıyor mu?
3. Başka bir teşhis programı veya telefon uygulaması adaptörü kullanıyor mu? Kapatın.
4. Adaptörü çıkarın, on saniye bekleyin, yeniden takın.
5. [Ayarlarda](Settings.md#connection-and-measuring) diğer protokol sırasını deneyin.

## Adaptör bulunamıyor

### Port görünmüyor

- Bazı kablolar yalnızca şarj eder. Başka bir kablo deneyin.
- Windows: Aygıt Yöneticisi'ni açın. Adaptör **Bağlantı Noktaları (COM ve LPT)** altında görünmelidir. *Diğer aygıtlar*
  altındaysa sürücü eksiktir. FTDI ve CH340 genellikle kendiliğinden gelir; CP210x ve PL2303 için sürücüyü çip
  üreticisinden alın.
- Linux: kullanıcınız `dialout` grubunda olmalıdır, bkz. [Kurulum](Installation.md#linux).

### Bluetooth

- Bluetooth LE adaptörleri sistemde eşleştirilmez, yalnızca Caruspex içinde aranır. OBDLink CX ve
  [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) bağlanırken eşleştirme ister.
- Adaptör bağlanıyor ama yanıt vermiyor: diğer OBD uygulamalarını kapatın. Android'de eşleştirmeyi kaldırın, adaptörü yeniden
  takın ve bir kez daha eşleştirin.
- Klasik adaptörler önce sistemde eşleştirilir, PIN genellikle `1234` veya `0000` olur.
- Bir adaptör yalnızca tek bir cihazla konuşur. Onu daha önce kullanan telefonda Bluetooth'u kapatın.
- iPhone: OBDLink MX+ adaptörünü önce iPhone ayarlarında eşleştirin, TestFlight sürümü gerekir. OBDLink LX gibi klasik Bluetooth kullanan diğer adaptörler çalışamaz, bkz.
  [Telefonlar ve tabletler](Phones-and-tablets.md#iphone-and-ipad).

### Wi-Fi

- Önce adaptörün ağına bağlanın. Orada "İnternet yok" normaldir.
- Çoğu `192.168.0.10:35000` kullanır. Bunu olduğu gibi bırakırsanız Caruspex bilinen diğer adresleri de dener, ama yalnızca
  cihazınızın bulunduğu ağda. Sizinkinin adresi farklıysa onu yazın.
- iPhone: yerel ağa erişime izin verin. Android: internet olmasa da ağda kalın.

## Adaptör yanıt veriyor, araç vermiyor

- Kontak açık mı? Öyleyse motoru bir kez çalıştırın: bazı araçlar ancak o zaman yanıt verir.
- Araçta hiç OBD-II var mı? Bkz. [Araçlar ve kapsam](Vehicles-and-coverage.md).
- Bir klonda aracınızın protokolü olmayabilir. Profesyonel moddaki **Adaptör** sayfası bunu test eder.
- Yaklaşık 2004 öncesi VW, Audi, Seat ve Skoda çoğu zaman bir [KKL kablosu](Older-VW-and-BMW-cars.md) ister.
- Teşhis soketinin veya çakmaklığın sigortası atmış mı? O zaman adaptörün ışığı da yanmaz.

## Bir CAN çubuğu veri yolunun sessiz olduğunu söylüyor

- Kontak açık mı? Uyuyan bir araç hiçbir şey göndermez.
- Daha yeni araçların çoğu, sorulana kadar diyagnoz soketinde hiçbir şey söylemez. **500 kbit/s ile bağlan** düğmesine basın.
- Bir bit hızı seçtiyseniz ve araç diğerinde çalışıyorsa Caruspex hiçbir şey göndermez ve doğrusunu söyler.

## Bağlantı kopuyor

- Bluetooth ve Wi-Fi üzerinden Caruspex kendiliğinden yeniden bağlanmayı dener, ilk dört denemeden sonra dakikada bir. Bir
  düğme bunu sonlandırır.
- USB: hub kullanmayın, başka kablo deneyin. Bluetooth ve Wi-Fi: bilgisayarı yaklaştırın.
- Yavaş bir klon için ayarlarda **Adaptöre sabır** değerini yükseltin.
- Kontak kapanınca birçok araç iletişimi keser. Bu normaldir. Caruspex o zaman gitgide daha seyrek sorar ve 15 dakika sonra
  durur.

## Ağ kablosu hiçbir şey bulmuyor

- Taktıktan sonra bilgisayar `169.254` ile başlayan bir adres alana kadar bir dakikaya kadar bekleyin.
- Güvenlik duvarı aramayı engelliyor olabilir. Aracın adresini elle yazın ya da Caruspex'e yerel ağda izin verin.

## Canlı değerler yavaş veya eksik

- Daha az değer işaretleyin. K-hattındaki araçlar saniyede yalnızca birkaç tane yetiştirir.
- Hangi değerleri vereceğine araç karar verir. Listede olmayan bir değeri araç sunmuyor demektir.

## Sistem açılışı reddediyor

Paketlerde ücretli sertifika olmadığı için Windows ve macOS uyarır. Nereye tıklayacağınız
[Kurulum](Installation.md#windows) sayfasındadır.

## Hiçbir şey işe yaramıyor

Bir kayıt alın ve [sorunu bildirin](Reporting-a-problem.md).
