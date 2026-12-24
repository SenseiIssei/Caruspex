<!-- en: c79a2a32 -->
# Bu wikiyi düzenleme

Bu wiki, deponun [docs/wiki](../wiki) klasöründen oluşturulur. **Web arayüzünde düzenlemeyin**: bir sonraki güncelleme
üzerine yazar. Bunun yerine bir pull request açın ya da neyin yanlış olduğunu [bana söyleyin](Reporting-a-problem.md).

## Bir sayfa nasıl yazılır

- Dosya adı başlıktır: `Health-check.md`, "Health check" olur. İlk satır bunu başlık olarak yineler.
- Bağlantılar görelidir: sayfa için `Glossary.md#adapters`, belge için `../ARCHITECTURE.md`, resim için
  `../screenshot-live.png`.
- Başka yerde bulunan sayılar elle yazılmaz. Çift süslü parantez içindeki bir yer tutucu onları kaynaktan alır, bkz.
  [tools/wiki.py](../../tools/wiki.py) içindeki `FACTS`.
- Her sayfa `_Sidebar.md` içinde yer alır.
- Yayımlanmış sürümü anlatın, yalnızca doğru olanı yazın ve neyin test edilmediğini söyleyin.

## Diğer diller

Her dilin aynı dosya adlarıyla bir klasörü vardır, örneğin `docs/wiki/de/Health-check.md`. Sayfalarında aynı başlıklar
aynı sırayla bulunur ve bağlantılar, çapalar dahil, İngilizce sayfadaki gibi kalır. İlk satır, çevrilen İngilizce sayfanın
parmak izini taşır:

```bash
python tools/wiki.py --stamp de/Health-check.md
```

İngilizce sayfa sonradan değiştiğinde, biri güncelleyene kadar çevirinin başında bir not görünür.

## Kontrol

```bash
python tools/wiki.py --check
python tools/wiki.py --out target/wiki
```

İlk komut kırık bağlantıları, eksik sayfaları ve yanlış adları bulur. İkincisi bakabilmeniz için hazır sayfaları yazar.
Birleştirmeden sonra [wiki.yml](../../.github/workflows/wiki.yml) iş akışı onları buraya kopyalar.
