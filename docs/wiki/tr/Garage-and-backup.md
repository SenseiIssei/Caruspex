<!-- en: b21ffc04 -->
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
- **Eğri hesaplama.** **Eğriyi hesapla ve kullan** kartı kullanılan tabloyu ve hesaplanan öneriyi bir eğri resmi olarak, girişi ve çıkışı aynı birimde olan eğriler için ayrıca bir sapma resmi (düzeltilmiş değer eksi sensör değeri) olarak gösterir. Sapma resminin y ekseni -35 % ile +10 % arasındadır ve 0'ın altındaki bir değer, göstergenin düzeltilmiş değerden yüksek gösterdiği anlamına gelir. Verisi olmayan aralık bölümleri kesikli çizilir. Kart, önerinin güvenilirliğini 100 üzerinden bir sayı olarak (iyi, orta veya ön), aralığın ne kadarının veri içerdiğini ve varsa tahmini kapasiteyi gösterir. Toplanan verilerin desteklediği yöntemlerden bir hesaplama yöntemi seçin ya da otomatikte bırakın ve **Şimdi hesapla** düğmesine basın. **Her sürüş sonunda eğri hesapla** siz açana kadar kapalıdır; açıldığında her sürüşün sonu arka planda yeni bir öneri hesaplar. Bir öneri kullanılan tabloyu asla kendiliğinden değiştirmez.
- **Eğriyi kullanma.** **Bu eğriyi kullan** bir kez sorar, özelliğin deneysel olduğunu söyler ve öneriyi Garaj'daki eğrinin tablosuna yazar. Daha önce orada olan bir tablo, örneğin elle girilmiş bir tablo, kopya olarak saklanır. **Vazgeç** öneriyi atar ve kullanılan tabloyu olduğu gibi bırakır. **Önceki tabloya dön** saklanan kopyayı geri getirir ya da önceden tablo yoksa **Ham sensör değerine dön** tabloyu kaldırır. Eğri uygulandıktan sonra tablo elle düzenlendiyse, başka bir öneri kullanılmadan, önceki tabloya dönülmeden ve eğri silinmeden önce onay istenir; devam ederseniz düzenlenen tablo Garaj'da `fuel_level_saved_1` gibi bir adla saklanır. Kullanımdaki bir eğriyi silmek, eğriden önceki tabloyu geri getirir. Kaydetme başarısız olursa hiçbir şey değişmez.
- **Yakıt seviyesi 012F.** Bir yakıt eğrisi kullanıldığı sürece yakıt seviyesi 012F bu eğrinin sensöründen okunur ve kullanılan tablodan geçirilir, böylece 012F dolu deponun oranını gösterir. Sensör, eğride kayıtlı olan sensördür, örneğin bir üretici değeri, ya da 012F'nin kendisidir. Araç için kayıtlı değerler değiştirilmez. Yakıt seviyesi için standart değer olarak kullanılan bir değer, eğrinin sensöründen farklı bir değer okuyorsa **Bu eğriyi kullan** reddedilir ve hiçbir şey yazılmaz; ileti bu değeri belirtir. Böyle bir değer eğri kullanılırken sonradan ayarlanırsa 012F eğri yerine bu değeri gösterir ve **Eğriyi hesapla ve kullan** kartı, kullanılan yakıt eğrisinin 012F için kullanılmadığını ve nedenini söyler. Kart bunu, eğrinin sensörü 012F'nin kaynağı olarak okunamıyorsa, bu araç için kapalıysa ya da okunmuyorsa, eğrinin tablosu artık Garajda değilse ya da kullanılan başka bir yakıt eğrisi 012F'nin izlediği eğriyse de söyler. **Önceki tabloya dön** (ya da **Ham sensör değerine dön**) saklanan kopyayı geri getirir ya da önceden tablo yoksa tabloyu kaldırır ve eğriyi 012F için kullanmayı bırakır. 012F sonra yeniden önceki gibi okunur: standart değeri olarak kullanılan değerden, araç için bulunan yakıt seviyesi kaynağından ya da aracın kendi 012F değerinden. Yakıt eğrisi olmayan bir eğri, örneğin bir akü eğrisi, 012F'yi değiştirmez.
- **Uygulama olmadan hesaplama.** Komut satırı aracı, dışa aktarılmış bir dosyadan uygulama olmadan eğri hesaplayabilir: `caruspex_cli calibrate export.json`. Hesaplanan tabloyu ve 100 üzerinden kalite puanını yazar. `--method` yöntemi seçer, `--trusted-min` ve `--trusted-max` güvenilir aralığın yerine geçer, `--json` sonucu JSON olarak yazar, `--chart file.svg` eğri ve sapma resimlerini yazar, `--animate file.html` ölçümler eklendikçe eğrinin nasıl değiştiğini gösteren bir animasyon yazar. `--reference curve.json` resimlerin üzerine bilinen bir eğri çizer; `--reference-all-frames` verilmedikçe yalnızca animasyonun son karesinde.

Sürüş sırasında toplayıcı, herhangi bir eğri uygulanmadan önce sensör değerini kaydeder, hareket halindeki sürüşün kısa bölümlerini ve ayrı olarak değerin durulduğu duruşları saklar. Saklanan ölçümlerde tarih, konum veya VIN yoktur. Demo ve yeniden oynatma bağlantıları bir aracın kalibrasyon verilerini asla okumaz veya yazmaz. **Tüm verileri sil** kalibrasyon verilerini de kaldırır.

Veri toplama, hangi sayfa açık olursa olsun araç bağlıyken uygulamanın arka planında çalışır. Android'de Caruspex, veri toplama etkinken sessiz ve kalıcı bir bildirimle bir ön plan hizmeti de başlatır; böylece uygulama değiştirdiğinizde veya ekranı kapattığınızda veri toplamaya devam eder. Bağlantıyı kestiğinizde veya toplamayı kapattığınızda hizmet durur. Android 13 ve üzeri sürümler kalıcı bildirimi gösterebilmek için bir kez bildirim izni ister. Başlatılmış bir yol bilgisayarı da hizmeti aynı şekilde çalışır durumda tutar ve hizmet, veri toplama veya yol bilgisayarı ona ihtiyaç duyduğu sürece çalışmaya devam eder. **Arka planda çalışmaya devam et** ayarı hizmeti denetler ve varsayılan olarak açıktır.
