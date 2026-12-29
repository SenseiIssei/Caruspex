<!-- en: 3c0b36cc -->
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
