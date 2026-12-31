# machine translated (Korean), not yet reviewed by a person.

# Settings: the Users page (src/settings/panels/users.rs).

## The Users page (src/settings/panels/users.rs)

# Name of the Users page, in the page list and as its heading.
settings-users-title = 사용자
# Words people may search for to find the Users page, separated by spaces.
settings-users-keywords = 계정 사람 비밀번호 사진 그림 관리자 지문 지문 인식기 fingerprint finger reader
# Beside a change that is waiting for the administrator's password to be typed.
settings-users-waiting = 비밀번호를 기다리는 중…
# Headline of the Users page when nobody on the computer is an administrator.
settings-users-sum-nobody-admin = 관리자가 없어서 아무도 모두를 위해 설치하거나 바꿀 수 없어요.
# Headline of the Users page when you are the only person and an administrator.
settings-users-sum-only-you = 한 사람이 컴퓨터를 쓰고, 관리자예요.
# Headline of the Users page when one person who is not you uses the computer.
settings-users-sum-only-one = 한 사람이 컴퓨터를 써요.
# Headline of the Users page: how many people use the computer, and you are the one administrator.
settings-users-sum-you-admin =
    { $n ->
       *[other] { $n }명이 컴퓨터를 써요. 로그인한 사람이 관리자예요.
    }
# Headline of the Users page: how many people use the computer, and one of them is the administrator.
settings-users-sum-one-admin =
    { $n ->
       *[other] { $n }명이 컴퓨터를 써요. 그중 한 명이 관리자예요.
    }
# Headline of the Users page: how many people use the computer and how many are administrators.
settings-users-sum-admins =
    { $n ->
       *[other] { $n }명이 컴퓨터를 써요. 그중 { $a }명이 관리자예요.
    }
# Under a person's name on their card when the card is yours.
settings-users-this-is-you = 현재 로그인함
# Under a person's name on their card when the card is someone else's: the name shown is their login name.
settings-users-login-name = 로그인 이름
# Tip of the round button on a person's card that picks their picture, and title of the window that opens.
settings-users-choose-picture = 사진 고르기
# Name of the picture type filter in the window for choosing a person's picture.
settings-users-pictures-filter = 사진
# Tip of the round button on a person's card that changes their password.
settings-users-change-password = 비밀번호 바꾸기
# Tip of the round button on a person's card that deletes them and their files.
settings-users-delete = 계정과 파일 삭제
# Said beside a person once they are deleted.
settings-users-deleted = 삭제됨
# Label of the administrator switch and of the line it sits on, on a person's card and in the Add someone form.
settings-users-administrator = 관리자
# Tip of the administrator switch on your own card, and said when you press it: you cannot remove your own administrator rights.
settings-users-cannot-take-away = 사용 중인 계정의 관리자 권한은 없앨 수 없어요.
# Said beside a person after they are made an administrator.
settings-users-admin-now = 이제 관리자
# Said beside a person after they stop being an administrator.
settings-users-admin-no-longer = 더 이상 관리자 아님
# Typing box in the change password form, for your own current password.
settings-users-current-password = 현재 비밀번호
# Typing box in the change password form for the new password.
settings-users-new-password = 새 비밀번호
# Typing box in the change password form where the new password is typed again.
settings-users-again = 비밀번호 다시 입력
# Button in the change password form that saves the new password.
settings-users-save = 저장
# Spoken name of the Save button in the change password form.
settings-users-save-new = 비밀번호 저장
# Tip of the button that closes a form on the Users page without saving.
settings-users-cancel = 취소
# Red words in the change password form when your current password was left empty.
settings-users-need-current = 저장된 로그인이 계속 작동하도록 현재 비밀번호도 입력하세요.
# Red words in the change password form when the new password is too short.
settings-users-at-least-8 = 8자 이상으로 입력하세요.
# Red words in the change password form when the two new passwords differ.
settings-users-no-match = 비밀번호가 일치하지 않아요.
# Said beside a person once their password is changed.
settings-users-password-changed = 비밀번호가 바뀌었어요
# Red words after a password change when the saved logins could not take the new password.
settings-users-not-rekeyed = 비밀번호는 바뀌었지만 저장된 로그인은 아직 예전 비밀번호를 써요.
# Red words when the chosen file is not a picture the page can use.
settings-users-png-please = PNG, JPG, WebP 사진을 고르세요.
# Red words when a person's picture could not be changed.
settings-users-picture-not-changed = 사진을 바꾸지 못했어요. 다시 시도하세요.
# Red words when your new picture works at login but could not be copied to your home folder.
settings-users-picture-not-shared = 사진은 로그인 화면에 나오지만, Trindle이 다른 프로그램과 공유하지 못했어요.
# Heading of the form for adding a person.
settings-users-add-someone = 사람 추가
# Heading of the line in the Add someone form that holds the button.
settings-users-new-account = 새 계정
# Typing box in the Add someone form for the person's full name.
settings-users-full-name = 전체 이름
# Typing box in the Add someone form for the login name.
settings-users-login-name-lower = 로그인 이름 (소문자)
# Typing box in the Add someone form for the first password.
settings-users-password = 비밀번호
# Tip of the button that adds the new person.
settings-users-add-this = 사람 추가
# Red words when the login name typed is not allowed.
settings-users-login-rules = 로그인 이름은 영문 소문자와 숫자만 쓸 수 있고, 문자로 시작해야 해요.
# Red words when the new person's password is too short.
settings-users-password-8 = 비밀번호는 8자 이상이어야 해요.
# Red words when the login name typed is already taken: the name is { $name }.
settings-users-exists = { $name }은(는) 이미 있어요.
# Heading of the Saved logins card.
settings-users-saved-logins = 저장된 로그인
# Heading of the line on the Saved logins card when the logins are kept by Trindle's keyring.
settings-users-kept-trindle = Trindle 키링에 있음
# Heading of the line on the Saved logins card when the logins are kept by GNOME's keyring.
settings-users-kept-gnome = GNOME 키링에 있음
# Under the heading when the logins are still kept by GNOME's keyring.
settings-users-could-not-move = 로그인할 때 Trindle이 옮기지 못했어요.
# Tip of the button that moves saved logins to Trindle's keyring.
settings-users-move-keyring = Trindle 키링으로 옮기기
# Typing box for your password in the form for moving saved logins.
settings-users-your-password = 로그인 비밀번호
# Tip of the button that starts moving the saved logins.
settings-users-go-ahead = 지금 옮기기
# Typing box for the password of one GNOME keyring that stayed shut: the keyring's name is { $name }.
settings-users-password-for = { $name }의 비밀번호
# Red words when the move of saved logins was started without a password.
settings-users-your-password-please = 로그인 비밀번호를 입력하세요.
# Said beside the Saved logins line while they are copied.
settings-users-copying = 저장된 로그인을 복사하는 중…
# Said beside the Saved logins line when the copy is done: how many logins were copied.
settings-users-copied = { $n }개 복사됨
# Red words when keyrings stayed shut: the keyrings' names are { $names } and there are { $n } of them.
settings-users-nothing-moved =
    { $n ->
       *[other] 아직 아무것도 옮기지 않았어요. { $names }의 비밀번호를 입력하세요.
    }
# Red words when the move of saved logins stopped unexpectedly.
settings-users-stopped = 끝내지 못했어요. 다시 시도하세요.
# Words in place of the people while the accounts are still being read.
settings-users-looking-accounts = 계정을 확인하는 중…
# Heading of the placeholder card shown while the accounts are being read.
settings-users-people = 사람
# Under the Administrator line of the placeholder card.
settings-users-looking = 불러오는 중…

# Title of the card for the fingerprints that unlock the screen; shown only with a fingerprint reader.
settings-users-fingers-title = 지문

# Heading of the line for adding a fingerprint.
settings-users-fingers-add = 지문 추가

# Name of the list for choosing which finger to add.
settings-users-fingers-which = 손가락

# Name of the button that starts adding the chosen finger.
settings-users-fingers-start = 손가락 추가

# Name of the button that stops adding a finger.
settings-users-fingers-stop = 중지

# Name of the bin button that removes a fingerprint.
settings-users-fingers-remove = 지문 빼기

# The fingerprint ring's name for a screen reader while adding: { $done } touches done of { $all } the reader wants.
settings-users-fingers-touches = { $all }번 중 { $done }번 터치

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipes = { $all }번 중 { $done }번 쓸기

# While adding, once the reader waits for a touch; the ring shows how many are done.
settings-users-fingers-touch-on = 대고, 떼고, 반복하세요

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipe-on = 리더 위로 손가락 쓸기

# While adding, when the reader could not read the last touch.
settings-users-fingers-touch-again = 리더가 읽지 못했어요. 다시 대세요.

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipe-again = 리더가 읽지 못했어요. 다시 쓸어 주세요.

# Under Add fingerprint until the password is given: nothing is read yet.
settings-users-fingers-wait-password = 비밀번호를 기다리는 중이에요. 아직 리더에 손대지 마세요.

# The same, when a paired phone is asked first and the password box follows.
settings-users-fingers-wait-phone = 휴대전화, 그다음 비밀번호를 기다리는 중이에요. 아직 리더에 손대지 마세요.

# While adding: the reader says the touch was too light, too quick or unclear.
settings-users-fingers-retry-scan = 읽지 못했어요. 조금 더 세게 누르고 움직이지 않은 채 다시 대세요.

# While adding: a swipe was too short.
settings-users-fingers-retry-short = 너무 짧게 밀었어요. 끝까지 다시 미세요.

# While adding: the finger was not on the middle of the reader.
settings-users-fingers-retry-centre = 손가락이 가운데에 있지 않아요. 가운데에 맞춰 다시 대세요.

# While adding: the finger has to be lifted off the reader first.
settings-users-fingers-retry-remove = 손가락을 뗀 뒤 다시 대세요.

# Red words when the reader says the finger is already stored on it (match-on-chip readers keep prints inside, so the list cannot show it).
settings-users-fingers-same = 그 손가락은 다른 시스템에서 저장했을 수 있는데, 이미 리더에 저장되어 있고 여기에는 표시할 수 없어요. 다른 손가락으로 해 보세요.

# Red words when the reader has no room for another fingerprint.
settings-users-fingers-full = 지문 최대 개수에 도달했습니다.

# Red words when the reader was unplugged while adding.
settings-users-fingers-unplugged = 리더가 뽑혔어요.

# Red words when another program is using the reader.
settings-users-fingers-busy = 다른 프로그램이 리더를 쓰고 있어요. 잠시 뒤에 다시 시도하세요.

# Red words when the password was not given, so nothing was added.
settings-users-fingers-refused = 추가된 것이 없어요. 비밀번호가 입력되지 않았어요.

# Red words when the reader felt no finger for half a minute.
settings-users-fingers-too-long = 한동안 손가락이 닿지 않아서 추가를 멈췄어요. 다시 시도하세요.

# Red words when adding failed for any other reason.
settings-users-fingers-failed = 지문을 추가하지 못했어요. 다시 시도하세요.

# Red words when the fingerprints kept could not be read.
settings-users-fingers-not-read = 저장된 지문을 읽지 못했어요. 다시 시도하세요.

# Red words under a fingerprint that could not be removed.
settings-users-fingers-not-removed = 지문을 제거하지 못해서 아직 그 지문으로 화면 잠금을 풀 수 있어요. 다시 시도하세요.

# Red words when the password was not given for removing a fingerprint.
settings-users-fingers-remove-refused = 지문이 아직 저장돼 있어요. 비밀번호가 입력되지 않았어요.

# The names of the fingers.
settings-users-finger-right-index = 오른손 검지

settings-users-finger-left-index = 왼손 검지

settings-users-finger-right-thumb = 오른손 엄지

settings-users-finger-left-thumb = 왼손 엄지

settings-users-finger-right-middle = 오른손 중지

settings-users-finger-left-middle = 왼손 중지

settings-users-finger-right-ring = 오른손 약지

settings-users-finger-left-ring = 왼손 약지

settings-users-finger-right-little = 오른손 새끼손가락

settings-users-finger-left-little = 왼손 새끼손가락

# Label of the switch on a person's card that takes them straight to their desktop at start-up.
settings-users-auto-login = 자동 로그인

# Under that switch: an automatic login does not open the saved logins keyring, so it stays locked.
settings-users-keyring-locked = 키링은 잠긴 채로 유지됨

# Said beside a person after automatic login is turned on.
settings-users-auto-now = 자동으로 로그인함

# Said beside a person after automatic login is turned off.
settings-users-auto-no-longer = 비밀번호를 물어봄
