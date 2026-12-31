# machine translated (Brazilian Portuguese), not yet reviewed by a person.

# Name of the Snapshots page, in the page list, as its heading and on the card listing the snapshots.
settings-snap-title = Instantâneos

# Words people may search for to find the Snapshots page, separated by spaces.
settings-snap-keywords = instantâneos snapshot snapshots restaurar desfazer reverter voltar backup cópia atualização quebrou btrfs snapper menu de boot grub versões anteriores versão antiga arquivo apagado recuperar pasta pessoal cópias instantâneo diário arquivos ocultos com ponto

# Red words under the daily snapshot switch when a snapshot was skipped because the disk is nearly full.
settings-snap-nearly-full = O Trindle não tirou um instantâneo porque o disco está quase cheio.

# Time of a snapshot taken today: { $time } is the hour and minute.
settings-snap-today = hoje às { $time }

# Time of a snapshot taken yesterday: { $time } is the hour and minute.
settings-snap-yesterday = ontem às { $time }

# Time of an older snapshot: { $date } is the day and month.
settings-snap-on = em { $date }

# Red words when the computer would not restart on its own after a restore.
settings-snap-not-restart = Não foi possível reiniciar o computador. Reinicie-o pelo anel.
# Red words when the computer would not restart on its own after a restore.
# Shown instead of settings-snap-not-restart when the desktop has the bar.
settings-snap-not-restart-bar = Não foi possível reiniciar o computador. Reinicie-o pela barra.

# Said beside the Take a snapshot line while it works.
settings-snap-taking = Tirando um instantâneo

# Said beside the set aside line while the space is freed.
# SAFETY: needs a human review before it ships
settings-snap-freeing = Liberando…

# Said beside the set aside line once the space is freed.
# SAFETY: needs a human review before it ships
settings-snap-freed = Liberado

# Said beside a snapshot while it is restored.
# SAFETY: needs a human review before it ships
settings-snap-restoring = Restaurando

# Said beside a snapshot once it is restored: { $n } is the snapshot's number.
settings-snap-restored = Após a próxima reinicialização, o sistema volta ao instantâneo { $n }. As mudanças desde então ficam de lado, não se perdem.

# Said beside a snapshot while it is deleted.
# SAFETY: needs a human review before it ships
settings-snap-deleting = Apagando

# Said beside a snapshot once it is deleted.
# SAFETY: needs a human review before it ships
settings-snap-deleted = Apagado

# Said beside a setting while the administrator's password is awaited.
settings-snap-waiting = Aguardando a senha…

# Said beside the daily snapshot switch once it is turned on.
settings-snap-copy-daily = Um instantâneo é tirado a cada dia

# Said beside the daily snapshot switch once it is turned off.
settings-snap-no-more = Sem mais instantâneos

# Said beside the list of how long snapshots are kept once the choice is saved.
settings-snap-kept = Guardado

# Said beside the home folder snapshots while they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-clearing = Apagando

# Said beside the home folder snapshots once they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-cleared = Apagado

# Heading of the line about the home folder snapshots: how many there are.
settings-snap-copies =
    { $n ->
        [0] Nenhum instantâneo ainda
        [one] Um instantâneo
        [many] { $n } de instantâneos
       *[other] { $n } instantâneos
    }

# Under the number of home folder snapshots when there are none.
settings-snap-first-soon = A primeira é feita em até um dia.

# Under the number of home folder snapshots: { $size } is the room they take and { $when } when it was measured.
settings-snap-they-take = Ocupam { $size }, medido { $when }.

# Tip of the button that clears all home folder snapshots, and its label while working.
settings-snap-clear-all = Apagar tudo

# Heading of the card about the daily snapshot of the home folder.
settings-snap-earlier = Instantâneos da pasta pessoal

# Help text of the Home folder snapshots card (the information button).
settings-snap-earlier-about = Tira um instantâneo por dia da pasta pessoal inteira de cada pessoa no computador, incluindo pastas ocultas como .config. Cada instantâneo é guardado pelos dias escolhidos e depois removido. O Folders pode trazer de volta uma versão anterior de qualquer arquivo, ou um apagado por engano: clique nele com o botão direito e escolha Versões anteriores. Cada pessoa só vê o que podia ver naquele dia, então as pastas pessoais privadas continuam privadas. Um arquivo que outras pessoas podiam abrir continua aberto a elas naquele instantâneo até ele ser removido. Uma pasta pessoal em um disco próprio não é incluída. Esses instantâneos são separados dos do sistema. Eles usam espaço em disco: um arquivo apagado ou alterado ocupa espaço até o último instantâneo que o guarda ser removido. Apagá-los libera o espaço na hora para todos e não pode ser desfeito. Nenhum instantâneo é tirado enquanto o disco está quase cheio. É preciso a senha de um administrador para mudar qualquer coisa aqui.

# Label of the switch for the daily snapshot of the home folder, and heading of its line.
settings-snap-keep-earlier = Instantâneo diário da pasta pessoal

# Under the daily snapshot switch: { $time } is how long each snapshot is kept, such as a week.
settings-snap-deleted-stay = Cada pasta pessoal inteira, inclusive pastas ocultas, uma vez por dia. Guardado por { $time }.

# Heading of the line with the list of how long each daily snapshot is kept.
settings-snap-keep-each = Guardar instantâneos por

# Name of the list of how long each daily snapshot is kept.
settings-snap-how-long = Tempo de guarda

# Headline of the Snapshots page while the snapshots are read.
settings-snap-looking = Verificando os instantâneos…

# Headline of the Snapshots page when the snapshots could not be read.
settings-snap-not-read = Não foi possível ler os instantâneos.

# Headline of the Snapshots page when the computer started from a snapshot: { $n } is its number.
settings-snap-started-from = Iniciado a partir do instantâneo { $n }, então nada feito agora é guardado.

# Headline of the Snapshots page: how many snapshots there are and { $when } the time of the newest.
settings-snap-go-back =
    { $n ->
        [one] { $n } instantâneo, feito { $when }.
       *[other] { $n } instantâneos. O mais recente foi feito { $when }.
    }

# Headline of the Snapshots page when there are none yet.
settings-snap-none-yet = Nenhum instantâneo ainda. Um é tirado antes de cada mudança de software.

# Under a snapshot's number and date when it is kept until deleted: { $what } is what it was taken for.
settings-snap-kept-until-deleted = { $what }, guardado até ser apagado

# Tip of the button that restores the system to a snapshot, and its label while working.
settings-snap-restore-this = Restaurar instantâneo

# Tip of the button that deletes a snapshot.
settings-snap-delete-this = Apagar instantâneo

# Tip of the button that restarts the computer after a restore.
settings-snap-restart-now = Reiniciar agora

# Under the heading when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-sub = Ainda não estão configurados.

# Help text of the No snapshots card when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-about = Os instantâneos não estão configurados. Reinstalar o pacote trindle os configura: sudo apt install --reinstall trindle.

# Name used for the kind of disk format when it is not known.
settings-snap-another-kind = outro tipo

# Under the heading when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs = Os instantâneos precisam de Btrfs. O sistema usa { $fs }.

# Help text of the No snapshots card when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs-about = Os instantâneos precisam de Btrfs. O sistema usa { $fs }. Escolha Btrfs para o sistema ao instalar o Debian.

# Headline of the Snapshots page when the computer has none.
settings-snap-no-snapshots = Nenhum instantâneo

# Heading of the card shown when the computer has no snapshots.
settings-snap-no-snapshots-title = Nenhum instantâneo

# Heading of the line shown when the computer has no snapshots.
settings-snap-no-snapshots-line = Nenhum instantâneo

# Shown in place of the list while the snapshots are read.
settings-snap-looking-short = Carregando…

# Heading of the line shown when the snapshots could not be read; the reason is under it.
settings-snap-not-read-line = Não foi possível ler os instantâneos

# Heading of the line shown when there are no snapshots yet.
settings-snap-none-line = Nenhum ainda

# Tip of the button that takes a snapshot now, and heading of its line.
settings-snap-take-now = Tirar instantâneo agora

# Under the Take a snapshot now heading when the computer started from a snapshot.
settings-snap-not-while = Reinicie normalmente primeiro.

# Heading of the line about systems set aside by restoring: how many there are.
settings-snap-set-aside =
    { $n ->
        [one] Um sistema antigo guardado à parte após uma restauração
       *[other] { $n } sistemas antigos guardados à parte após restaurações
    }

# Tip of the button that frees the space the set aside systems use.
settings-snap-free-them = Apagar

# Heading of the card for taking a snapshot.
settings-snap-take-one = Novo instantâneo

# Heading of a line on the Before restoring card: { $n } is the number of the snapshot started from.
settings-snap-started-line = Iniciado a partir do instantâneo { $n }

# Under the Started from snapshot heading.
settings-snap-nothing-kept = As mudanças não serão guardadas.

# Heading of a line on the Before restoring card.
settings-snap-files-too = Arquivos pessoais nos instantâneos

# Heading of the card about what to know before restoring.
settings-snap-before = Antes de restaurar

# Help text of the Before restoring card (the information button).
settings-snap-before-about = Iniciado a partir de um instantâneo, então nada feito agora é guardado. Para manter o sistema como está, clique em Restaurar instantâneo ao lado dele na lista e depois reinicie. A pasta pessoal pode fazer parte do sistema. Se for o caso, restaurar também devolve os arquivos pessoais ao que eram, então copie antes qualquer coisa nova para um lugar seguro.
# The title of a snapshot's row; { $n } is its number and { $when } its date.
settings-snapshots-row = { $n }  { $when }

# Name of the switch that keeps the system's own files read-only.
settings-snap-locked = Arquivos do sistema bloqueados

# Said beside the System files locked switch once it is turned on.
settings-snap-locked-now = Bloqueados

# Said beside the System files locked switch once it is turned off.
settings-snap-unlocked-now = Desbloqueados
