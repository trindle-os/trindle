# machine translated (Brazilian Portuguese), not yet reviewed by a person.

# Name of the AI programs page, in the page list, as its heading and on the card listing the programs.
settings-ai-title = Programas de IA

# Words people may search for to find the AI programs page, separated by spaces.
settings-ai-keywords = ia programas claude codex cursor gemini aider agente cerca sandbox privado pastas compartilhar ssh chaves token sudo

# Headline of the AI programs page.
settings-ai-note = A cerca mantém os programas de IA longe dos arquivos pessoais. Por exemplo, impede que um programa enganado junte extratos bancários e os envie. A proteção tem limites e não é uma garantia. Algo ainda pode passar se um programa for determinado, se o software do computador tiver uma falha, ou se um pedido for aprovado ou uma pasta for compartilhada.

# Red words when a change to the fence could not be made.
settings-ai-not-changed = Não foi possível alterar a configuração. Tente de novo.

# Said beside a setting on the AI programs page once it is saved.
settings-ai-saved = Salvo

# Title of the window for choosing a folder to share with AI programs.
settings-ai-choose-folder = Escolha uma pasta para compartilhar

# Red words when the key for AI programs to reach computers by ssh could not be made.
settings-ai-key-not-made = Não foi possível criar a chave. Tente de novo.

# Label of the switch that limits the network of AI programs, and heading of its line.
settings-ai-limit-net = Só os sites listados

# Tip of the button that removes a site from the list AI programs may reach.
settings-ai-stop-site = Remover site

# Example in the box for typing a site AI programs may reach.
settings-ai-eg-site = api.anthropic.com

# Tip of the button that adds a site AI programs may reach.
settings-ai-let-site = Adicionar site

# Heading of the line for adding a site.
settings-ai-add-site = Adicionar um site

# Heading of the card that limits the network of AI programs.
settings-ai-network = Rede

# Help text of the Network card (the information button).
settings-ai-network-about = Quando desligado, os programas de IA usam a rede normalmente. Quando ligado, eles só alcançam os sites abaixo, por https, e a cerca não tem rede própria. As ferramentas de um programa precisam usar as configurações de proxy que recebem. Adicione o site do serviço de IA e qualquer fonte de pacotes de que uma instalação precise.

# Label of the switch that keeps AI programs inside the fence, and heading of its line.
settings-ai-keep-inside = Manter na cerca

# Under the fence switch when it is off.
settings-ai-fence-off = A cerca está desligada. Os programas de IA agora podem ver tudo o que o usuário vê.

# Heading of the card with the fence switch.
settings-ai-the-fence = A cerca

# Help text of The fence card (the information button).
settings-ai-fence-about = Os programas de IA ainda podem usar o sistema. No lugar da pasta pessoal, eles recebem uma pasta privada vazia, mantida entre as execuções. Só as pastas compartilhadas aparecem nela. Eles não veem outros programas, a sessão, chaves nem senhas. Um programa iniciado de outra forma, e não por um nome da lista, não fica na cerca.

# Label of the switch that fences one AI program: its name is { $name }.
settings-ai-fence-name = Cercar { $name }

# Tip of the button that takes one program off the list: its name is { $name }.
settings-ai-take-off = Remover { $name }

# Label of the switch for using a program's existing settings folder: its name is { $name }.
settings-ai-own-for = Usar pasta existente para { $name }

# Heading of the line with the switch for using a program's existing settings folder.
settings-ai-own = Usar pasta existente

# Example in the box for typing the name of an AI program.
settings-ai-eg-program = claude

# Tip of the button that adds an AI program, and heading of its line.
settings-ai-add-program = Adicionar um programa

# Help text of the AI programs card (the information button).
settings-ai-programs-about = Os programas iniciam dentro da cerca. Se Usar pasta existente estiver desligado, o programa começa com uma pasta privada nova. Cada programa faz login por conta própria, dentro da cerca.

# Heading of the line shown when no folder is shared with AI programs.
settings-ai-nothing-shared = Nada é compartilhado

# Label of the switch that lets AI programs only read a shared folder.
settings-ai-only-read = Somente leitura

# Tip of the button that stops sharing a folder with AI programs.
settings-ai-make-private = Remover pasta

# Under a shared folder's path, beside the switch that makes it read only.
settings-ai-only-read-short = Somente leitura

# Tip of the button that shares a folder, and heading of its line.
# SAFETY: needs a human review before it ships
settings-ai-share-folder = Adicionar pasta

# Heading of the card listing folders shared with AI programs.
settings-ai-shared = Pastas compartilhadas

# Help text of the shared folders card (the information button).
settings-ai-shared-about = As outras pastas da pasta pessoal ficam privadas. Pastas ocultas, e pastas que guardam chaves, senhas ou e-mail, nunca podem ser compartilhadas. Uma pasta compartilhada fica disponível na próxima vez que o programa iniciar.

# Tip of the button that removes a computer from the list AI programs may reach by ssh.
settings-ai-stop-computer = Remover computador

# Example in the box for typing a computer AI programs may reach by ssh.
settings-ai-eg-computer = nas.local

# Tip of the button that adds a computer AI programs may reach by ssh.
settings-ai-let-computer = Adicionar computador

# Heading of the line for adding a computer.
settings-ai-add-computer = Adicionar um computador

# Note showing the public key to put on each computer: the key is { $key }.
settings-ai-put-key = Coloque a chave em cada computador: { $key }

# Tip of the button that makes a key for AI programs.
settings-ai-make-key = Criar a chave

# Heading of the line for making a key for AI programs.
settings-ai-make-key-for = Criar uma chave

# Heading of the card listing computers AI programs may reach by ssh.
settings-ai-ssh = Computadores (ssh)

# Help text of the ssh card (the information button).
settings-ai-ssh-about = Dentro da cerca, o ssh se conecta por meio do Trindle, com uma chave própria e só para os computadores listados. Os programas de IA nunca veem as chaves pessoais.

# Tip of the button that stops giving AI programs a key.
settings-ai-stop-key = Remover chave

# Example in the box for typing a key to give AI programs: a name, an equals sign and the value.
settings-ai-eg-key = NOME=valor

# Tip of the button that gives AI programs a key.
settings-ai-give-key = Adicionar chave

# Heading of the line for adding a key.
settings-ai-add-key = Adicionar uma chave

# Heading of the card listing keys given to AI programs.
settings-ai-keys = Chaves

# Help text of the keys card (the information button).
settings-ai-keys-about = Os programas de IA nunca recebem as chaves e tokens da sessão, só as chaves adicionadas à lista.
# Under the AI programs card, greyed, when none of the listed AI programs is on this computer.
settings-ai-none-installed = Nenhum programa de IA instalado
# Under the box, when the program typed in to add is not on this computer.
settings-ai-not-installed = O programa não está instalado. Verifique o nome.

# Heading of the card that saves and puts back Claude's files.
settings-ai-copy-title = Cópia do Claude

# Help text of the Copy of Claude card (the information button).
settings-ai-copy-about = Salva as pastas e configurações do Claude, e as pastas de projeto adicionadas, em um único arquivo datado na pasta de backups do Claude. Os dados de login ficam de fora. O Claude não pode estar em execução. Os arquivos que seriam substituídos são mantidos ao lado dos novos.

# Tip of the button that saves a copy of Claude, and heading of its line.
settings-ai-copy-save = Salvar uma cópia

# Tip of the button that puts the newest copy of Claude back, and heading of its line.
settings-ai-copy-back = Restaurar cópia mais recente

# Tip of the button that adds a project folder to the copy, and heading of its line.
settings-ai-copy-add = Adicionar pasta de projeto

# Tip of the button that takes a project folder out of the copy.
settings-ai-copy-forget = Remover

# Title of the window for choosing a project folder for the copy.
settings-ai-copy-choose = Escolher uma pasta de projeto

# Said beside the button while the copy is saved or put back.
settings-ai-copy-working = Trabalhando

# Red words when the copy could not be saved or put back and no cause is known.
settings-ai-copy-not-done = Não foi possível concluir. Tente de novo.

# Under the button when some files were left out: { $count } is how many.
settings-ai-copy-left-out = Pronto. { $count } arquivos não foram incluídos.

# Red words when Claude is running.
settings-ai-backup-running = O Claude está em execução. Feche-o e tente de novo.

# Red words when another copy of Trindle is saving or putting back.
settings-ai-backup-busy = Outra cópia está sendo salva ou restaurada. Tente de novo mais tarde.

# Red words when there is nothing to save, or no saved copy to put back.
settings-ai-backup-nothing = Nada para salvar ou restaurar

# Red words when a saved copy can't be trusted and nothing was put back.
settings-ai-backup-bad = Essa cópia não pode ser usada. Nada foi alterado.

# Red words when there is too much to save.
settings-ai-backup-too-much = Há coisa demais para salvar. Remova algumas pastas de projeto e tente de novo.

# Red words when the folder chosen can't be used as a project folder.
settings-ai-backup-folder = Não foi possível adicionar a pasta. Escolha outra.
