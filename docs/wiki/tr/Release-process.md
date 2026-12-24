<!-- en: 7be16d1a -->
# Sürüm süreci

Sürümleri yalnızca ben, projenin bakımcısı, çıkarırım. Bu sayfa nasıl yapıldığını gösterir, böylece paketlerin nereden
geldiğini bilirsiniz.

1. `bash tools/release.sh <version>` bir dal hazırlar: sürüm, Almanca ve İngilizce değişiklik listesi, tüm kontroller,
   paketler, bir duman testi ve yeni ekran görüntüleri. Hiçbir şey yayımlamaz.
2. Dal, diğerleri gibi bir pull request olur.
3. Birleştirmeden sonra `v<version>` etiketini gönderirim. Sürümü yalnızca bir etiket başlatır.
4. CI paketleri Windows, Linux ve macOS'ta derler, her birini kurar ve başlatır.
5. Sürüm işi bağımlılık denetimini ve sanitizer'ları bekler. Sürümü kontrol eder, güncelleme paketlerini imzalar ve her
   şeyi sağlama toplamları, derleme kaynağı kaydı ve malzeme listeleriyle yayımlar.
6. Android uygulaması ayrı bir işte imzalanır. iPhone uygulaması TestFlight'a gider.

Pull request'ler ve fork'lar asla bir imzalama anahtarı görmez.

## Kullanıcılar bundan ne kazanır

- Güncelleyici yalnızca uygulamaya gömülü iki anahtardan biriyle imzalanmış paketleri kabul eder.
- Herkes bir dosyayı doğrulayabilir, bkz. [Güncellemeler ve indirmeleri doğrulama](Updates-and-verifying-downloads.md).

Tüm sürümlerin değişiklik listeleri [changelog](../../changelog) klasöründe, kontrol listesi
[docs/cra/release-checklist.md](../cra/release-checklist.md) dosyasındadır.
