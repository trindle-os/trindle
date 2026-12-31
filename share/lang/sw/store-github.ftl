# machine translated (Swahili), not yet reviewed by a person.

# Over the projects GitHub found, while there are any: what is checked of a download and what is not.
store-gh-unchecked = Hakuna anayekagua miradi hii. Kila upakuaji hulinganishwa na checksum ya GitHub ikiwepo; sahihi hazikaguliwi.

# What a project with nothing to install here is told as.
store-gh-no-files = Matoleo ya mradi hayana faili ya AppImage, Flatpak au .deb kwa kompyuta.

# What a project that has never made a release is told as.
store-gh-no-releases = GitHub haina matoleo ya mradi.

# In the GitHub key's box: the keyring is being asked.
store-gh-keyis-looking = Inatafuta ufunguo kwenye keyring

# In the GitHub key's box: a key is stored.
store-gh-keyis-stored = Ufunguo umehifadhiwa

# In the GitHub key's box: no key is stored.
store-gh-keyis-none = Hakuna ufunguo uliohifadhiwa

# In the GitHub key's box: there is no keyring.
store-gh-keyis-nokeyring = Hakuna keyring, kwa hiyo ufunguo hauwezi kuhifadhiwa

# Red words: the key is still in a plain file; why it was not moved follows.
store-gh-keyis-plain = Ufunguo wa GitHub bado uko kwenye faili ya kawaida ya zamani, ambayo Trindle haisomi tena. { $why }

# Red words: the keyring could not say; why is given first.
store-gh-keyis-hidden = { $why } Kwa hiyo Trindle hutumia GitHub bila ufunguo, hata kama ufunguo umehifadhiwa.

# Red words: a stored key has a space or line break in it.
store-gh-keyis-unsendable = Trindle haiwezi kutuma ufunguo wa GitHub uliohifadhiwa kwa sababu una nafasi au mstari mpya ndani yake, kwa hiyo GitHub hutumiwa bila ufunguo. Ondoa ufunguo na ubandike tena.

# Reason the plain file holding the key could not be removed.
store-gh-keyis-file-stays = Faili haikuweza kuondolewa.

# Reason the keyring did not take the key.
store-gh-keyis-not-taken = Keyring haikuuhifadhi, kwa hiyo Trindle hutumia GitHub bila ufunguo.

# Red words when a pasted key has a space or line break in it.
store-gh-key-spaces = Ufunguo ni mstari mmoja usio na nafasi. Ufunguo uliobandikwa una mstari mpya au nafasi. Bandika ufunguo peke yake.

# GitHub's limit was reached: which limit, when it answers again.
store-gh-limit = GitHub imeacha kujibu kwa sasa, kwa sababu { $which }. { $when }

# The same, with where the key goes that raises the limit.
store-gh-limit-hint = GitHub imeacha kujibu kwa sasa, kwa sababu { $which }. { $when } { $hint }

# Part of the limit words: how long to wait is not known.
store-gh-wait-later = Jaribu tena baadaye.

# Part of the limit words: how long until GitHub answers again.
store-gh-wait-minutes =
    { $n ->
        [one] Inapaswa kujibu tena baada ya takriban dakika moja.
       *[other] Inapaswa kujibu tena baada ya takriban dakika { $n }.
    }

# Part of the limit words: the limit of searches with a key.
store-gh-limit-search-key = inaruhusu utafutaji 30 kwa dakika

# Part of the limit words: the limit of searches without a key.
store-gh-limit-search = inaruhusu utafutaji 10 kwa dakika

# Part of the limit words: the limit of questions with a key.
store-gh-limit-key = maombi 5,000 kwa saa ambayo ufunguo unaruhusu yametumika yote

# Part of the limit words: the limit of questions without a key.
store-gh-limit-plain = inaruhusu maombi 60 kwa saa kutoka anwani moja bila ufunguo

# Part of the limit words: how the key raises the limit.
store-gh-limit-key-hint = Ufunguo wa GitHub huongeza hadi 5,000. Bonyeza kitufe cha ufunguo kilicho juu kulia mwa Tafuta GitHub.

# Red words when GitHub does not accept the key.
store-gh-key-refused = GitHub haikukubali ufunguo. Unda mpya, au ondoa wa zamani, ukitumia kitufe cha ufunguo kilicho juu kulia mwa Tafuta GitHub.

# Red words when GitHub answered with a code and no words.
store-gh-answered = GitHub ilirudisha { $code }.

# Red words when GitHub refused a question without saying why.
store-gh-refused-plain = GitHub ilizuia ombi, ingawa kikomo hakijafikiwa.

# Red words when GitHub refused a question; its reason is given.
store-gh-refused = GitHub ilizuia ombi: { $why }.

# Red words: projects found could not be looked at.
store-gh-unread =
    { $n ->
        [one] Trindle haikuweza kuangalia mradi 1 uliopatikana, kwa hiyo haujaorodheshwa
       *[other] Trindle haikuweza kuangalia miradi { $n } iliyopatikana, kwa hiyo haijaorodheshwa
    }

# Red words: the above made a sentence.
store-gh-unread-sentence = { $which }.

# Red words: the above and why the last could not be looked at.
store-gh-unread-why = { $which }: { $why }.

# Red words when GitHub could not be reached.
store-gh-unreached = GitHub haikuweza kufikiwa.

# Red words over what a search found when only half of it was answered; why GitHub did not answer follows.
store-gh-half = Miradi inayotaja AppImage haikutafutwa, kwa sababu GitHub haikujibu. { $why }

# Word on a GitHub file's dial while it downloads.
store-gh-step-downloading = Inapakua

# Word on a GitHub file's dial while it is put in.
store-gh-step-installing = Inasakinisha

# Red words when a download did not finish; what curl said follows.
store-gh-download-failed = Upakuaji haukukamilika. { $why }
# Red words when a download does not match the SHA-256 GitHub gives for it: it is removed, not installed.
store-gh-sum-wrong = Upakuaji haulingani na checksum ya GitHub, kwa hivyo haukusakinishwa.
# Reason a GitHub download did not start: its address does not begin with https.
store-gh-not-https = Anwani haianzi na https.

# The size of a download that is under a megabyte.
store-size-under = chini ya MB 1
