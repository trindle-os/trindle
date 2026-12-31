store-driver-head = { $name } contém um driver ou um serviço em segundo plano, então não pode rodar em um sandbox.
store-driver-install = Instalar
store-driver-ask = Instalar { $name } para o computador inteiro?
store-driver-warning-driver = Contém um driver, então não pode rodar em um sandbox. Passa a fazer parte do sistema e pode ler, alterar e apagar tudo neste computador. Um driver com defeito pode impedir o computador de iniciar.
store-driver-warning-service = Contém um serviço em segundo plano, então não pode rodar em um sandbox. Passa a fazer parte do sistema e pode ler, alterar e apagar tudo neste computador.
store-driver-warning-both = Contém um driver e um serviço em segundo plano, então não pode rodar em um sandbox. Passa a fazer parte do sistema e pode ler, alterar e apagar tudo neste computador. Um driver com defeito pode impedir o computador de iniciar.
store-driver-row-file = Arquivo
store-driver-row-holds = Contém
store-driver-row-also = Também instala
store-driver-row-removes = Remove
store-driver-row-snapshot = Instantâneo
store-driver-row-updates = Atualizações
store-driver-updates-none = Nenhuma
store-driver-updates-source = Da própria fonte
store-driver-also =
    { $count ->
        [0] Nada
        [one] { $count } pacote do Debian
       *[other] { $count } pacotes do Debian
    }
store-driver-nothing = Nada
store-driver-snapshot-made = Criado antes
store-driver-snapshot-none = Não disponível
store-driver-holds-driver = Driver
store-driver-holds-service = Serviço em segundo plano
store-driver-holds-startup = Scripts de inicialização
store-driver-holds-kernel = Parte do kernel
store-driver-holds-source = Fonte de software
store-driver-holds-key = Chave de assinatura
store-driver-holds-setuid = Programa com poderes de administrador: { $file }
store-driver-holds-sudo = Regra do sudo: { $file }
store-driver-holds-polkit = Regra de permissão: { $file }
store-driver-holds-cron = Tarefa agendada: { $file }
store-driver-holds-more = mais { $count }
store-driver-cancel = Cancelar
store-driver-go = Instalar
store-driver-reading = Lendo o pacote…
store-driver-installing = Instalando
store-driver-installed = { $name } está instalado para o computador inteiro.
store-driver-restart = Reinicie para concluir.
store-driver-secure-key = Com o Secure Boot ligado, este driver não será carregado até que a chave de drivers deste computador seja aprovada.
store-driver-secure-module = Com o Secure Boot ligado, este driver pode não ser carregado.
store-driver-no-snapshot = O instantâneo falhou. Instalar sem ele?
store-driver-changed = A instalação mudou. Confira de novo.
store-driver-row-driver = Driver, para o computador inteiro
store-driver-row-service = Serviço, para o computador inteiro
store-driver-row-both = Driver e serviço, para o computador inteiro
store-driver-row-half = Não concluído
store-driver-uninstall = Desinstalar
store-driver-stays = Permanece: { $what }
store-driver-stays-headers = Cabeçalhos do Linux
store-driver-removed = Removido: { $what }
store-driver-un-ask = Desinstalar { $name }?
store-driver-un-driver =
    { $count ->
        [0] O driver é removido. Depois disso, o computador precisa ser reiniciado.
        [one] O driver e { $count } pacote instalado com ele são removidos. Depois disso, o computador precisa ser reiniciado.
       *[other] O driver e { $count } pacotes instalados com ele são removidos. Depois disso, o computador precisa ser reiniciado.
    }
store-driver-un-both =
    { $count ->
        [0] O driver e o serviço em segundo plano dele são removidos. Depois disso, o computador precisa ser reiniciado.
        [one] O driver, o serviço em segundo plano dele e { $count } pacote instalado com ele são removidos. Depois disso, o computador precisa ser reiniciado.
       *[other] O driver, o serviço em segundo plano dele e { $count } pacotes instalados com ele são removidos. Depois disso, o computador precisa ser reiniciado.
    }
store-driver-un-service =
    { $count ->
        [0] O serviço em segundo plano é removido.
        [one] O serviço em segundo plano e { $count } pacote instalado com ele são removidos.
       *[other] O serviço em segundo plano e { $count } pacotes instalados com ele são removidos.
    }
store-driver-not-offered = O arquivo não contém driver nem serviço em segundo plano.
store-driver-unreadable = Não foi possível ler o pacote.
store-driver-bad-path = O pacote contém um caminho de arquivo que leva para fora do lugar dele.
store-driver-arch = O pacote é para computadores { $arch }.
store-driver-trindle = O pacote faz parte do Trindle.
store-driver-essential = O pacote se declara essencial.
store-driver-debian-name = O Debian tem um pacote chamado { $name }.
store-driver-no-lists = A lista de pacotes do Debian não existe. Procure atualizações primeiro.
store-driver-removes-needed = Isso removeria { $name }, de que o computador precisa.
store-driver-changes-needed = Precisa de uma versão mais nova de { $name }. Atualize o computador primeiro.
store-driver-replaces = Ele toma o lugar de { $name }.
store-driver-downgrade = Isso instalaria versões mais antigas de pacotes.
store-driver-elsewhere = Precisa de { $name }, que não é do Debian.
store-driver-overwrites = Isso sobrescreveria { $file }.
store-driver-diverts = Ele afasta arquivos de outro pacote.
store-driver-apt = Não pode ser instalado: { $why }
store-driver-not-regular = Não foi possível entregar o arquivo.
store-driver-too-big = O pacote é grande demais.
store-driver-not-same = O arquivo não é o que foi mostrado.
store-driver-snapshot-failed = O instantâneo falhou.
store-driver-failed = { $name } não foi instalado e foi retirado de novo.
store-driver-build = Não foi possível compilar o driver para este computador, então ele foi retirado de novo.
store-driver-stuck = { $name } está instalado só em parte. Desinstale-o em Instalados.
store-driver-diverted = { $name } afastou arquivos do sistema, então foi retirado de novo.
store-driver-not-listed = Isso não foi instalado a partir de um arquivo.
store-driver-other-version = A versão instalada mudou, então não foi removida.
store-driver-takes-more = Removê-lo também removeria { $name }.
store-driver-left = As próprias etapas de remoção dele falharam e foram ignoradas. Alguns arquivos dele podem ficar.
polkit-step-driver-take = Ler um pacote de driver
polkit-step-driver-install = Instalar { $name } para o computador inteiro a partir de { $file } ({ $code })
polkit-step-driver-remove = Desinstalar { $name } do computador inteiro
store-driver-snapshot-name = Antes de instalar { $name }
