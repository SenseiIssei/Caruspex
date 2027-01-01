# Caruspex على iPhone و iPad

التطبيق مجاني وقيد الاختبار عبر TestFlight من Apple. وليس في App Store بعد.

[انضم عبر TestFlight](https://testflight.apple.com/join/R3R5avF2)

## كيف تحصل عليه

1. ثبّت [TestFlight](https://apps.apple.com/app/testflight/id899247664)، تطبيق Apple المجاني. يحتاج Caruspex إلى iOS 15 أو أحدث.
2. افتح [الدعوة](https://testflight.apple.com/join/R3R5avF2) على الجهاز نفسه وثبّت Caruspex من هناك.
3. شغّل Caruspex. تعمل السيارة التجريبية المدمجة من دون محوّل.

تصل الإصدارات الجديدة عبر TestFlight. يعمل كل إصدار تجريبي 90 يوماً.

## المحوّلات المناسبة

| يعمل | لا يعمل |
|---|---|
| Bluetooth LE، مثل Vgate iCar Pro BLE و OBDLink CX و Veepeak BLE | Bluetooth الكلاسيكي: المقابس الرخيصة برمز PIN، و OBDLink LX |
| محوّلات Wi-Fi | كابلات USB و KKL والشبكة |
| OBDLink MX+، لم يُجرَّب بعد مع جهاز حقيقي، انظر أدناه | |

يسأل iOS مرة عن Bluetooth ومرة عن الشبكة المحلية. يحتاج Caruspex إلى أحدهما حسب المحوّل.

لا تقرن المحوّل في إعدادات iOS، فـ Caruspex يجده بنفسه. وحدهما OBDLink CX و WiCAN يطلبان الاقتران.

الاستثناء هو **OBDLink MX+**: اقرنه أولًا في إعدادات iPhone ضمن Bluetooth، ثم ابحث عنه في Caruspex. تستطيع نسخة TestFlight استخدامه، لكن لم يجرّبه أحد بعد مع جهاز MX+ حقيقي. لا تستطيع النسخ المشتقة ولا النسخ التي تبنيها بنفسك استخدامه، ولذلك عليك أن تسأل OBDLink بنفسك.

حتى الآن اتصل التطبيق بسيارة حقيقية واحدة من iPhone، عبر Bluetooth LE. [تقرير اختبار](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) يفيد الجميع، حتى عندما لا يعمل شيء ما.
