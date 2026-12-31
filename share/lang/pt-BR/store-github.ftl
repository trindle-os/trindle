
# machine translated (Brazilian Portuguese), not yet reviewed by a person.

# Over the projects GitHub found, while there are any: what is checked of a download and what is not.
store-gh-unchecked = Ninguém revisa estes projetos. Cada download é comparado com o checksum do GitHub quando há um; assinaturas não são verificadas.

# What a project with nothing to install here is told as.
store-gh-no-files = As versões do projeto não têm arquivo AppImage, Flatpak ou .deb para o computador.

# What a project that has never made a release is told as.
store-gh-no-releases = O GitHub não tem versões publicadas do projeto.

# In the GitHub key's box: the keyring is being asked.
store-gh-keyis-looking = Procurando uma chave no chaveiro

# In the GitHub key's box: a key is stored.
store-gh-keyis-stored = Há uma chave guardada

# In the GitHub key's box: no key is stored.
store-gh-keyis-none = Não há chave guardada

# In the GitHub key's box: there is no keyring.
store-gh-keyis-nokeyring = Não há chaveiro, então não é possível guardar uma chave

# Red words: the key is still in a plain file; why it was not moved follows.
store-gh-keyis-plain = A chave do GitHub ainda está num arquivo simples antigo, que o Trindle não lê mais. { $why }

# Red words: the keyring could not say; why is given first.
store-gh-keyis-hidden = { $why } Por isso o Trindle usa o GitHub sem chave, mesmo que haja uma guardada.

# Red words: a stored key has a space or line break in it.
store-gh-keyis-unsendable = O Trindle não consegue enviar a chave do GitHub salva, porque ela tem um espaço ou uma quebra de linha, então o GitHub é usado sem chave. Remova a chave e cole de novo.

# Reason the plain file holding the key could not be removed.
store-gh-keyis-file-stays = Não foi possível remover o arquivo.

# Reason the keyring did not take the key.
store-gh-keyis-not-taken = O chaveiro não guardou a chave, então o Trindle usa o GitHub sem chave.

# Red words when a pasted key has a space or line break in it.
store-gh-key-spaces = Uma chave é uma só linha, sem espaços. A chave colada tem uma quebra de linha ou um espaço. Cole só a chave.

# GitHub's limit was reached: which limit, when it answers again.
store-gh-limit = O GitHub parou de responder por enquanto, porque { $which }. { $when }

# The same, with where the key goes that raises the limit.
store-gh-limit-hint = O GitHub parou de responder por enquanto, porque { $which }. { $when } { $hint }

# Part of the limit words: how long to wait is not known.
store-gh-wait-later = Tente de novo mais tarde.

# Part of the limit words: how long until GitHub answers again.
store-gh-wait-minutes =
    { $n ->
        [one] Deve voltar a responder em cerca de um minuto.
       *[other] Deve voltar a responder em cerca de { $n } minutos.
    }

# Part of the limit words: the limit of searches with a key.
store-gh-limit-search-key = ele permite 30 buscas por minuto

# Part of the limit words: the limit of searches without a key.
store-gh-limit-search = ele permite 10 buscas por minuto

# Part of the limit words: the limit of questions with a key.
store-gh-limit-key = as 5.000 solicitações por hora que a chave permite acabaram

# Part of the limit words: the limit of questions without a key.
store-gh-limit-plain = ele permite 60 solicitações por hora de um mesmo endereço sem chave

# Part of the limit words: how the key raises the limit.
store-gh-limit-key-hint = Uma chave do GitHub aumenta esse limite para 5.000. Clique no botão da chave no canto superior direito de Buscar no GitHub.

# Red words when GitHub does not accept the key.
store-gh-key-refused = O GitHub não aceitou a chave. Crie uma nova ou remova a antiga, usando o botão da chave no canto superior direito de Buscar no GitHub.

# Red words when GitHub answered with a code and no words.
store-gh-answered = O GitHub retornou { $code }.

# Red words when GitHub refused a question without saying why.
store-gh-refused-plain = O GitHub bloqueou o pedido, mesmo sem o limite ter sido atingido.

# Red words when GitHub refused a question; its reason is given.
store-gh-refused = O GitHub bloqueou o pedido: { $why }.

# Red words: projects found could not be looked at.
store-gh-unread =
    { $n ->
        [one] O Trindle não conseguiu examinar 1 projeto que encontrou, por isso ele não está na lista
        [many] O Trindle não conseguiu examinar { $n } de projetos que encontrou, por isso eles não estão na lista
       *[other] O Trindle não conseguiu examinar { $n } projetos que encontrou, por isso eles não estão na lista
    }

# Red words: the above made a sentence.
store-gh-unread-sentence = { $which }.

# Red words: the above and why the last could not be looked at.
store-gh-unread-why = { $which }: { $why }.

# Red words when GitHub could not be reached.
store-gh-unreached = Não foi possível acessar o GitHub.

# Red words over what a search found when only half of it was answered; why GitHub did not answer follows.
store-gh-half = Os projetos que mencionam AppImage não foram buscados, porque o GitHub não respondeu. { $why }

# Word on a GitHub file's dial while it downloads.
store-gh-step-downloading = Baixando

# Word on a GitHub file's dial while it is put in.
store-gh-step-installing = Instalando

# Red words when a download did not finish; what curl said follows.
store-gh-download-failed = O download não terminou. { $why }
# Red words when a download does not match the SHA-256 GitHub gives for it: it is removed, not installed.
store-gh-sum-wrong = O download não confere com o checksum do GitHub, então não foi instalado.
# Reason a GitHub download did not start: its address does not begin with https.
store-gh-not-https = O endereço não começa com https.

# The size of a download that is under a megabyte.
store-size-under = menos de 1 MB
