
# machine translated (Brazilian Portuguese), not yet reviewed by a person.

# Under the app's name: its one line, with the maker left out because the app has none to show.
store-app-line-said = { $said }

# Under the app's name when only the maker is known.
store-app-line-by = Por { $by }

# Under the app's name: its one line, then who made it.
store-app-line-both = { $said }, por { $by }

# The state beside the dot while the app is being taken off.
store-app-state-removing = Removendo

# The state beside the dot while the app is being fetched.
store-app-state-downloading = Baixando

# The state beside the dot while Flatpak is putting the fetched app in.
store-app-state-putting-in = Instalando

# The state beside the dot while the app's own update goes in.
store-app-state-updating = Atualizando

# The state beside the dot for an installed app whose updates are held back and whose version is not known.
store-app-state-held = Instalado, atualizações retidas

# The state beside the dot for an installed app whose updates are held back.
store-app-state-held-version = Instalado, atualizações retidas na versão { $version }

# The state beside the dot for an installed app with an update waiting; the end says what waits.
store-app-state-waiting = Instalado, { $waits }

# The same, with the installed version.
store-app-state-waiting-version = Instalado, versão { $version }, { $waits }

# The state beside the dot for an installed app that is up to date.
store-app-state-current = Instalado, atualizado

# The same, with the installed version.
store-app-state-current-version = Instalado, versão { $version }, atualizado

# The state beside the dot for an app that is not installed and whose size is not known.
store-app-state-absent = Não instalado

# The same, with the size of the download.
store-app-state-absent-size = Não instalado, { $size } para baixar

# Word beside the spinner while the app is being taken off.
store-app-busy-removing = Removendo

# Word beside the spinner while the app is being put in.
store-app-busy-installing = Instalando

# Tip and spoken name of the round button that gives up a download.
store-app-stop = Parar

# SAFETY: needs a human review before it ships
# Tip and spoken name of the round button that takes the app off.
store-app-remove = Desinstalar

# Round button beside Update or Release that opens the app.
store-app-open-round = Abrir

# Main button that releases an app whose updates are held back.
store-app-release = Permitir atualizações

# Main button that updates the app.
store-app-update = Atualizar

# Main button that opens the app.
store-app-open = Abrir

# Main button that installs the app.
store-app-install = Instalar

# Button that opens the app's website.
store-app-website = Site

# In the picture frame when the app has no pictures.
store-app-no-pictures = Sem imagens

# In the picture frame when the picture could not be fetched.
store-app-picture-missed = O Trindle não conseguiu obter a imagem.

# In the picture frame while the picture is being fetched.
store-app-picture-fetching = Baixando a imagem…

# In the picture frame when the computer has no internet.
store-app-picture-offline = Conecte-se à internet para ver imagens.

# Between the picture buttons: which picture, when it has no caption.
store-app-picture-of = Imagem { $at } de { $n }

# Between the picture buttons: which picture, then its caption.
store-app-picture-of-caption = Imagem { $at } de { $n }: { $caption }

# Tip of the round button that shows the picture before.
store-app-picture-earlier = Imagem anterior

# Tip of the round button that shows the picture after.
store-app-picture-later = Próxima imagem

# Licence shown in Facts for an app that is not open source.
store-app-proprietary = Proprietário

# Name of the Facts card.
store-app-facts = Informações

# Facts line: the size of the download.
store-app-fact-download = Tamanho do download

# Facts line: where the app comes from.
store-app-fact-source = Origem

# Facts line: the version.
store-app-fact-version = Versão

# Facts line: the licence of an open source app.
store-app-fact-licence = Licença

# Facts line: the licence of an app that is not open source.
store-app-fact-licence-closed = Licença, não é código aberto

# Facts line: who made the app.
store-app-fact-made-by = Feito por

# Under the stars: how many people rated the app.
store-app-rating-from = { $stars }  de { $n ->
        [one] { $count } avaliação
        [many] { $count } avaliações
       *[other] { $count } avaliações
    }

# Under the stars when nobody has rated the app.
store-app-rating-none = Ainda sem avaliações

# Under the stars when ratings cannot be fetched.
store-app-rating-none-offline = Nenhuma avaliação para mostrar

# Under the stars while the ratings are being fetched.
store-app-rating-looking = Buscando avaliações…

# Last line of the Rating card: where the ratings come from.
store-app-rating-source = Do serviço aberto de avaliações do GNOME

# Last line of the Rating card when there is no internet.
store-app-rating-offline = O computador não está conectado à internet

# Name of the Rating card.
store-app-rating = Avaliação

# Text of the About card when the app says nothing of itself.
store-app-no-description = Sem descrição

# Name of the About card.
store-app-about = Sobre

# Heading of a review that has no title.
store-app-review-no-title = Sem título

# Under What people say when nobody has written.
store-app-people-none = Ainda sem comentários

# Under What people say when there is no internet.
store-app-people-offline = Conecte-se à internet para ler as avaliações.

# Under What people say while reviews are being fetched.
store-app-people-looking = Carregando avaliações…

# Name of the card of reviews.
store-app-people = Avaliações
# Name of a star row in the ratings bars, such as 5 ★. { $n } is the number of stars.
store-app-stars = { $n } ★
# Under a review: who wrote it and when. { $who } is the name, { $when } the date.
store-review-by-when = { $who }, { $when }

# Facts line: when the app's project was made.
store-app-fact-created = Criado

