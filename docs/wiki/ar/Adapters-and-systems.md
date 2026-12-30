<!-- en: 9e3b9051 -->
# المحوّلات والأنظمة

## ما يعمل وأين

| المحوّل | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 أو OBDLink عبر USB | نعم | نعم | نعم | نعم، بكابل OTG | لا |
| Bluetooth LE | نعم | نعم | نعم | نعم | نعم |
| البلوتوث الكلاسيكي | نعم | نعم | فقط إذا وفّر macOS منفذاً تسلسلياً | نعم | لا |
| واي فاي | نعم | نعم | نعم | نعم | نعم |
| كابل KKL ‏(خط K) | نعم | نعم | نعم | للقراءة فقط، مع كابل OTG | لا |
| كابل K+DCAN ‏(خط K) | نعم | نعم | نعم | لا | لا |
| كابل ENET ‏(BMW وMini)، وDoIP | نعم | نعم | نعم | لا | لا |
| محوّل ENET بشبكة واي فاي خاصة به | نعم | نعم | نعم | نعم | نعم |
| SLCAN وGVRET عبر USB | نعم | نعم | نعم | لا | لا |
| SLCAN وGVRET عبر واي فاي | نعم | نعم | نعم | نعم | نعم |
| وصلات candleLight ‏(CANable وCANtact) | نعم، دون تعريف | كـ SocketCAN | نعم، دون تعريف | لا | لا |
| SocketCAN | لا | نعم | لا | لا | لا |
| J2534 PassThru | نعم | لا | لا | لا | لا |
| محوّل OpenDIAG (USB أو Bluetooth LE) | نعم | نعم | نعم | نعم، مع كابل OTG | Bluetooth LE فقط |
| PEAK PCAN وKvaser بتعريف الشركة المصنّعة | نعم | كـ SocketCAN | لا | لا | لا |

"نعم" تعني أن Caruspex يدعمه. أما ما جُرّب فعلاً على سيارة فهو في [السيارات المجرَّبة](Tested-cars.md).

## ما يستطيعه كل واحد

| المحوّل | المحرك (OBD-II) | كل وحدات التحكم | سيارات مجموعة VW القديمة | السرعة |
|---|---|---|---|---|
| ELM327 | نعم | معظم السيارات من نحو 2008 | لا | مقبولة |
| OBDLink ‏(شريحة STN) | نعم | نعم، وبعضها يصل أيضاً إلى شبكات الهيكل في Ford وGM | لا | جيدة |
| كابل KKL | لا | مجموعة VW من نحو 1990 إلى 2004 | نعم | بطيئة، مثل السيارة |
| ENET وDoIP | نعم | نعم | لا | جيدة جداً |
| واجهة CAN | نعم | نعم، وأيضاً VW TP 2.0 | عبر J2534 فقط | جيدة جداً |

## إعداد كل نوع

في الموقع صفحة لكل نوع، مع التعريفات والنصائح والمشكلات المعتادة:

- [ELM327 عبر USB](https://senseiissei.github.io/Caruspex/en/elm327-usb.html)، [عبر البلوتوث](https://senseiissei.github.io/Caruspex/en/elm327-bluetooth.html)، [عبر واي فاي](https://senseiissei.github.io/Caruspex/en/elm327-wifi.html)
- [OBDLink وشرائح STN](https://senseiissei.github.io/Caruspex/en/obdlink-stn.html)
- [كابل KKL](https://senseiissei.github.io/Caruspex/en/kkl.html)، [كابل K+DCAN](https://senseiissei.github.io/Caruspex/en/kdcan.html)
- [ENET](https://senseiissei.github.io/Caruspex/en/enet.html)، [DoIP](https://senseiissei.github.io/Caruspex/en/doip.html)
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html)، [SLCAN وGVRET وcandleLight](https://senseiissei.github.io/Caruspex/en/slcan.html)، [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html)، [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html)، [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## وصلات CAN تستمع أولاً

وصلات SLCAN وGVRET وcandleLight تكتفي بالاستماع في البداية. يأخذ Caruspex سرعة النقل التي يسمعها على الناقل، ولا يرسل
شيئاً قبل أن يعرفها. وينطبق ذلك على الشاحنات أيضاً.

- عندما يكون الناقل صامتاً لا يرسل البحث التلقائي شيئاً ويخبرك بذلك. عندها يسأل الزر **اتصل بسرعة 500 kbit/s** السيارة
  بالسرعة التي تعمل بها معظم السيارات تقريباً.
- لا تستطيع J2534 وPCAN وKvaser وSocketCAN فعل ذلك هنا. فهي تفتح بسرعة النقل التي اخترتها.

## WiCAN وWiCAN PRO

عبر واي فاي يعمل WiCAN PRO كما هو من العلبة: انضم إلى شبكته واترك العنوان في Caruspex كما هو. أما في WiCAN فيجب أن يكون
البروتوكول في إعداداته الخاصة `elm327`.

يكون Bluetooth LE مطفأً في كليهما وهما جديدان، ويحتاج إلى خطوات أكثر:

1. شغّل البلوتوث في إعدادات المحوّل. يطلب WiCAN PRO رمز مرور خاصاً بك من ستة أرقام.
2. في WiCAN PRO أضف هناك أيضاً اتصالاً بين شريحة OBD والبلوتوث.
3. عند الاتصال يطلب جهازك الأرقام الستة. من دونها لا يردّ المحوّل. ولا يقبل WiCAN PRO جهازاً جديداً
   إلا لمدة خمس دقائق بعد تشغيل البلوتوث أو الضغط على زره.

على iPhone وعلى الحاسوب ينتظر Caruspex هذه الأرقام حتى 30 ثانية. الخطوات مأخوذة من
[دليل الشركة المصنّعة](https://docs.meatpi.com/). ولم أجرّبها مع WiCAN حقيقي.

## حدود معروفة

- **OBDLink MX+ على iPhone**: بنسخة TestFlight فقط، ولم يُجرَّب بعد مع جهاز حقيقي، انظر [الهواتف والأجهزة اللوحية](Phones-and-tablets.md#iphone-and-ipad).
- **OBDLink LX على iPhone**: غير ممكن. يستخدم البلوتوث الكلاسيكي الذي لا تفتحه Apple إلا للمحوّلات المعتمدة.
- **K+DCAN**: وضع K-Line فقط، لا D-CAN.
- **CAN FD**: عبر SocketCAN وJ2534 وcandleLight فقط.
- **candleLight وGVRET وENET عبر واي فاي**: لم تُجرَّب إلا مع أجهزة محاكاة، لا مع أجهزة حقيقية.
- **كابل KKL على هاتف Android**: لم يُجرَّب على هاتف ولا على سيارة بعد، لذلك يقرأ فقط.
- **J2534**: اختُبر على تعريف محاكى، وليس بعد على جهاز حقيقي.
- **OBDLink**: اجتاز واحد منها اختبار المحوّل. الطلبات المجمّعة والشبكات الإضافية لم تتأكد على سيارة بعد.
- **عدة برامج في وقت واحد**: المحوّل يخدم برنامجاً واحداً فقط. أغلق برامج التشخيص وتطبيقات الهاتف الأخرى.
