<!-- en: 07b6c315 -->
# البنية المعمارية

Caruspex مساحة عمل Cargo واحدة بلغة Rust وفوقها تطبيق Tauri. الواجهة React وTypeScript في عارض الويب التابع للنظام.
الخريطة الكاملة في [docs/ARCHITECTURE.md](../ARCHITECTURE.md)، وهذه هي النظرة العامة.

```mermaid
flowchart LR
  page["Page<br/>app/src"] -- command --> tauri["Tauri command"]
  tauri -- job --> worker["Worker thread"]
  worker --> protocol["Protocol"]
  protocol --> transport["Transport"]
  transport --> adapter["Adapter"]
  adapter --> car["Car"]
  worker -- events --> page
```

## الفكرة

- **خيط واحد يملك الاتصال.** ينفّذ العامل المهام واحدة تلو الأخرى. الواجهة لا تنتظر السيارة أبداً.
- **كل شيء يبدو مثل ELM327.** كابلات الشبكة وواجهات CAN والسيارة التجريبية والتسجيلات تنتهي كلها بشيء يجيب مثل ELM327.
  والبروتوكولات التي فوقها لا يهمها ما تحتها.
- **لا حاجة إلى سيارة.** السيارة التجريبية والتسجيلات وسائط نقل عادية، فتعمل كل الاختبارات دون عتاد.

## الحزم (crates)

| الحزمة | ما تحتويه |
|---|---|
| `caruspex-link` | طرق الوصول إلى المحوّل: التسلسلي وTCP والبلوتوث وخط K وتعريف ELM327 |
| `caruspex-net` | واجهات ENET وDoIP وCAN الخام مع بروتوكول النقل الخاص بها |
| `caruspex-j2534` | تعريفات J2534 والمساعد الخاص بتعريفات 32 بت |
| `caruspex-protocols` | OBD-II وUDS وKWP1281 وKWP2000 وTP 2.0 وخط K في BMW وJ1939 |
| `caruspex-data` | رموز الأعطال ومعرّفات PID وعناوين وحدات التحكم |
| `caruspex-vehicles` | VIN وفهرس المركبات والمقابس والأبعاد والاستدعاءات |
| `caruspex-record` | التسجيلات وإعادة التشغيل وحزم قيم الشركات وبلاغات المشكلات |
| `caruspex-analysis`, `caruspex-advice` | فحص الصحة وفحص السيارة المستعملة واختبار البطارية، وماذا تفعل |
| `caruspex-demo` | السيارة والشاحنة التجريبيتان |
| `caruspex-tune` | محاكي التعديل، دون أي طريق إلى سيارة |
| `caruspex-pdf` | كاتب PDF صغير |
| `caruspex-i18n` | اللغات الـ 19 |
| `caruspex-cli`, `caruspex-dtc`, `caruspex-web` | أداة سطر الأوامر، والبحث عن الرموز، ونسخة المتصفح |
| `app/src-tauri` | التطبيق: النافذة والعامل والإعدادات والكراج والمحدِّث |

أعراف شيفرة Rust في [crates/README.md](../../crates/README.md).

## تتبّع ضغطة واحدة

"قراءة ذاكرة الأعطال" تنتقل من `FaultsPage.tsx` عبر الأمر `read_faults` في `commands.rs` كمهمة إلى العامل، ومن هناك عبر
`caruspex_protocols::Obd2` وتعريف ELM327 إلى المحوّل. يعود الرد على شكل الحدث `faults`. كل أمر وحدث معرَّف في
`app/src/api/contract.ts`. وفي متصفح عادي تحلّ خلفية محاكاة محل Rust.

## صغير وسريع

الأرقام المقاسة واختبار الأداء المرجعي واختبارات الحماية في [docs/performance.md](../performance.md).
