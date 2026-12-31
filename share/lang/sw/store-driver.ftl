store-driver-head = { $name } ina kiendeshi au huduma ya usuli, kwa hiyo haiwezi kuendeshwa ndani ya sandbox.
store-driver-install = Sakinisha
store-driver-ask = Sakinisha { $name } kwa kompyuta nzima?
store-driver-warning-driver = Ina kiendeshi, kwa hiyo haiwezi kuendeshwa ndani ya sandbox. Inakuwa sehemu ya mfumo na inaweza kusoma, kubadilisha na kufuta kila kitu kwenye kompyuta hii. Kiendeshi chenye hitilafu kinaweza kuzuia kompyuta kuwaka.
store-driver-warning-service = Ina huduma ya usuli, kwa hiyo haiwezi kuendeshwa ndani ya sandbox. Inakuwa sehemu ya mfumo na inaweza kusoma, kubadilisha na kufuta kila kitu kwenye kompyuta hii.
store-driver-warning-both = Ina kiendeshi na huduma ya usuli, kwa hiyo haiwezi kuendeshwa ndani ya sandbox. Inakuwa sehemu ya mfumo na inaweza kusoma, kubadilisha na kufuta kila kitu kwenye kompyuta hii. Kiendeshi chenye hitilafu kinaweza kuzuia kompyuta kuwaka.
store-driver-row-file = Faili
store-driver-row-holds = Ina
store-driver-row-also = Pia husakinisha
store-driver-row-removes = Huondoa
store-driver-row-snapshot = Kijipicha
store-driver-row-updates = Masasisho
store-driver-updates-none = Hakuna
store-driver-updates-source = Kutoka chanzo chake
store-driver-also =
    { $count ->
        [0] Hakuna kitu
        [one] Kifurushi { $count } kutoka Debian
       *[other] Vifurushi { $count } kutoka Debian
    }
store-driver-nothing = Hakuna kitu
store-driver-snapshot-made = Hutengenezwa kwanza
store-driver-snapshot-none = Hakipatikani
store-driver-holds-driver = Kiendeshi
store-driver-holds-service = Huduma ya usuli
store-driver-holds-startup = Hati za kuanzisha
store-driver-holds-kernel = Sehemu ya kernel
store-driver-holds-source = Chanzo cha programu
store-driver-holds-key = Ufunguo wa kusaini
store-driver-holds-setuid = Programu ya msimamizi: { $file }
store-driver-holds-sudo = Sheria ya sudo: { $file }
store-driver-holds-polkit = Sheria ya ruhusa: { $file }
store-driver-holds-cron = Kazi iliyoratibiwa: { $file }
store-driver-holds-more = { $count } zaidi
store-driver-cancel = Ghairi
store-driver-go = Sakinisha
store-driver-reading = Inasoma kifurushi…
store-driver-installing = Inasakinisha
store-driver-installed = { $name } imesakinishwa kwa kompyuta nzima.
store-driver-restart = Anzisha upya ili kumalizia.
store-driver-secure-key = Secure Boot ikiwa imewashwa, kiendeshi hiki hakitapakiwa hadi ufunguo wa viendeshi wa kompyuta hii uidhinishwe.
store-driver-secure-module = Secure Boot ikiwa imewashwa, huenda kiendeshi hiki kisipakiwe.
store-driver-no-snapshot = Imeshindwa kutengeneza kijipicha. Sakinisha bila hicho?
store-driver-changed = Usakinishaji umebadilika. Ukague tena.
store-driver-row-driver = Kiendeshi, kwa kompyuta nzima
store-driver-row-service = Huduma, kwa kompyuta nzima
store-driver-row-both = Kiendeshi na huduma, kwa kompyuta nzima
store-driver-row-half = Haijakamilika
store-driver-uninstall = Ondoa programu
store-driver-stays = Itabaki: { $what }
store-driver-stays-headers = Vichwa vya Linux
store-driver-removed = Imeondolewa: { $what }
store-driver-un-ask = Ondoa { $name }?
store-driver-un-driver =
    { $count ->
        [0] Kiendeshi kinaondolewa. Baadaye kompyuta inahitaji kuanzishwa upya.
        [one] Kiendeshi na kifurushi { $count } kilichosakinishwa nacho vinaondolewa. Baadaye kompyuta inahitaji kuanzishwa upya.
       *[other] Kiendeshi na vifurushi { $count } vilivyosakinishwa nacho vinaondolewa. Baadaye kompyuta inahitaji kuanzishwa upya.
    }
store-driver-un-both =
    { $count ->
        [0] Kiendeshi na huduma yake ya usuli vinaondolewa. Baadaye kompyuta inahitaji kuanzishwa upya.
        [one] Kiendeshi, huduma yake ya usuli na kifurushi { $count } kilichosakinishwa nacho vinaondolewa. Baadaye kompyuta inahitaji kuanzishwa upya.
       *[other] Kiendeshi, huduma yake ya usuli na vifurushi { $count } vilivyosakinishwa nacho vinaondolewa. Baadaye kompyuta inahitaji kuanzishwa upya.
    }
store-driver-un-service =
    { $count ->
        [0] Huduma ya usuli inaondolewa.
        [one] Huduma ya usuli na kifurushi { $count } kilichosakinishwa nayo vinaondolewa.
       *[other] Huduma ya usuli na vifurushi { $count } vilivyosakinishwa nayo vinaondolewa.
    }
store-driver-not-offered = Faili haina kiendeshi wala huduma ya usuli.
store-driver-unreadable = Kifurushi hakikuweza kusomwa.
store-driver-bad-path = Kifurushi kina njia ya faili inayoelekea nje ya mahali pake.
store-driver-arch = Kifurushi ni cha kompyuta za { $arch }.
store-driver-trindle = Kifurushi ni sehemu ya Trindle.
store-driver-essential = Kifurushi kinajitaja kuwa cha lazima.
store-driver-debian-name = Debian ina kifurushi kinachoitwa { $name }.
store-driver-no-lists = Orodha ya vifurushi vya Debian haipo. Angalia masasisho kwanza.
store-driver-removes-needed = Ingeondoa { $name }, ambayo kompyuta inahitaji.
store-driver-changes-needed = Inahitaji { $name } mpya zaidi. Sasisha kompyuta kwanza.
store-driver-replaces = Inachukua nafasi ya { $name }.
store-driver-downgrade = Ingesakinisha matoleo ya zamani zaidi ya vifurushi.
store-driver-elsewhere = Inahitaji { $name }, ambayo haitoki Debian.
store-driver-overwrites = Ingeandika juu ya { $file }.
store-driver-diverts = Inasogeza kando faili za kifurushi kingine.
store-driver-apt = Haiwezi kusakinishwa: { $why }
store-driver-not-regular = Faili haikuweza kukabidhiwa.
store-driver-too-big = Kifurushi ni kikubwa mno.
store-driver-not-same = Faili si ile iliyoonyeshwa.
store-driver-snapshot-failed = Imeshindwa kutengeneza kijipicha.
store-driver-failed = { $name } haikusakinishwa, na imeondolewa tena.
store-driver-build = Kiendeshi hakikuweza kujengwa kwa kompyuta hii, kwa hiyo kimeondolewa tena.
store-driver-stuck = { $name } imesakinishwa kwa sehemu tu. Iondoe kutoka Zilizosakinishwa.
store-driver-diverted = { $name } ilisogeza kando faili za mfumo, kwa hiyo imeondolewa tena.
store-driver-not-listed = Hiyo haikusakinishwa kutoka kwenye faili.
store-driver-other-version = Toleo lililosakinishwa limebadilika, kwa hiyo halikuondolewa.
store-driver-takes-more = Kuiondoa kungeondoa pia { $name }.
store-driver-left = Hatua zake zenyewe za kuondoa zilishindwa na zikarukwa. Baadhi ya faili zake huenda zikabaki.
polkit-step-driver-take = Kusoma kifurushi cha kiendeshi
polkit-step-driver-install = Sakinisha { $name } kwa kompyuta nzima kutoka { $file } ({ $code })
polkit-step-driver-remove = Ondoa { $name } kutoka kompyuta nzima
store-driver-snapshot-name = Kabla ya kusakinisha { $name }
