<!-- en: dc3e4280 -->
# إضافة البيانات والمحوّلات

الصيغة المختصرة لأكثر التغييرات شيوعاً. الصيغة المطولة في
[CONTRIBUTING.md](../../CONTRIBUTING.md#common-changes-step-by-step). ليس لديك شيفرة بعد؟
[تقرير](Reporting-a-problem.md) مع مصدر يساعد أيضاً.

## مركبة

1. أضف صفاً إلى الملف المناسب في `data/vehicles/`، صفاً لكل جيل طراز، مع مصدره في العمود الأخير. الماركة الجديدة تُضاف
   إلى `brands.csv` أولاً.
2. إذا كنت تعرف المكان الدقيق للمقبس، فأضفه إلى `data/obd_sockets.csv`.
3. شغّل المولّدات والاختبارات:

```bash
python tools/gen_vehicles.py
python tools/gen_shapes.py
python app/scripts/extract-catalog.py
cargo test -p caruspex-vehicles
```

## رمز عطل

1. الرموز العامة في `tools/dtc/generic.py` و`extended.csv`، ورموز الشركات في `brand_codes.csv` و`brands.py`.
2. اذكر المصدر. يُعد الرمز *مؤكداً* بمصدرين مستقلين، وإلا فهو *أحادي المصدر*، والتطبيق يذكر ذلك.
3. شغّل `python tools/gen_dtc.py`. النصوص الجديدة تحتاج إلى كل اللغات، انظر [الترجمات](Translations.md).

## وحدة تحكم

أضف صفاً إلى ملف الماركة في `data/ecus/` مع العنوان والاسمين بالألمانية والإنجليزية والمصدر. شغّل
`python tools/gen_ecus.py`. إذا كان سؤال الوحدة قد يطلق إنذار السيارة، فعلّم ذلك في العمود `alarm`.

## قيم الشركة المصنّعة

ملف CSV في `data/pids/` بصيغة تطبيق Torque مع بضعة أعمدة إضافية. كل قيمة تذكر مصدرها. شغّل `python tools/gen_pids.py`،
ثم جرّب الحزمة على تسجيل:

```bash
cargo run -p caruspex-cli -- custom --replay session.jsonl --pack <id>
```

القيم في `data/obdb/` و`data/opendbc/` تأتي من مشاريع أخرى. صحّحها هناك.

## محوّل

1. الطريقة الجديدة للوصول إلى ELM327 تنفّذ `Transport` في `caruspex-link`. كابل خط K ينفّذ `ByteStream`. واجهة الشبكة أو
   CAN توضع في `caruspex-net` وتنتهي بشيء يجيب مثل ELM327.
2. اختبرها على محاكاة للجهاز.
3. أضف مهمة في العامل، وأمراً، والخيار في صفحة الاتصال.
4. وثّقها في الموقع وفي هذا الويكي، وأضفها إلى نموذج تقرير الاختبار.

## سيارة مجرَّبة

مدخل في `data/tested.json` مع رقم التقرير العلني. ثم شغّل `python tools/readme_languages.py`.
