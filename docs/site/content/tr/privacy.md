# Gizlilik

Caruspex bilgisayarınızda çalışır. Hesabı, bulutu ve izlemesi yoktur.

## Neler kaydedilir

Her şey bilgisayarınızda kalır:

| Ne | Ne zaman | Nerede |
|---|---|---|
| Ayarlar | her zaman | sisteminizin ayarlar klasörü (ayarlardaki **Depolama konumunu aç** düğmesi bunu gösterir) |
| Garaj: VIN, araç, kontroller, kilometre okumaları, tüm kontrol ünitelerinin son on taraması (parça numaraları, yazılım sürümleri, arıza kodları), parça testlerinin son yirmi sonucu (mod 06), son çalışan bağlantı, VIN'i olmayan araçları ayırt eden bilgiler (kontrol ünitelerinin seri numarası ve yazılımı), bir araca atanan adaptörler | bir araç bağlandıktan sonra | ayarların yanında, Caruspex veri klasöründe |
| Caruspex'in bir araca yazdıkları (şimdilik yalnızca demo araç): saat, VIN, kontrol ünitesinin parça numarası, eski ve yeni değer, öncesindeki ve sonrasındaki arıza kodları | yalnızca bir şey yazdırdığınızda | garajın yanındaki `writes` klasörü |
| Kayıtlar ve CSV dosyaları | yalnızca siz başlattığınızda | onları kaydettiğiniz yerde |
| Canlı değerlerin son dakikaları, en fazla on | canlı değerleri ölçerken | yalnızca bellekte, sonraki araç bağlanana ya da Caruspex kapatılana kadar |
| Bakım tarihlerini içeren takvim dosyası: aracın adı, bakımlar ve notları, VIN olmadan | yalnızca siz kaydettiğinizde | onu kaydettiğiniz yerde |
| Günlük dosyası | yalnızca ayarlarda açarsanız | seçtiğiniz yol |
| Çökme raporları | yalnızca Caruspex çökerse | garajın yanındaki `crash-reports` klasörü |
| Sorun raporları | yalnızca bir bildirim interneti beklemek zorundaysa, ayrıca gönderilen bildirimlerin numaraları | garajın yanındaki `problem-reports` klasörü |
| Kendi canlı değerlerin | yalnızca bir liste içe aktarırsan | `custom_pids.csv`, `kept_values.json`, ayarların yanında |
| İlk KKL testinin raporları | yalnızca bir rapor kaydettiğinizde | ayarlar klasöründeki `test-reports` klasörü; kutuyu işaretlemezseniz VIN ve immobilizer numarası kısaltılır |
| Bir sensörün kalibrasyon verileri | yalnızca garajda bir eğri eklerseniz | `garage.json` yanındaki `calibration` klasörü; tarih, konum ve VIN içermez |

Bu dosyalardan herhangi birini istediğiniz zaman silebilirsiniz. Telefonda sistemin yedeği (Google, iCloud) bir kopya içerebilir.

## Neler gönderilir

Caruspex her kurulumda, daha eski bir sürümden güncelleme yapıldığında da, bir kez güncelleme aranıp aranmayacağını sorar. Yalnızca evet yanıtından sonra GitHub'a daha yeni bir sürüm olup olmadığını sorar; açılışta ve çalıştığı sürece her altı saatte bir. Bu sırada sizinle veya aracınızla ilgili hiçbir şey gönderilmez. Evet demezseniz GitHub'a hiçbir istek gitmez. Bunu ayarlarda **Pencere ve dil** altından istediğiniz zaman değiştirebilirsiniz. Bunun dışında Caruspex yalnızca bir sorun raporu veya tam kontrolün dosyasını gönderdiğinizde internete bağlanır (aşağıya bakın). Bir Wi-Fi adaptörü, ENET kablosu veya DoIP araçla iletişim yerel ağınızda kalır.

0.42 sürümünden itibaren bir istek daha var, o da yalnızca yol bilgisayarında yakıt fiyatı için bir ülke seçerseniz. Caruspex o zaman günde en fazla bir kez, GitHub'da barındırılan kendi web sitesinden tüm ülkelerin ortalama fiyatlarını içeren küçük bir dosya indirir. Seçtiğiniz ülke gönderilmez. GitHub IP adresinizi ve Caruspex sürümünü görür.

Yalnızca GitHub'da yayımlanan sürümler güncelleme arar; kendi derlediğiniz bir kopya bunu asla yapmaz. Caruspex bir güncelleme aradığında veya indirdiğinde, GitHub her indirmede olduğu gibi bilgisayarın IP adresini ve Caruspex sürümünü görür; Caruspex bunun dışında hiçbir şey göndermez veya saklamaz, proje dahil kimse de bunu görmez. Bunun için GitHub'ın gizlilik bildirimi geçerlidir. Güncellemeler yalnızca Caruspex deposunun sürümlerinden indirilir. **GitHub'da bildir** gibi düğmeler yalnızca tarayıcınızı açar; orada ne paylaşacağınıza siz karar verirsiniz. F-Droid üzerinden kurulduğunda Caruspex sormaz ve hiçbir zaman güncelleme aramaz: güncellemeleri F-Droid getirir.

## iPhone ve iPad

Caruspex, bir Bluetooth LE adaptörüne ulaşmak için Bluetooth iznini, bir Wi-Fi adaptörüne ulaşmak için yerel ağ iznini ister. Konumunuzu asla istemez. 0.42 sürümünden itibaren TestFlight sürümü, yukarıda açıklandığı gibi GitHub'da yeni sürüm arayıp arayamayacağını bir kez sorar. Bunun dışında uygulama yalnızca bir sorun raporu veya tam kontrolün dosyasını gönderdiğinizde internete bağlanır; yeni sürümler Apple üzerinden gelir. TestFlight ile bir test sürümü kurarsanız Apple, çökme raporlarını, kullanım verilerini ve gönderdiğiniz geri bildirimi projeye iletir. Bunun için Apple'ın gizlilik politikası geçerlidir.

## Android

Android 11'e kadar sistem, bir uygulamanın Bluetooth LE adaptörlerini yalnızca konum izniyle bulmasına izin verir. Caruspex bu izni yalnızca bu nedenle ister ve konumunuzu asla okumaz. Android 12'den itibaren bunun yerine, konum için asla kullanılmadığı belirtilen Bluetooth iznini ister. Klasik Bluetooth kullanan bir adaptör bağlantıyı reddederse Caruspex, Torque uygulamasının yüklü olup olmadığına bakar, çünkü adaptörü o kullanıyor olabilir. Bu yalnızca ekrandaki bir ipucu içindir.

## Sorun raporları yalnızca istek üzerine

Bir şey çalışmazsa veya Caruspex çökerse **Sorun bildir** bilgisayarınızda bir rapor hazırlar: sürüm, sistem, dil, açık sayfa, hata, adaptörün türü ve bağlı olup olmadığı, kaç kontrol ünitesi ve kod bulunduğu, protokol, aracın markası, modeli ve yılı ile araca gönderilen son istekler ve yanıtları. Hangi sayfaları açtığınız, hangi düğmelere bastığınız ve programın o sırada ne yaptığı da zamanıyla yazar, ama yazdıklarınız asla yer almaz. VIN'in son yedi karakteri, seri numaraları, immobilizer numarası, adresler, adaptörün adı, garaj notlarınız ve ana klasörünüz çıkarılır. **Ne gönderiliyor?** tam olarak bu metni gösterir. Metni kopyalayabilir, kaydedebilir veya herkese açık olan GitHub'da bildirebilirsiniz. Android, iPhone ve Mac'te Caruspex'in Bluetooth kullanma izninin olup olmadığı da yazar. Bir Bluetooth LE cihazı için hizmetlerinin teknik numaraları da yazar, adı ve adresi yazmaz. Raporu e-postayla da gönderebilirsiniz; o zaman proje e-posta adresinizi görür. GitHub'da raporun yanında hesabınızın adı görünür.

**Aracın tamamını kontrol et** her şeyi bir kez okur ve adaptöre ve araca giden her sorguyu yanıtı ve süresiyle yazar, günlük kapalıyken de. Caruspex bundan tek bir dosya yapar: bu günlük ve yukarıdaki gibi, arıza kodlarını da içeren bir rapor. Aynı veriler çıkarılır. Pencere içinde ne olduğunu gösterir ve sen **Dosyayı gönder** düğmesine basmadıkça ya da kaydedip kendin iletmedikçe dosya hiçbir yere gitmez. Temizlenmemiş günlük dosya hazır olur olmaz, dosya da pencere kapanınca silinir. Cihazında yalnızca kaydettiğin kalır.

**Anonim gönder** ve **Dosyayı gönder**, raporu veya dosyayı projenin sunucusuna gönderir, ve yalnızca bu düğmelere bastığınızda. Sunucuyu Caruspex'in geliştiricisi (SenseiIssei, dev@senseiissei.dev) işletir; sunucu Almanya'da IONOS SE'dedir. Raporlar ve dosyalar orada en fazla 30 gün kalır, sonra silinir. Bir hatayı gidermek için bir kopya projenin bilgisayarına alınabilir; o da en geç 180 gün sonra silinir. Aktarım şifrelidir. Bu sırada sunucu IP adresinizi görür, istek yağmuruna karşı korunmak için birkaç dakika bellekte tutar ve hiçbir yere yazmaz. Gönderme o anda olmazsa rapor cihazınızda en fazla 30 gün bekler ve mümkün olur olmaz gider; o zamana kadar ayarlarda **Bildirimlerim** altından silebilirsiniz. Dosya beklemez. E-posta adresiniz yalnızca yanıt istediğiniz için kendiniz yazarsanız raporda yer alır; o zaman rapor artık anonim değildir.

Bir onarımdan sonra Caruspex ne olduğunu sorar. Cevap cihazınızda kalır. **Paylaş** düğmesine basarsanız pencere, bir şey gönderilmeden önce metni gösterir: arıza kodu, araç türü, parça ve yazdığınız cümle. Metni yukarıda belirtilen sunucuya anonim olarak gönderebilir ya da tarayıcınızda GitHub'ı veya bir e-posta açabilirsiniz; kendiliğinden hiçbir şey gönderilmez.

## Sorumlu kişi ve haklarınız

Projeye ulaşan verilerden sorumlu olan kişi:

Jakob Hollwedel<br>
c/o Impressumservice Dein-Impressum<br>
Stettiner Str. 41<br>
35410 Hungen, Deutschland<br>
dev@senseiissei.dev

Caruspex özel bir kişinin hobi projesidir, bir şirket değildir.

**Hukuki dayanak:** Raporları ve dosyaları, düğmeye basarak verdiğiniz onayla işlerim (GDPR madde 6, fıkra 1, bent a). Sunucunun IP adresini kısa süre bellekte tutması, onu istek yağmuruna karşı korumaya yönelik meşru menfaate dayanır (GDPR madde 6, fıkra 1, bent f). Hiçbir şey göndermek zorunda değilsiniz; Caruspex bu olmadan da çalışır.

**Haklarınız:** Verileriniz hakkında bilgi isteyebilir, onları düzelttirebilir, sildirebilir veya işlenmelerini kısıtlatabilir, yaygın bir biçimde alabilir ve işlenmelerine itiraz edebilirsiniz. Onayınızı istediğiniz zaman geleceğe yönelik olarak geri çekebilirsiniz. Bunun için yukarıdaki adrese yazın ve raporunuzun numarasını belirtin. Numara olmadan anonim bir rapor hiç kimseyle eşleştirilemez.

**Şikâyet:** Bir veri koruma denetim makamına, örneğin yaşadığınız yerdekine şikâyette bulunabilirsiniz.

## Yapay zekâ programları (MCP sunucusu)

0.33 sürümünden itibaren komut satırı aracı `caruspex_cli`, Claude Desktop gibi yapay zekâ programları için MCP sunucusu olarak çalışabilir. Yalnızca onu oraya kendiniz eklerseniz çalışır. Caruspex bu sırada da internete hiçbir şey göndermez, ancak yanıtlarını yapay zekâ programına verir ve bu programların çoğu yanıtları yapay zekânın sağlayıcısına iletir.

Bu yanıtlarda arıza kodları, canlı değerler, aracın markası, modeli ve yılı, parça numaraları ve kısaltılmış VIN bulunur. Tam VIN ve seri numaraları yalnızca sunucuyu `--full-ids` ile başlatırsanız yer alır. Garaj hiçbir zaman okunmaz. Yapay zekâ sağlayıcısının yanıtlarla ne yaptığı kendi gizlilik politikasında yazar.

Uygulama bağlantısını bu sunucuya ödünç verebilir, ancak yalnızca ayarlarda **Yapay zekâ okuyor** seçeneğini açarsanız ve yalnızca Caruspex'i kapatana kadar. O zaman aynı yanıtlar, `--full-ids` ile bile her zaman kısaltılmış VIN ile yapay zekâya gider. Başlık çubuğundaki bir işaret bunun açık olduğunu ve o anda neyin okunduğunu gösterir. Son 20 sorgu yalnızca bellekte tutulur.

## Kayıtları kişisel veri olmadan paylaşma

Gerçek araçlardan alınan kayıtlar Caruspex'i daha fazla araç için daha iyi yapmaya yardımcı olur. **Kaydı paylaş** bir kopya hazırlar ve neyin kalıp neyin gittiğini size tam olarak gösterir:

- **Kaldırılanlar**: VIN'in son haneleri (dosyanın her yerinde), port adı ve adaptörün Bluetooth veya ağ adresi, günün saati, seri numaraları ve servis kodları, immobilizer ve adaptör numaraları.
- **Bir kayıtta asla bulunmayanlar**: konumunuz ve kullanıcı verileriniz.
- **Kalanlar**: istekler ve yanıtlar, adaptör türü, protokol ve tarih. Bir üretici seri numarasını kendine özgü bir yerde tutuyorsa, bu numara bir yanıtta yine de bulunabilir.

Dosya, siz kaydedip kendiniz bir GitHub kaydına (issue) ekleyene kadar bilgisayarınızda kalır. Hiçbir şey otomatik olarak yüklenmez.

## Test programı

[Test raporu formu](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) aracı, yılı, motoru ve adaptörü sorar. Yalnızca kısaltılmış bir VIN ister; tam VIN'i, plakanızı veya adınızı asla paylaşmayın.

## Caruspex Web

Caruspex Web tamamen tarayıcıda çalışır. Sayfa yalnızca kendi dosyalarını GitHub Pages'ten yükler; her web sitesinde olduğu gibi GitHub IP adresini görür. Adaptör yalnızca açık sekmeyle konuşur, arıza kodları hiçbir yere gönderilmez ve ziyaretten sonra hiçbir şey saklanmaz: hesap yok, çerez yok, sayım yok. Sayfanın güvenlik politikası başka herhangi bir adrese bağlantıyı engeller. Arıza kodları yalnızca onaydan sonra silinir.
