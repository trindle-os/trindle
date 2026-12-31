# machine translated (Arabic), not yet reviewed by a person.

# Heading of the permission window, naming the app.
store-ask-title = أذونات { $app }

# Under the list of switches in the permission window when all start off.
store-ask-above-off = لم يُسمح بشيء بعد

# Tip of the button that turns every switch on.
# SAFETY: needs a human review before it ships
store-ask-allow-all = اسمح بالكل

# Main button of the permission window that keeps the choices and closes it.
store-ask-keep = احتفظ بالخيارات
store-first-title = المسموح لـ { $app }
store-first-asks = يطلب الإذن أولًا
store-first-may-record = قد يُستخدم
store-first-next = من الفتح القادم
store-first-close = إغلاق
store-mic-asks = السماح لـ { $app } باستخدام الميكروفون؟
store-mic-late = توقف { $app } عن الانتظار. بعد السماح، حاول مرة أخرى في { $app }.
store-mic-never = عدم السماح أبدًا
store-mic-allow = السماح
store-mic-always = السماح دائمًا
store-sandbox-did-not-open = لم يُفتح { $app } داخل صندوق الحماية الخاص به
store-sandbox-off-can = مع إيقاف صندوق الحماية، يمكن لـ { $app } قراءة كل ما في هذا الحساب وتغييره وحذفه، وتغيير ما يُسمح به للتطبيقات الأخرى.
store-sandbox-on-may-not = مع تشغيله، قد لا يُفتح { $app }.
store-sandbox-turn-off = إيقاف صندوق الحماية؟
store-sandbox-flathub-can = مع منحه كل ما يمكن لـ Flatpak السماح به، يمكن لـ { $app } قراءة كل ما في هذا الحساب وتغييره وحذفه، وتغيير ما يُسمح به للتطبيقات الأخرى. وهذا ليس مثل العمل بلا صندوق حماية، وقد لا يكون كافيًا.
store-sandbox-flathub-may-not = بدون ذلك، قد لا يُفتح { $app }.
store-sandbox-flathub-allow = السماح بكل ما يمكن لـ Flatpak السماح به؟
store-sandbox-from-flathub = { $app }، من Flathub
store-sandbox-no = لا
store-sandbox-yes = نعم
store-sandbox-not-saved = لم يتم الحفظ
store-sandbox-from-debian = { $package } { $version }، من Debian
store-sandbox-from-github = { $package } { $version }، من github.com/{ $repo }
store-sandbox-from-file = { $package } { $version }، من ملف
store-sandbox-from-image = { $file }، من ملف
store-sandbox-where = يمكن إيقاف صندوق الحماية الخاص به من الإعدادات، الأذونات.
store-sandbox-flathub-where = يمكن السماح بالمزيد من الإعدادات، الأذونات.
store-boxed-not-there = { $app } غير موجود على هذا الحاسوب
store-boxed-not-there-package = أُلغي تثبيته وبقي مشغّله.
store-boxed-not-there-file = ملفه لم يعد موجودًا: { $file }
store-boxed-did-not-open = لم يُفتح { $app }
store-boxed-part-missing = شيء يحتاج إليه مفقود.
store-boxed-older-off = قد يحتاج { $app } إلى نوافذه القديمة
store-boxed-older-off-where = هي متوقفة له، ويمكن تغيير ذلك من الإعدادات، الأذونات.
store-boxed-files-refused = { $n ->
        [zero] لم يُمنح { $app } أي ملف ({ $n })
        [one] لم يُمنح { $app } ملفًا واحدًا ({ $n })
        [two] لم يُمنح { $app } ملفين ({ $n })
        [few] لم يُمنح { $app } { $n } ملفات
        [many] لم يُمنح { $app } { $n } ملفًا
       *[other] لم يُمنح { $app } { $n } ملف
    }
store-boxed-files-refused-why = لا تُسلَّم إليه الروابط وملفات النظام أبدًا.
store-boxed-no-bus = فُتح { $app } مع أجزاء ناقصة
store-boxed-no-bus-why = لن تعمل نافذة الملفات وأيقونة الصينية والإشعارات.
store-boxed-launchers-left = لم تُضف إلى التطبيقات، لأن برنامجًا آخر يحمل الاسم نفسه أو لأنها لا تعمل داخل صندوق: { $names }

## Links of apps in a sandbox (src/store/boxed/links.rs, src/store/link_ask.rs)

store-link-failed = تعذّر على { $app } فتح رابط
store-link-no-browser = لم يُختر متصفح. يمكن اختياره من الإعدادات، التطبيقات الافتراضية.
store-link-no-mail = لم يُختر تطبيق بريد. يمكن اختياره من الإعدادات، التطبيقات الافتراضية.
store-link-no-app = لا يوجد تطبيق يفتح روابط { $kind }.
store-link-not-started = لم يبدأ { $opener }.
store-link-kind = لا تُفتح الروابط من ذلك النوع من صندوق الحماية.
store-link-many = روابط كثيرة جدًا دفعة واحدة.
store-link-asks = يريد { $app } فتح { $opener }
store-link-open = فتح
