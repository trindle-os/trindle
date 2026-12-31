# machine translated (Swahili), not yet reviewed by a person.

# Name of the installer's window (what the window list and a screen reader call it).
installer-window-title = Sakinisha { $name }

# Name of the first stop on the line the mark rolls along, the welcome page.
installer-stop-welcome = Karibu

# Name of the second stop on that line, the page where the disk is chosen.
installer-stop-disk = Diski

# Name of the third stop on that line, the page about encrypting the disk.
installer-stop-privacy = Faragha

# Name of the fourth stop on that line, the page for the disk password.
installer-stop-password = Nenosiri

# Name of the fifth stop on that line, the page about the person.
installer-stop-you = Akaunti

# Name of the sixth stop on that line, the page that says what is about to happen.
installer-stop-ready = Tayari

# Name of the seventh stop on that line, shown while the install runs.
installer-stop-installing = Inasakinisha

# Name of the last stop on that line, shown when the install is done.
installer-stop-done = Imekamilika

# Foot of the install page, before the helper has said what it is doing.
installer-getting-ready = Inajiandaa

# Red line at the foot when the installer's helper could not be started.
installer-no-start = Imeshindwa kuanzisha kisakinishi: { $why }

# Written to the error output when the plan sent to the helper could not be read.
installer-plan-unreadable = Imeshindwa kusoma mpango.

# Written to the error output when the plan sent to the helper could not be read, with the reason.
installer-plan-unreadable-why = Imeshindwa kusoma mpango: { $why }

# Red line at the foot when the helper stopped without saying why.
installer-stopped = Usakinishaji umesimama. Hakuna kingine kilichoandikwa.

# Name of the round button at the foot that goes back a page.
installer-back = Rudi nyuma

# Name of the main button at the foot that goes to the next page.
installer-next = Endelea

# Name of the main button at the foot of the Ready page that starts the install.
installer-install = Sakinisha

# Name of the main button at the foot of the last page that restarts the computer.
installer-restart = Anzisha upya sasa

# Beside the keyboard test box on the first page.
installer-try-keyboard = Jaribu kibodi

# Name of the box on the first page where the person types to try the keyboard.
installer-try-keyboard-box = Andika kujaribu kibodi

# Note beside Install after one press, when the second press writes beside another system.
installer-arm = Bofya tena ili kusakinisha

# Note beside Install after one press, when the second press erases a whole disk.
# SAFETY: needs a human review before it ships
installer-arm-erase = Bofya tena ili kufuta na kusakinisha

# Note beside Next on the first page while no language is chosen.
installer-missing-language = Chagua lugha
# Note beside Next on the first page while Trindle's language is not chosen.
installer-missing-trindle-language = Chagua lugha ya Trindle

# Note beside Next on the first page while no keyboard is chosen.
installer-missing-keyboard = Chagua kibodi

# Note beside Next on the first page while no time zone is chosen.
installer-missing-time = Weka ukanda wa saa

# Note beside Next on the disk page while no disk is chosen.
installer-missing-disk = Chagua diski

# Note beside Next on the disk page while the disks are read again, after one turned out not to be the disk shown.
installer-disks-rereading = Inasoma hifadhi tena

# Note beside Next on the disk password page while no password has been typed twice.
installer-missing-disk-password = Andika nenosiri lilelile la diski mara mbili

# Note beside Next on the account page while the sign-in name is not good.
installer-missing-username = Andika jina la kuingia

# Note beside Next on the account page while the computer's name is not good.
installer-missing-hostname = Weka jina la kompyuta

# Note beside Next on the account page while no password has been typed twice.
installer-missing-password = Andika nenosiri mara mbili

# Note beside Next on the account page while neither Ring nor Bar is chosen.
installer-missing-ring-or-bar = Chagua pete au upau

installer-flatpak-no-browser = Hakuna kivinjari cha wavuti kitakachosakinishwa

# Title of the first page.
installer-welcome-title = Karibu kwenye { $name }

# Head of the card for choosing the computer's language (dates, spelling, other programs), and the name of its search box.
installer-language = Lugha
# Head of the card for choosing the language of Trindle's own words (only those Trindle has), and the name of its search box.
installer-trindle-language = Lugha ya Trindle

# Head of the card for choosing the keyboard, and the name of its search box.
installer-keyboard = Kibodi

# Head of the card for choosing the time zone, and the name of its search box.
installer-time = Saa

# Under a card's head while nothing has been chosen in its list.
installer-select = Chagua

# Title of the disk page.
installer-disks-title = Diski ya { $name }

# Sentence under the title of the disk page.
installer-disks-help = Hubadilisha kila kitu kwenye diski iliyochaguliwa, isipokuwa kusakinisha kando ya kilichopo kumechaguliwa.

# Shown when the chosen disk is too small for the install.
installer-disks-none = Trindle haikupata diski kubwa ya kutosha. Inahitaji GB 20.

# Name and words of the choice to erase a whole disk.
installer-disks-whole = Futa diski nzima

# Name and words of the choice to keep a partition and share the disk; it says which one.
installer-disks-share = Shiriki diski na { $what }

# Under the slider that decides how much of a shared partition is kept: the size each side gets.
installer-disks-split = Kwa kilichopo sasa: { $kept }. Kwa Trindle: { $mine }

# A partition or disk with its size, such as the name of a disk and how big it is.
installer-named-size = { $name }, { $size }

# Name of a partition with nothing on it.
installer-empty-space = Nafasi tupu

# Names run together in a list, the last one after the word and.
installer-list-and = { $rest } na { $last }

# Under a disk's name: what is on it.
installer-disk-has = Ina { $list }

# Under a disk's name: what is on it, when it is encrypted.
installer-disk-has-encrypted = Ina { $list }, imefungwa kwa usimbaji fiche

# Under a disk's name: it holds an encrypted system Trindle cannot read.
installer-disk-has-encrypted-system = Ina mfumo uliosimbwa

# Under a disk's name: there is nothing on it.
installer-disk-empty = Tupu

# Under a disk's name: it holds files but no system Trindle knows.
installer-disk-has-files = Ina faili, lakini hakuna mfumo ambao Trindle inautambua

# Head of the card with the choice about a swap file, with the size of this computer's memory.
installer-swap-title = Faili ya swap, GB { $gb }

# Name of the switch that makes a swap file.
installer-swap-switch = Tengeneza faili ya swap

# Name of the card on the account page that asks whether to put Flatpak on; Yes and No follow it. Nothing is chosen at first.
installer-flatpak = Sakinisha Flatpak

# The two answers to that card's question.
installer-flatpak-yes = Ndiyo
installer-flatpak-no = Hapana

# An answer's whole name for a screen reader, for either question on the account page: { $question } is the card's name, { $answer } is Yes or No.
installer-answer-said = { $question }: { $answer }

# Under the swap file's head when Secure Boot is on.
installer-swap-secure-boot = Secure Boot imewashwa, kwa hiyo hibernate haiwezekani, lakini faili ya swap bado husaidia kumbukumbu inapopungua. Hutengenezwa tu ikiwa diski ina nafasi nyingi.

# Title of the page about encrypting the disk.
installer-privacy-title = Usimbaji fiche wa diski

# Head of the card with the three choices.
installer-privacy-locked = Kufuli ya diski

# Name and words of the choice not to encrypt the disk.
installer-privacy-none = Usisimbe

# Name and words of the choice to encrypt the disk with a password typed at start-up.
installer-privacy-password = Simba, omba nenosiri wakati wa kuanza

# Name and words of the choice to encrypt the disk and let the computer's TPM chip unlock it.
installer-privacy-chip-choice = Simba, fungua kwa chipu ya TPM

# Head of the card about the TPM chip.
installer-privacy-about = Chipu ya TPM

# In the card about the chip, on a computer that has one.
installer-privacy-chip = Kompyuta ina chipu ya TPM. Kuanza kwa kwanza baada ya kusakinisha huomba nenosiri mara moja wakati chipu inaandaliwa. Baada ya hapo chipu hufungua diski. Hifadhi nenosiri. Linahitajika ikiwa chipu itabadilishwa au diski ikihamishiwa kompyuta nyingine.

# In the card about the chip, on a computer that has none Trindle can use.
installer-privacy-no-chip = Kompyuta haina chipu ya TPM ambayo Trindle inaweza kutumia, kwa hiyo nenosiri huombwa kila inapoanza.

# Title of the disk password page.
installer-disk-title = Nenosiri la diski

# Head of the card with the disk password boxes, and the name of the first box.
installer-disk-password = Nenosiri la diski

# Name of the round button that makes up a passphrase.
installer-disk-suggest = Pendekeza kifungu cha siri

# Label and name of the second box of a password, where it is typed again.
installer-same-again = Rudia nenosiri

# Red line under the password boxes when the two do not match.
# SAFETY: needs a human review before it ships
installer-mismatch = Manenosiri hayo mawili hayalingani.

# Head of the card that tells the person to write the password down.
installer-disk-write-down = Nakala ya karatasi

# Words in that card.
installer-disk-write-down-text = Andika nenosiri kwenye karatasi na uliweke mahali salama, mbali na kompyuta. Bila hilo, hakuna anayeweza kufungua diski kamwe. Hakuna njia ya kurudi ndani. Kifungu cha siri chenye maneno manne ya kawaida ni rahisi kuandika na kigumu kubashiri.

# Title of the account page.
installer-you-title = Akaunti ya mtumiaji

# Head of the card with the name boxes.
installer-account = Majina

# Label and name of the box for the person's name.
installer-your-name = Jina kamili

# Grey example words in the empty Full name, Login name and Computer name boxes: a made-up person's name, then a login name in a-z.
installer-your-name-example = Juma Hamisi
installer-user-name-example = juma
installer-host-name-example = laptop

# Label and name of the box for the sign-in name.
installer-user-name = Jina la kuingia

# Label and name of the box for the computer's name.
installer-host-name = Jina la kompyuta

# Head of the card with the password boxes.
installer-your-password = Nenosiri

# Label and name of the first password box.
# SAFETY: needs a human review before it ships
installer-password = Nenosiri

# Label of the strength meter and the name a screen reader gives it.
installer-strength = Uimara wa nenosiri

# Red line under the account boxes: the sign-in name is empty.
installer-user-needed = Andika jina la kuingia.

# Red line under the account boxes: a name is too long.
installer-name-too-long = Jina hilo ni refu mno.

# Red line under the account boxes: the sign-in name does not start with a small letter.
installer-user-start = Anza kwa herufi a-z.

# Red line under the account boxes: the sign-in name uses letters it may not.
installer-user-letters = Tumia a-z, 0-9, - na _ tu.

# Red line under the account boxes: the sign-in name belongs to the system.
installer-user-taken = Mfumo tayari unatumia jina hilo.

# Red line under the account boxes: the computer's name is empty.
installer-host-needed = Ipe kompyuta jina.

# Red line under the account boxes: the computer's name uses letters it may not.
installer-host-letters = Tumia herufi, tarakimu na - tu.

# Under the strength meter: how long a computer would take to guess the password, when it is at once.
installer-guess-now = Hubashiriwa papo hapo.

# Under the strength meter: how long a computer would take to guess the password, in minutes.
installer-guess-minutes =
    { $n ->
        [one] Hubashiriwa kwa takriban dakika { $n }.
       *[other] Hubashiriwa kwa takriban dakika { $n }.
    }

# Under the strength meter: how long a computer would take to guess the password, in hours.
installer-guess-hours =
    { $n ->
        [one] Hubashiriwa kwa takriban saa { $n }.
       *[other] Hubashiriwa kwa takriban saa { $n }.
    }

# Under the strength meter: how long a computer would take to guess the password, in days.
installer-guess-days =
    { $n ->
        [one] Hubashiriwa kwa takriban siku { $n }.
       *[other] Hubashiriwa kwa takriban siku { $n }.
    }

# Under the strength meter: how long a computer would take to guess the password, in years.
installer-guess-years =
    { $n ->
        [one] Kubashiri kungechukua takriban mwaka { $n }.
       *[other] Kubashiri kungechukua takriban miaka { $n }.
    }

# Under the strength meter: the password is too strong to guess in any time worth saying.
installer-guess-never = Kubashiri kungechukua muda mrefu kuliko historia yote iliyorekodiwa.

# Title of the Ready page.
installer-ready-title = Tayari kusakinisha

# Head of the card about security updates.
installer-ready-security = Masasisho ya usalama

# In the card about security updates.
installer-ready-security-text = { $name } husakinisha marekebisho ya usalama ya Debian kila siku. Zima kwenye Mipangilio, Kuhusu kompyuta.
installer-ready-notice = Programu huria ya chanzo huria chini ya GNU GPL toleo la 3, bila dhamana.

# Sentence under the title when a whole disk will be replaced.
# SAFETY: needs a human review before it ships
installer-ready-replaced = Kila kitu kilicho kwenye { $disk } kitabadilishwa.

# Sentence under the title when the install goes beside what is there.
installer-ready-kept = Kila kitu kilicho kwenye { $part } kinabaki, lakini kihifadhi nakala kwanza. Umeme ukikatika wakati inapunguzwa ukubwa, faili zinaweza kupotea.

# Sentence under the title when no disk has been chosen.
installer-ready-none = Hakuna diski iliyochaguliwa

# Name of a row in the list: the whole disk will be used.
installer-ready-whole = { $disk } yote

# Words of that row.
# SAFETY: needs a human review before it ships
installer-ready-whole-text = Kila kitu kilicho juu yake kinabadilishwa na { $name }.

# Name of a row in the list: the install goes beside a partition.
installer-ready-beside = Kando ya { $part }

# Words of that row.
installer-ready-beside-text = { $part } inapungua hadi { $size }, na { $name } inasakinishwa kwenye nafasi inayoachwa wazi.

# Name of a row in the list when no disk is chosen.
installer-ready-no-disk = Hakuna diski

# Words of that row.
installer-ready-no-disk-text = Chagua diski.

# Name of a row in the list: the disk will not be encrypted.
# SAFETY: needs a human review before it ships
installer-ready-plain = Haijasimbwa

# Words of that row.
# SAFETY: needs a human review before it ships
installer-ready-plain-text = Yeyote atakayeitoa diski anaweza kuisoma.

# Name of a row in the list: the disk will be encrypted.
installer-ready-locked = Imesimbwa

# Words of that row when a password is typed at each start.
installer-ready-locked-password = Nenosiri huandikwa kila kompyuta inapoanza.

# Words of that row when the TPM chip unlocks the disk.
installer-ready-locked-chip = Nenosiri huandikwa mara moja, kisha chipu ya TPM hufungua diski.

# Added to the end of the disk's row on the last page when a swap file is to be made, with its size in GB.
installer-ready-swap = Pamoja na faili ya swap ya GB { $gb }.

# Under the choice to let the TPM chip unlock the disk, on a computer with no usable chip.
installer-privacy-chip-off = Inahitaji chipu ya TPM ambayo Trindle inaweza kutumia.

# In the card about the chip when the disk is not being encrypted, on a computer that has a chip.
installer-privacy-chip-none = Kompyuta ina chipu ya TPM, inayoweza kufungua diski iliyosimbwa.

# In the card about the chip when the disk is not being encrypted, on a computer with no chip Trindle can use.
installer-privacy-no-chip-none = Kompyuta haina chipu ya TPM ambayo Trindle inaweza kutumia.

# Words of the language row: Trindle's language (its own name), the keyboard and the time zone chosen.
installer-ready-language = Trindle kwa { $trindle }, kibodi { $keyboard }, saa { $zone }.

# Title of the page shown while the install runs.
installer-installing-title = Inasakinisha { $name }

# Head of the card that holds the short tour.
installer-tour = Ziara fupi

# Title of the last page.
installer-done-title = { $name } imesakinishwa

# Head of the card that repeats the warning about the disk password.
installer-done-keep = Nenosiri la diski

# In that card when the TPM chip unlocks the disk.
installer-keep-chip = Diski imesimbwa. Kuanza kwa kwanza huomba nenosiri la diski mara moja wakati chipu inaandaliwa, kisha diski hujifungua yenyewe. Andika nenosiri kwenye karatasi na ulihifadhi mahali salama, mbali na kompyuta. Bila hilo, hakuna anayeweza kufungua diski kamwe.

# In that card when the password is typed at each start.
installer-keep-password = Diski imesimbwa. Kama bado, andika nenosiri la diski kwenye karatasi na ulihifadhi mahali salama, mbali na kompyuta. Bila hilo, hakuna anayeweza kufungua diski kamwe.

# Title of the first slide.
installer-slide-ring = Kila kitu katika duara moja
# Title of the first slide.
# Shown instead of installer-slide-ring when the desktop has the bar.
installer-slide-ring-bar = Kila kitu katika menyu moja

# Words of the first slide.
installer-slide-ring-text = Sogeza kielekezi hadi ukingo wa skrini na ubofye kufungua duara. Programu ziko kwenye ukingo wa nje, na saa na swichi ziko katikati.
# Words of the first slide.
# Shown instead of installer-slide-ring-text when the desktop has the bar.
installer-slide-ring-text-bar = Bonyeza kitufe kilicho upande wa kushoto wa upau, au kitufe cha Super, kufungua menyu. Programu ziko kwenye menyu, pamoja na vitelezi vya sauti na mwangaza na swichi zilizo kando yake.

# Title of the second slide.
installer-slide-snapshots = Tengua sasisho baya

# Words of the second slide.
installer-slide-snapshots-text = Trindle huchukua snapshot ya mfumo kabla na baada ya kila badiliko la programu. Rudisha mfumo kwenye yoyote kati yake kwenye Mipangilio, au kutoka kwenye menyu ya kuwasha kompyuta isipoanza.

# Title of the third slide.
installer-slide-apps = Programu zisizokusumbua

# Words of the third slide.
installer-slide-apps-text = Programu za Flathub, programu za Debian yenyewe, AppImage na vyanzo vya programu vyote viko mahali pamoja, pamoja na nakala rudufu zinazoweza kubebwa hadi kompyuta nyingine.

# Title of the fourth slide.
installer-slide-yours = Ibinafsishe

# Words of the fourth slide.
installer-slide-yours-text = Chagua nuru au giza, chagua sauti, na tumia ubao wa kunakili unaokumbuka kilichonakiliwa.

# Title of the fifth slide.
installer-slide-small = Ndogo na tulivu

# Words of the fifth slide.
installer-slide-small-text = Eneo-kazi hutumia kumbukumbu kidogo na huanza kwa sekunde chache, hivyo kompyuta ya zamani huhisi mpya tena.

# Title of the tour slide about the ring.
installer-tour-ring = Duara ndilo eneo-kazi lote

# Note on the ring picture, at the corner of the screen.
installer-tour-ring-corner = Bofya kwenye ukingo wa skrini na duara hufunguka

# Note on the ring picture, at the time.
installer-tour-ring-time = Saa na tarehe ziko katikati

# Note on the ring picture, at the programs.
installer-tour-ring-programs = Programu ziko kwenye ukingo wa nje

# Note on the ring picture, at the switches.
installer-tour-ring-switches = Swichi za sauti, skrini, programu zote, kuzuia kulala na kuzima

# Title of the tour slide about Settings.
installer-tour-settings = Mipangilio, kwa maneno rahisi

# Note on the Settings picture, at Network.
installer-tour-settings-network = Jiunge na mtandao wa Wi-Fi kwenye Mtandao

# Note on the Settings picture, at the light or dark choice.
installer-tour-settings-dark = Nuru au giza, wakati wowote

# Note on the Settings picture, at the colours.
installer-tour-settings-colours = Rangi ishirini, au andika nyingine

# Title of the tour slide about Apps.
installer-tour-apps = Programu, kwa kila kitu kingine

# Note on the Apps picture, at the list.
installer-tour-apps-many = Maelfu ya programu za bure, kutoka Flathub na Debian

# Note on the Apps picture, at updates.
installer-tour-apps-updates = Masasisho ya kila kitu, ikiwemo Trindle yenyewe

# Title of the tour slide about voice control.
installer-tour-voice = Ongea na kompyuta

# Note on the voice picture, at where voice control lives.
installer-tour-voice-where = Udhibiti wa sauti uko kwenye Mipangilio, kisha Pete
# Note on the voice picture, at where voice control lives.
# Shown instead of installer-tour-voice-where when the desktop has the bar.
installer-tour-voice-where-bar = Udhibiti wa sauti uko kwenye Mipangilio, kisha Upau

# Note on the voice picture, at the button that adds voice.
installer-tour-voice-add = Bonyeza Ongeza udhibiti kwa sauti mara moja. Upakuaji ni takriban MB 150 na huchukua dakika chache

# Note on the voice picture, about what to say.
installer-tour-voice-say = Kisha gusa katikati ya duara na useme jina la programu, “sauti juu”, au “mipangilio ya Wi-Fi”
# Note on the voice picture, about what to say.
# Shown instead of installer-tour-voice-say when the desktop has the bar.
installer-tour-voice-say-bar = Kisha bonyeza na ushikilie kitufe cha menyu na useme jina la programu, “sauti juu”, au “mipangilio ya Wi-Fi”

# Note on the voice picture, about where speech is understood.
installer-tour-voice-private = Usemi huelewekwa kwenye kompyuta na hautumwi popote pengine kamwe

# Title of the tour slide about snapshots.
installer-tour-snapshots = Rudi kabla ya badiliko

# Note on the snapshots picture, about when a snapshot is taken.
installer-tour-snapshots-before = Trindle huchukua picha ya mfumo kabla ya kila sasisho

# Note on the snapshots picture, about going back.
installer-tour-snapshots-back = Kitu kikiharibika, rudi nyuma kutoka kwenye menyu ya kuwasha

# Name of the picture of the ring, and the head of its card.
installer-live-caption = Duara, lenye kila kitu ndani yake
# Name of the picture of the bar with its menu open, and the head of its card, when the bar is chosen.
installer-live-caption-bar = Upau, pamoja na menyu yake

# Head of the card with the three first things to do.
installer-live-begin = Kuanza

# Name of the first thing to do.
installer-live-open = Fungua duara
# Name of the first thing to do when the bar is chosen: its menu.
installer-live-open-bar = Fungua menyu

# Name of the second thing to do.
installer-live-speak = Tumia udhibiti kwa sauti

# Name of the third thing to do.
installer-live-tab = Vyote kwenye duara
# Name of the third thing to do when the bar is chosen.
installer-live-tab-bar = Vyote kwenye menyu

# The choice of the dark look.
installer-live-dark = Giza

# The choice of the light look.
installer-live-light = Nuru

# Name the screen reader gives to the choice between dark and light.
installer-live-look = Nuru au giza

# Name of the round button that closes this window and, with the ring, opens it.
installer-live-around = Tazama kwanza

# Name of the main button that opens the installer.
installer-live-install = Sakinisha { $name }

# Foot of the install page while room is made on the disk.
installer-step-room = Inagawanya diski

# Foot of the install page while the disk is prepared.
installer-step-prepare = Inaandaa diski

# Foot of the install page while a place is made beside another system.
installer-step-place = Inaunda sehemu za diski za Trindle

# Foot of the install page while the disk is looked at.
installer-step-check = Inakagua kilichopo tayari kwenye diski

# Foot of the install page while another system is made smaller.
installer-step-smaller = Inapunguza ukubwa wa mfumo mwingine

# Foot of the install page while the disk is encrypted.
installer-step-lock = Inasimba diski

# Foot of the install page while the TPM chip is set up.
installer-step-chip = Inaweka chipu ya TPM

# Foot of the install page while the system is copied.
installer-step-copy = Inanakili Trindle kwenye diski

# Foot of the install page while settings are written.
installer-step-settings = Inaandika mipangilio

# Foot of the install page while the person's account is made.
installer-step-account = Inatengeneza akaunti

# Foot of the install page while the stick's own parts are taken out.
installer-step-live-parts = Inaondoa faili zinazohitajika tu kwenye USB

# Foot of the install page while Flatpak is put in from the stick, when it was chosen.
installer-step-flatpak = Inaongeza Flatpak

# Foot of the install page while the start-up files are made.
installer-step-startup = Inatengeneza faili za kuanzia

# Foot of the install page while the boot menu is set up.
installer-step-boot = Inaweka menyu ya kuwasha

# Foot of the install page while snapshots are set up.
installer-step-snapshots = Inaweka picha za mfumo (snapshots)

# Foot of the install page at the very end.
installer-step-finishing = Inamalizia

# Red line at the foot: a program the installer runs could not start.
installer-run-no-start = { $program } haikuweza kuanza: { $why }

# Red line at the foot: a program the installer runs did not finish.
installer-run-failed = { $program } haikumaliza. { $why }

# Red line at the foot: a file could not be written.
installer-write-failed = Imeshindwa kuandika { $path }: { $why }

# Red line at the foot: something given as a disk is not one.
installer-not-a-disk = { $dev } si diski.

# Red line at the foot: something given as a disk is not on this computer.
installer-not-a-disk-here = { $dev } si diski.

# Red line at the foot: no disk was chosen.
installer-no-disk-chosen = Hakuna diski iliyochaguliwa.

# Red line at the foot: the sign-in name cannot be used.
installer-bad-username = Jina hilo la kuingia haliwezi kutumiwa na Trindle.

# Red line at the foot: the computer's name cannot be used.
installer-bad-hostname = Jina hilo la kompyuta haliwezi kutumiwa na Trindle.

# Red line at the foot: the language cannot be used.
installer-bad-language = Lugha hiyo haiwezi kutumiwa na Trindle.

# Red line at the foot: the keyboard cannot be used.
installer-bad-keyboard = Kibodi hiyo haiwezi kutumiwa na Trindle.

# Red line at the foot: the time zone cannot be used.
installer-bad-timezone = Ukanda huo wa saa hauwezi kutumiwa na Trindle.

# Red line at the foot: the person's name has something that cannot be written.
installer-bad-fullname = Jina hilo lina herufi ambayo Trindle haiwezi kutumia.

# Red line at the foot: a password has a line break in it.
# SAFETY: needs a human review before it ships
installer-bad-password = Nenosiri haliwezi kuwa na mstari mpya.

# Red line at the foot: the second half of the installer was not started as root.
installer-needs-root = Sehemu ya pili ya kisakinishi inahitaji kuendeshwa kama root.

# Red line at the foot: there is no boot partition to share.
installer-no-boot-partition = Diski haina kizigeu cha kuwasha cha kushiriki, kwa hiyo Trindle haiwezi kusakinishwa kando ya kilichopo juu yake.

# Red line at the foot: the partition just made cannot be found.
installer-new-part-missing = Trindle haikupata kizigeu kipya.

# Red line at the foot: the size of a partition cannot be read.
installer-size-unreadable = Imeshindwa kusoma ukubwa wa { $part }.

# Red line at the foot: a partition of this kind cannot be made smaller.
installer-cannot-shrink = Trindle haiwezi kupunguza ukubwa wa vizigeu vya { $fs }.

# Red line at the foot: a partition of a kind that is not known cannot be made smaller.
installer-cannot-shrink-unknown = Trindle haiwezi kupunguza ukubwa wa kizigeu cha aina isiyojulikana.

# Red line at the foot: encrypting needs a password and there is none.
installer-disk-password-needed = Nenosiri linahitajika ili kusimba diski.
# Red line under the disk password boxes, and at the foot: with the chip and PIN, a password of 4 to 12 digits would be taken for the PIN at start-up.
installer-disk-password-like-pin = Nenosiri la tarakimu 4 hadi 12 pekee litasomwa kama PIN.

# Red line at the foot: the copy of the system could not start.
installer-copy-no-start = Imeshindwa kunakili mfumo: { $why }

# Red line at the foot: the copy of the system failed.
installer-copy-failed = Imeshindwa kunakili mfumo. { $why }

# Red line at the foot: there is not enough room for a swap file.
installer-swap-no-room = Hakuna nafasi ya kutosha ya faili ya swap.

# Under the swap file switch when the chosen disk or space is too small for one; the switch is then off and cannot be turned on.
installer-swap-too-small = Nafasi ni ndogo mno kwa faili ya swap.

# Red line at the foot: the swap file's place on the disk cannot be read.
installer-swap-unreadable = Trindle haikuweza kusoma mahali faili ya swap ilipo kwenye diski.

# Red line at the foot: the new partitions could not be named in the table of disks.
installer-fstab-unidentified = Trindle haikuweza kutambua vizigeu vipya.

# Red line at the foot: the time zone could not be set.
installer-timezone-failed = Imeshindwa kuweka ukanda wa saa: { $why }

# Red line at the foot: the boot menu could not be installed.
installer-boot-failed = Trindle haikuweza kusakinisha menyu ya kuwasha.

# Name of that button after one press, when a second press goes ahead.
installer-sure = Thibitisha usakinishaji

# Note on the ring picture, at the tab at the edge.
installer-tour-ring-foot = Ona kilicho wazi, tumia ubao wa kunakili, na uonyeshe eneo-kazi kwa kitufe kimoja

# Red line at the foot: the chosen disk is the stick Trindle started from.
installer-disk-is-stick = { $dev } ni kijiti ambacho Trindle inaendeshwa kutoka kwacho.

# Red words under the disk, back on the disk page: something on the chosen disk is mounted, swapped to or open.
installer-disk-in-use = { $dev } inatumika. Funga chochote kinachoitumia, kisha uchague diski tena.

# Said beside how far the install has got, once it has started.
installer-started = Inasakinisha

# The button that ends an install under way.
installer-halt = Simamisha

# Beside Stop after its first press.
installer-halt-sure = Kusimamisha usakinishaji? Yaliyokuwa kwenye diski tayari yamepotea.

# While an install is being stopped.
installer-halting = Inasimamisha

# When Stop could not let go of the disk.
installer-halt-stuck = Trindle haikuweza kuachilia diski. Washa kompyuta upya ujaribu tena.

# The copy is done and the person is still answering.
installer-step-waiting = Imenakiliwa. Inasubiri majibu.

installer-already-running = Kisakinishi kingine tayari kinafanya kazi.

# Shown beside the disabled Next button on the first page, and as the reason the install will not start, when the computer has under 1 GB of memory.
installer-memory-short = Trindle inahitaji angalau GB 1 ya kumbukumbu, na kompyuta ina kidogo kuliko hiyo.

# Shown beside the disabled Next button on the privacy page, and as the reason the install will not start, when the disk is to be encrypted on a computer that did not start by UEFI.
installer-lock-needs-uefi = Usimbaji fiche wa diski unahitaji kuanza kwa UEFI, ambako kompyuta haitumii.

# Red words when the Windows partition chosen to share the disk was hibernated or left in Windows' fast start-up; { $part } is the partition.
installer-windows-asleep = Windows kwenye { $part } ilikuwa imejihifadhi usingizini (hibernate) au kuzimwa kwa kuanza haraka. Kuipunguza ukubwa sasa kunaweza kupoteza faili zake. Washa Windows, chagua Anzisha upya, kisha jaribu tena.

# Red words on the last page when the snapshots could not be set up; { $why } is the reason.
installer-snapshots-failed = Trindle imesakinishwa, lakini haikuweza kusanidi picha za hali: { $why }

# Red words on the last page when the boot menu could not be made after setting up snapshots; { $why } is the reason.
installer-snapshots-menu-failed = Trindle imesakinishwa, lakini haikuweza kuweka picha za hali kwenye menyu ya kuwasha: { $why }

# Head of the card on the last page that lists what could not be done.
installer-done-problems = Si kila kitu kilisanidiwa

# Red line under the disk password boxes: the computer gave no random numbers, so no passphrase could be made.
installer-suggest-failed = Trindle haikuweza kutengeneza kifungu cha siri. Andika kimoja badala yake.

# Red words on the disk page: the disk was swapped for another after the list was read.
installer-disk-changed = { $dev } si diski iliyoonyeshwa. Chagua diski tena.

# Note under a disk, and the red line at the foot if it is tried anyway: the computer's firmware is 32-bit, which starts only one system by itself, so Trindle cannot share a disk there.
installer-whole-disk-only = Programu dhibiti ni ya biti 32, kwa hiyo Trindle inahitaji diski nzima.

# Red line at the foot: a disk with an old-style partition table cannot be shared with.
installer-no-gpt = { $dev } haitumii jedwali la vizigeu la GPT, kwa hiyo Trindle haiwezi kusakinishwa kando ya kilichopo juu yake.

# Red line at the foot: the boot partition on the disk is too small to share.
installer-boot-partition-small = Kizigeu cha kuwasha kwenye diski ni kidogo mno kushirikiwa, kwa hiyo Trindle haiwezi kusakinishwa kando ya kilichopo juu yake.

# Note on the last page: the swap file was not made, with why.
installer-swap-failed = Trindle imesakinishwa, lakini haikuweza kutengeneza faili ya swap: { $why }

# Red line at the foot: a partition's identity could not be read after it was made.
installer-uuid-missing = Trindle haikuweza kutambua { $dev } baada ya kuiandaa.

# Words on the last page: the disk that will be replaced, with what it holds.
installer-ready-replaced-known = Kila kitu kilicho kwenye { $disk } kitabadilishwa ({ $holds }).

# A disk named with its model and size, then its place such as /dev/sda.
installer-disk-named = { $what }, { $dev }

# Red line at the foot: a program the installer runs stopped before it had all it was given.
installer-run-stopped = { $program } ilisimama kabla ya kumaliza: { $why }

# Red words on the last page: the TPM chip could not be set up to open the disk, so the disk password is asked for at every start.
installer-chip-not-set-up = Chipu ya TPM haikuweza kuandaliwa, kwa hiyo diski huomba nenosiri lake kila kompyuta inapoanza.

# Red words on the last page: the keyboard for the disk password screen could not be set, so it may be the American one.
installer-start-keyboard-failed = Trindle imewekwa, lakini skrini ya nenosiri la diski inaweza kutumia kibodi ya Kimarekani.

# Red words on the last page: the login screen could not be switched on; { $why } is the reason.
installer-login-screen-failed = Trindle imewekwa, lakini haikuweza kuwasha skrini ya kuingia: { $why }

# Red words on the last page: Flatpak was chosen and could not be put in; { $why } is the reason. It can be switched on later in Apps.
installer-flatpak-failed = Trindle imesakinishwa, lakini Flatpak imeshindwa kuongezwa: { $why }

# Red words on the last page: Flatpak is on, but its parts could not be marked to go with it when it is switched off; { $why } is the reason.
installer-flatpak-parts-kept = Flatpak imeongezwa, lakini sehemu zake zitabaki ikizimwa: { $why }

# Red words on the last page: Trindle could not be set to take its own updates; { $why } is the reason.
installer-updates-held = Trindle imewekwa, lakini bado haitapokea masasisho yake yenyewe: { $why }

# Red words on the last page: daily snapshots of the home folder could not be switched on.
installer-home-snapshots-failed = Trindle imesakinishwa, lakini vijipicha vya kila siku vya folda ya nyumbani vimezimwa. Viwashe katika Mipangilio, Vijipicha vya mfumo.

# Red words on the last page: Trindle could not be added to the computer's own start-up list; { $why } is the reason.
installer-firmware-entry-failed = Trindle imewekwa, lakini haikuweza kujiongeza kwenye orodha ya kuanzisha ya kompyuta: { $why }

# Red line: the account the stick ran as could not be removed from the new system, so the install stopped.
installer-live-account-left = Imeshindwa kuondoa akaunti ya kijiti { $user } kwenye mfumo mpya.

# Under the swap file's switch when a size smaller than memory is chosen.
installer-swap-no-hibernate = Ndogo kuliko kumbukumbu ya kompyuta, kwa hiyo haiwezi kufanya hibernate.

# In the swap size list: the size of the computer's memory, which hibernating needs.
installer-swap-size-hibernate = GB { $gb }, ya kutosha kujihifadhi usingizini

# In the swap size list: a smaller size.
installer-swap-size = GB { $gb }

# Tip of the swap size list.
installer-swap-size-tip = Ukubwa wa faili ya swap

# Why logind holds off sleep and shutting down while the installer changes the disk (shown by systemd-inhibit --list).
installer-power-held = Trindle inasakinishwa

# Shown on the disk page when no disk can be used: none was found, or none is big enough.
installer-disks-hidden = Trindle haikupata diski inayoweza kutumia. Inahitaji GB 20. Kompyuta mpakato zingine huficha diski: weka hali ya hifadhi ya BIOS iwe AHCI. Ikiwa Windows iko juu yake, weka Windows kwa AHCI kwanza, la sivyo haitaanza.

# Red words on the last page: Flatpak's packages on the stick could not be read.
installer-flatpak-list-bad = vifurushi vya Flatpak kwenye kijiti haviwezi kusomwa

# Red words on the last page: the stick's copy of Flatpak's packages could not be taken off the new system; { $why } is the reason.
installer-flatpak-copy-kept = Trindle imesakinishwa, lakini nakala ya Flatpak ya kijiti bado iko kwenye diski: { $why }


# Name of the choice to encrypt the disk and let the computer's TPM chip unlock it once a PIN is typed at start-up.
installer-privacy-chip-pin-choice = Simba, fungua kwa chipu ya TPM na PIN

# In the card about the chip, on a computer that has one, when the chip and PIN is chosen.
installer-privacy-chip-pin = Kompyuta ina chipu ya TPM. Kuanza kwa kwanza baada ya kusakinisha huomba nenosiri mara moja wakati chipu inaandaliwa. Baada ya hapo chipu hufungua diski PIN inapoandikwa, na hujifunga yenyewe baada ya PIN chache zisizo sahihi. Hifadhi nenosiri. Linahitajika ikiwa PIN itasahaulika, chipu ikibadilishwa au diski ikihamishiwa kompyuta nyingine.

# Label and name of the box for the PIN the chip asks for at start-up.
installer-pin = PIN

# Label and name of the second box, where the PIN is typed again.
installer-pin-again = Rudia PIN

# Red line under the PIN boxes when the PIN is not 6 to 12 digits.
installer-pin-digits = PIN lazima iwe na tarakimu 6 hadi 12.

# Red line under the PIN boxes when the two do not match.
installer-pin-mismatch = PIN hizo mbili hazilingani.

# Note beside Next on the disk password page while no PIN has been typed twice.
installer-missing-pin = Andika PIN ile ile mara mbili

# Red line at the foot: the chip and PIN was chosen and there is no PIN of 6 to 12 digits.
installer-pin-needed = PIN ya tarakimu 6 hadi 12 inahitajika kwa chipu.

# Words of the encryption row on the last page when the TPM chip unlocks the disk once the PIN is typed.
installer-ready-locked-chip-pin = Nenosiri huandikwa mara moja, kisha chipu ya TPM hufungua diski kwa PIN.

# In the card on the last page when the TPM chip unlocks the disk with a PIN.
installer-keep-chip-pin = Diski imesimbwa. Kuanza kwa kwanza huomba nenosiri la diski mara moja wakati chipu inaandaliwa, kisha chipu hufungua diski kwa PIN. Andika nenosiri kwenye karatasi na ulihifadhi mahali salama, mbali na kompyuta. Bila hilo, hakuna anayeweza kufungua diski kamwe.

# Words of the desktop row on the last page (its name is Ring or Bar) when Flatpak is to be added.
installer-ready-flatpak = Pamoja na Flatpak.

# Words of the desktop row on the last page when Flatpak is not to be added.
installer-ready-no-flatpak = Bila Flatpak.

## Beta note on the first page

# Heading of the beta note on the first page, above the line asking for feedback.
installer-beta-title = Trindle beta
# Line under the beta heading.
installer-beta-line = Maoni yako yanakaribishwa sana.
# Button in the beta note that opens the report window.
installer-beta-send = Ripoti tatizo au toa maoni
installer-privacy-chip-bios = Inahitaji kuwasha kwa UEFI.
installer-privacy-chip-32 = Inahitaji kuwasha kwa UEFI ya biti 64.
installer-chip-needs-64 = Chipu ya TPM inahitaji kuwasha kwa UEFI ya biti 64, ambayo kompyuta haina.
