
# machine translated (Brazilian Portuguese), not yet reviewed by a person.

# Name of the Settings page about the wallpaper, in the list and as its heading.
settings-wallpaper-title = Papel de parede

# Words a person might type into the Settings search to find the wallpaper page; separate them with spaces.
settings-wallpaper-keywords = fundo imagem apresentação slideshow foto

# Choice in the list of how long each picture stays.
settings-wallpaper-every-10s = 10 segundos

# Choice in the list of how long each picture stays.
settings-wallpaper-every-30s = 30 segundos

# Choice in the list of how long each picture stays.
settings-wallpaper-every-1m = 1 minuto

# Choice in the list of how long each picture stays.
settings-wallpaper-every-5m = 5 minutos

# Choice in the list of how long each picture stays.
settings-wallpaper-every-15m = 15 minutos

# Choice in the list of how long each picture stays.
settings-wallpaper-every-30m = 30 minutos

# Choice in the list of how long each picture stays.
settings-wallpaper-every-1h = 1 hora

# Choice in the list of how long each picture stays.
settings-wallpaper-every-1d = 1 dia

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-fill = Preencher a tela

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-fit = Ajustar a imagem inteira

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-center = Centralizar, tamanho real

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-stretch = Esticar

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-tile = Repetir em mosaico

# Choice in the list of the order pictures change in: at random.
settings-wallpaper-order-shuffle = Aleatória

# Choice in the list of the order pictures change in: by file name.
settings-wallpaper-order-name = Pelo nome do arquivo

# Red words when the program that draws the wallpaper would not start.
settings-wallpaper-no-changer = O Trindle não conseguiu iniciar o programa que troca o papel de parede.

# Under the large picture, when counting; { $used } of { $all } pictures are used.
settings-wallpaper-count =
    { $all ->
        [one] { $used } de { $all } imagem
        [many] { $used } de { $all } de imagens
       *[other] { $used } de { $all } imagens
    }

# Under the large picture; { $folder } is a folder with no pictures in it.
settings-wallpaper-empty-folder = { $folder } não tem imagens

# Under the large picture, for the pictures that come with Trindle; { $used } of { $all } are used.
settings-wallpaper-count-own =
    { $all ->
        [one] { $used } de { $all } imagem que acompanha o Trindle
        [many] { $used } de { $all } de imagens que acompanham o Trindle
       *[other] { $used } de { $all } imagens que acompanham o Trindle
    }

# Under the large picture, for a folder; { $used } of { $all } pictures are used and { $folder } is the folder.
settings-wallpaper-count-folder =
    { $all ->
        [one] { $used } de { $all } imagem de { $folder }
        [many] { $used } de { $all } de imagens de { $folder }
       *[other] { $used } de { $all } imagens de { $folder }
    }

# Under the large picture, for one of Trindle's own pictures; { $name } is its name.
settings-wallpaper-file-own = { $name }, uma das imagens que acompanham o Trindle

# Under the large picture when there is only a colour.
settings-wallpaper-plain-below = Uma cor lisa, definida abaixo.

# Under the large picture when the picture or folder has gone.
settings-wallpaper-gone-below = A imagem ou a pasta não está mais lá. Escolha outra.

# Sentence about the wallpaper when it is a plain colour.
settings-wallpaper-plain = Cor lisa
# Sentence about the wallpaper when pictures change; { $place } is own (Trindle's pictures) or folder, { $every } is how often, { $used } of { $all } pictures are used, { $folder } is the folder's name. { $tail } says which added sentences follow: none, more, left or both; { $more } and { $left } are those sentences.
settings-wallpaper-changing =
    { $place ->
        [own]
            { $all ->
                [one] Uma nova imagem a cada { $every }, usando { $used } da { $all } imagem que vem com o Trindle.
               *[other] Uma nova imagem a cada { $every }, usando { $used } das { $all } imagens que vêm com o Trindle.
            }
       *[folder]
            { $all ->
                [one] Uma nova imagem a cada { $every }, usando { $used } da { $all } imagem em { $folder }.
               *[other] Uma nova imagem a cada { $every }, usando { $used } das { $all } imagens em { $folder }.
            }
    }{ $tail ->
        [more] { " " }{ $more }
        [left] { " " }{ $left }
        [both] { " " }{ $more } { $left }
       *[none] { "" }
    }

# Sentence about the wallpaper when its folder has no pictures; { $folder } is the folder.
settings-wallpaper-empty-folder-choose = A pasta { $folder } não tem imagens. Escolha outra.

# Added to the sentence about the wallpaper when a folder holds more than Trindle looks through.
settings-wallpaper-more-than-looked-at = A pasta tem mais imagens do que o Trindle consegue examinar, então algumas podem ficar de fora.

# Sentence about the wallpaper for one of Trindle's own pictures; { $name } is its name.
settings-wallpaper-file-own-said = { $name }, uma das imagens que acompanham o Trindle.

# Sentence about the wallpaper for one chosen picture; { $name } is its name.
settings-wallpaper-file-one = A imagem { $name } é sempre mostrada.

# Sentence about the wallpaper when the chosen picture cannot be used; { $why } is the reason.
settings-wallpaper-file-refused = O Trindle não está usando essa imagem. { $why } Em vez dela, a imagem do próprio Trindle é mostrada.

# Sentence about the wallpaper when the picture has gone.
settings-wallpaper-file-gone = A imagem não está mais lá. Escolha uma imagem ou uma pasta.

# Small word drawn in the corner of a moving picture's tile.
settings-wallpaper-animated = Animada

# Title of the window for choosing a picture.
settings-wallpaper-chooser-title = Escolher imagem

# Name of the filter in that window that shows only pictures.
settings-wallpaper-chooser-filter = Imagens

# Title of the window for choosing a folder of pictures.
settings-wallpaper-chooser-folder = Escolher pasta de imagens

# Spoken description of the large picture when the wallpaper is a plain colour.
settings-wallpaper-plain-name = Uma cor lisa

# Name of the large picture of what is on the screen.
settings-wallpaper-on-screen = Na tela

# Title of the Wallpaper card.
settings-wallpaper-card-title = Papel de parede

# Heading of the wallpaper line, and name of its switch.
settings-wallpaper-wallpaper = Papel de parede

# Heading of the line for choosing where the picture comes from.
settings-wallpaper-picture = Imagem

# Name of the round button that chooses one picture.
settings-wallpaper-choose-picture-button = Escolher imagem

# Name of the round button that chooses a folder of pictures.
settings-wallpaper-choose-folder = Escolher pasta

# Name of the round button that chooses Trindle's own pictures.
settings-wallpaper-own-pictures = Imagens do próprio Trindle

# Heading of the fit line.
settings-wallpaper-fit = Ajuste

# Name of the list of how the picture fits the screen.
settings-wallpaper-fit-name = Ajuste

# Heading of the colour line.
settings-wallpaper-colour = Cor

# Small words under the colour line when a picture covers it.
settings-wallpaper-colour-hidden = Escondida pela imagem.

# Placeholder and name of the box for typing the colour as a hex code; the example is a code.
settings-wallpaper-colour-hex = Um código hexadecimal, como #09090b

# Small words on the cards that are greyed while the wallpaper is off.
settings-wallpaper-waits = Ligue o Papel de parede para usá-los.

# Heading of the line, and name of its switch, for changing the picture now and then.
settings-wallpaper-rotate = Trocar imagens

# Heading of the line, and name of its list, for how long each picture stays.
settings-wallpaper-every = Trocar a cada

# Heading of the line, and name of its list, for the order pictures change in.
settings-wallpaper-order = Ordem

# Heading of the line, and name of its button, for moving to the next picture.
settings-wallpaper-next = Próxima imagem

# Title of the Changing pictures card.
settings-wallpaper-changing-title = Imagens que mudam

# Title of the Pictures card.
settings-wallpaper-pictures-title = Imagens

# Spoken description of the empty frame shown when there are no pictures.
settings-wallpaper-no-pictures-name = Sem imagens

# Heading of the line shown when there are no pictures to choose from.
settings-wallpaper-no-pictures = Não há imagens para escolher
