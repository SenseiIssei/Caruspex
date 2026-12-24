<!-- en: e91fa862 -->
# Kod stili ve güvenlik kuralları

## Güvenlik kuralları

Araçla konuşan her şey için geçerlidir ve bir pull request içinde tartışmaya açık değildir.

- **Varsayılan okumaktır.** Bağlanmak, taramak ve okumak araçta asla bir şey değiştirmez.
- **Araca bir şey yaptıran işlem önce sorar**, sade bir dille, ve asla kendiliğinden başlamaz.
- Kodlama ve uyarlama değeri yazma için **önce benimle konuşun**. Bu olmadan bu konularda pull request göndermeyin.
- **Asla** yazılım yükleme, belleğe yazma, fren veya direksiyon kodlama yok.
- İmmobilizer, anahtarlar, kilometre, hava yastığı ve kaza verileri, takograflar veya emisyon kontrolünü kapatmayla ilgili
  **asla** hiçbir şey; gizli olarak ya da test amaçlı da olmaz.
- **Asla** korumalı erişimi aşma, erişim kodlarını toplama veya tahmin etme yok.
- **Zamanlamayı koruyun.** Gerçek kontrol ünitelerinin ihtiyaç duyduğu beklemeler kalır.
- **Özel veriler özel kalır.** VIN, yer veya ad, kullanıcının bir eylemi olmadan cihazdan çıkmaz.

## Ev kuralları

- Küçük pull request'ler: tek bir düzeltme veya tek bir özellik.
- Yorumlar bir sonraki satırın ne yaptığını değil, *neden* yaptığını açıklar.
- Arayüzde sade sözcükler. Bir mühendise değil, araç sahibine seslenirler.
- Neyin test edildiğini ve neyin edilmediğini dürüstçe söyleyin.
- Kodda, yorumlarda ve metinlerde uzun tire (U+2014 ve U+2013) yok.
- GPL projelerinden veya açık bir lisansı olmayan kod yok.
- Yeni bir bağımlılık serbest bir lisans gerektirir. Sonrasında `python tools/gen_notices.py` çalıştırın.

## Rust ve TypeScript

- `cargo fmt` ve `clippy`'den hiç uyarı yok.
- Hatalar, kullanıcının okuyabileceği bir mesajla `Result<T, String>` biçimindedir.
- `unsafe` yalnızca işletim sisteminin gerektirdiği yerde, zaten içeren modüllerde.
- Araç ne yanıt verirse versin, bir ayrıştırıcı asla panik yapmamalıdır.
- İş akışlarındaki eylemler commit ile sabitlenir, sürüm bir yorumda belirtilir.

Daha fazlası [CONTRIBUTING.md](../../CONTRIBUTING.md#house-rules) ve [crates/README.md](../../crates/README.md) dosyalarında.
