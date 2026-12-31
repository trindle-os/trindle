# machine translated (Brazilian Portuguese), not yet reviewed by a person.

# Heading of the card asking for the administrator's password.
polkit-title = Senha do administrador

# Under the heading: whose password the box is for; the person's name comes in.
# SAFETY: needs a human review before it ships
polkit-password-for = Senha de { $user }

# Button that lets the step go ahead once the password is typed.
# SAFETY: needs a human review before it ships
polkit-allow = Permitir

# Button that stops the step and closes the question.
# SAFETY: needs a human review before it ships
polkit-cancel = Cancelar

# Said when the password typed is not accepted, and the question is asked again.
# SAFETY: needs a human review before it ships
polkit-not-accepted = Senha incorreta. Tente novamente.

# Name a screen reader speaks for the password question window.
polkit-spoken = Senha

# Under the password box, when other requests for a password are waiting for
# this one to end. { $n } is how many.
polkit-waiting-behind =
    { $n ->
        [one] Outro pedido está esperando.
       *[other] { $n } outros pedidos estão esperando.
    }

# Under the heading, when Drives asks for the password to take the snapshot before making room.
polkit-reason-drives-snapshot = Unidades precisa da senha de um administrador para fazer um instantâneo antes de liberar espaço.

# Under the heading, when Drives asks for the password to switch a swap file off before making room.
polkit-reason-drives-swap-off = Unidades precisa da senha de um administrador para desligar o arquivo de swap enquanto libera espaço.

# Under the heading, when Drives asks for the password to switch a swap file back on.
polkit-reason-drives-swap-on = Unidades precisa da senha de um administrador para ligar o arquivo de swap de novo.

# Heading of the password box for switching auto update on.
polkit-step-auto-update-on = Ativar a atualização automática

# Heading of the password box for switching auto update off.
polkit-step-auto-update-off = Desativar a atualização automática

## What the password is for (src/common/admin_words.rs)

# Heading line of the password box for a step of the computer's own helper: the action, then the thing it is done to. { $name } is a person, program, plugin or share.
polkit-step-add = Adicionar a pessoa { $name }
polkit-step-password = Alterar a senha de { $name }
polkit-step-admin-on = Tornar { $name } administrador
polkit-step-admin-off = Remover { $name } dos administradores
polkit-step-delete = Excluir a pessoa { $name } e seus arquivos
polkit-step-face = Alterar a foto de { $name }
polkit-step-face-remove = Remover a foto de { $name }
polkit-step-hands-clicker = Manter o auxiliar de cliques ativado ao iniciar a sessão
polkit-step-hands-plugin = Guardar a escolha de mouse e teclado para { $name }
polkit-step-chip-reseal = Renovar o desbloqueio do disco por chip
polkit-step-locale = Adicionar o idioma { $name }
polkit-step-locale-remove = Remover o idioma { $name }
polkit-step-hostname = Renomear o computador para { $name }
polkit-step-apt-refresh = Verificar atualizações do Debian
polkit-step-apt-upgrade = Atualizar pacotes do Debian e Trindle
polkit-step-apt-upgrade-named =
    { $count ->
        [one] Atualizar o pacote do Debian { $names } e Trindle
        [many] Atualizar { $count } pacotes do Debian e Trindle: { $names }
       *[other] Atualizar { $count } pacotes do Debian e Trindle: { $names }
    }
polkit-step-apt-upgrade-debian = Atualizar pacotes do Debian
polkit-step-apt-upgrade-debian-named =
    { $count ->
        [one] Atualizar o pacote do Debian { $names }
        [many] Atualizar { $count } pacotes do Debian: { $names }
       *[other] Atualizar { $count } pacotes do Debian: { $names }
    }
polkit-step-apt-upgrade-trindle = Atualizar Trindle
polkit-step-source-add = Instalar { $name }
polkit-step-source-custom = Adicionar a fonte de software { $name }
polkit-step-source-remove = Remover { $name }
polkit-step-charge-limit-on = Limitar a carga a 80%
polkit-step-charge-limit-off = Permitir carga até 100%
polkit-step-boot-menu-shown = Mostrar o menu de inicialização
polkit-step-boot-menu-hidden = Ocultar o menu de inicialização
polkit-step-update-checks-on = Ativar a verificação de atualizações
polkit-step-update-checks-off = Desativar a verificação de atualizações
polkit-step-security-updates-on = Ativar as atualizações automáticas de segurança
polkit-step-security-updates-off = Desativar as atualizações automáticas de segurança
polkit-step-radio-wifi = Ativar o Wi-Fi
polkit-step-radio-bluetooth = Ativar o Bluetooth
polkit-step-bluetooth-off = Desativar o Bluetooth
polkit-step-bluetooth-hide = Ocultar o computador de outros dispositivos
polkit-step-firewall-sharing-on = Permitir que outros computadores acessem as pastas compartilhadas
polkit-step-firewall-sharing-off = Impedir que outros computadores acessem as pastas compartilhadas
polkit-step-firewall-on = Ativar o firewall
polkit-step-firewall-off = Desativar o firewall
polkit-step-firewall-plugin = Abrir portas do firewall para o plugin { $name }
polkit-step-firewall-plugin-close = Fechar portas do firewall do plugin { $name }
polkit-step-firewall-port-open = Abrir a porta { $name } do firewall
polkit-step-firewall-port-close = Fechar a porta { $name } do firewall
polkit-step-firmware-update = Atualizar o firmware
polkit-step-firmware-update-named = Atualizar o firmware de { $names }
polkit-step-tailscale-on = Ativar o Tailscale
polkit-step-tailscale-off = Desativar o Tailscale
polkit-step-remove = Remover { $name }
polkit-step-install = Instalar { $name }
polkit-step-flatpak-on = Instalar Flatpak
polkit-step-flatpak-off = Remover Flatpak e seus aplicativos
polkit-step-wifi-driver-install = Instalar o driver de Wi-Fi
polkit-step-dns-on = Ativar o DNS privado
polkit-step-dns-off = Desativar o DNS privado
polkit-step-dns-allow = Nunca bloquear { $name }
polkit-step-dns-block = Bloquear { $name } novamente
polkit-step-dns-provider = Usar { $name } para o DNS privado
polkit-step-plugin-catalogue-restart = Reiniciar o catálogo de plugins
polkit-step-snapshot-create = Criar instantâneo
polkit-step-snapshot-delete = Excluir o instantâneo { $name }
polkit-step-snapshot-restore = Restaurar o instantâneo { $name }
polkit-step-snapshot-forget = Excluir o sistema mantido após a restauração
polkit-step-zram-on = Ativar a memória compactada
polkit-step-zram-off = Desativar a memória compactada
polkit-step-home-snapshots-on = Ativar os instantâneos da pasta pessoal
polkit-step-home-snapshots-off = Desativar os instantâneos da pasta pessoal
polkit-step-home-snapshots-keep = Alterar por quanto tempo os instantâneos da pasta pessoal são mantidos
polkit-step-home-snapshots-clear = Excluir todos os instantâneos da pasta pessoal
polkit-step-split-lock-on = Ativar a desaceleração por split lock
polkit-step-split-lock-off = Desativar a desaceleração por split lock
polkit-step-games-drive = Usar unidade para jogos
polkit-step-games-drive-forget = Deixar de usar a unidade para jogos
polkit-step-voice-install = Instalar Voice
polkit-step-voice-remove = Remover Voice
polkit-step-voice-tools-remove = Remover as ferramentas do Voice
polkit-step-mount = Montar o compartilhamento { $name }
polkit-step-unmount = Desmontar o compartilhamento { $name }
polkit-step-unmount-all = Desmontar todos os compartilhamentos
polkit-step-sharing-setup = Configurar o compartilhamento de pastas
polkit-step-sharing-password = Alterar a senha de compartilhamento
polkit-step-read-only-on = Ativar a proteção do sistema
polkit-step-read-only-off = Desativar a proteção do sistema
# A step only the computer's own services start, asked for by hand: it says only that it changes the system.
polkit-step-internal = Alterar as configurações do sistema
# Names of programs in a row, then how many more there are: { $names } is the first few, { $n } the rest.
polkit-names-more = { $names } e mais { $n }

## A program that asks for the password itself (src/common/admin_words.rs)

# A program run as administrator through pkexec: { $name } is its name, never its path.
polkit-run-program = Executar { $name } como administrador
# The live system's installer asking for the password.
polkit-run-installer = Instalar Trindle
# The same for a program inside a plugin's own folder; { $name } is the plugin.
polkit-run-plugin = Executar o plugin { $name } como administrador
# What an action is, in the words of its own policy, and the program that asked.
polkit-asked-by = { $what } (solicitado por { $asker })
# When only the program that asked is known.
polkit-asked-only-by = Acesso de administrador para { $asker }

# Words in the administrator's password box when someone is set to log in automatically. { $name } is the login name.
polkit-step-auto-login-on = Entrar automaticamente como { $name }

# Words in the administrator's password box when someone stops logging in automatically. { $name } is the login name.
polkit-step-auto-login-off = Parar de entrar automaticamente como { $name }

# Box asking for the administrator's password: the step that moves the disk's chip unlock to the new way (Settings, Hardware, Security chip, Move).
polkit-step-chip-move = Mover o desbloqueio do disco para o chip

# Box asking for the administrator's password: the step that sets a new disk password when the old one is forgotten (Settings, Hardware, Security chip, Forgotten password).
polkit-step-chip-new-password = Definir a senha do disco

# Box asking for the administrator's password: the step that makes a new phone code for the start screen and shows it (Settings, Hardware, Security chip, Show code).
polkit-step-chip-code = Mostrar o código do celular
polkit-step-chip-repair = Reparar arquivos de inicialização
polkit-step-smb-new = Abrir uma pasta compartilhada em um computador nunca usado antes
polkit-step-smb-outside = Abrir uma pasta compartilhada fora da rede local
polkit-step-hands-clicker-off = Desativar o auxiliar de cliques
polkit-step-hands-plugin-drop = Remover a escolha de mouse e teclado para { $name }

# Title of the password box before read aloud (the screen reader) is switched on (Settings, Appearance).
# SAFETY: needs a human review before it ships
polkit-ask-screen-reader = Ativar a leitura em voz alta
# Title of the password box before the on-screen keyboard's button is switched on (Settings, Keyboard).
# SAFETY: needs a human review before it ships
polkit-ask-keyboard = Ativar o teclado na tela
# Title of the password box before a keyboard or mouse a program made counts as a real one. $name is the device's name.
# SAFETY: needs a human review before it ships
polkit-ask-made-input = Tratar { $name } como um teclado ou mouse real
# Title of the password box before a Bluetooth device is paired. $name is the device's name and address.
# SAFETY: needs a human review before it ships
polkit-ask-pair = Parear { $name }
# Title of the password box for pairing a Bluetooth keyboard; $name is its address and own name.
polkit-ask-pair-keyboard = Parear teclado { $name }
# Title of the password box for pairing a Bluetooth mouse; $name is its address and own name.
polkit-ask-pair-mouse = Parear mouse { $name }
polkit-ask-forget = Remover { $name }
polkit-pair-code = Digitar no teclado e pressionar Enter
# Title of the password box before the computer is made visible to Bluetooth devices nearby.
# SAFETY: needs a human review before it ships
polkit-ask-visible = Tornar o computador visível para outros dispositivos
# Title of the password box before a plugin may control the keyboard, mouse and clipboard. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-control = Deixar { $name } controlar o teclado, o mouse e a área de transferência
# Title of the password box before a plugin may share the mouse and keyboard with another computer. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-capture = Deixar { $name } compartilhar o mouse e o teclado com outro computador
# Title of the password box before a folder is shared with AI programs. $name is the folder.
# SAFETY: needs a human review before it ships
polkit-ask-ai-share = Compartilhar { $name } com programas de IA
# Over the password field of that box, when it is the person's own password.
# SAFETY: needs a human review before it ships
polkit-ask-password = Senha
# In red under the control when the password box was closed: the act was not done.
# SAFETY: needs a human review before it ships
polkit-ask-not-given = Senha não informada
