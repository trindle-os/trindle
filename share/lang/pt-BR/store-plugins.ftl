
# machine translated (Brazilian Portuguese), not yet reviewed by a person.

# Tip of the round button that opens a plugin's settings.
store-plugins-open-settings = Abrir configurações

# Red words under the plugin catalogue when starting again did not work; the reason follows.
store-plugins-not-done = Não foi possível reiniciar: { $why }

# Said on a plugin's row when its update asks for a new permission and so waits for the person.
store-plugins-waits-for-you = A atualização precisa de uma permissão nova, então está esperando ser permitida.

# On a plugin's row: the version it has and the one that is ready.
store-plugins-waiting = A versão { $new } está pronta. A versão { $mine } está instalada.

# On a plugin's row: the same, and what the new one asks for that the old one did not; the list and the note that it waits follow.
store-plugins-waiting-more = A versão { $mine } está instalada. A versão { $new } precisa de mais permissões: { $more }. { $waits }

# Said after who is putting updates in, on the Updates and Plugins pages.
store-plugins-come-back = Os botões voltam quando terminar.

# Line under the title of the Plugins page while the lists are read.
store-plugins-looking = Procurando plugins…

# Line under the title of the Plugins page when there are no plugins at all.
store-plugins-none = Nenhum plugin instalado ou disponível ainda

# Line under the title of the Plugins page when none are installed and some are on offer.
store-plugins-none-ready =
    { $n ->
        [one] Nenhum plugin está instalado ainda. 1 está pronto para instalar.
       *[other] Nenhum plugin está instalado ainda. { $n } estão prontos para instalar.
    }

# How many plugins are installed, as part of a line.
store-plugins-count-installed =
    { $n ->
        [one] 1 plugin está instalado
        [many] { $n } de plugins estão instalados
       *[other] { $n } plugins estão instalados
    }

# How many plugins have an update waiting, as part of a line.
store-plugins-count-have-update =
    { $n ->
        [one] 1 tem atualização
        [many] { $n } de plugins têm atualização
       *[other] { $n } têm atualização
    }

# How many plugins have an update held back, as part of a line.
store-plugins-count-held =
    { $n ->
        [one] 1 atualização está retida
        [many] { $n } de atualizações estão retidas
       *[other] { $n } atualizações estão retidas
    }

# Line under the title of the Plugins page: how many are installed, with some updates held back.
store-plugins-line-held = { $installed }. { $held }.

# Line under the title of the Plugins page: how many are installed.
store-plugins-line-installed = { $installed }.

# Line under the title of the Plugins page: all are up to date.
store-plugins-line-current = { $installed }, todos atualizados.

# Line under the title of the Plugins page: some have updates waiting.
store-plugins-line-updates = { $installed }, e { $have }.

# The same, with some updates held back.
store-plugins-line-updates-held = { $installed }, e { $have }. { $held }.

# On a plugin's card when it asks for nothing.
store-plugins-asks-nothing = Não pede nada

# On a plugin's card: what it asks for.
store-plugins-asks = Pede: { $list }

# Title of the Plugins page.
store-plugins-title = Plugins

# On a plugin's card: the new version is ready and held back is not said.
store-plugins-version-ready = A versão { $mine } está instalada. A versão { $new } está pronta.

# On a plugin's card: its installed version.
store-plugins-version-installed = Versão { $version } instalada

# On a plugin's card: the version on offer.
store-plugins-version-offered = Versão { $version }

# On a plugin's card: the version held back, with the end of the sentence.
store-plugins-version-held = { $words }.

# Tip of the round button that installs a plugin.
store-plugins-install = Instalar { $name }

# Tip of the round button that releases a plugin whose updates are held back.
store-plugins-release = Permitir atualizações de { $name }

# Tip of the round button that updates a plugin to a version.
store-plugins-update-to = Atualizar para { $version }

# Heading of the card that says where plugins come from.
store-plugins-where = Origens de plugins

# Red words under a plugin that went in but whose background part is not running; the reason follows.
store-plugins-not-running = Ele está instalado, mas a parte dele que roda em segundo plano não está funcionando: { $why }

# Red words under a plugin that could not be removed; the reason follows.
store-plugins-not-removed = Não foi possível removê-lo: { $why }

# Heading of the card on the Plugins page that lists the optional extras.
store-extras-title = Extras opcionais

# Name of the optional extra that lets an AI assistant work Trindle.
store-extras-mcp-name = Conexão com assistente

# The line under the assistant connection's name.
store-extras-mcp-about = Permite que um assistente de IA no computador veja como ele está configurado e o altere depois de receber permissão.

# Tip of the round button that installs an optional extra. { $name } is its name.
store-extras-install = Instalar { $name }

# Tip of the round button that removes an optional extra. { $name } is its name.
store-extras-remove = Desinstalar { $name }
# Red words at the top of Apps when a plugin asked for by its id is not in the catalogue.
store-plugins-not-found = Plugin não encontrado
