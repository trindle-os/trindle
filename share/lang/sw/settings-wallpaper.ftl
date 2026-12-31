
# machine translated (Swahili), not yet reviewed by a person.

# Name of the Settings page about the wallpaper, in the list and as its heading.
settings-wallpaper-title = Mandharinyuma

# Words a person might type into the Settings search to find the wallpaper page; separate them with spaces.
settings-wallpaper-keywords = mandharinyuma picha onyesho la picha ukuta wallpaper background picture slideshow photo

# Choice in the list of how long each picture stays.
settings-wallpaper-every-10s = sekunde 10

# Choice in the list of how long each picture stays.
settings-wallpaper-every-30s = sekunde 30

# Choice in the list of how long each picture stays.
settings-wallpaper-every-1m = dakika 1

# Choice in the list of how long each picture stays.
settings-wallpaper-every-5m = dakika 5

# Choice in the list of how long each picture stays.
settings-wallpaper-every-15m = dakika 15

# Choice in the list of how long each picture stays.
settings-wallpaper-every-30m = dakika 30

# Choice in the list of how long each picture stays.
settings-wallpaper-every-1h = saa 1

# Choice in the list of how long each picture stays.
settings-wallpaper-every-1d = siku 1

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-fill = Jaza skrini

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-fit = Ikae, picha nzima ionekane

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-center = Katikati, ukubwa halisi

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-stretch = Nyoosha

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-tile = Rudia

# Choice in the list of the order pictures change in: at random.
settings-wallpaper-order-shuffle = Kwa mpangilio holela

# Choice in the list of the order pictures change in: by file name.
settings-wallpaper-order-name = Kwa jina la faili

# Red words when the program that draws the wallpaper would not start.
settings-wallpaper-no-changer = Trindle haikuweza kuanzisha programu inayobadilisha mandharinyuma.

# Under the large picture, when counting; { $used } of { $all } pictures are used.
settings-wallpaper-count =
    { $all ->
        [one] picha { $used } kati ya { $all }
       *[other] picha { $used } kati ya { $all }
    }

# Under the large picture; { $folder } is a folder with no pictures in it.
settings-wallpaper-empty-folder = { $folder } haina picha

# Under the large picture, for the pictures that come with Trindle; { $used } of { $all } are used.
settings-wallpaper-count-own =
    { $all ->
        [one] picha { $used } kati ya { $all } zinazokuja na Trindle
       *[other] picha { $used } kati ya { $all } zinazokuja na Trindle
    }

# Under the large picture, for a folder; { $used } of { $all } pictures are used and { $folder } is the folder.
settings-wallpaper-count-folder =
    { $all ->
        [one] picha { $used } kati ya { $all } kutoka { $folder }
       *[other] picha { $used } kati ya { $all } kutoka { $folder }
    }

# Under the large picture, for one of Trindle's own pictures; { $name } is its name.
settings-wallpaper-file-own = { $name }, moja ya picha zinazokuja na Trindle

# Under the large picture when there is only a colour.
settings-wallpaper-plain-below = Rangi moja, iliyowekwa hapa chini.

# Under the large picture when the picture or folder has gone.
settings-wallpaper-gone-below = Picha au folda haipo tena. Chagua nyingine.

# Sentence about the wallpaper when it is a plain colour.
settings-wallpaper-plain = Rangi moja
# Sentence about the wallpaper when pictures change; { $place } is own (Trindle's pictures) or folder, { $every } is how often, { $used } of { $all } pictures are used, { $folder } is the folder's name. { $tail } says which added sentences follow: none, more, left or both; { $more } and { $left } are those sentences.
settings-wallpaper-changing =
    { $place ->
        [own]
            { $all ->
                [one] Picha mpya kila { $every }, kutoka { $used } kati ya picha { $all } inayokuja na Trindle.
               *[other] Picha mpya kila { $every }, kutoka { $used } kati ya picha { $all } zinazokuja na Trindle.
            }
       *[folder]
            { $all ->
                [one] Picha mpya kila { $every }, kutoka { $used } kati ya picha { $all } iliyo kwenye { $folder }.
               *[other] Picha mpya kila { $every }, kutoka { $used } kati ya picha { $all } zilizo kwenye { $folder }.
            }
    }{ $tail ->
        [more] { " " }{ $more }
        [left] { " " }{ $left }
        [both] { " " }{ $more } { $left }
       *[none] { "" }
    }

# Sentence about the wallpaper when its folder has no pictures; { $folder } is the folder.
settings-wallpaper-empty-folder-choose = Folda { $folder } haina picha. Chagua nyingine.

# Added to the sentence about the wallpaper when a folder holds more than Trindle looks through.
settings-wallpaper-more-than-looked-at = Folda ina picha nyingi kuliko Trindle inavyoweza kukagua, kwa hiyo baadhi huenda zimeachwa.

# Sentence about the wallpaper for one of Trindle's own pictures; { $name } is its name.
settings-wallpaper-file-own-said = { $name }, moja ya picha zinazokuja na Trindle.

# Sentence about the wallpaper for one chosen picture; { $name } is its name.
settings-wallpaper-file-one = { $name } huonyeshwa kila wakati.

# Sentence about the wallpaper when the chosen picture cannot be used; { $why } is the reason.
settings-wallpaper-file-refused = Trindle haitumii picha hiyo. { $why } Picha ya Trindle yenyewe inaonyeshwa badala yake.

# Sentence about the wallpaper when the picture has gone.
settings-wallpaper-file-gone = Picha haipo tena. Chagua picha au folda.

# Small word drawn in the corner of a moving picture's tile.
settings-wallpaper-animated = Inasogea

# Title of the window for choosing a picture.
settings-wallpaper-chooser-title = Chagua picha

# Name of the filter in that window that shows only pictures.
settings-wallpaper-chooser-filter = Picha

# Title of the window for choosing a folder of pictures.
settings-wallpaper-chooser-folder = Chagua folda ya picha

# Spoken description of the large picture when the wallpaper is a plain colour.
settings-wallpaper-plain-name = Rangi moja

# Name of the large picture of what is on the screen.
settings-wallpaper-on-screen = Kwenye skrini

# Title of the Wallpaper card.
settings-wallpaper-card-title = Mandharinyuma

# Heading of the wallpaper line, and name of its switch.
settings-wallpaper-wallpaper = Mandharinyuma

# Heading of the line for choosing where the picture comes from.
settings-wallpaper-picture = Picha

# Name of the round button that chooses one picture.
settings-wallpaper-choose-picture-button = Chagua picha

# Name of the round button that chooses a folder of pictures.
settings-wallpaper-choose-folder = Chagua folda

# Name of the round button that chooses Trindle's own pictures.
settings-wallpaper-own-pictures = Picha za Trindle yenyewe

# Heading of the fit line.
settings-wallpaper-fit = Mkao

# Name of the list of how the picture fits the screen.
settings-wallpaper-fit-name = Mkao

# Heading of the colour line.
settings-wallpaper-colour = Rangi

# Small words under the colour line when a picture covers it.
settings-wallpaper-colour-hidden = Imefichwa na picha.

# Placeholder and name of the box for typing the colour as a hex code; the example is a code.
settings-wallpaper-colour-hex = Msimbo wa hex, mfano #09090b

# Small words on the cards that are greyed while the wallpaper is off.
settings-wallpaper-waits = Washa Mandharinyuma ili kuzitumia.

# Heading of the line, and name of its switch, for changing the picture now and then.
settings-wallpaper-rotate = Badilisha picha

# Heading of the line, and name of its list, for how long each picture stays.
settings-wallpaper-every = Badilisha kila

# Heading of the line, and name of its list, for the order pictures change in.
settings-wallpaper-order = Mpangilio

# Heading of the line, and name of its button, for moving to the next picture.
settings-wallpaper-next = Picha inayofuata

# Title of the Changing pictures card.
settings-wallpaper-changing-title = Picha zinazobadilika

# Title of the Pictures card.
settings-wallpaper-pictures-title = Picha

# Spoken description of the empty frame shown when there are no pictures.
settings-wallpaper-no-pictures-name = Hakuna picha

# Heading of the line shown when there are no pictures to choose from.
settings-wallpaper-no-pictures = Hakuna picha za kuchagua
