# Caruspex

<!-- languages -->
[English](README.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português](README.pt.md) · [Italiano](README.it.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [Türkçe](README.tr.md) · **العربية** · [中文](README.zh.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [हिन्दी](README.hi.md) · [Bahasa Indonesia](README.id.md)
<!-- /languages -->

<div dir="rtl">

[![Build](https://github.com/SenseiIssei/Caruspex/actions/workflows/build.yml/badge.svg)](https://github.com/SenseiIssei/Caruspex/actions/workflows/build.yml)
![Rust](https://img.shields.io/badge/Rust-2024-orange)
![Tauri 2](https://img.shields.io/badge/Tauri-2-24c8db)
![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux%20%7C%20macOS%20%7C%20Android-lightgrey)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)

تشخيص مفتوح المصدر للسيارات على Windows وLinux وmacOS وAndroid، مكتوب بلغة Rust وبواجهة Tauri 2.
كابل واحد أو محوّل واحد، وتطبيق واحد: قراءة رموز الأعطال ومسحها، ومتابعة قيم الحساسات المباشرة،
وفحص جاهزية السيارة لفحص الانبعاثات، والتخاطب مع وحدات التحكم في سيارات VW/Audi على مستوى البايت عبر كابل K-Line.

![نظرة عامة مع المؤشرات المباشرة](docs/screenshot-overview.png)

<!-- start -->
## ابدأ في ثلاث خطوات

**1. محوّل لمقبس التشخيص**

| سيارتك | ما يناسبها |
|---|---|
| كل سيارة تقريبًا: بنزين منذ 2001، ديزل منذ 2004، وفي الولايات المتحدة منذ 1996 | [محوّل ELM327](https://senseiissei.github.io/Caruspex/ar/elm327-bluetooth.html) عبر USB أو Bluetooth أو Wi-Fi، أو [OBDLink](https://senseiissei.github.io/Caruspex/ar/obdlink-stn.html) |
| VW وAudi وSeat وSkoda من نحو 1990 إلى 2004 | [كابل KKL](https://senseiissei.github.io/Caruspex/ar/kkl.html) (VAG 409.1)، والأفضل بشريحة FTDI: يصل إلى كل وحدات التحكم |
| BMW وMini بدءًا من الفئة F | محوّل ELM327 أو [كابل ENET](https://senseiissei.github.io/Caruspex/ar/enet.html) |

لا تملك محوّلًا بعد؟ تعرض السيارة التجريبية المدمجة كل شيء من دونه. بقية الكابلات في صفحة [المحوّلات والواجهات](https://senseiissei.github.io/Caruspex/ar/interfaces.html).

**2. التنزيل، مجانًا وبلا حساب**

[Windows](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) · [macOS (Apple Silicon)](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) · [Linux AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) · [Debian, Ubuntu](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) · [Android](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) · [iPhone, iPad (TestFlight)](https://testflight.apple.com/join/R3R5avF2) · [كل الملفات](https://github.com/SenseiIssei/Caruspex/releases/latest)

الحزم غير موقّعة بعد، لذلك يسأل النظام مرة واحدة. Windows: "مزيد من المعلومات" ثم "التشغيل على أي حال". macOS: بعد المحاولة الأولى، إعدادات النظام، الخصوصية والأمن، "فتح على أي حال". Android: افتح الملف واسمح للمتصفح مرة واحدة بتثبيت التطبيقات غير المعروفة. يسأل أندرويد لأن التطبيق لا يأتي من متجر Play.

**3. وصّل المحوّل، شغّل الإشعال، "البحث عن المحوّلات"**

يعرض Caruspex ما وجده، ونقرة واحدة تصل. إنه يقرأ فقط؛ ولا يمسح الأعطال أو يحرّك قطعة إلا بعد أن يسألك. تطبيق iPhone قيد الاختبار عبر [TestFlight](https://testflight.apple.com/join/R3R5avF2)، وليس في App Store بعد. جُرِّب حتى الآن على عدد قليل من السيارات الحقيقية، لذلك يفيد [تقرير الاختبار](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) الجميع.
<!-- /start -->

<!-- docs -->
**التوثيق:** [التثبيت، الخطوات الأولى، كل محوّل وكل واجهة، الخصوصية، الأسئلة الشائعة](https://senseiissei.github.io/Caruspex/ar/index.html)، بجميع اللغات الـ18.

**الويكي:** [كل صفحات التطبيق وكل المحولات وسطر الأوامر وكيفية بناء Caruspex](https://github.com/SenseiIssei/Caruspex/wiki/Home-ar).

**بدون تثبيت:** يقرأ [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html?lang=ar) أكواد الأعطال ويمسحها في Chrome أو Edge (نموذج أولي)، وتشرح [قاعدة بيانات أكواد الأعطال](https://senseiissei.github.io/Caruspex/ar/dtc/index.html) أكثر من 3400 كود عام، كل كود في صفحة خاصة به.
<!-- /docs -->

<!-- contrib -->
**المساهمة:** نرحّب بالشيفرة والترجمات وتقارير الاختبار، راجع [CONTRIBUTING.md](CONTRIBUTING.md) (بالإنجليزية). للأسئلة والأفكار وتجاربك مع سيارتك هناك [Discussions](https://github.com/SenseiIssei/Caruspex/discussions).
<!-- /contrib -->

<!-- ask -->
**سؤال أو مشكلة؟** اكتب رسالة إلى [dev@senseiissei.dev](mailto:dev@senseiissei.dev) أو اكتب على [GitHub](https://github.com/SenseiIssei/Caruspex/issues/new/choose)، كلاهما مناسب. على GitHub يستطيع الجميع القراءة. لا ترسل رقم الهيكل ولا بيانات خاصة أخرى إذا كنت لا تريد مشاركتها.
<!-- /ask -->

جاء الاسم من *الهاروسبيكس*، العرّاف الروماني الذي كان يقرأ الفأل من أحشاء الحيوانات. أما Caruspex فيقرأ أحشاء السيارة.

يتحدث التطبيق 20 لغة، في الواجهة وفي نصوص رموز الأعطال كلها: الإنجليزية والألمانية والإسبانية
والفرنسية والبرتغالية والإيطالية والهولندية والبولندية والتشيكية والروسية والأوكرانية والتركية والعربية والعبرية (من اليمين إلى اليسار) والصينية (المبسطة والتقليدية)
واليابانية والكورية والهندية والإندونيسية. يتبع التطبيق لغة النظام، ويمكن تغييرها من الإعدادات،
أو فرضها لتشغيلة واحدة بكتابة `--language fr` وما شابهها. تجد طريقة إعداد الترجمات ومراجعتها في
[translations/TRANSLATING.md](translations/TRANSLATING.md).

## المزايا

### يعرف السيارة
- بعد الاتصال يقرأ Caruspex رقم VIN ويخبرك أي سيارة هي: الماركة والطراز والجيل وسنة الطراز.
- كتالوج يضم أكثر من 8800 جيل من الطرازات لـ 583 ماركة، من 1980 حتى اليوم، بما فيها ماركات لم تعد موجودة.
- لكل جيل: أي موصّل تشخيص، وأين يقع، وأي بروتوكول، وهل يعمل OBD-II أو كابل KKL أم أدوات الشركة المصنّعة وحدها.
- فاحص VIN لأي رقم VIN: المصنّع والبلد وسنة الطراز ورقم التحقق ورمز الطراز.
- كراج يتعرّف على كل سيارة من رقم VIN ويحتفظ بسجل فحوصاتها وقراءات عدّاد المسافة.

![المركبات](docs/screenshot-vehicles.png)

### فحص الصحة بضغطة واحدة
- يقرأ ذاكرة الأعطال ومراقبات الجاهزية واختبارات المكوّنات، ثم يراقب الخليط ودرجات الحرارة وحساسات الأكسجين وجهد الشحن لمدة نصف دقيقة.
- درجة من 0 إلى 100 يُشرح فيها كل نقطة مفقودة بكلمات بسيطة مع الخطوة التالية.
- هل السيارة جاهزة لفحص الانبعاثات؟ أي مراقب ما زال مفتوحاً وكيف تقود لإكماله.
- تقرير فحص بصيغة PDF، للطباعة أو للورشة.

![فحص الصحة](docs/screenshot-health.png)

### ذاكرة الأعطال
- الرموز المخزّنة والمعلّقة والدائمة؛ ومع وجود عدة وحدات تحكم يظهر عند كل رمز من أبلغ عنه (المحرك، ناقل الحركة).
- نحو 9400 رمز قياسي (P وC وB وU) إضافة إلى رموز الشركات المصنّعة لـ VAG وFord وGM وToyota وHonda وNissan وHyundai/Kia وSubaru وغيرها. يُقرأ رمز P1 بالمعنى الذي تقصده الماركة المكتشفة.
- إشارة مرور لكل رمز والسؤال الذي يطرحه الجميع أولاً: هل يمكنني مواصلة القيادة؟
- الأسباب المعتادة، وما يمكنك فحصه بنفسك، وفئة تقريبية للتكلفة.
- السيارة بعرض شفاف تبيّن مكان القطعة المعنية.
- المسح مع تحذير واضح وإعادة قراءة تلقائية؛ وتصدير إلى CSV.
- بعد الإصلاح يسأل عمّا كان السبب في النهاية. تبقى الإجابة مع السيارة، ويمكنك مشاركتها.

![ذاكرة الأعطال](docs/screenshot-faults.png)

### ماذا عليّ أن أفعل الآن؟
- صفحة واحدة ترتّب كل ما وجده Caruspex في ثلاث خطوات: توقف الآن، إلى الورشة قريباً، يمكنه الانتظار.
- لكل نقطة جملة بسيطة تشرح السبب، ونطاق تقريبي للتكلفة، وملاحظة تعرضها في الورشة (الرمز، وحدة التحكم، المنطقة، الأسباب المعتادة).
- لا يستطيع OBD أن يرى هل يومض مصباح المحرك أو يضيء مصباح تحذير أحمر: لذلك يسأل مربعا اختيار عن ذلك، وإذا كان المصباح يومض مع فشل اشتعال تنتقل النقطة إلى «توقف الآن».

![ماذا عليّ أن أفعل الآن](docs/screenshot-todo.png)

### فحص سيارة مستعملة
- لمعاينة السيارة قبل الشراء: هل رقم الهيكل (VIN) في السيارة يطابق الأوراق والكتالوج، وهل تتفق المسافة المقطوعة بين وحدات التحكم، وهل مُسحت الأعطال قبل وقت قصير (المسافة والمدة منذ المسح)؟
- مراقبات الجاهزية، والأعطال المخزّنة، وفحص الحالة، وفي السيارات الكهربائية حالة البطارية.
- إشارة مرور ملوّنة، وأسئلة تطرحها على البائع، وملف PDF للشراء.

![فحص سيارة مستعملة](docs/screenshot-used-car.png)

### عرض الأشعة السينية ثلاثي الأبعاد
- السيارة المتصلة كنموذج زجاجي يمكنك تدويره: المحرك أو المحركات، وعلبة التروس، والخزان أو بطارية الجهد العالي، والعادم، والرادياتير، وبطارية 12 فولت، ومقبس OBD، موزّعة وفق شكل الهيكل ونظام الدفع للسيارة المكتشفة.
- كل وحدة تحكم وجدها الفحص تقع حيث توجد عادة، وتربطها خطوط بياناتها (CAN لنقل الحركة والراحة)؛ وبينما يقرأ Caruspex تنتقل حزم صغيرة إلى الوحدة التي يسألها.
- الأعطال تضيء منطقتها وتصبغ وحدة التحكم المسؤولة بالأحمر، والقيم المباشرة تظهر على الجزء الذي تخصه، وزر «فحص السيارة» يوجّه الكاميرا إلى كل نتيجة. ويمكن إيقاف الطبقات واحدة تلو الأخرى.
- أبعاد نموذجية لشكل الهيكل والحقبة، وليست نسخة طبق الأصل من الطراز نفسه: فبيانات التصميم ومخططات الأسلاك لدى الشركات المصنّعة غير متاحة بحرية.

![عرض الأشعة السينية](docs/screenshot-xray.png)

![سيارات ودراجات نارية من الكتالوج في عرض الأشعة السينية](docs/xray-cars.png)

### القيم المباشرة
- كل قيمة من الوضع 01 في SAE J1979 حتى PID C4: 145 معرّف PID وأكثر من 300 قراءة، مجمّعة وقابلة للبحث.
- عدّاد المسافة، والترس، ودرجة حرارة الزيت، ومعدل استهلاك الوقود، وعزم الدوران، والشحن التوربيني، ودرجات حرارة العادم، ومرشح الجسيمات، وAdBlue، وNOx، وبطارية الهجين، بقدر ما تبلّغ عنه السيارة.
- مخطط متحرك وتسجيل إلى CSV.

![القيم المباشرة](docs/screenshot-live.png)

### القياس
- حاسوب الرحلة: الاستهلاك الحالي والمتوسط، والتكلفة، وCO2، والمسافة، ودرجة لطيفة لأسلوب القيادة، حتى للسيارات التي لا تملك حاسوب رحلة خاصاً بها.
- الأداء: من 0 إلى 100 كم/س، ومن 80 إلى 120، وربع الميل، ومسافة الكبح من إشارة السرعة (على طرق مغلقة فقط).
- البطارية والمولّد: الجهد في السكون، وهبوط الجهد أثناء التدوير، وجهد الشحن بحمل ودون حمل، بإرشاد في أربع خطوات.

### الفحص
- مراقبات الجاهزية بكلمات بسيطة، والإطار المجمّد، وVIN.
- مراقبة المكوّنات في الوضع 06 مع القيمة والحدود، وعدّادات الإخفاق في الاشتعال لكل أسطوانة.
- أسماء وحدات التحكم ومعرّفات المعايرة والمجاميع الاختبارية من الوضع 09، لكل وحدة تحكم.
- طرفية ELM327 الخام.

### اختبار المحوّل
- ELM327 أصلي أم مقلّد؟ يسأل عن أوامر كل إصدار ويقيس زمن الاستجابة ويقول بصراحة ما يترتب على ذلك.
- يتعرّف على OBDLink ومحوّلات STN الأخرى.
- لا يكتب أي شيء في المحوّل أبداً.

![اختبار المحوّل](docs/screenshot-adapter.png)

### كل كابل، وكل طريق إلى السيارة
يكتشف Caruspex بنفسه ما هو موصول وبأي لغة تتحدث السيارة.

| الواجهة | أمثلة | الطريقة |
|---|---|---|
| ELM327 عبر USB وBluetooth وBluetooth LE وWi-Fi | ELM327 الرخيصة، Vgate، vLinker، Veepeak | منفذ تسلسلي، BLE مقترن أو مباشر، TCP |
| شرائح STN | OBDLink SX وEX وMX+ وCX | مثل ELM327، بتوقيت أسرع |
| SAE J2534 PassThru | Tactrix OpenPort 2.0، Mongoose، VCX Nano، Scanmatik، Godiag، VAS 5054A بوضع J2534 | برنامج تشغيل 64 بت من الشركة المصنّعة، وCAN مع ISO-TP يتولاهما Caruspex |
| SLCAN / Lawicel | CANable، USBtin، CANUSB | منفذ تسلسلي، يُعثر عليه بالبحث التلقائي عن المنافذ |
| candleLight (Windows، macOS) | CANable، CANtact | مباشرةً عبر USB، من دون برنامج تشغيل |
| GVRET | Macchina M2 وA0، ESP32RET | منفذ تسلسلي أو واي فاي، والأخير على الهاتف أيضًا |
| SocketCAN (Linux) | PEAK PCAN-USB، Kvaser، CANable مع candleLight، لوحات CAN لـ Raspberry Pi | can0 وأخواتها |
| كابل KKL (VAG 409.1) | كابلات FTDI أو CP2102 | K-Line وKWP1281 وKWP2000 |
| كابل ENET | BMW وMini من السلسلة F فصاعداً | HSFZ عبر Ethernet |
| كابل DoIP | سيارات كثيرة من نحو 2016 | ISO 13400 عبر Ethernet |

وتعمل على كل واحدة منها الوظائف نفسها: OBD-II وOBD فوق UDS، وكل وحدات التحكم عبر UDS، وعنونة BMW،
والاستماع إلى القيم المبثوثة (Tesla)، والتسجيل والإعادة.

لم يُجرَّب candleLight وGVRET وCAN عبر واي فاي حتى الآن إلا مع أجهزة محاكاة، لا مع أجهزة حقيقية.

![الاتصال](docs/screenshot-connect.png)

### كل وحدات التحكم عبر CAN (UDS)
- مع ELM327 عادي يسأل Caruspex كل وحدة تحكم على حدة: المحرك، ناقل الحركة، ABS، الوسائد الهوائية، لوحة العدادات، المناخ وغيرها، في معظم السيارات من نحو 2008.
- ذاكرة الأعطال لكل وحدة مع نوع العطل (قصر دائرة، دائرة مفتوحة، قيمة غير معقولة ...)، ورقم القطعة، وإصدار البرمجيات والعتاد.
- قوائم عناوين لـ VAG وBMW وMini وFord وMazda وGM وToyota وNissan وHyundai/Kia وRenault وPSA؛ ولكل ما عداها مسح للعناوين المعتادة.
- BMW وMini من السلسلة F فصاعداً بعنونة BMW الموسّعة الخاصة بها عبر 6F1، إضافة إلى مسح لكل عناوين التشخيص الـ 160؛ ورموز الأعطال بتنسيق BMW كما يعرضها ISTA (مثل 480A10).
- المسح لكل وحدة، مع تحذير.

![كل وحدات التحكم](docs/screenshot-ecus.png)

### VW وAudi عبر كابل KKL (KWP1281 وKWP2000)
- تكيّف جسم الخانق: الإعداد الأساسي الحقيقي في كتلة القياس 060 أو 098 (عبر KWP1281 فقط؛ وهو مقفل حاليًا عبر KWP2000 وTP 2.0 لأنه لا توجد طريقة آمنة موثّقة).
- فحص كل وحدات التحكم، بما فيها ABS والوسائد الهوائية ولوحة العدادات والراحة، مع تقرير قابل للطباعة.
- قنوات التكيّف واختبارات المخارج، للقراءة فقط عن قصد.

### قيم الشركات المصنّعة والقيم المخصصة
- بطاريات السيارات الكهربائية: الصحة والشحن وجهود الخلايا مع التباين ودرجات الحرارة، لسيارات Hyundai Kona وIoniq وKia e-Niro وRenault Zoe وNissan Leaf وTesla Model 3 وY (بالاستماع إلى ناقل CAN)؛ ولكل قيمة مصدر موثّق.
- قيم الشركة المصنّعة لنحو 640 مركبة أخرى من مشروع [OBDb](https://github.com/OBDb) (البطارية، ضغط الإطارات، الزيت، عداد المسافة وغيرها)، تُعرض تلقائياً للسيارة المكتشفة؛ وكل معادلة مفحوصة بمفكّك الترميز الخاص بـ OBDb.
- حمّل قيمك المخصصة بصيغة Torque CSV الشائعة، مع مقيّم كامل لمعادلات Torque.

![البطارية والشحن](docs/screenshot-battery.png)

### التسجيل والإعادة
- سجّل جلسة مع السيارة في ملف وأعد تشغيلها لاحقاً دون السيارة، وهذا مفيد في تتبّع الأعطال.

### دون سيارة أو محوّل
- سيارة تجريبية مدمجة: تسير وتسخن ولديها بعض الأعطال المخزّنة وتتخاطب كأنها ELM327 حقيقي عبر CAN.
- معجم غير متصل بكل الرموز، قابل للتصفية حسب الماركة.

### الشكل والإحساس
- واجهة جديدة على طراز Odysync: هادئة وداكنة وبانتقالات سلسة.
- اتصال خطوة بخطوة مع بحث تلقائي في كل المنافذ، وعند الفشل قائمة تحقق قصيرة لنوع الاتصال هذا (برنامج التشغيل، الاقتران، الإشعال، معدل البت، المحولات المقلّدة) مع ما اكتشفه Caruspex بالفعل.
- وضع «مبتدئ» ووضع «محترف»: يرى المبتدئ الصفحات اليومية، وتظهر أدوات الورشة (KKL، والتكييف، والأوامر الخام، والعناوين) في وضع «محترف».
- 20 لغة؛ وتسري الإعدادات فوراً.
- يخبرك عند صدور إصدار جديد: عند البدء يسأل GitHub عن أحدث إصدار ولا شيء غير ذلك (لا بيانات
  عنك أو عن السيارة)؛ ويمكن إيقافه من الإعدادات.

## المركبات المدعومة

أي مركبة بنظام OBD-II أو EOBD: في أوروبا سيارات البنزين من 2001 والديزل من 2004، وفي الولايات المتحدة من 1996. سيارات VW وAudi وSeat وSkoda الأقدم من نحو 1990 تعمل عبر كابل KKL. تخبرك صفحة المركبات أي طريق يناسب سيارة بعينها.

| الحقبة | الناقل | أمثلة |
|---|---|---|
| حتى نحو 1995 | خاص بالشركة المصنّعة | VAG مع KKL عبر مقابس 2x2، وإلا فأدوات الورش وحدها |
| من 1996 إلى نحو 2003 | K-Line (ISO 9141-2، KWP2000) | Audi A2، VW Golf IV، Toyota، Renault |
| من نحو 2004 | CAN (ISO 15765-4) | Audi A4 B7، VW Golf V، السيارات اليابانية الحديثة |
| الولايات المتحدة حتى نحو 2005 | SAE J1850 PWM وVPW | Ford، Chevrolet |
| أحدث السيارات | OBD فوق UDS (SAE J1979-2) | مطلوب في الولايات المتحدة من طراز 2027، وموجود أصلاً في بعض السيارات الأحدث؛ يُكتشف ويُترجم تلقائياً |
| BMW وMini من السلسلة F فصاعداً | ENET (HSFZ عبر Ethernet) أو D-CAN بعنونة 6F1 | كل وحدة تحكم |
| سيارات كثيرة من نحو 2016 | DoIP (ISO 13400) مع كابل DoIP | OBD عبر Ethernet، يُكتشف تلقائياً |
| Tesla Model 3 وY | بلا OBD: إطارات CAN مبثوثة | البطارية والخلايا ودرجات الحرارة والسرعة وعدّاد المسافة بالاستماع (كابل تحويل في الجزء الخلفي من الكونسول الأوسط، وليس على موصّل التشخيص) |

السيارات الكهربائية الخالصة غير ملزمة بتقديم بيانات انبعاثات OBD-II. وبعضها يجيب جزئياً رغم ذلك؛ أما السيارات التي لا تجيب لكن فيها حركة على الناقل، فيتصل Caruspex بها للاستماع ويقرأ ما تعرفه الحزم المدمجة (Tesla Model 3 وY حتى الآن).

## المحوّلات المدعومة

- أي محوّل متوافق مع **ELM327**: USB، وBluetooth الكلاسيكي (مباشرة عبر RFCOMM في Windows وLinux بعد الاقتران، أو عبر منفذ COM الخاص به)، و**Bluetooth LE**
  (Vgate iCar Pro BLE وvLinker وOBDLink CX وVeepeak BLE ومحوّلات أخرى بخدمات GATT المعتادة؛ تُكتشف بالمسح،
  دون اقتران) أو Wi-Fi عبر TCP
- **كابل ENET** (من OBD إلى RJ45) لسيارات BMW وMini من السلسلة F فصاعداً: يجد Caruspex السيارة على الشبكة
  (HSFZ، المنفذان 6811 و6801) ويقرأ كل وحدة تحكم عبر Ethernet، دون شريحة محوّل بينهما. يحتاج الحاسوب
  إلى عنوان تلقائي (169.254.x.x)، وتمنحه أنظمة Windows وmacOS وLinux من تلقاء نفسها حين لا يردّ DHCP.
  وهنا أيضاً يقرأ Caruspex فقط؛ أما الترميز والفلاشة فتبقى لـ E-Sys أو ISTA أو أدوات الضبط.
- أي **كابل KKL (VAG 409.1)**. كابلات FTDI أو CP2102 أوثق بكثير على K-Line من
  أرخص النسخ المقلّدة؛ ومع KWP1281 يوصى بشريحة FTDI FT232RL الأصلية.
  وكذلك على هاتف Android بمحوّل OTG، للقراءة فقط (جديد في 0.36 ولم يُجرَّب على سيارة بعد).
- **محوّل OpenDIAG** المفتوح المصدر (ESP32-S3): ELM327 عبر USB وBluetooth LE، وبرنامج تشغيل J2534 الخاص به. البرنامج الثابت في [opendiag-firmware](https://github.com/maximus64/opendiag-firmware)، واللوحة في [opendiag-hardware](https://github.com/maximus64/opendiag-hardware). لم يُختبر بعد على سيارة.

الواجهات الاحتكارية مثل Delphi DS150E وAutocom وVAS 5054A غير مدعومة، فهي لا تتحدث ELM327.

| الوظيفة | ELM327 | KKL 409.1 |
|---|---|---|
| قراءة أعطال المحرك ومسحها | نعم | نعم |
| القيم المباشرة والإطار المجمّد والجاهزية | نعم | نعم |
| ABS والوسائد الهوائية ولوحة العدادات والراحة | عبر CAN، منذ نحو 2008 | نعم |
| كتل القياس الخاصة بالشركة المصنّعة | **لا** | نعم |
| **تكيّف جسم الخانق** | **لا** | نعم |

هذا حدّ في العتاد لا في البرمجيات: KWP1281 بروتوكول كتل يؤكد فيه الطرف الآخر كل بايت.
أما برمجيات ELM327 الثابتة فلا تتعامل إلا مع أزواج الطلب/الاستجابة الكاملة.
ويمرّر كابل KKL خط K-Line خاماً، فيستطيع Caruspex التحدث بالبروتوكول بنفسه.

### بروتوكولان لـ VAG، يُكتشفان تلقائياً

| البروتوكول | شائع في | الإعدادات الأساسية |
|---|---|---|
| KWP1281 (بروتوكول كتل) | محركات 1.4 MPI | أمر مخصص (الكتلة 0x28) |
| KWP2000 (ISO 14230) | 1.6 FSI مع Bosch MED | مقفل حاليًا، لا توجد طريقة آمنة موثّقة |

قنوات التكيّف واختبارات المخارج منفّذة حالياً على مسار KWP1281؛ وعلى KWP2000
يقول التطبيق ذلك صراحة بدل أن يفشل بصمت.

تستخدم سيارات VW وAudi وSeat وSkoda من نحو 2004 إلى 2012 بروتوكول VW TP 2.0 عبر CAN. يصل التطبيق فيها إلى جميع وحدات التحكم عبر واجهة CAN الخام (J2534، SLCAN، SocketCAN، PCAN، Kvaser). ويستطيع برنامج سطر الأوامر (`caruspex_cli tp20`) ذلك أيضًا عبر محوّل ELM327 أو STN، للقراءة فقط. جرى اختبار ذلك حتى الآن مع وحدات تحكم مُحاكاة، وليس على سيارة.

## أبرز المزايا

- **حزمتا تشخيص كاملتان**: OBD-II/EOBD القياسي عبر أي محوّل ELM327، وتشخيص الشركة المصنّعة
  لسيارات VW/Audi (KWP1281 وKWP2000) عبر كابل KKL خام لخط K-Line.
- **بروتوكولات مكتوبة من الصفر**: يؤكد KWP1281 كل بايت بمتمّمه إلى الواحد،
  وهو ما لا تستطيعه برمجيات ELM327 الثابتة. يتحكم Caruspex بخط K-Line بنفسه، بما في ذلك عنوان الإيقاظ بسرعة 5 باود
  الذي يُرسل يدوياً بتبديل إشارة break في المنفذ التسلسلي مع توقيت قائم على المواعيد النهائية، فلا
  يتراكم اضطراب جدولة نظام التشغيل عبر البتات العشرة.
- **كشف تلقائي للبروتوكول**: بعد الإيقاظ يبيّن بايتا المفتاح في وحدة التحكم
  هل تتحدث KWP1281 أم KWP2000 (ISO 14230)، ويتحوّل Caruspex تبعاً لذلك.
- **مساحة عمل Rust معيارية**: وحدة (crate) لكل مجال (وصلات المحوّلات، البروتوكولات، الشبكة وCAN، السيارات، البيانات،
  التسجيلات، التحليل، السيارة التجريبية، أداة سطر الأوامر)، والتطبيق Tauri فوقها. لا تعرف النواة شيئاً
  عن الواجهة، فيعمل التطبيق وأداة سطر الأوامر على الشيفرة نفسها تماماً.
- **مُختبَر دون سيارة**: وحدات تحكم محاكاة (`crates/caruspex-protocols/tests/common/`) تعيد إنتاج
  المصافحة بايتاً ببايت، وبوابات مزيفة تقوم مقام ENET وDoIP، وبرنامج تشغيل J2534 مزيف يغطي مسار PassThru،
  ومحاكي ELM327 بلغة Python يتيح تشغيل التطبيق من البداية إلى النهاية.
- **مجموعة ترجمات واحدة**: تتشارك النواة والواجهة ملفات الترجمة نفسها
  في `translations/<code>/`، بـ 20 لغة. تبحث النواة عن نصوصها بالنص الإنجليزي، وتبني الواجهة
  فهارسها من الملفات نفسها.
- **يتعرّف على كل سيارة**: فاكّ ترميز VIN بـ 1280 رمز مصنّع وكتالوج يضم أكثر من 8800
  جيل من الطرازات منذ 1980 يبيّنان أي سيارة متصلة وما الذي يعمل معها.
- **سيارة تجريبية مدمجة**: ELM327 داخل العملية مع محرك وناقل حركة على CAN، فيمكن تجربة كل شيء
  دون أي عتاد.
- **بيانات مولَّدة لا مكتوبة باليد**: نحو 16000 رمز عطل، كثير منها محسوب من عائلات رموز منتظمة
  (لكل أسطوانة، لكل صف، لكل حسّاس أكسجين) بواسطة `tools/gen_dtc.py`.

## التقنيات

| المجال | التقنية |
|---|---|
| اللغة | Rust (edition 2024) |
| الواجهة | Tauri 2 مع React 19 وTypeScript، ببناء Vite |
| المكتبات | `serialport` (المنافذ التسلسلية)، `btleplug` (Bluetooth LE)، `libloading` (برامج تشغيل J2534) |
| التوطين | مجموعة واحدة من ملفات JSON في `translations/` للنواة والواجهة، 20 لغة |
| البناء | مساحة عمل Cargo، وnpm للواجهة |
| الاختبارات | `cargo test` على وحدات تحكم محاكاة وبوابات مزيفة وبرنامج تشغيل J2534 مزيف |
| الأدوات | Python 3 (مولّدات الشيفرة والجداول، فحوص الترجمة، محاكي ELM327) |
| المنصات | Windows 10 و11، وLinux، وmacOS، وAndroid |

<!-- tested -->
## جُرِّب مع

ما جُرِّب فعلًا مع Caruspex حتى الآن، مذكور بصدق. كل ما عدا ذلك مبني وفق المعايير ومختبر على وحدات تحكم محاكاة وبوابات وهمية وبرامج تشغيل وهمية، لكن ليس بعد على سيارة حقيقية.

| السيارة | الواجهة | يعمل | ما زال مفتوحًا | الإصدار والتقرير |
| --- | --- | --- | --- | --- |
| Acura TL II, 2000, V6 | ELM327 v1.5, Bluetooth | القيم المباشرة والجاهزية والأعطال عبر OBD (السيارة لا ترسل رقم الهيكل) | تغيّر في 0.34.1، ولم يُؤكَّد بعد على السيارة | 0.34.0، [#414](https://github.com/SenseiIssei/Caruspex/issues/414) |
| Audi A4 B7, 2007, 2.0 TDI | OBDLink EX, USB | • رقم الهيكل والجاهزية والأعطال عبر OBD<br>• أعطال مقروءة: المحرك، ABS، الوسائد الهوائية، مكيّف الهواء، لوحة العدادات، مانع التشغيل، نظام الراحة | جُرّب بنسخة بناها صاحب التقرير بنفسه، ولم يُجرَّب بعد بإصدار منشور | 0.40.0، [#615](https://github.com/SenseiIssei/Caruspex/issues/615) |
| Audi A4 B8, 2010, 2.0 TDI (CAHB) | OBD-Diag AGV4000B v1.3 | رقم الهيكل والجاهزية والأعطال عبر OBD | وحدات التحكم كل على حدة | 0.29.0، [#137](https://github.com/SenseiIssei/Caruspex/issues/137) |
| Audi A6 C5 Avant, 2001, 1.8T (AWT) | كابل KKL، VAG 409.1, FTDI FT232R | • أعطال مقروءة: المحرك، ABS، الوسائد الهوائية، لوحة العدادات<br>• يستجيب: مانع التشغيل<br>• مجموعات القياس | • لم يُعثر عليه: مكيّف الهواء<br>• تغيّر في 0.30.0، ولم يُؤكَّد بعد على السيارة | 0.29.0، [#69](https://github.com/SenseiIssei/Caruspex/issues/69) |
| Audi TT 8N, 1.8T (BAM) | كابل KKL، FTDI FT232R | • أعطال مقروءة: المحرك، ABS، الوسائد الهوائية، لوحة العدادات<br>• يستجيب: مانع التشغيل<br>• مجموعات القياس | • يستجيب أحيانًا فقط: ABS<br>• لم يُعثر عليه: مكيّف الهواء<br>• تغيّر في 0.30.0، ولم يُؤكَّد بعد على السيارة | 0.29.0 ([a2aaf94d](https://github.com/SenseiIssei/Caruspex/commit/a2aaf94d))، [#72](https://github.com/SenseiIssei/Caruspex/issues/72)، [#110](https://github.com/SenseiIssei/Caruspex/issues/110)، [#133](https://github.com/SenseiIssei/Caruspex/issues/133)، مع سجل |
| BMW i4 G26 | كابل شبكة ENET | • وحدات تحكم مع أعطالها: 28<br>• بطارية الجهد العالي وعدّاد المسافة | قيم OBD عبر هذا الكابل | 0.28.0 ([84e3c5b5](https://github.com/SenseiIssei/Caruspex/commit/84e3c5b5))، [#117](https://github.com/SenseiIssei/Caruspex/issues/117)، [#119](https://github.com/SenseiIssei/Caruspex/issues/119)، مع سجل |
| Fiat Doblo, 2013, 1.6 Multijet | Vgate iCar Pro 2S, Bluetooth | القيم المباشرة والجاهزية والأعطال عبر OBD (السيارة لا ترسل رقم الهيكل) | وحدات التحكم كل على حدة | 0.34.0، [#427](https://github.com/SenseiIssei/Caruspex/issues/427) |
| Ford E-350, 1999, V10 | ELM327 v1.5, Bluetooth | القيم المباشرة والجاهزية والأعطال عبر OBD (السيارة لا ترسل رقم الهيكل) |  | 0.34.0، [#366](https://github.com/SenseiIssei/Caruspex/issues/366) |
| VW Golf IV, 2001, 1.6 (AZD) | كابل KKL، VAG 409.1, CH340 | • أعطال مقروءة: المحرك، ABS، الوسائد الهوائية، مكيّف الهواء، لوحة العدادات، نظام الراحة<br>• أعطال تم مسحها: المحرك، ABS، الوسائد الهوائية، مكيّف الهواء، نظام الراحة | • يستجيب أحيانًا فقط: الوسائد الهوائية، مكيّف الهواء<br>• جُرّب بنسخة بناها صاحب التقرير بنفسه، ولم يُجرَّب بعد بإصدار منشور | 0.39.0، [#605](https://github.com/SenseiIssei/Caruspex/issues/605) |
| لا توجد، اختبار المحوّل بلا سيارة | OBDLink بشريحة STN2232 | تم التعرف على الشريحة والبرنامج الثابت والأوامر |  |  |
|  | كل المحوّلات والواجهات الأخرى |  | لم تُختبر بعد على سيارة حقيقية |  |

هل جرّبت Caruspex على سيارتك؟ أرسل من فضلك [تقرير اختبار](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml): كل تقرير يدخل هذه القائمة حسب العلامة والواجهة.
<!-- /tested -->

<!-- help -->
## كيف يمكنك المساعدة

Caruspex مشروع هواية أعمل عليه في وقت فراغي. هناك أشياء لا أستطيع القيام بها وحدي، وكل واحد منها يفيد جميع المستخدمين:

- **جرّبه على سيارتك.** باستثناء السيارة التجريبية، لم يُختبر كل شيء تقريبًا حتى الآن إلا على وحدات تحكم محاكاة. [تقرير اختبار](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) قصير يذكر السيارة والمحوّل وما نجح أو فشل هو أنفع مساعدة على الإطلاق. أحتاج بشكل خاص إلى:
  - سيارات بخط K-Line، مثل سيارات مجموعة VW حتى نحو 2005 أو BMW من الفئة E، مع كابل KKL أو OBDLink؛
  - سيارات الديزل من مجموعة VW: هل تسمح وحدة التحكم في المحرك بجلسة التشخيص الموسّعة لقيم السخام، في وضع الخمول وأثناء القيادة؛
  - السيارات الأحدث المزوّدة بـ DoIP (VW MEB وVolvo وMercedes مع MBUX): قائمة وحدات التحكم التي يعثر عليها الفحص؛
  - السيارات الكهربائية، وقبل كل شيء Tesla Model S وX وBYD وXpeng وNIO.
- **شارك تسجيلًا.** سجّل جلسة في التطبيق واستخدم **مشاركة التسجيل**: فهي تزيل البيانات الشخصية وتعرض لك ما سيبقى قبل أن يغادر أي شيء حاسوبك. تُظهر التسجيلات بدقة كيف تجيب السيارة، وتتيح لي دعمها دون أن تكون عندي.
- **دلّني على مصادر حرة.** رموز الأعطال الخاصة بالشركات المصنّعة (مثل BMW وOpel وRenault وPSA وVolvo)، والموضع الدقيق لمقبس OBD، والإشارات لمزيد من السيارات لا تدخل إلا من مصادر يجوز استخدامها بحرية (CC0 أو CC BY أو CC BY-SA أو MIT أو الملكية العامة). إن كنت تعرف مصدرًا منها، فافتح بلاغًا (issue) مع الرابط. ويفيد أيضًا أن تخبرني أين يقع المقبس في سيارتك.
- **حسّن ترجمة.** يتحدث Caruspex 20 لغة، ومعظمها لم يراجعه بعد أي متحدث أصلي. إن بدا لك شيء غريبًا في لغتك، فإن [translations/TRANSLATING.md](translations/TRANSLATING.md) يشرح كيف تصلحه.
- **الشيفرة.** طلبات السحب (pull requests) مرحّب بها، راجع [CONTRIBUTING.md](CONTRIBUTING.md).
- **ادعمني بفنجان قهوة.** Caruspex مجاني وسيبقى مجانيًا. إذا وفّر عليك زيارة إلى الورشة، يمكنك دعمه على [GitHub Sponsors](https://github.com/sponsors/SenseiIssei) أو [PayPal](https://paypal.me/DevMercySF) أو [Ko-fi](https://ko-fi.com/senseiissei).

[![Sponsors](https://senseiissei.github.io/Caruspex/sponsors.svg)](https://github.com/sponsors/SenseiIssei)
<!-- /help -->

## التنزيل

الحزم الجاهزة في [صفحة الإصدارات](https://github.com/SenseiIssei/Caruspex/releases):

| النظام | الملف | ملاحظات |
|---|---|---|
| Windows 10 و11، 64 بت | `Caruspex-<version>-windows-x64-setup.exe` | يُثبَّت دون صلاحيات المسؤول ويمكنه وضع `caruspex_cli` في مسار البحث. يحدّث إصدار 0.8 المثبّت في مكانه، ويثبّت WebView2 فقط إن لم يكن موجوداً |
| Windows 10 و11، 64 بت | `Caruspex-<version>-windows-x64.zip` | محمول، فكّ الضغط وشغّل. يحتاج WebView2 الموجود أصلاً في Windows 10 و11 |
| macOS 13 فما فوق، Apple Silicon | `Caruspex-<version>-macos.dmg` | اسحب التطبيق إلى Applications |
| Linux، x86_64 | `Caruspex-<version>-linux-x86_64.AppImage` | `chmod +x` ثم شغّله |
| Debian وUbuntu، 64 بت | `Caruspex-<version>-linux-amd64.deb` | ثبّته بالأمر `sudo apt install ./Caruspex-<version>-linux-amd64.deb` |
| أندرويد 7 وما بعده (ARM, 64-bit) | `Caruspex-<version>-android-arm64.apk` | افتح الملف واسمح للمتصفح مرة واحدة بتثبيت التطبيقات غير المعروفة. يسأل أندرويد لأن التطبيق لا يأتي من متجر Play. |
| أداة سطر الأوامر فقط | `caruspex_cli-<version>-windows-x64.zip` و`caruspex_cli-<version>-linux-x86_64.tar.gz` و`caruspex_cli-<version>-macos.tar.gz` | للنصوص البرمجية والخوادم، بلا واجهة |

الحزم غير موقّعة بعد، لذلك يسأل النظام مرة واحدة. Windows: "مزيد من المعلومات" ثم "التشغيل على أي حال". macOS: بعد المحاولة الأولى، إعدادات النظام، الخصوصية والأمن، "فتح على أي حال".

## البناء

المتطلبات: سلسلة أدوات Rust المستقرة (edition 2024، وRust 1.94 أو أحدث)، وNode 26 مع npm، وPython 3 من أجل
المولّدات وفحوص الترجمة. وفي Linux حزم النظام التي تحتاجها الواجهة ووصلات المحوّلات
(بأسماء Debian وUbuntu):

```bash
sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config
```

يحتاج Windows إلى أدوات C++ من Visual Studio (حزمة العمل "Desktop development with C++" في [Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)) وإلى WebView2 (وهو جزء من Windows 10 و11)، ويحتاج macOS إلى أدوات سطر الأوامر من Xcode (`xcode-select --install`).

ثبّت تبعيات الواجهة مرة واحدة، ثم ابنِ أداة سطر الأوامر والتطبيق:

```bash
npm --prefix app ci
```

```bash
cargo build --release -p caruspex-cli
```

```bash
npm --prefix app run tauri -- build
```

يشغّل `npm --prefix app run dev:app` التطبيق مع إعادة تحميل فورية أثناء عملك عليه. وتعمل
الواجهة وحدها، دون نافذة Tauri، في متصفح عادي مع السيارة التجريبية المدمجة:

```bash
npm --prefix app run dev
```

افتح `http://localhost:5287/?demo` للاتصال بالسيارة التجريبية فوراً. يختار `?lang=de` لغة، ويختار
`?theme=light` السمة الفاتحة، مثلاً `?demo&lang=de&theme=light`. وبدون غلاف Tauri لا يوجد وصول
إلى المحوّل، لذلك لا تعرف نسخة المتصفح غير السيارة التجريبية.

### أذونات المنفذ التسلسلي في Linux

للوصول إلى المحوّل دون `sudo`:

```bash
sudo usermod -aG dialout $USER
```

ثم سجّل الخروج وادخل من جديد.

## مخرجات البناء

| المخرج | الوصف |
|---|---|
| `target/release/caruspex` / `caruspex.exe` | التطبيق بواجهة Tauri (ويكتب `tauri build` أيضاً المثبّتات والحزم في `target/release/bundle/`) |
| `target/release/caruspex_cli` / `caruspex_cli.exe` | أداة سطر أوامر قابلة للبرمجة على النواة نفسها، انظر [أداة سطر الأوامر](#أداة-سطر-الأوامر) |

### الحزم والإصدارات

يبني `bash tools/package.sh` حزم النظام الحالي في `dist/`: المثبّت وملفّي zip في
Windows (يحتاج المثبّت إلى [Inno Setup 6](https://jrsoftware.org/isinfo.php))، وdmg وأرشيف أداة سطر الأوامر
في macOS، وAppImage و`.deb` وأرشيف أداة سطر الأوامر في Linux. ثم يثبّت `bash tools/smoke_test.sh` الحزم أو
يفتحها كما يفعل المستخدم، ويشغّل البرنامجين ويزيلها مجدداً. وينفّذ CI الأمرين عند كل تشغيل.

ينشأ الإصدار من وسم (tag). يجهّزه `bash tools/release.sh <version>` على فرع خاص به دون دفع أي شيء:
فيضبط الإصدار في `Cargo.toml` و`app/package.json`، وينشئ `changelog/<version>.md` (بالألمانية والإنجليزية)،
ويشغّل الفحوص والاختبارات والتحزيم واختبار الدخان، ويحدّث لقطات شاشة README (`tools/screenshots.sh de` و
`tools/screenshots.sh en`). بعد دمج طلب السحب، ضع الوسم `v<version>` وادفعه. يبني CI الأنظمة الثلاثة كلها
وينشر الإصدار مع الحزم وقائمة التغييرات.

يشغّل CI (`.github/workflows/build.yml`) أولاً على Linux التنسيق وفحص الجداول المولَّدة وفحص الترجمة
وبناء الواجهة وclippy، ثم يختبر Windows وLinux وmacOS ويحزّمها ويجري عليها اختبار الدخان.
ويبحث سير عمل ثانٍ (`.github/workflows/data-check.yml`) مرة كل شهر عن رموز VIN وسيارات وملفات DBC جديدة
في المصادر الأصلية، ويفتح بلاغاً (issue) بالجديد.

## الاختبارات

```bash
cargo test --workspace
```

يجري نحو 2000 اختبار في بضع دقائق، كلها دون سيارة. وهي تغطي محلل استجابات ELM327 وفك ترميز رموز الأعطال
وتحويل PID وملفات تعريف المركبات وفاكّ ترميز VIN وخدمات OBD-II وUDS على السيارة التجريبية
وجلسات KWP1281 وKWP2000 الكاملة مع وحدات تحكم محاكاة، وENET (HSFZ) وDoIP على بوابات مزيفة،
وSLCAN ومسار J2534 على برنامج تشغيل مزيف، والتسجيلات والإعادة، والتحليل (فحص الصحة واختبار البطارية
وحاسوب الرحلة ومؤقّت الأداء). وتشغّل اختبارات أداة سطر الأوامر `caruspex_cli` المبنية وتقارن مخرجاتها
بالملفات المرجعية في `crates/caruspex-cli/tests/golden/`، وفيها ما كانت تطبعه نسخة C++ السابقة للأوامر نفسها،
فيظهر أي اختلاف عن الأداة القديمة.

الفحوص التي يشغّلها CI إلى جانب الاختبارات:

```bash
cargo fmt --all --check
```

```bash
cargo clippy --workspace --all-targets -- -D warnings
```

```bash
python tools/i18n_rust.py --strict
```

```bash
npm --prefix app run build
```

الأولان للتنسيق والتدقيق. يفشل `tools/i18n_rust.py --strict` عندما يغيب نص من النواة عن
ملفات الترجمة أو تغيب ترجمة في إحدى اللغات الـ 20؛ وتفحص عملية بناء الواجهة نصوصها
بالطريقة نفسها عند ضبط `I18N_STRICT=1`. شغّل `python tools/gen_dtc.py` و`gen_vehicles.py` و`gen_ecus.py` و
`gen_pids.py` لتحديث الجداول المولَّدة؛ ويفشل CI إذا اختلفت عمّا هو مودَع.

## جرّبه دون سيارة

أسرع طريقة هي السيارة التجريبية المدمجة: اختر "السيارة التجريبية" في صفحة الاتصال، أو شغّل

```bash
target/release/caruspex --demo --language en
```

يعرض `caruspex --help` كل خيارات التطبيق: `--tcp` و`--port` و`--bluetooth` و`--enet` و`--can` و
`--replay` و`--report` و`--language` و`--theme` و`--page` و`--shot` و`--size`.

يمثّل المحاكي بلغة Python إما محرك Audi A2 على K-Line، أو، مع `--can`، سيارة CAN بمحرك
وناقل حركة (الترويسات وISO-TP والوضعان 06 و09 لكل وحدة تحكم):

```bash
python tools/mock_elm327.py --can
```

ثم اربط التطبيق (في Windows الملف التنفيذي هو `target/release/caruspex.exe`):

```bash
target/release/caruspex --tcp 127.0.0.1:35000 --language en
```

وتعمل أداة سطر الأوامر مع المحاكي أيضاً:

```bash
target/release/caruspex_cli read --tcp 127.0.0.1:35000
```

### أداة سطر الأوامر

`caruspex_cli <command>` مع `--demo` أو `--tcp HOST[:PORT]` أو `--port NAME [--baud N]` أو `--enet HOST|auto` أو
`--can SPEC` أو `--replay FILE`:

| الأمر | ما يفعله |
|---|---|
| `read` | مصباح التحذير والجاهزية ورموز الأعطال، مع المعنى الخاص بالماركة إذا كشفها VIN |
| `vin` | رقم VIN وما يدل عليه (المصنّع والبلد وسنة الطراز ورقم التحقق) والسيارة المطابقة من الكتالوج |
| `freeze` | كل الإطارات المجمّدة، واحد لكل عطل مخزّن |
| `lifetime` | المسافة والوقود ومدة تشغيل المحرك منذ أن كانت السيارة جديدة، كما يجب على السيارات الجديدة في الاتحاد الأوروبي أن تقدّمها منذ 2021. غير مؤكد: لم يُتحقق من بنية الرد إلا على سيارة واحدة |
| `health` | فحص الصحة: الأعطال والجاهزية والوضع 06 وسلسلة قيم مباشرة (`--seconds N`، الافتراضي 15) |
| `probe` | اختبار المحوّل: ما هو ELM327 حقاً، وأي أوامر يعرف، وأزمنة الذهاب والإياب |
| `uds` | UDS على CAN: التعريف وذاكرة الأعطال لكل وحدة تحكم (`--ids A,B,...` لعناوينك الخاصة) |
| `custom` | قيم الشركة المصنّعة والقيم المخصصة من حزمة مدمجة (`--pack NAME`) أو Torque CSV (`--csv FILE`)، مرة واحدة |
| `log` | القيم المباشرة بصيغة CSV، سطراً بعد سطر في ملف أو إلى الخرج القياسي (`--pids 0C,0D` و`--every MS` و`--seconds N`)، وبذاكرة قليلة بعد يوم كما بعد دقيقة |
| `pids` | القيم المباشرة التي تقدمها السيارة (الوضع 01) بصيغة CSV، أو بصيغة JSON مع `--json`. لا يوجد VIN في ملف CSV |
| `live` و`info` و`clear` و`ecus` و`ports` و`kklcheck` | القيم المباشرة، وVIN وأول إطار مجمّد، والمسح، وكلها لكل وحدة تحكم، والمنافذ التسلسلية، واختبار ذاتي لكابل KKL |
| `enet` و`interfaces` | يبحث عن سيارات BMW وMini وسيارات DoIP على الشبكة؛ ويسرد واجهات CAN في هذا الحاسوب (برامج تشغيل J2534، وSocketCAN) |
| `mcp` | خادم MCP: تقرأ برامج الذكاء الاصطناعي مثل Claude Desktop وClaude Code وVS Code وCursor السيارة عبر Caruspex، انظر [docs/mcp.md](docs/mcp.md) |
| `version` و`help` | إصدار البرنامج، والقائمة الكاملة للأوامر والخيارات |

يطبع `--json` الأوامر `read` و`clear` و`live` و`vin` و`health` و`probe` و`freeze` و`info` و`ecus` و`uds` و`custom` بصيغة JSON للنصوص البرمجية، ويحفظ `--record FILE`
الجلسة كاملة مع المحوّل من أجل `--replay`، ويحوّل `--fast-timing` المحوّل إلى توقيت تكيّفي
جريء، ويسجّل `-v` كل أمر للمحوّل (إلى stderr مع `--json`). ويسرد `caruspex_cli help` كل شيء.
ويُبقي `--no-can` سيارة Toyota 4Runner من عام 2003 أو 2004 بعيدة عن CAN (فحتى المحاولة قد تُربك نظام الثبات فيها).

```bash
target/release/caruspex_cli health --demo --json > health.json
```

لقطات الشاشة في هذه الصفحة من السيارة التجريبية، التقطها التطبيق نفسه:
يفتح `--demo --page faults --shot shot.png --size 1440x920` صفحة، ويحفظ صورة للنافذة بعد
بضع ثوانٍ ثم يخرج (ويلتقط `tools/screenshots.sh` المجموعة كلها).

## بنية المشروع

```
crates/caruspex-i18n/       اللغات: الألمانية والإنجليزية في الشيفرة، والـ 17 الأخرى من translations/
crates/caruspex-vehicles/   فاكّ ترميز VIN وكتالوج المركبات (ماركات، طرازات، أجيال، موصّلات، نواقل)
crates/caruspex-data/       رموز الأعطال وPID وعناوين وحدات التحكم وربط الرمز بالمكوّن
crates/caruspex-link/       طرق الوصول إلى المحوّل (تسلسلي، TCP، Bluetooth LE) وبرنامج تشغيل ELM327 واختبار المحوّل
crates/caruspex-protocols/  OBD-II وUDS وKWP2000 وKWP1281 (K-Line، بايتاً ببايت)
crates/caruspex-net/        BMW ENET (HSFZ) وDoIP وSLCAN وGVRET وcandleLight وSocketCAN وJ2534 PassThru
crates/caruspex-record/     التسجيلات والإعادة، والقيم المخصصة (Torque CSV، حزم PID)، وكاتب JSON
crates/caruspex-analysis/   فحص الصحة، دليل دورة القيادة، حاسوب الرحلة، مؤقّت الأداء، اختبار البطارية
crates/caruspex-demo/       السيارة التجريبية المدمجة: ELM327 مع وحدات تحكم محاكاة
crates/caruspex-local/      القناة المحلية التي يعير عبرها التطبيق اتصاله إلى caruspex_cli mcp
crates/caruspex-mcp/        خادم MCP لبرامج الذكاء الاصطناعي (caruspex_cli mcp)
crates/caruspex-cli/        أداة سطر الأوامر، مع اختبارات الملفات المرجعية
app/src/                    الواجهة: React 19 وTypeScript (الصفحات، الغلاف، الحالة، التقرير، i18n)
app/src-tauri/              تطبيق Tauri: النافذة والأوامر وفحص التحديث وخيارات سطر الأوامر
translations/               ملفات ترجمة مشتركة للنواة والواجهة، 20 لغة
data/                       كتالوج المركبات بصيغة CSV يُصان يدوياً، ومصادر وحدات التحكم وPID
tools/                      المولّدات وفحوص الترجمة وسكربتات التحزيم والإصدار ولقطات الشاشة، ومحاكي ELM327
docs/                       لقطات شاشة README
packaging/                  سكربت مثبّت Windows وملف سطح مكتب Linux وInfo.plist لـ macOS
changelog/                  ملاحظات الإصدار لكل نسخة، بالألمانية والإنجليزية
```

قاعدة بيانات رموز الأعطال مولَّدة: يوسّع `tools/gen_dtc.py` عائلات رموز EOBD المنتظمة
والقوائم المنتقاة في `tools/dtc/` إلى `crates/caruspex-data/src/generated/*.rs`. أعد تشغيله بعد تغيير البيانات:

```bash
python tools/gen_dtc.py
```

وكتالوج المركبات يعمل بالطريقة نفسها: عدّل ملفات CSV في `data/vehicles/`، ثم شغّل

```bash
python tools/gen_vehicles.py
```

ولعناوين وحدات التحكم وحزم PID الأداتان `tools/gen_ecus.py` و`tools/gen_pids.py`. وتوصف الترجمات
في [translations/TRANSLATING.md](translations/TRANSLATING.md)؛ وبعد إضافة نص في الشيفرة،
يعرض `python tools/i18n_rust.py` ما ما زال يحتاج إلى ترجمة.

## ملاحظة عن مسح الرموز

يمسح وضع OBD رقم 04 ذاكرة الأعطال والإطار المجمّد ومراقبات الجاهزية. وبعده مباشرة
ترسب السيارة في فحص الانبعاثات حتى تكمل عدة دورات قيادة كاملة، وسيعود الرمز الذي
ما زال سببه قائماً بعد قيادة قصيرة. المسح ليس إصلاحاً.

<!-- people -->
## المساهمون

الشيفرة والبيانات والترجمات:

<a href="https://github.com/SenseiIssei"><img src="https://github.com/SenseiIssei.png?size=96" width="48" height="48" alt="SenseiIssei" title="SenseiIssei"></a>
<a href="https://github.com/lkusinski"><img src="https://github.com/lkusinski.png?size=96" width="48" height="48" alt="lkusinski" title="lkusinski"></a>
<a href="https://github.com/davidelang"><img src="https://github.com/davidelang.png?size=96" width="48" height="48" alt="davidelang" title="davidelang"></a>
<a href="https://github.com/a0548499477"><img src="https://github.com/a0548499477.png?size=96" width="48" height="48" alt="a0548499477" title="a0548499477"></a>
<a href="https://github.com/iceyy-y"><img src="https://github.com/iceyy-y.png?size=96" width="48" height="48" alt="iceyy-y" title="iceyy-y"></a>
<a href="https://github.com/mhdwasi"><img src="https://github.com/mhdwasi.png?size=96" width="48" height="48" alt="mhdwasi" title="mhdwasi"></a>
<a href="https://github.com/matt2005"><img src="https://github.com/matt2005.png?size=96" width="48" height="48" alt="matt2005" title="matt2005"></a>
<a href="https://github.com/peter9811"><img src="https://github.com/peter9811.png?size=96" width="48" height="48" alt="peter9811" title="peter9811"></a>
<a href="https://github.com/MauroKinjuk"><img src="https://github.com/MauroKinjuk.png?size=96" width="48" height="48" alt="MauroKinjuk" title="MauroKinjuk"></a>
<a href="https://github.com/janokary"><img src="https://github.com/janokary.png?size=96" width="48" height="48" alt="janokary" title="janokary"></a>
<a href="https://github.com/pgibertini"><img src="https://github.com/pgibertini.png?size=96" width="48" height="48" alt="pgibertini" title="pgibertini"></a>

[SenseiIssei](https://github.com/SenseiIssei) · [lkusinski](https://github.com/lkusinski) · [davidelang](https://github.com/davidelang) · [a0548499477](https://github.com/a0548499477) · [iceyy-y](https://github.com/iceyy-y) · [mhdwasi](https://github.com/mhdwasi) · [matt2005](https://github.com/matt2005) · [peter9811](https://github.com/peter9811) · [MauroKinjuk](https://github.com/MauroKinjuk) · [janokary](https://github.com/janokary) · [pgibertini](https://github.com/pgibertini)

بلاغات من سيارات وأجهزة حقيقية أدت إلى إصلاح: [harrifi](https://github.com/harrifi), [FranzBranntvino](https://github.com/FranzBranntvino), [rb9b45n62s-spec](https://github.com/rb9b45n62s-spec), [San0M](https://github.com/San0M), [tolgakurtuluss](https://github.com/tolgakurtuluss), [xiaolong100](https://github.com/xiaolong100), [Frosty-Teh-Snowman](https://github.com/Frosty-Teh-Snowman), [pgibertini](https://github.com/pgibertini)
<!-- /people -->

<!-- legal -->
## السلامة والمسؤولية

Caruspex مشروع هواية حر ويُقدَّم بلا أي ضمان، كما ينص [ترخيص MIT](LICENSE). تستخدمه على مسؤوليتك الخاصة.

- لا تستخدمه أبدًا أثناء القيادة. اضبطه والسيارة متوقفة؛ ويمكن لراكب أن يتابع القيم المباشرة.
- مسح الأعطال واختبارات المشغّلات والإعدادات الأساسية تجعل السيارة تقوم بشيء ما. يسأل Caruspex قبل كل منها؛ نفّذها فقط والسيارة متوقفة ومؤمّنة، وفقط على مركبات يحق لك العمل عليها.
- لا يغني Caruspex عن الورشة. رمز العطل يدل على عَرَض، وليس دائمًا على سببه. المكابح والوسائد الهوائية والتوجيه وكل ما يهم السلامة يجب أن يتولاه مختصون.
- المسح ليس إصلاحًا. قد يؤدي مسح الأعطال وإعادة ضبط اختبارات الجاهزية إلى الرسوب في فحص الانبعاثات أو الفحص الفني.
- لا يغيّر Caruspex عداد المسافة ولا نظام منع التشغيل ولا المفاتيح ولا نظام التحكم في الانبعاثات ولا جهاز التاكوغراف، ولا يقبل المشروع مساهمات تفعل ذلك. التلاعب بعدادات المسافة أو أنظمة الانبعاثات أو أجهزة التاكوغراف مخالف للقانون في كثير من الدول.

## العلامات التجارية

أسماء الشركات المصنّعة للمركبات والطرازات والمحوّلات والبرامج والمعايير (مثل Volkswagen وAudi وBMW وMercedes-Benz وTesla وOBDLink وELM327 وVCDS وISTA) علامات تجارية لأصحابها. وهي مذكورة فقط لبيان السيارات والمحوّلات والواجهات التي يعمل معها Caruspex. Caruspex مشروع مستقل لا يرتبط بأي شركة مصنّعة للمركبات أو للمحوّلات أو مزوّد برمجيات، ولا تعتمده أو ترعاه أي منها. لا يستخدم التطبيق ولا هذا المستودع شعارات هذه الشركات.

## الترخيص والمصادر

الشيفرة مرخّصة بموجب ترخيص MIT، انظر [LICENSE](LICENSE). المكتبات الموجودة في البرامج وتراخيصها مدرجة في [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)؛ ويعرضها التطبيق في الإعدادات. البيانات المضمّنة في البرامج:

- قيم الشركات المصنّعة لنحو 640 مركبة، محوّلة من [OBDb](https://github.com/OBDb)، ومرخّصة مثل OBDb بموجب CC BY-SA 4.0: منفصلة عن الشيفرة في [data/obdb](data/obdb) مع الترخيص وقائمة المصادر ([ATTRIBUTION.md](data/obdb/ATTRIBUTION.md)).
- تعريفات إشارات CAN من [opendbc](https://github.com/commaai/opendbc) (comma.ai) و[model3dbc](https://github.com/joshwardell/model3dbc)، بترخيص MIT ([data/opendbc](data/opendbc)، [data/tesla](data/tesla)).
- قيم البطارية لسيارات Hyundai Ioniq وKona وKia e-Niro وNissan Leaf وRenault Zoe وفق OBDb (بترخيص CC BY-SA 4.0 مثل هذه الحزم) و[Open Vehicle Monitoring System](https://github.com/openvehicles/Open-Vehicle-Monitoring-System-3) و[evDash](https://github.com/nickn17/evDash) (كلاهما بترخيص MIT): [data/pids](data/pids) ([ATTRIBUTION.md](data/pids/ATTRIBUTION.md)).
- رموز المحركات من مقالات ويكيبيديا، CC BY-SA 4.0 ([data/engines](data/engines)، مع المقالة والمراجعة في كل سطر).
- رموز الشركات المصنّعة في رقم VIN مُتحقَّق منها في [NHTSA vPIC](https://vpic.nhtsa.dot.gov) (ملكية عامة) و[Wikidata](https://www.wikidata.org) (CC0)؛ أما الرموز التي لا توجد إلا في [قائمة WMI في ويكي الكتب](https://en.wikibooks.org/wiki/Vehicle_Identification_Numbers_%28VIN_codes%29/World_Manufacturer_Identifier_%28WMI%29) فهي بترخيص CC BY-SA 4.0 ومحفوظة على حدة في [data/wmi](data/wmi). الطرازات المستخرجة من رقم VIN مأخوذة من إحصاءات في سجلات المركبات المفتوحة في نيوزيلندا (NZTA Waka Kotahi) وفنلندا (Traficom) وأوكرانيا (وزارة الداخلية) وإسبانيا (DGT)، CC BY؛ وأرقام هياكل السيارات المصنوعة لليابان مأخوذة أيضًا من قوائم وزارة النقل اليابانية [MLIT](https://www.mlit.go.jp/jidosha/) بعد تحريرها، Public Data License 1.0.
- أبعاد المركبات من [ويكي بيانات](https://www.wikidata.org) / [RDW Open Data](https://opendata.rdw.nl)، CC0.
- الأسماء الصينية واليابانية والكورية للعلامات والطرازات من [ويكي بيانات](https://www.wikidata.org)، CC0؛ والرموز التقليدية والمبسطة من [قاعدة بيانات Unihan](https://www.unicode.org/reports/tr38/)، Unicode License V3.
- خطوط مرخّصة بموجب SIL Open Font License 1.1: JetBrains Mono ([OFL.txt](resources/fonts/OFL.txt)), Inter ([OFL-Inter.txt](resources/fonts/OFL-Inter.txt)), Plus Jakarta Sans ([OFL-PlusJakartaSans.txt](resources/fonts/OFL-PlusJakartaSans.txt)).
<!-- /legal -->
