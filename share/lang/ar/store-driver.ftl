store-driver-head = يحتوي { $name } على برنامج تشغيل أو خدمة في الخلفية، لذا لا يمكنه العمل داخل صندوق حماية.
store-driver-install = تثبيت
store-driver-ask = هل تريد تثبيت { $name } للحاسوب كله؟
store-driver-warning-driver = يحتوي على برنامج تشغيل، لذا لا يمكنه العمل داخل صندوق حماية. يصبح جزءًا من النظام، ويمكنه قراءة كل ما على هذا الحاسوب وتغييره وحذفه. وقد يمنع برنامج تشغيل معيب الحاسوب من الإقلاع.
store-driver-warning-service = يحتوي على خدمة في الخلفية، لذا لا يمكنه العمل داخل صندوق حماية. يصبح جزءًا من النظام، ويمكنه قراءة كل ما على هذا الحاسوب وتغييره وحذفه.
store-driver-warning-both = يحتوي على برنامج تشغيل وخدمة في الخلفية، لذا لا يمكنه العمل داخل صندوق حماية. يصبح جزءًا من النظام، ويمكنه قراءة كل ما على هذا الحاسوب وتغييره وحذفه. وقد يمنع برنامج تشغيل معيب الحاسوب من الإقلاع.
store-driver-row-file = الملف
store-driver-row-holds = يحتوي على
store-driver-row-also = يثبّت أيضًا
store-driver-row-removes = يزيل
store-driver-row-snapshot = اللقطة
store-driver-row-updates = التحديثات
store-driver-updates-none = لا توجد
store-driver-updates-source = من مصدرها الخاص
store-driver-also =
    { $count ->
        [0] لا شيء
        [zero] لا شيء
        [one] حزمة واحدة من Debian ({ $count })
        [two] حزمتان من Debian ({ $count })
        [few] { $count } حزم من Debian
        [many] { $count } حزمة من Debian
       *[other] { $count } حزمة من Debian
    }
store-driver-nothing = لا شيء
store-driver-snapshot-made = تُؤخذ أولًا
store-driver-snapshot-none = غير متاحة
store-driver-holds-driver = برنامج تشغيل
store-driver-holds-service = خدمة في الخلفية
store-driver-holds-startup = برامج نصية عند بدء التشغيل
store-driver-holds-kernel = جزء من النواة
store-driver-holds-source = مصدر برامج
store-driver-holds-key = مفتاح توقيع
store-driver-holds-setuid = برنامج بصلاحيات المدير: { $file }
store-driver-holds-sudo = قاعدة sudo: { $file }
store-driver-holds-polkit = قاعدة أذونات: { $file }
store-driver-holds-cron = مهمة مجدولة: { $file }
store-driver-holds-more = { $count } غير ذلك
store-driver-cancel = إلغاء
store-driver-go = تثبيت
store-driver-reading = جارٍ قراءة الحزمة…
store-driver-installing = جارٍ التثبيت
store-driver-installed = تم تثبيت { $name } للحاسوب كله.
store-driver-restart = أعد التشغيل للإكمال.
store-driver-secure-key = مع تفعيل Secure Boot، لن يُحمَّل برنامج التشغيل هذا حتى تتم الموافقة على مفتاح برامج التشغيل لهذا الحاسوب.
store-driver-secure-module = مع تفعيل Secure Boot، قد لا يُحمَّل برنامج التشغيل هذا.
store-driver-no-snapshot = تعذّر أخذ اللقطة. هل تريد التثبيت بدونها؟
store-driver-changed = تغيّر ما سيجري تثبيته. تحقق منه مرة أخرى.
store-driver-row-driver = برنامج تشغيل، للحاسوب كله
store-driver-row-service = خدمة، للحاسوب كله
store-driver-row-both = برنامج تشغيل وخدمة، للحاسوب كله
store-driver-row-half = لم يكتمل
store-driver-uninstall = إلغاء التثبيت
store-driver-stays = يبقى: { $what }
store-driver-stays-headers = ملفات ترويسة لينكس
store-driver-removed = أُزيل: { $what }
store-driver-un-ask = إلغاء تثبيت { $name }؟
store-driver-un-driver =
    { $count ->
        [0] يُزال برنامج التشغيل. ويحتاج الحاسوب بعدها إلى إعادة التشغيل.
        [zero] يُزال برنامج التشغيل. ويحتاج الحاسوب بعدها إلى إعادة التشغيل.
        [one] يُزال برنامج التشغيل وحزمة واحدة مثبتة معه ({ $count }). ويحتاج الحاسوب بعدها إلى إعادة التشغيل.
        [two] يُزال برنامج التشغيل وحزمتان مثبتتان معه ({ $count }). ويحتاج الحاسوب بعدها إلى إعادة التشغيل.
        [few] يُزال برنامج التشغيل و{ $count } حزم مثبتة معه. ويحتاج الحاسوب بعدها إلى إعادة التشغيل.
        [many] يُزال برنامج التشغيل و{ $count } حزمة مثبتة معه. ويحتاج الحاسوب بعدها إلى إعادة التشغيل.
       *[other] يُزال برنامج التشغيل و{ $count } حزمة مثبتة معه. ويحتاج الحاسوب بعدها إلى إعادة التشغيل.
    }
store-driver-un-both =
    { $count ->
        [0] يُزال برنامج التشغيل وخدمته في الخلفية. ويحتاج الحاسوب بعدها إلى إعادة التشغيل.
        [zero] يُزال برنامج التشغيل وخدمته في الخلفية. ويحتاج الحاسوب بعدها إلى إعادة التشغيل.
        [one] يُزال برنامج التشغيل وخدمته في الخلفية وحزمة واحدة مثبتة معه ({ $count }). ويحتاج الحاسوب بعدها إلى إعادة التشغيل.
        [two] يُزال برنامج التشغيل وخدمته في الخلفية وحزمتان مثبتتان معه ({ $count }). ويحتاج الحاسوب بعدها إلى إعادة التشغيل.
        [few] يُزال برنامج التشغيل وخدمته في الخلفية و{ $count } حزم مثبتة معه. ويحتاج الحاسوب بعدها إلى إعادة التشغيل.
        [many] يُزال برنامج التشغيل وخدمته في الخلفية و{ $count } حزمة مثبتة معه. ويحتاج الحاسوب بعدها إلى إعادة التشغيل.
       *[other] يُزال برنامج التشغيل وخدمته في الخلفية و{ $count } حزمة مثبتة معه. ويحتاج الحاسوب بعدها إلى إعادة التشغيل.
    }
store-driver-un-service =
    { $count ->
        [0] تُزال الخدمة التي تعمل في الخلفية.
        [zero] تُزال الخدمة التي تعمل في الخلفية.
        [one] تُزال الخدمة التي تعمل في الخلفية وحزمة واحدة مثبتة معها ({ $count }).
        [two] تُزال الخدمة التي تعمل في الخلفية وحزمتان مثبتتان معها ({ $count }).
        [few] تُزال الخدمة التي تعمل في الخلفية و{ $count } حزم مثبتة معها.
        [many] تُزال الخدمة التي تعمل في الخلفية و{ $count } حزمة مثبتة معها.
       *[other] تُزال الخدمة التي تعمل في الخلفية و{ $count } حزمة مثبتة معها.
    }
store-driver-not-offered = لا يحتوي الملف على برنامج تشغيل ولا خدمة في الخلفية.
store-driver-unreadable = تعذّرت قراءة الحزمة.
store-driver-bad-path = تحتوي الحزمة على مسار ملف يقود إلى خارج موضعها.
store-driver-arch = الحزمة مخصصة لحواسيب { $arch }.
store-driver-trindle = الحزمة جزء من Trindle.
store-driver-essential = تصف الحزمة نفسها بأنها أساسية.
store-driver-debian-name = لدى Debian حزمة باسم { $name }.
store-driver-no-lists = قائمة حزم Debian غير موجودة. تحقق من التحديثات أولًا.
store-driver-removes-needed = سيؤدي إلى إزالة { $name } الذي يحتاجه الحاسوب.
store-driver-changes-needed = يحتاج إلى إصدار أحدث من { $name }. حدّث الحاسوب أولًا.
store-driver-replaces = يحل محل { $name }.
store-driver-downgrade = سيثبّت إصدارات أقدم من بعض الحزم.
store-driver-elsewhere = يحتاج إلى { $name }، وهو ليس من Debian.
store-driver-overwrites = سيكتب فوق { $file }.
store-driver-diverts = ينحّي ملفات حزمة أخرى جانبًا.
store-driver-apt = لا يمكن تثبيته: { $why }
store-driver-not-regular = تعذّر تسليم الملف.
store-driver-too-big = الحزمة أكبر من اللازم.
store-driver-not-same = الملف ليس الملف المعروض.
store-driver-snapshot-failed = تعذّر أخذ اللقطة.
store-driver-failed = لم يُثبَّت { $name }، وقد أُزيل من جديد.
store-driver-build = تعذّر بناء برنامج التشغيل لهذا الحاسوب، لذا أُزيل من جديد.
store-driver-stuck = ثُبّت { $name } جزئيًا فقط. ألغِ تثبيته من المثبتة.
store-driver-diverted = نحّى { $name } ملفات النظام جانبًا، لذا أُزيل من جديد.
store-driver-not-listed = لم يُثبَّت ذلك من ملف.
store-driver-other-version = تغيّر الإصدار المثبت، لذا لم تجرِ إزالته.
store-driver-takes-more = ستؤدي إزالته إلى إزالة { $name } أيضًا.
store-driver-left = أخفقت خطوات الإزالة الخاصة به وجرى تخطيها. قد تبقى بعض ملفاته.
polkit-step-driver-take = قراءة حزمة برنامج تشغيل
polkit-step-driver-install = تثبيت { $name } للحاسوب كله من { $file } ({ $code })
polkit-step-driver-remove = إلغاء تثبيت { $name } من الحاسوب كله
store-driver-snapshot-name = قبل تثبيت { $name }
