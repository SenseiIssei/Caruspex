<!-- en: 52865af6 -->
# Garaj ve yedekleme

Caruspex'in gördüğü her araç, genellikle VIN'inden tanınarak **Garaj** içinde bir kayıt alır. Her şey cihazınızda kalır.

## Bir araçta neler bulunur

| Sekme | İçinde ne var |
|---|---|
| Geçmiş | puan, arızalar ve kilometre ile her kontrol; kilometre geriye gitmişse uyarı |
| Servis | mesafeye veya zamana göre neyin ne zaman yapılacağı; **Takvim için** tarihleri telefonunuz veya bilgisayarınız için bir dosya olarak kaydeder |
| Yolculuklar | yolculuk bilgisayarının yolculukları |
| Yakıt kaydı | yakıt alımları; iki tam depo gerçek tüketimi verir |
| Taramalar | tüm kontrol ünitelerinin son taramaları ve aralarında neyin değiştiği |
| Parça testleri | aracın kendi testlerinin zaman içinde sınırlarına ne kadar yaklaştığı |
| Not | hatırlamak istediğiniz her şey, yakıt deposunun kapasitesi ve yolculuk bilgisayarının kullandığı yakıt ile motor hacmi |
| Kalibrasyon | bu aracın eğrileri ve onlar için toplanan ölçümler |

## VIN'i olmayan araçlar

Birçok eski araç VIN bildirmez. Caruspex onları başka şeylerden tanır, örneğin motor kontrol ünitesinin seri numarasından.
Emin değilse sorar.

- **VIN olmadan araç ekle** böyle bir aracı elle oluşturur.
- **Bu adaptör sabit olarak bu araçta kalır** bir adaptörü tek bir araca bağlar. Araç hiçbir şey bildirmediğinde bu işe yarar.
- Yanlış araç çıktıysa **Bu araç değil: yeni araç olarak kaydet** bunu düzeltir.
- Modeli başlangıç sayfasında seçin. Arıza metinleri ve ek değerler bundan sonra ona göre belirlenir, bir dahaki sefer de.

## Yedekleme

1. **Garajı yedekle** her şeyi tek bir JSON dosyasına kaydeder.
2. **Yedeği yükle** böyle bir dosyadaki araçları ekler. Hiçbir şeyi silmez ve ikisinde de bulunan bir araç
   birleştirilir. Garajda zaten bulunan bir araç için yakıt deposu boyutu ve kaynağı, yakıt türü ve motor hacmi yedekten geri yüklenir. Bunlardan biri farklıysa Caruspex değişiklikleri listeler ve değiştirmeden önce sorar. İptal edilirse hiçbir şey yüklenmez. Yedekte bunlardan biri için geçerli bir değer yoksa araç mevcut değerini korur ve Caruspex bunu size bildirir.

Garajınızı başka bir bilgisayara taşımanın yolu da budur. Dosyada tam VIN'ler ve notlarınız vardır, bu yüzden herkese açık
bir yerde paylaşmayın.

**Kaldır**, bir aracı geçmişiyle birlikte siler. Bu geri alınamaz.

## Dosyalar nerede

Ayarlardaki **Depolama konumunu aç** klasörü açar. Garaj tek bir dosyadır: `garage.json`. Örneğin bir yedekleme programı
tuttuğu için açılamıyorsa Caruspex bunu söyler ve yeniden dener. Dosya bozulmuşsa üzerine yazılmaz ve son üç kopya saklanır.

## Kalibrasyon

Bazı sensörler görmek istediğiniz değerle ilişkili bir şeyi ölçer ve bir eğri birini diğerine dönüştürür: yakıt şamandırasının konumunu depodaki yakıta, akü voltajını kalan şarja ya da bir sıcaklık sensörünün voltajını sıcaklığa. Bir denklemdeki `INTERP(expr:'name')` böyle bir eğriyi aracın adlı bir tablosundan okur; bu tablonun noktaları aksi halde `garage.json` içine elle yazılmalıdır.

Bir aracın **Kalibrasyon** sekmesi, böyle bir eğrinin belirlenebileceği ölçümleri toplar. Her aracın birden çok eğrisi olabilir; bunlar `garage.json` yanında `calibration/<car>/<curve>/` içinde saklanır.

- **Eğriler.** Bir şablondan eğri ekleyin (yakıt seviyesi, akü şarjı, sıcaklık veya basınç, özel sensör) ve ayarlarını değiştirin: tablonun adı, isteği, paketi ve başlığıyla x ekseni sensörü, çıkış birimi, eğrinin artan mı azalan mı olduğu, ölü bölgeleri olan sensörler için isteğe bağlı güvenilir aralık, değerleri zaman içinde toplanan isteğe bağlı bir akış sensörü (yakıt debisi veya akü akımı), depo kapasitesi gibi isteğe bağlı bir kapasite ve eğrinin hangi kayıt türlerini kullandığı. Yakıt seviyesi şablonu aracın yakıt seviyesi kaynağını ve depo kapasitesini alır. Zaten ölçümü olan bir eğrinin sensörlerini değiştirmek reddedilir, böylece farklı sensörlerin verileri karışmaz; bunun yerine başka bir eğri oluşturun.
- **Veri toplama.** Sürüş sırasında toplama ve ham değerleri saklama, bir eğri için açana kadar kapalıdır. Durum satırı veri toplanıp toplanmadığını söyler ve sekme aracın 8 MiB depolama alanının ne kadarının kullanıldığını gösterir. Depolama dolduğunda toplama duraklar ve sekme bir eğrinin ölçüm verilerini silmeyi önerir.
- **Elle kayıt.** Yönlendirmeli ölçülen adımlar: bir oturum başlatın, değer sabitlenene kadar bekleyin, başlangıç değerini alın, pompadaki litre gibi ölçülen bir miktar ekleyin ve sonraki sabit değeri kaydedin, gerektiği kadar tekrarlayın. Referans noktaları: değer sabitlenene kadar bekleyin ve bilinen gerçek değeri girin. İkisi de sürüş sırasında toplama kapalıyken çalışır. Seçili aracın bağlı olması gerekir.
- **Toplanan veriler.** Ölçümler türlerine göre listelenir: sürüşler, durulmuş duruşlar, ölçülen adımlar ve referans noktaları. Her biri hariç tutulabilir, yeniden dahil edilebilir veya silinebilir. Bir eğrinin verileri JSON veya JSONL olarak dışa aktarılabilir; bu, eğriyi kendiniz belirleyip tablo olarak girmek için yeterlidir.

Sürüş sırasında toplayıcı, herhangi bir eğri uygulanmadan önce sensör değerini kaydeder, hareket halindeki sürüşün kısa bölümlerini ve ayrı olarak değerin durulduğu duruşları saklar. Saklanan ölçümlerde tarih, konum veya VIN yoktur. Demo ve yeniden oynatma bağlantıları bir aracın kalibrasyon verilerini asla okumaz veya yazmaz. **Tüm verileri sil** kalibrasyon verilerini de kaldırır.

Veri toplama, hangi sayfa açık olursa olsun araç bağlıyken uygulamanın arka planında çalışır. Android'de Caruspex, veri toplama etkinken sessiz ve kalıcı bir bildirimle bir ön plan hizmeti de başlatır; böylece uygulama değiştirdiğinizde veya ekranı kapattığınızda veri toplamaya devam eder. Bağlantıyı kestiğinizde veya toplamayı kapattığınızda hizmet durur. Android 13 ve üzeri sürümler kalıcı bildirimi gösterebilmek için bir kez bildirim izni ister. Başlatılmış bir yol bilgisayarı da hizmeti aynı şekilde çalışır durumda tutar ve hizmet, veri toplama veya yol bilgisayarı ona ihtiyaç duyduğu sürece çalışmaya devam eder. **Arka planda çalışmaya devam et** ayarı hizmeti denetler ve varsayılan olarak açıktır.

## Boş seviyesinin altındaki yedek

Gösterge, depo boşalmadan önce boş gösterir. Caruspex bundan sonra en fazla ne kadar yakıt geldiğini aklında tutar. Her iki değer de aracın not sekmesindedir ve yedekte yer alır. Boşken gösterge değerini veya yakıt seviyesi kaynağını değiştirdikten sonra yedeğin hâlâ doğru olup olmadığını kontrol edin.

Bu bir garanti değildir. Araç daha erken durabilir ve kuru çalışan yakıt pompası bozulur. Zamanında yakıt alın.
