<!-- en: 8199679d -->
# Ayarlar

Bir sonraki açılışta değişen dil ve görünüm dışında her şey hemen uygulanır.

## Günlük ayarlar

| Ayar | Ne yapar |
|---|---|
| Mod | Başlangıç veya Profesyonel, bkz. [Uygulamada yol bulma](Finding-your-way-around.md) |
| Kurulum yardımcısını aç | adaptörden ilk bağlantıya kadar yeniden yol gösterir |
| Yüksek kontrast, yazı boyutu | güneş altında bile daha kolay okunur |
| Başlangıçta en son kullanılan porta bağlan | hep aynı adaptörü kullanıyorsanız bir tıklama kazandırır |
| Ölçüm sırasında yeni arıza kodlarını izle | 30 saniyede bir sorar, başta kapalıdır |

## Bağlantı ve ölçüm

Bunlar zor adaptörler içindir. Varsayılanlar neredeyse herkese uyar.

| Ayar | Varsayılan | Ne zaman değiştirmeli |
|---|---|---|
| Adaptör baud hızı | otomatik | hızı biliyorsanız ve daha hızlı bağlanmak istiyorsanız |
| Protokol sırası | önce K-hattı | *önce CAN*, yeni araçları biraz daha hızlı bulur |
| Adaptöre sabır | %100 | ağır kalan bir klon için artırın |
| Zamanlama | standart | *daha hızlı* yalnızca iyi bir adaptörle |
| İki istek arasındaki aralık | 20 ms | 0, adaptörün yetişebildiği kadar hızlı demektir |
| Grafik zaman penceresi | 60 s | bir saate kadar |
| Genişletilmiş teşhis oturumu | açık | istemiyorsanız kapatın, bkz. [Canlı değerler](Live-values.md#values-of-the-maker) |
| Kalıcı silme için deneme sayısı | 5 | |
| Silmeden önce sor | açık | açık bırakın |
| Arka planda çalışmaya devam et (yalnızca Android) | açık | uygulama ekranda değilken yolculuk bilgisayarı ve kalibrasyon dursun istiyorsanız kapatın |

## Pencere ve dil

- **Dil**: 20 dil veya sisteminizin dili. **Görünüm**: koyu, açık veya sistemdeki gibi.
- Yeni sürüm kontrolü ve **Güncellemeleri otomatik kur**, bkz.
  [Güncellemeler ve indirmeleri doğrulama](Updates-and-verifying-downloads.md).

- **Birimler** ve **Para birimi**: bölgeye göre veya elle seçilir, örneğin mil, °F, galon ve mpg.

## Tek bir araca ait olanlar

Yakıt, motor hacmi, depo büyüklüğü, gösterge panoları ve kendi değerleriniz ayarlarda değildir. Caruspex bunları her araçla birlikte
[garajda](Garage-and-backup.md) saklar ve başka bir araca bağlandığınızda kendisi değiştirir. Yedeğe dahildirler.

## Yapay zekâ okuyor

Bu bilgisayardaki bir yapay zekâ programı Caruspex'in bağlantısını kullanabilir, yalnızca okumak için ve yalnızca Caruspex'i
kapatana kadar. Siz açana kadar kapalıdır. Bunun ne anlama geldiği [yapay zekâ programları](AI-programs.md) sayfasında yazıyor.

## Verileriniz

- **Kayıt**: günlük (log) bir dosyaya da yazılabilir. Pencerenin aksine dosya hiçbir şeyi gizlemez ve VIN'in tamamını içerebilir.
- **Depolama konumunu aç**, Caruspex'in kaydettiği her şeyin bulunduğu klasörü gösterir.
- **Tüm verileri sil**, bu cihazdaki garajı, kalibrasyon verilerini, ayarları ve raporları siler. Geri alınamaz. Araçta hiçbir şey değişmez.
  Kendiniz kaydettiğiniz dosyalar kalır.
