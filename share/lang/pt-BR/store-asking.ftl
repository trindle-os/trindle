
# machine translated (Brazilian Portuguese), not yet reviewed by a person.

# Heading of the permission window, naming the app.
store-ask-title = Permissões para { $app }

# Under the list of switches in the permission window when all start off.
store-ask-above-off = Nada permitido ainda

# Tip of the button that turns every switch on.
# SAFETY: needs a human review before it ships
store-ask-allow-all = Permitir tudo

# Main button of the permission window that keeps the choices and closes it.
store-ask-keep = Manter escolhas
store-first-title = Permitido para { $app }
store-first-asks = Pergunta antes
store-first-may-record = Pode ser usado
store-first-next = A partir da próxima abertura
store-first-close = Fechar
store-mic-asks = Permitir que { $app } use o microfone?
store-mic-late = { $app } parou de esperar. Depois de permitir, tentar de novo em { $app }.
store-mic-never = Nunca permitir
store-mic-allow = Permitir
store-mic-always = Sempre permitir
store-sandbox-did-not-open = { $app } não abriu no sandbox dele
store-sandbox-off-can = Com o sandbox desligado, { $app } pode ler, alterar e apagar tudo nesta conta, e mudar o que é permitido a outros aplicativos.
store-sandbox-on-may-not = Com ele ligado, { $app } pode não abrir.
store-sandbox-turn-off = Desligar o sandbox?
store-sandbox-flathub-can = Com tudo o que o Flatpak pode permitir, { $app } pode ler, alterar e apagar tudo nesta conta, e mudar o que é permitido a outros aplicativos. Não é o mesmo que não ter sandbox, e pode não ser suficiente.
store-sandbox-flathub-may-not = Sem isso, { $app } pode não abrir.
store-sandbox-flathub-allow = Permitir tudo o que o Flatpak pode permitir?
store-sandbox-from-flathub = { $app }, do Flathub
store-sandbox-no = Não
store-sandbox-yes = Sim
store-sandbox-not-saved = Não foi salvo
store-sandbox-from-debian = { $package } { $version }, do Debian
store-sandbox-from-github = { $package } { $version }, de github.com/{ $repo }
store-sandbox-from-file = { $package } { $version }, de um arquivo
store-sandbox-from-image = { $file }, de um arquivo
store-sandbox-where = O sandbox dele pode ser desligado em Configurações, Permissões.
store-sandbox-flathub-where = É possível permitir mais em Configurações, Permissões.
store-boxed-not-there = { $app } não está neste computador
store-boxed-not-there-package = Ele foi desinstalado, mas o atalho ficou para trás.
store-boxed-not-there-file = O arquivo dele não existe mais: { $file }
store-boxed-did-not-open = { $app } não abriu
store-boxed-part-missing = Falta algo de que ele precisa.
store-boxed-older-off = { $app } talvez precise das janelas antigas
store-boxed-older-off-where = Elas estão desligadas para ele em Configurações, Permissões.
store-boxed-files-refused = { $n ->
        [one] { $app } não recebeu { $n } arquivo
        [many] { $app } não recebeu { $n } de arquivos
       *[other] { $app } não recebeu { $n } arquivos
    }
store-boxed-files-refused-why = Links e arquivos do sistema nunca são entregues a ele.
store-boxed-no-bus = { $app } abriu com partes faltando
store-boxed-no-bus-why = A janela de arquivos, o ícone na bandeja e as notificações dele não vão funcionar.
store-boxed-launchers-left = Não adicionados aos aplicativos, porque outro programa tem o mesmo nome ou não podem rodar em uma caixa: { $names }

## Links of apps in a sandbox (src/store/boxed/links.rs, src/store/link_ask.rs)

store-link-failed = { $app } não conseguiu abrir um link
store-link-no-browser = Nenhum navegador foi escolhido. Ele pode ser escolhido em Configurações, Aplicativos padrão.
store-link-no-mail = Nenhum aplicativo de e-mail foi escolhido. Ele pode ser escolhido em Configurações, Aplicativos padrão.
store-link-no-app = Nenhum aplicativo abre links { $kind }.
store-link-not-started = { $opener } não iniciou.
store-link-kind = Links desse tipo não abrem a partir de um sandbox.
store-link-many = Links demais de uma vez.
store-link-asks = { $app } quer abrir { $opener }
store-link-open = Abrir
