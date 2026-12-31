# machine translated (Russian), not yet reviewed by a person.

# Over the projects GitHub found, while there are any: what is checked of a download and what is not.
store-gh-unchecked = Эти проекты никто не проверяет. Каждая загрузка сверяется с контрольной суммой GitHub, если она есть; подписи не проверяются.

# What a project with nothing to install here is told as.
store-gh-no-files = В выпусках проекта нет файла AppImage, Flatpak или .deb для компьютера.

# What a project that has never made a release is told as.
store-gh-no-releases = У проекта на GitHub нет выпусков.

# In the GitHub key's box: the keyring is being asked.
store-gh-keyis-looking = Поиск ключа в связке ключей

# In the GitHub key's box: a key is stored.
store-gh-keyis-stored = Ключ сохранён

# In the GitHub key's box: no key is stored.
store-gh-keyis-none = Ключ не сохранён

# In the GitHub key's box: there is no keyring.
store-gh-keyis-nokeyring = Связки ключей нет, поэтому ключ сохранить нельзя

# Red words: the key is still in a plain file; why it was not moved follows.
store-gh-keyis-plain = Ключ GitHub всё ещё лежит в старом обычном файле, который Trindle больше не читает. { $why }

# Red words: the keyring could not say; why is given first.
store-gh-keyis-hidden = { $why } Поэтому Trindle обращается к GitHub без ключа, даже если он сохранён.

# Red words: a stored key has a space or line break in it.
store-gh-keyis-unsendable = Trindle не может отправить сохранённый ключ GitHub, потому что в нём есть пробел или перевод строки, поэтому GitHub используется без ключа. Удалите ключ и вставьте его заново.

# Reason the plain file holding the key could not be removed.
store-gh-keyis-file-stays = Не удалось удалить файл.

# Reason the keyring did not take the key.
store-gh-keyis-not-taken = Связка ключей его не сохранила, поэтому Trindle работает с GitHub без ключа.

# Red words when a pasted key has a space or line break in it.
store-gh-key-spaces = Ключ состоит из одной строки без пробелов. Во вставленном ключе есть перевод строки или пробел. Вставьте только сам ключ.

# GitHub's limit was reached: which limit, when it answers again.
store-gh-limit = GitHub пока перестал отвечать, потому что { $which }. { $when }

# The same, with where the key goes that raises the limit.
store-gh-limit-hint = GitHub пока перестал отвечать, потому что { $which }. { $when } { $hint }

# Part of the limit words: how long to wait is not known.
store-gh-wait-later = Попробуйте позже.

# Part of the limit words: how long until GitHub answers again.
store-gh-wait-minutes =
    { $n ->
        [one] Ответит снова примерно через { $n } минуту.
        [few] Ответит снова примерно через { $n } минуты.
        [many] Ответит снова примерно через { $n } минут.
       *[other] Ответит снова примерно через { $n } минуты.
    }

# Part of the limit words: the limit of searches with a key.
store-gh-limit-search-key = он разрешает 30 поисков в минуту

# Part of the limit words: the limit of searches without a key.
store-gh-limit-search = он разрешает 10 поисков в минуту

# Part of the limit words: the limit of questions with a key.
store-gh-limit-key = израсходованы 5000 запросов в час, которые разрешает ключ

# Part of the limit words: the limit of questions without a key.
store-gh-limit-plain = он разрешает 60 запросов в час с одного адреса без ключа

# Part of the limit words: how the key raises the limit.
store-gh-limit-key-hint = Ключ GitHub повышает этот предел до 5000. Нажмите кнопку с ключом вверху справа в «Поиск на GitHub».

# Red words when GitHub does not accept the key.
store-gh-key-refused = GitHub не принял ключ. Создайте новый или удалите старый кнопкой с ключом вверху справа в «Поиск на GitHub».

# Red words when GitHub answered with a code and no words.
store-gh-answered = GitHub ответил кодом { $code }.

# Red words when GitHub refused a question without saying why.
store-gh-refused-plain = GitHub заблокировал запрос, хотя предел не достигнут.

# Red words when GitHub refused a question; its reason is given.
store-gh-refused = GitHub заблокировал запрос: { $why }.

# Red words: projects found could not be looked at.
store-gh-unread =
    { $n ->
        [one] Не удалось просмотреть найденных проектов: { $n }, поэтому их нет в списке
        [few] Не удалось просмотреть найденных проектов: { $n }, поэтому их нет в списке
        [many] Не удалось просмотреть найденных проектов: { $n }, поэтому их нет в списке
       *[other] Не удалось просмотреть найденных проектов: { $n }, поэтому их нет в списке
    }

# Red words: the above made a sentence.
store-gh-unread-sentence = { $which }.

# Red words: the above and why the last could not be looked at.
store-gh-unread-why = { $which }: { $why }.

# Red words when GitHub could not be reached.
store-gh-unreached = Не удалось связаться с GitHub.

# Red words over what a search found when only half of it was answered; why GitHub did not answer follows.
store-gh-half = Проекты, где упоминается AppImage, не искались, потому что GitHub не ответил. { $why }

# Word on a GitHub file's dial while it downloads.
store-gh-step-downloading = Загрузка

# Word on a GitHub file's dial while it is put in.
store-gh-step-installing = Установка

# Red words when a download did not finish; what curl said follows.
store-gh-download-failed = Загрузка не завершилась. { $why }
# Red words when a download does not match the SHA-256 GitHub gives for it: it is removed, not installed.
store-gh-sum-wrong = Загрузка не совпадает с контрольной суммой GitHub, поэтому не установлена.
# Reason a GitHub download did not start: its address does not begin with https.
store-gh-not-https = Адрес не начинается с https.

# The size of a download that is under a megabyte.
store-size-under = меньше 1 МБ
