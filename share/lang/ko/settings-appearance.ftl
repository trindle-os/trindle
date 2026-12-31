# machine translated (Korean), not yet reviewed by a person.

# Settings page "Appearance": themes, highlight colour, reading the screen aloud, icons, fonts and the pointer. The names of the palette colours come from the toolkit.

## Page (src/settings/panels/appearance.rs)

# Name of the Settings page about appearance, in the list and as its heading.
settings-appearance-title = 화면 모양
# Words a person might type into the Settings search to find the appearance page; separate them with spaces.
settings-appearance-keywords = 색 색상 강조 테마 모양 스킨 유리 어둡게 밝게 모드 햇빛 밝은 아이콘 글꼴 폰트 커서 포인터 화면 낭독기 시각장애 읽기 소리 접근성 라벨 이름 툴팁 가리키기
# Question along the bottom of the page while a theme is on trial.
settings-appearance-foot-keep = 모양을 유지할까요?
# Small words beside the question along the bottom while a theme is on trial.
settings-appearance-foot-escape = Escape를 눌러 되돌리기

## Looks and the top sentence

# Name of the dark look, on a theme's button and in the top sentence.
settings-appearance-look-dark = 어둡게
# Name of the light look, on a theme's button and in the top sentence.
settings-appearance-look-light = 밝게
# The dark look in the middle of a sentence, so in lower case where the language does that.
settings-appearance-look-dark-lower = 어두운
# The light look in the middle of a sentence, so in lower case where the language does that.
settings-appearance-look-light-lower = 밝은
# Spoken name of a theme's Dark or Light button; { $name } is the theme and { $look } the look.
settings-appearance-theme-spoken = { $name }, { $look }
# Spoken description of the small picture of a theme; { $name } is the theme and { $look } its look, such as dark.
settings-appearance-sample-spoken = { $name } 미리 보기, { $look }
# Said aloud after Dark or Light was chosen; { $look } is dark or light.
settings-appearance-aloud-look = { $look } 모양이에요.
# Sentence at the top of the page when a theme cannot be used; { $theme } is its name and { $why } the reason.
settings-appearance-top-unusable = { $theme } 테마를 쓸 수 없어서 Trindle 기본 모양을 쓰고 있어요. { $why }
# Sentence at the top of the page for a theme that has dark and light looks; { $theme } is the theme, { $look } dark or light, { $accent } the highlight colour and { $shape } round or square.
settings-appearance-top-theme-look = { $theme } 테마, { $look } 모양, 강조 색 { $accent }, { $shape } 아이콘이에요.
# Sentence at the top of the page for a theme with one look; { $theme } is the theme, { $accent } the highlight colour and { $shape } round or square.
settings-appearance-top-theme = { $theme } 테마, 강조 색 { $accent }, { $shape } 아이콘이에요.
# Sentence at the top of the page when no theme is chosen; { $look } is Dark or Light, { $accent } the highlight colour and { $shape } round or square.
settings-appearance-top-look = { $look }, 강조 색 { $accent }, { $shape } 아이콘이에요.
# Shape of the icons in the top sentence.
settings-appearance-shape-square = 사각
# Shape of the icons in the top sentence.
settings-appearance-shape-round = 둥근
# Name of Trindle's own highlight colour, first in the list of colours.
settings-appearance-trindle-yellow = Trindle 노랑

## Theme card

# Red words under the icon shape line when the icons could not be remade.
settings-appearance-no-icons = Trindle이 아이콘을 모두 바꾸지 못해서 일부는 예전 모양 그대로예요. 다시 시도하려면 아이콘 세트를 다시 고르세요.
# Small words on a theme's tile when Trindle made some of its colours clearer.
settings-appearance-corrected = Trindle이 일부 글자를 읽기 쉽게 고쳤어요.
# Said aloud when a theme is tried; { $theme } is its name and { $seconds } how long until the old look comes back.
settings-appearance-aloud-trying =
    { $seconds ->
       *[other] { $theme } 테마를 써 보는 중이에요. 유지를 누르지 않으면 { $seconds }초 뒤에 이전 모양으로 돌아가요. 지금 돌아가려면 Escape를 누르세요.
    }
# Name of Trindle's own theme when none is named.
settings-appearance-trindle = Trindle
# Said aloud when a theme was kept; { $theme } is its name.
settings-appearance-aloud-kept = { $theme } 테마를 유지했어요.
# Red words under the Theme line when the old look could not be written back.
settings-appearance-back-failed = 시간이 다 되면 이전 모양으로 돌아가요.
# Said aloud when the look from before is back.
settings-appearance-aloud-back = 이전 모양으로 돌아왔어요.
# Title of the window for choosing a theme file.
settings-appearance-chooser-title = 테마 고르기
# Name of the filter in that window that shows only themes.
settings-appearance-chooser-filter = 테마
# Words under the Add a theme line after a theme was added; { $name } is its name.
settings-appearance-added = { $name } 추가됨
# Red words under the Theme line when a theme could not be removed.
settings-appearance-not-removed = 테마를 제거하지 못했어요. 다시 시도하세요.
# Red words under the theme tiles when a theme cannot be used; { $theme } is its name and { $why } the reason.
settings-appearance-cannot-use = Trindle이 { $theme } 테마를 쓸 수 없어요. { $why }
# Name of the bin button that removes one of the person's own themes.
settings-appearance-remove-theme = 테마 빼기
# Name of the button that chooses a theme; { $name } is the theme.
settings-appearance-use-theme = { $name } 사용
# Small words on a theme's tile naming its author; { $author } is the name.
settings-appearance-by = 만든 이: { $author }
# Name of the button that adds a theme, and heading of its line.
settings-appearance-add-theme = 테마 추가
# Spoken name of the turning ring shown while themes are being found.
settings-appearance-looking = 테마 찾는 중
# Title of the Theme card.
settings-appearance-theme-card = 테마
# Heading of the line holding the theme tiles.
settings-appearance-theme-line = 테마
# Words of the link that opens help about what a theme file holds.
settings-appearance-theme-file-help = 테마 파일 내용

## Colour

# Red words under the colour box when what was typed is not a colour.
settings-appearance-hex-bad = 0-9와 a-f를 쓰세요. 예: #fbc711.
# Spoken description of the small dot that shows the colour typed.
settings-appearance-dot = 입력한 색
# Placeholder of the box for typing a colour code.
settings-appearance-hex-code = 16진수 코드
# Spoken name of the box for typing a colour as a hex code; the example is a code.
settings-appearance-hex-spoken = 16진수 코드로 입력하는 모든 색, 예: #fbc711
# Heading of the line for typing any colour.
settings-appearance-any-colour = 아무 색
# Title of the Colour card.
settings-appearance-colour-title = 색
# Heading of the line with the highlight colour swatches.
settings-appearance-highlight = 강조 색

## Reading the screen

# Heading of the line, and name of its switch, for reading the screen aloud.
settings-appearance-reader = 소리 내어 읽기
# Heading of the line, and name of its switch, for keeping labels while pointing.
settings-appearance-labels = 라벨 유지
# Title of the Reading the screen card.
settings-appearance-reading-title = 화면 읽기
## Icons

# Name of the set of round icons.
settings-appearance-icons-circles = 원형
# Name of the set of square icons.
settings-appearance-icons-squares = 사각형
# Words beside the turning ring while the icons are remade.
settings-appearance-icons-working = 아이콘 바꾸는 중
# Words under the shape line after the icons were remade.
settings-appearance-icons-changed = 바꿨어요
# Name of the button that chooses an icon set; { $name } is the set, such as Circles.
settings-appearance-icons-set = { $name } 아이콘
# Heading of the line for the shape of the icons.
settings-appearance-shape = 모양
# Title of the Icons card.
settings-appearance-icons-title = 아이콘
## Text

# Name of the list of font families, and heading of the font line.
settings-appearance-font = 글꼴
# Name of the font line's choice before the font in use has been read, so a screen reader has a word to say.
settings-appearance-font-default = 기본
# Name of the list of font sizes.
settings-appearance-font-size = 글꼴 크기
# Name of the button that adds fonts, and heading of its line.
settings-appearance-add-fonts = 글꼴 추가
# Words of the link that opens help about what a font file must contain.
settings-appearance-fonts-help = 파일 요건
# Title of the Text card.
settings-appearance-text-title = 글자
# Title of the window for choosing font files.
settings-appearance-chooser-fonts = 글꼴 고르기
# Red words when a font could not be replaced; { $name } is the file name.
settings-appearance-font-not-replaced = { $name }을(를) 바꾸지 못했어요. 다시 시도하세요.
# Words after one font took the place of the one there; { $name } is the file name.
settings-appearance-font-replaced-one = Trindle이 { $name }을(를) 바꿨어요. 지금부터 시작하는 프로그램에 적용돼요.
# Words after several fonts took the place of the ones there; { $n } of { $total } were done.
settings-appearance-font-replaced-some = Trindle이 글꼴 { $total }개 중 { $n }개를 바꿨어요. 지금부터 시작하는 프로그램에 적용돼요.
# Words after fonts were added; { $n } is how many.
settings-appearance-fonts-added =
    { $n ->
       *[other] 글꼴 { $n }개 추가됨
    }
# Words after added fonts were already in the list.
settings-appearance-fonts-in-list = 이미 목록에 있는 글꼴

## Pointer

# Choice in the list of cursor sizes: the normal size.
settings-appearance-cursor-normal = 보통
# Choice in the list of cursor sizes: a large size.
settings-appearance-cursor-large = 크게
# Choice in the list of cursor sizes: the largest size.
settings-appearance-cursor-larger = 더 크게
# Spoken name of a picture of a cursor size; { $size } is its name, such as Large.
settings-appearance-pointer-spoken = 포인터 { $size }
# Name of Trindle's own pointer set in the list of pointer sets: the one every Trindle starts with.
settings-appearance-cursor-standard = 표준
# Name of Trindle's own big pointer set in the list of pointer sets.
settings-appearance-cursor-big = 큰 포인터
# Name of the list of cursor themes, and heading of its line.
settings-appearance-cursor = 포인터
# Name of the list of cursor sizes, and heading of its line.
settings-appearance-cursor-size = 포인터 크기
# Title of the Pointer card.
settings-appearance-pointer-title = 포인터
