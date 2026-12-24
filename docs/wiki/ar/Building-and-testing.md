<!-- en: 210e3d1b -->
# البناء والاختبار

الدليل الكامل هو [CONTRIBUTING.md](../../CONTRIBUTING.md). هذه الصفحة تساعدك على البدء.

## ما تحتاجه

- Rust {{rust}} أو أحدث مع `rustfmt` و`clippy`
- Node 26 مع npm
- Python 3.12 للأدوات (المكتبة القياسية فقط)، وعلى Windows اكتب `py -I` بدلاً من `python`
- على Linux: `sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config`
- على Windows: بيئة تشغيل WebView2، وهي موجودة في Windows 10 و11

## البناء الأول

```bash
git clone https://github.com/SenseiIssei/Caruspex.git
cd Caruspex
npm --prefix app ci
npm --prefix app run build
cargo run -p caruspex-app -- --demo
```

الواجهة مدمجة في التطبيق، فابنها قبل أول أمر `cargo` وبعد أي تغيير في `app/src`.

## أثناء العمل

| الأمر | ما تحصل عليه |
|---|---|
| `npm --prefix app run dev:app` | التطبيق مع إعادة التحميل الفورية |
| `npm --prefix app run dev` | الواجهة وحدها في متصفح، على `http://localhost:5287/?demo` |
| `cargo run -p caruspex-cli -- read --demo` | أداة سطر الأوامر مع السيارة التجريبية |
| `python tools/mock_elm327.py --can` | محوّل محاكى على `127.0.0.1:35000` |

استخدم للاختبارات كراجاً خاصاً بها ليبقى كراجك نظيفاً: اضبط `CARUSPEX_GARAGE` على ملف أو `CARUSPEX_PROFILE_DIR` على مجلد.

## الاختبارات

لا يحتاج أي اختبار إلى سيارة أو محوّل.

```bash
cargo test --workspace
npm --prefix app test
```

كل ما يجب أن يجتازه طلب الدمج يعمل بأمر واحد، دون اتصال:

```bash
bash tools/check_all.sh
```

يتابع بعد أي فشل ويسرد كل الإخفاقات في النهاية. تشغّل منظومة CI الشيء نفسه على Windows وLinux وmacOS وتبني الحزم.

## طلب الدمج الخاص بك

1. إصلاح واحد أو ميزة واحدة، على `main`.
2. اذكر ما الذي تغيّر ولماذا وكيف اختبرته: السيارة التجريبية أو تسجيل أو سيارة حقيقية.
3. اتبع [أسلوب الشيفرة وقواعد السلامة](Code-style-and-safety-rules.md).
4. تُنشر مساهمتك برخصة MIT.
