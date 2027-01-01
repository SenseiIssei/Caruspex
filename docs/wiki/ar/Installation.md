<!-- en: 93ca5945 -->
# التثبيت

كل الإصدارات موجودة في [صفحة الإصدارات](https://github.com/SenseiIssei/Caruspex/releases/latest). الروابط أدناه تجلب
دائماً أحدثها. نزّل Caruspex من هناك فقط: النسخ من أماكن أخرى قد تكون معدَّلة.

| النظام | الملف | ملاحظات |
|---|---|---|
| Windows 10 و11 | [برنامج التثبيت](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) | لا يحتاج إلى صلاحيات المسؤول |
| macOS 13 وأحدث، Apple Silicon | [صورة القرص](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) | لا توجد نسخة Intel |
| Linux x86_64 | [AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) | يعمل على كل التوزيعات تقريباً |
| Debian وUbuntu | [حزمة .deb](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) | |
| Android 8 وأحدث | [APK](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) | ARM بمعمارية 64 بت، أي كل هاتف تقريباً |
| iPhone وiPad | [TestFlight](https://testflight.apple.com/join/R3R5avF2) | قيد التجربة عبر TestFlight، وليس في App Store |

حزمتا Windows وmacOS **غير موقّعتين بشهادة مدفوعة**، لذلك يسألك النظام مرة واحدة قبل التشغيل الأول. طريقة التأكد من أن
الملف هو الأصلي مشروحة في [التحديثات والتحقق من التنزيلات](Updates-and-verifying-downloads.md).

كل الحزم تأتي من GitHub، ولا يمكن الوصول إليه دائماً من البر الرئيسي للصين. إذا انقطع التنزيل، فحاول مرة أخرى
لاحقاً أو عبر شبكة أخرى. لا توجد نسخة رسمية في أي مكان آخر. إذا حصلت على ملف من شخص آخر، فتحقق منه قبل أن تفتحه.

## Windows

1. شغّل برنامج التثبيت. يمكنه أيضاً إضافة أداة سطر الأوامر `caruspex_cli` إلى مسار البحث، ولا يثبّت بيئة تشغيل
   WebView2 من Microsoft إلا إذا كانت ناقصة.
2. إذا قال SmartScreen إن التطبيق غير معروف، فاضغط **مزيد من المعلومات** ثم **تشغيل على أي حال**.

توجد أيضاً نسخة محمولة بصيغة zip في صفحة الإصدارات: فك ضغطها وشغّل `caruspex.exe`.

محوّلات USB تحتاج إلى تعريف للشريحة الموجودة داخلها. غالباً يجده Windows بنفسه. إذا لم يظهر منفذ COM، انظر
[حل المشكلات](Troubleshooting.md#no-port-appears).

## macOS

1. افتح صورة القرص واسحب Caruspex إلى **التطبيقات**.
2. يُرفض التشغيل الأول. افتح **إعدادات النظام**، ثم **الخصوصية والأمن**، واضغط **فتح على أي حال** في الأسفل.
   هذا مطلوب مرة واحدة فقط.

## Linux

يجب جعل ملف AppImage قابلاً للتنفيذ، ثم يعمل ويحدّث نفسه لاحقاً:

```bash
chmod +x Caruspex-linux-x86_64.AppImage
./Caruspex-linux-x86_64.AppImage
```

حزمة .deb تُثبَّت بواسطة `apt`:

```bash
sudo apt install ./Caruspex-linux-amd64.deb
```

المحوّلات التسلسلية تتبع المجموعة `dialout`. أضف نفسك إليها مرة واحدة، ثم سجّل الخروج وادخل من جديد:

```bash
sudo usermod -aG dialout $USER
```

## Android

افتح ملف APK واسمح لمتصفحك مرة واحدة بتثبيت تطبيقات غير معروفة. يسأل Android لأن التطبيق لا يأتي من Play Store.
ما يعمل على الهاتف وما لا يعمل مذكور في [الهواتف والأجهزة اللوحية](Phones-and-tablets.md).

## iPhone وiPad

التطبيق موجود وقيد التجربة عبر [TestFlight](https://testflight.apple.com/join/R3R5avF2) من Apple. وهو **ليس في App Store بعد**.
ما يقدر على فعله وما لا يقدر مذكور في [الهواتف والأجهزة اللوحية](Phones-and-tablets.md#iphone-and-ipad).

## أداة سطر الأوامر فقط

تأتي `caruspex_cli` مع برنامج تثبيت Windows، وأيضاً كأرشيف مستقل لأنظمة Windows وLinux وmacOS في صفحة الإصدارات.
انظر [سطر الأوامر](Command-line.md).

## إزالة Caruspex

1. إذا أردت أن تُحذف بياناتك أيضاً، فاضغط أولاً **حذف جميع البيانات** في [الإعدادات](Settings.md).
2. في Windows: **الإعدادات** ثم **التطبيقات**. في macOS: اسحب Caruspex من **التطبيقات**. في Linux: احذف ملف AppImage أو
   نفّذ `sudo apt remove caruspex`. في الهاتف: احذف التطبيق، فتُحذف بياناته معه.

التقارير والتسجيلات التي حفظتها بنفسك تبقى حيث حفظتها.

## ما يحتاجه أثناء التشغيل

في وضع السكون تأخذ كل العمليات مجتمعة نحو 220 إلى 330 MB من الذاكرة، معظمها لعارض الويب التابع للنظام الذي يرسم
الواجهة. البرنامج نفسه يأخذ أقل من 10 MB، والمعالج شبه خامل. طريقة القياس مشروحة في
[docs/performance.md](../performance.md).
