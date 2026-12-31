# machine translated (Korean), not yet reviewed by a person.

# Words of the administrator's helper (trindle-admin), which Settings and Apps show when a step behind the administrator's password fails or is refused. The 'usage:' lines it prints to its maker, and the words it hands to other programs to read, are not here.

## Accounts and passwords (src/admin/mod.rs)

# Red words in Settings when a new person's login name has letters, digits or marks that are not allowed.
admin-login-invalid = 그 로그인 이름은 쓸 수 없어요.

# Red words in Settings when a new person's login name is longer than 32 letters.
admin-login-too-long = 로그인 이름이 너무 길어요.

# Red words in Settings when the account asked about does not exist. { $name } is the login name.
admin-user-none = { $name }(이)라는 사용자가 없어요.

# Red words in Settings when the account asked about is the system's own and not a person's. { $name } is the login name.
admin-user-system = { $name }은(는) 시스템 계정이라 Trindle이 바꾸지 않았어요.

# Red words in Settings when no password reached the helper that sets it.
admin-password-none = 비밀번호가 입력되지 않았어요.

# Red words in Settings when a new password is too short. { $n } is the fewest letters allowed.
admin-password-short =
    { $n ->
       *[other] 비밀번호는 { $n }자 이상이어야 해요.
    }

# Red words in Settings when a new password has a line break in it.
admin-password-line-break = 비밀번호에는 줄바꿈을 넣을 수 없어요.

# Red words in Settings when the login name chosen for a new person is taken. { $name } is the login name.
admin-user-exists = { $name }은(는) 이미 있어요.

# Red words in Settings when the only administrator is asked to stop being one. { $name } is the login name.
admin-user-only-admin = { $name }은(는) 유일한 관리자라서 계속 관리자여야 해요.

# Red words in Settings when a person tries to delete the account they are signed in to.
admin-delete-self = 로그인한 계정은 삭제할 수 없어요.

# Red words in Settings when an account was deleted but its picture on the login screen could not be removed. { $name } is the login name; { $why } is the system's reason.
admin-delete-picture-kept = Trindle이 { $name } 계정을 삭제했지만 로그인 화면 사진은 지우지 못했어요: { $why }

# Red words in Settings when the picture chosen for the login screen is too big.
admin-picture-large = 사진이 너무 커요.

# Red words in Settings when the picture chosen for the login screen is not one Trindle made.
admin-picture-not-ours = Trindle이 만든 사진이 아니에요.

# Red words in Settings when the folder of login pictures could not be opened to the login screen. { $why } is the system's reason.
admin-picture-folder = Trindle이 로그인 화면에서 사진 폴더를 열 수 있게 하지 못했어요: { $why }

## Language, computer name and charging (src/admin/mod.rs)

# Red words in Settings when the language chosen has a name that cannot be one.
admin-language-invalid = 언어 이름이 올바르지 않아요.

# Red words in Settings when Debian's list of languages could not be read. { $why } is the system's reason.
admin-language-list = Trindle이 Debian의 언어 목록을 읽지 못했어요: { $why }

# Red words in Settings when the language chosen is not one Debian knows. { $code } is the language's code.
admin-language-unknown = Debian이 { $code } 언어를 알지 못해요.

# Red words in Settings when the computer name typed is not allowed.
admin-hostname-invalid = 컴퓨터 이름에는 글자, 숫자, 하이픈만 쓸 수 있어요. 63자까지 가능하고 하이픈으로 시작하거나 끝날 수 없어요.

# Red words in Settings when the 80% charging limit is on but could not be kept for the next start. { $why } is the system's reason.
admin-charge-limit-lost = 충전 제한이 지금은 켜져 있지만 컴퓨터를 끄면 사라져요: { $why }

# Red words in Settings when charging was set to full but the limit could not be taken off for good. { $why } is the system's reason.
admin-charge-limit-returns = 완전 충전이 지금은 켜져 있지만 다음에 컴퓨터를 시작하면 제한이 돌아와요: { $why }

# Red words in Settings when a radio's block would not come off. { $words } is why; { $said } is what the system added.
admin-radio-refused = { $words } { $said }

## Sharing and plugins through the firewall (src/admin/mod.rs)

# Red words in Settings when the switch that lets other computers connect could not be put off. { $why } is the system's reason.
admin-sharing-still-on = Trindle이 공유를 끄지 못해서 다른 컴퓨터가 계속 연결할 수 있어요: { $why }

# Red words in Settings when a plugin's id is not one.
admin-plugin-id-invalid = 플러그인 ID가 올바르지 않아요.

# Red words in Settings when the person a firewall step is for is not known.
admin-person-unknown = 그런 사람이 없어요.

# Red words in Settings when the folder of the person a step is for is not known.
admin-person-folder-unknown = 그 사람의 폴더가 없어요.

# Red words in Settings when the list of plugins let through the firewall could not be kept. { $why } is the system's reason.
admin-plugins-list-not-kept = Trindle이 허용된 플러그인 목록을 저장하지 못했어요: { $why }.

# Red words in Settings when the plugin a firewall step is for was not found.
admin-plugin-not-found = 그런 플러그인이 없어요.

## Updates, apps, firmware and Tailscale (src/admin/mod.rs)

# Red words in Settings and Apps when Debian's updates were not installed because Trindle's own version could not be read.
admin-update-version-unknown = 업데이트하지 않았어요. Trindle이 설치된 자기 버전을 알 수 없어서 자기 업데이트를 빼놓을 수 없었어요.

# First line of the progress while Debian's updates go in.
admin-step-installing-updates = 업데이트 설치 중

# Progress line while an update waits a few minutes after the last one finished, so two never run back to back.
admin-step-waiting-last-update = 마지막 업데이트 후 몇 분 대기 중

# Last line of the progress after updates go in: what nothing needs any more is taken away.
admin-step-tidying = 정리 중

# First line of the progress while Trindle's own update goes in.
admin-step-installing-trindle = Trindle 설치 중

# Red words when the name of the package to remove is not a package's name.
admin-package-invalid = 패키지 이름이 올바르지 않아요.

# Red words when the package to remove is not installed.
admin-package-not-installed = 그 패키지는 설치되어 있지 않아요.

# Red words in Settings when the firmware device asked for is not one fwupd knows.
admin-device-invalid = fwupd가 아는 장치가 아니에요.

# Red words when installing a package failed and fetching the lists failed too. { $first } is why the install failed; { $lists } is why the lists failed.
admin-install-and-lists = { $first }; { $lists }

# Red words in Settings when Tailscale cannot be turned on because it is not known who asked.
admin-tailscale-who = Trindle이 누가 Tailscale 켜기를 요청했는지 알 수 없어요.

## Blocking sites and tools it runs (src/admin/mod.rs)

# Red words in Settings when the site blocking did not start in time.
admin-blocking-late = 차단이 제때 시작되지 않았어요.

# Red words in Settings when turning site blocking off left something on. { $why } lists what.
admin-blocking-not-off = 차단이 완전히 꺼지지 않았어요: { $why }

# Part of the red words when turning site blocking off could not put a file back. { $path } is the file; { $why } is the system's reason.
admin-file-not-put-back = Trindle이 { $path }을(를) 되돌려 놓지 못했어요: { $why }

# Red words in Settings when the site typed to never block is not a site name.
admin-site-invalid = 사이트 이름이 올바르지 않아요.

# Red words in Settings when the private server chosen for lookups is not one.
admin-server-unknown = 그런 서버가 없어요.

# Red words when a tool a step runs could not be started. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-error = { $tool }: { $why }

# Red words when a tool stopped before it was given everything. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-stopped = { $tool }이(가) 필요한 것을 다 받기 전에 멈춰서 작업이 끝나지 않았어요: { $why }

# Red words when a tool a step runs failed and said nothing. { $tool } is the tool's name.
admin-tool-failed = { $tool }이(가) 실패했어요.

# Red words when a file could not be taken away. { $path } is the file; { $why } is the system's reason.
admin-file-not-removed = Trindle이 { $path }을(를) 지우지 못했어요: { $why }

# Red words when a system file could not be read, so nothing was changed. { $why } is the system's reason; { $path } is the file.
admin-file-not-read = Trindle이 { $path }을(를) 읽지 못해서 아무것도 바꾸지 않았어요: { $why }

# Red words when a step failed and what it had done could not be put back either. { $why } is the first failure; { $problem } is the second.
admin-undone-failed = { $why } Trindle이 원래대로 되돌리지도 못했어요: { $problem }

## Snapshots of the home folder (src/admin/home_snapshots.rs)

# Red words in Settings when the time chosen for keeping home folder snapshots is not one on offer.
admin-home-keep-invalid = 그 기간은 선택할 수 있는 항목이 아니에요.

# Red words in Settings when the folder the home folder snapshots are kept in is not there.
admin-home-folder-missing = Trindle이 홈 폴더 스냅샷을 찾을 수 없어요.

# Red words in Settings when something that is not a folder is where the home folder snapshots would go.
admin-home-folder-blocked = 홈 폴더 스냅샷 폴더가 있어야 할 곳에 파일이 있어요.

## Shared folders on other computers (src/admin/shares.rs)

# Red words in Folders when it is not known who asked for a step.
admin-caller-unknown = Trindle이 누가 요청했는지 알 수 없어요.

# Red words when a step that must go through the administrator's password was started another way.
admin-pkexec-only = pkexec로만 실행할 수 있어요.

# Red words in Folders when the name of the computer to connect to is not a computer's name.
admin-share-computer-invalid = 컴퓨터 이름이 올바르지 않아요.

# Red words in Folders when the name of the shared folder is not one.
admin-share-name-invalid = 공유 폴더 이름이 올바르지 않아요.

# Red words in Folders when the address of the computer is not an address.
admin-share-address-invalid = 컴퓨터 주소가 올바르지 않아요.

# Red words in Folders when the path of the shared folder is not one.
admin-share-path-invalid = 공유 폴더 경로가 올바르지 않아요.

# Red words in Folders when the shared folder to close is not one of the person's own.
admin-share-not-yours = 여기서는 자신의 공유 폴더만 닫을 수 있어요.

# Red words in Folders when no shared folder is open at the place named.
admin-share-not-open = 그 자리에 열린 공유 폴더가 없어요.

# Red words in Folders when the folder shares open in has been changed by something else. { $path } is the folder.
admin-share-folder-changed = Trindle이 설정한 뒤에 다른 것이 { $path }을(를) 바꿔서 아무것도 연결하지 않았어요.

# Red words in Folders when the private folder the login is kept in has been changed by something else. { $path } is the folder.
admin-share-private-changed = { $path }이(가) Trindle이 둔 상태가 아니에요.

# Red words when a folder could not be made. { $path } is the folder; { $why } is the system's reason.
admin-path-error = { $path }: { $why }

# Red words in Folders when no more shared folders can be opened.
admin-share-too-many = 열려 있는 공유 폴더가 너무 많아요.

# Red words in Folders when the program that connects to a share is not installed. { $tool } is its name; { $package } is the Debian package it comes in.
admin-tool-missing = { $tool }이(가) 설치되어 있지 않아요. Debian의 { $package } 패키지에 들어 있어요.

# Red words in Folders when the login for a share could not be read.
admin-login-unreadable = Trindle이 로그인 정보를 읽지 못했어요.

# Red words in Folders when the list of what is open on this computer could not be read. { $why } is the system's reason.
admin-mounts-unreadable = Trindle이 마운트된 항목을 읽지 못했어요: { $why }

# Red words in Folders when a shared folder cannot be closed because a program is using it.
admin-share-busy = 프로그램이 아직 폴더 안의 무언가를 쓰고 있어요. 프로그램을 닫고 다시 시도하세요.

# Red words in Folders when a shared folder's computer does not answer while it is being closed.
admin-share-not-answering = 그 컴퓨터가 응답하지 않아요. 로그아웃하면 공유 폴더가 닫혀요.

# Red words in Folders when a shared folder on a computer outside the local network was not opened, as no administrator's password was given.
admin-share-outside = 로컬 네트워크 밖의 컴퓨터에는 관리자 암호가 필요합니다.

# Red words when the number given for a person is not a user number.
admin-user-id-invalid = 사용자 ID가 올바르지 않아요.

## Sharing folders from this computer (src/admin/sharing.rs)

# Red words in Settings when the group that may share folders could not be made.
admin-sharing-group = Trindle이 sambashare 그룹을 만들지 못했어요.

# First line of the progress while sharing is set up: the sharing software is fetched.
admin-step-fetching-samba = Samba 가져오는 중

# Last line of the progress while sharing is set up.
admin-step-setting-up-sharing = 공유 설정 중

# Red words in Settings when a sharing password is set before sharing is set up.
admin-sharing-not-set-up = 공유가 아직 설정되지 않았어요. 먼저 폴더를 공유하세요.

# Red words in Settings when this computer could not be hidden from others on the network. { $why } is the system's reason.
admin-sharing-still-shown = 컴퓨터가 아직 네트워크에 보여요: { $why }

## Snapshots of the system (src/admin/snapshots.rs)

# Red words in Settings when the snapshot asked for has a number that cannot be one.
admin-snapshot-number-invalid = 스냅샷 번호가 올바르지 않아요.

# Name given to a snapshot when the person did not type one; it is shown in the list of snapshots.
admin-snapshot-description = 설정에서 만듦

# Red words in Settings when it could not be told which disk the system is on.
admin-disk-unknown = Trindle이 시스템이 어느 디스크에 있는지 알 수 없어요.

# Red words in Settings when the system cannot be swapped for a snapshot because it is not in a subvolume of its own.
admin-system-subvolume = 시스템이 자체 Btrfs 서브볼륨에 있지 않아서 Trindle이 스냅샷으로 바꿀 수 없어요.

## Extra software sources and their programs (src/admin/sources.rs)

# Red words in Apps when a source's signing key could not be fetched. { $url } is the address.
admin-key-fetch = Trindle이 { $url }에서 서명 키를 가져오지 못했어요.

# Red words in Apps when the address given for a signing key gave back something else.
admin-key-invalid = 그 주소에서 서명 키가 오지 않았어요.

# Red words in Apps when a known source's signing key is not the one Trindle was built with. { $url } is the address.
admin-key-changed = { $url }의 서명 키가 알려진 키와 일치하지 않습니다. 아무것도 추가되지 않았습니다.

# Red words in Apps when a source's file could not be read, so nothing was changed. { $path } is the file; { $why } is the system's reason.
admin-source-file-unreadable = Trindle이 { $path }을(를) 읽지 못해서 아무것도 바꾸지 않았어요: { $why }

# First line of the progress while a source is added: the signing key is fetched.
admin-step-fetching-key = 서명 키 가져오는 중

# Second line of the progress while a source is added.
admin-step-adding-source = 추가하고 목록 읽는 중

# Red words in Apps when a source could not be used and an earlier one was kept. { $why } is the reason.
admin-source-unusable = Trindle이 출처를 사용할 수 없었어요. { $why }

# Red words in Apps when a source could not be used and so was taken away again. { $why } is the reason.
admin-source-unusable-removed = Trindle이 출처를 사용할 수 없어서 다시 제거했어요. { $why }

# Red words in Apps when the person could not be let switch Tailscale on or off. { $user } is the login name; { $why } is the reason.
admin-source-tailscale-operator = { $user }은(는) 아직 켜거나 끌 수 없어요: { $why }

# Red words in Apps when Syncthing could not be started for a person. { $user } is the login name; { $why } is the reason.
admin-source-syncthing = Trindle이 { $user }에게 시작해 주지 못했어요: { $why }

# Red words in Apps when the person could not be let use virtual machines, which Claude's Cowork needs. { $user } is the login name; { $why } is the reason.
admin-source-claude-kvm = Trindle이 { $user }이(가) Cowork에 필요한 가상 머신을 쓸 수 있게 하지 못했어요: { $why }

# Red words in Apps when the person could not be let use Docker without a password. { $user } is the login name; { $why } is the reason.
admin-source-docker = Trindle이 { $user }이(가) 비밀번호 없이 쓸 수 있게 하지 못했어요: { $why }

# Red words in Apps when a program was installed but its setting up did not finish. { $name } is the program; { $why } is the reason.
admin-source-set-up-failed = { $name }은(는) 설치됐지만 Trindle이 설정을 끝내지 못했어요: { $why }

# Line of the progress while a program is installed.
admin-step-installing-it = 설치 중

# Red words in Apps when the source asked for is not one of the ready-made ones.
admin-source-unknown = 준비된 출처 중 하나가 아니에요.

# Red words in Apps when a program is not made for this kind of computer. { $name } is the program; { $arch } is the kind of processor.
admin-source-arch = { $name }은(는) 그 종류의 컴퓨터({ $arch })용이 아니에요.

# Last line of the progress while a program is installed.
admin-step-setting-up = 설정 중

# Red words in Apps when the address of a custom source is not an https address.
admin-source-address = 주소는 https://로 시작하는 일반 웹 주소여야 해요.

# Red words in Apps when the suite or components of a custom source are not plain words.
admin-source-words = 스위트와 구성 요소는 일반 단어여야 해요.

# Red words in Apps when the package named for a custom source is not a package name.
admin-source-package = 패키지 이름이 올바르지 않아요.

# First line of the progress while a source and its program are taken away.
admin-step-removing = 제거 중

# Last line of the progress after a source is added or taken away: the lists are read again.
admin-step-reading-lists = 목록 다시 읽는 중

# Red words in Apps when the source to remove was not added by Trindle.
admin-source-not-ours = 여기서는 Trindle이 추가한 출처만 제거할 수 있어요.

# Red words in Apps when a source could not be taken away. { $why } is the reason.
admin-source-still-there = 출처가 아직 남아 있어요: { $why }

## Restoring a snapshot (src/admin/snapshots.rs)

# Red words in Settings when the snapshot to restore is not on the disk. { $n } is the snapshot's number.
admin-snapshot-missing = 스냅샷 { $n }이(가) 디스크에 없어요.

# Red words in Settings when a restore did not begin because the snapshot could not be made ready. { $why } is the reason.
admin-restore-not-ready = Trindle이 스냅샷을 준비하지 못해서 아무것도 바꾸지 않았어요. { $why }

# Red words in Settings when the present system could not be set aside during a restore. { $why } is the reason.
admin-restore-aside = Trindle이 현재 시스템을 따로 옮겨 두지 못했어요: { $why }

# Red words in Settings when a restore failed and the present system could not be put back under its name. { $aside } is the name it now has; { $sub } is the name it needs; { $why } is the reason.
admin-restore-stranded = 현재 시스템의 이름이 { $sub } 대신 { $aside }(으)로 되어 있어요. 이름을 { $sub }(으)로 되돌리기 전에는 컴퓨터가 시작되지 않아요: { $why }

# Red words in Settings when a restore swapped the systems but could not finish tidying up. { $why } is the reason.
admin-restore-finish-later = 스냅샷이 적용됐고 컴퓨터는 그것으로 시작해요. Trindle이 이전 시스템 정리를 끝내지 못해서 다음에 컴퓨터를 시작할 때 다시 시도해요: { $why }

# Red words in Settings when the earlier snapshots could not be moved into the restored system. { $why } is the reason.
admin-restore-snapshots-across = Trindle이 스냅샷을 옮기지 못했어요: { $why }

# Red words in Settings joining two reasons a restore could not be undone. { $first } and { $second } are the two reasons.
admin-both-failures = { $first }; { $second }

# Red words in Settings when the restored system could not be put in place. { $why } is the reason.
admin-restore-in-place = Trindle이 스냅샷을 제자리에 두지 못했어요: { $why }

# Red words in Settings when the list of systems set aside could not be brought up to date. { $why } is the reason.
admin-restore-list = Trindle이 따로 옮겨 둔 시스템 목록을 갱신하지 못했어요: { $why }

# Red words in Settings when systems set aside could not be removed. { $names } lists them.
admin-restore-not-removed = Trindle이 { $names }을(를) 지우지 못했어요.

# Last line of an update's tidying when it took programs away: which, and that nothing needed them. Help address updates-removed.
admin-tidied-away = 더 이상 필요 없어서 제거됨: { $list }.

# Red words in Settings and Apps when an update ended with packages still kept back. { $list } names them. Help address updates-kept-back.
admin-update-kept-back = 모든 업데이트가 설치되지는 않았어요. 보류됨: { $list }.

# Red words after an update when a driver (DKMS) would not build for the new kernel. The kernel and the rest of the update went in. { $driver } is the driver, { $feature } what is off. Help address updates-driver-off. Keep "DKMS) will not build": Help finds its page by those words.
admin-driver-off-known = 새 Linux 커널용 드라이버({ $driver }, DKMS)가 아직 빌드되지 않아서 { $feature }이(가) 꺼져 있어요.
admin-driver-off = 새 Linux 커널용 드라이버({ $driver }, DKMS)가 아직 빌드되지 않아요. 이 드라이버가 필요한 기능은 꺼져 있어요.
# Said once after the drivers that are off.
admin-driver-off-rest = 커널과 나머지 업데이트는 설치됐어요.
# The feature that the v4l2loopback driver gives.
admin-driver-virtual-camera = 가상 카메라

admin-language-in-use = { $code }은(는) 컴퓨터가 시작할 때 쓰는 언어라서 제거할 수 없어요.
# The kernel or chip has no split-lock slowing to turn off.
admin-split-lock-none = 끌 수 있는 split-lock 감속이 없어요.
# The drive chosen for games is not there, or is the computer's own.
admin-games-drive-not-found = Trindle이 그 드라이브를 찾지 못했거나 시스템 드라이브예요.
# The drive could not be closed where it was open.
admin-games-drive-busy = 드라이브를 쓰는 중이에요. 그 드라이브의 파일과 프로그램을 닫고 다시 시도하세요: { $why }
# Another software change has the read-only system open.
admin-system-busy = 다른 소프트웨어 변경이 진행 중이에요. 끝난 뒤에 다시 시도하세요.
# The read-only system could not be opened for a software change; nothing was changed.
admin-system-not-opened = Trindle이 시스템 잠금을 풀지 못해서 아무것도 바꾸지 않았어요: { $why }
# The read-only system could not be locked again after a change.
admin-system-left-open = Trindle이 시스템을 다시 잠그지 못했어요. 다음에 시작할 때 잠겨요: { $why }
# The system was locked, but /usr/local could not be kept writable on top of it.
admin-system-local-locked = Trindle이 /usr/local을 쓸 수 있게 유지하지 못했어요: { $why }
# A command that opens the system outside a software change, run other than by root itself.
admin-system-root-only = root만 실행할 수 있고 pkexec로는 안 돼요.
# Switching the read-only system on where the system's disk is not Btrfs.
admin-system-needs-btrfs = Btrfs가 필요해요.

# Red words in Settings when too many ports are open already. { $most } is a number.
admin-ports-too-many = 포트는 최대 { $most }개까지 열 수 있어요.

# Red words in Settings when the list of open ports could not be kept. { $why } is the system's reason.
admin-ports-not-kept = Trindle이 열린 포트 목록을 저장하지 못했어요: { $why }.

# Red words in Settings when the firewall could not be switched off. { $why } is the system's reason.
admin-firewall-still-on = 방화벽이 아직 켜져 있어요: { $why }
# Red line when a plugin now asks for other network ports than the ones the administrator's password was typed for.
admin-plugin-ports-changed = 플러그인이 이제 허용된 것과 다른 네트워크 포트를 요청해요. 포트를 열려면 다시 허용하세요.
# Red words when a program is asked to be set up for someone other than the person asking.
admin-source-not-you = 프로그램은 요청한 사람에게만 추가할 수 있어요.
# Red words when a snapshot is put back and the name for the system set aside is already used. 
admin-restore-name-taken = 방금 다른 복원이 같은 이름을 썼어요. 몇 초 기다렸다가 다시 시도하세요.

# Said when a shared folder can't be disconnected. { $path } is the folder, { $error } the system's reason.
admin-share-not-closed = Trindle이 { $path }의 연결을 끊지 못했어요: { $error }
# Said when shared folders don't answer while they are being disconnected. { $n } is how many.
admin-shares-left =
    { $n ->
       *[other] 공유 폴더 { $n }개가 응답하지 않아서 아직 연결되어 있어요. 컴퓨터를 끌 때 연결이 끊겨요.
    }

# Red words in Drives when a swap file could not be switched off before making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-off = Trindle이 스왑 파일 { $path }을(를) 끄지 못했어요: { $why }
# Red words in Drives when a swap file could not be switched back on after making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-on = Trindle이 스왑 파일 { $path }을(를) 다시 켜지 못했어요: { $why }
# Red words when Drives asks about a swap file that the system's own settings don't name.
admin-swap-not-listed = { $path }은(는) 시스템의 스왑 파일이 아니에요.
# Red words when a swap file, or a folder above it, could be changed or read by someone other than the administrator. { $why } is that file or folder.
admin-swap-not-safe = 다른 사람이 { $why }을(를) 바꾸거나 읽을 수 있어서 Trindle이 스왑 파일 { $path }을(를) 쓰지 않아요.
# Red words in Drives when, after making room, Trindle couldn't find where the swap file now starts, which waking from hibernation needs.
admin-swap-resume-unread = Trindle이 스왑 파일이 지금 어디 있는지 찾지 못했어요. 최대 절전 모드에서 깨어나지 못할 수 있어요.
# Said when the swap file moved and the running system couldn't be told: hibernation is refused until the computer restarts.
admin-swap-resume-restart = 다시 시작하면 최대 절전 모드가 다시 작동해요.
# Red words in Settings, Hardware, when Use the chip again is pressed while it is already running.
admin-chip-busy = 칩을 이미 설정하는 중이에요. 끝날 때까지 기다리세요.
# Red words in Settings, Hardware, when the disk password typed for Use the chip again is wrong.
admin-chip-wrong-password = 디스크 비밀번호가 올바르지 않아요.
# Red words in Settings, Hardware, after several wrong disk passwords in a row.
admin-chip-wait = 잘못된 비밀번호를 너무 많이 입력했어요. 1분 기다렸다가 다시 시도하세요.
# Red words in Settings, Hardware, when the chip unlocked the disk at the last start after all.
admin-chip-not-needed = 지난번 시작 때 칩이 디스크를 열었으니 할 일이 없어요.
# Red words in Settings, Hardware, when the disk is not the one the start-up screen noted.
admin-chip-changed = 컴퓨터를 시작한 뒤 디스크가 바뀌었어요. 다시 시작한 뒤 다시 시도하세요.
# Red words in Settings, Hardware, when the computer's TPM security chip can't be found.
admin-chip-none = 보안 칩을 찾지 못했어요. BIOS에서 켠 뒤 다시 시도하세요.
# Red words in Settings, Hardware, when clevis, the tool that sets up the chip, is missing.
admin-chip-no-clevis = 칩을 설정하는 도구인 clevis가 설치되어 있지 않아요.
# Red words in Settings, Hardware, when the disk has no room left for another key.
admin-chip-no-slot = 디스크에 키를 더 넣을 공간이 없어요.
# Red words in Settings, Hardware, when the chip couldn't be set up. The disk still opens with its password.
admin-chip-not-sealed = 칩을 설정하지 못했어요. 디스크는 비밀번호로 계속 열려요.
# Red words in Settings, Hardware, when this start is not the recorded one, so it was not approved by the disk password.
admin-chip-start-changed = 시작 파일이 업데이트 밖에서 바뀌어 칩을 설정하지 않았습니다.
# Red words in Settings, Hardware: the start-up files were recorded after this start read its own (an update, a repair), so it was not kept for the chip.
admin-chip-restart = 이번 시작은 현재 시작 파일을 사용하지 않았습니다. 다시 시작한 후 다시 시도하세요.
# Red words in Settings, Hardware: the firmware loaded a driver or program from a disk before Trindle, so this start was not kept for the chip.
admin-chip-firmware-loads = BIOS가 Trindle보다 먼저 디스크에서 드라이버나 프로그램을 불러오므로 칩이 설정되지 않았습니다. BIOS에서 이를 끈 후 다시 시작하세요.
# Red words in Settings, Hardware, beside Repair start-up files: this start is not the one the recorded start-up files make, for a reason a restart does not change.
admin-chip-unusual-start = Trindle의 평소 시작이 아니므로 칩이 설정되지 않았습니다. 디스크는 여전히 암호로 열립니다.
# Red words in Settings, Hardware: this start has Secure Boot off, where it was on when the chip was set up or where nothing about its Secure Boot state was kept, so the chip was not set up.
admin-chip-secure-boot-off = 보안 부팅이 꺼져 있어 칩이 설정되지 않았습니다. BIOS에서 켠 후 다시 시작하세요.
# Red words in Settings, Hardware: Secure Boot's keys changed since the chip was set up, so nothing was sealed; the card then asks for a second press to approve the change.
admin-chip-secure-boot = Secure Boot 키가 바뀌어 칩을 설정하지 않았습니다.
# Red words in Settings, Hardware: a forgotten password is replaced with the older chip key, which no longer opens the disk.
admin-chip-dead-password = 칩이 더 이상 디스크를 열지 않으므로 잊은 암호를 바꿀 수 없습니다.

# Red words in Settings when the boot menu is changed on a computer that was started from a snapshot.
admin-boot-menu-snapshot = 컴퓨터가 스냅샷으로 실행되는 동안에는 부팅 메뉴를 바꿀 수 없어요. 먼저 평소처럼 다시 시작하세요.

# Red words in Settings when the computer has no GRUB boot menu to change.
admin-boot-menu-no-grub = Trindle이 바꿀 수 있는 부팅 메뉴가 없어요.

# Red words in Settings when another change to the boot menu is still going on.
admin-boot-menu-busy = 부팅 메뉴를 이미 바꾸는 중이에요. 잠시 뒤에 다시 시도하세요.

# Red words in Settings when the boot menu choice could not be saved. { $why } is the system's reason.
admin-boot-menu-not-kept = Trindle이 부팅 메뉴 선택을 저장하지 못했어요: { $why }

# Red words in Settings when making the boot menu took too long and was stopped. The old choice is back.
admin-boot-menu-slow = 부팅 메뉴를 만드는 데 너무 오래 걸려서 원래대로 두었어요.

# Red words in Settings when the boot menu could not be made. { $why } is the last thing the system said. The old choice is back.
admin-boot-menu-failed = Trindle이 부팅 메뉴를 만들지 못했어요: { $why }

# Red words when installing an app from Debian would take other programs off the computer. { $list } names them.
admin-install-would-remove = 설치하지 않았어요. { $list }을(를) 제거하게 되기 때문이에요.

# Red words when the extra asked for is not one Apps offers.
admin-extra-not-offered = 그것은 추가 기능 중 하나가 아니에요.

# Red words when taking an extra off would take other programs with it. { $list } names them.
admin-extra-would-remove = 제거하지 않았어요. { $list }도 함께 제거하게 되기 때문이에요.

# Said when taking Flatpak off could not delete a folder of it; place is the folder, why the computer's own words.
admin-flatpak-not-removed = { $place }을(를) 삭제하지 못했어요: { $why }

# Said when an account's home folder is not that account's own folder (or is a link), so nothing in it was touched; name is the account.
admin-flatpak-not-theirs = { $name }의 홈 폴더가 본인의 폴더가 아니어서, 그 안의 Flatpak 데이터는 그대로 두었어요.

# Said when an account's home folder could not be opened, so nothing in it was touched; name is the account, why the computer's own words.
admin-flatpak-home-skipped = { $name }의 홈 폴더를 열 수 없어서, 그 안의 Flatpak 데이터는 그대로 두었어요: { $why }

# The feature that Broadcom's Wi-Fi driver (broadcom-sta) gives.
admin-driver-wifi = Wi-Fi

# Red words when the copy of the driver's packages isn't on this computer.
admin-wl-missing = Wi-Fi 드라이버 사본이 컴퓨터에 없어요.

# Red words when a file in the copy could be changed by someone other than the administrator, or is a link. { $path } is the file.
admin-wl-not-trusted = 설치하지 않았어요. { $path }이(가) 바뀌었을 수 있기 때문이에요.

# Red words when the list of the copy's packages is not as the install image wrote it.
admin-wl-list-bad = 설치하지 않았어요. Wi-Fi 드라이버 사본이 손상되었기 때문이에요.

# Red words when installing would also bring in packages that aren't in the copy. { $list } names them.
admin-wl-unlisted = 설치하지 않았어요. 사본에 없는 { $list }을(를) 인터넷에서 받아야 하기 때문이에요.

# Red words when the copy was made for another Linux kernel than the one running.
admin-wl-other-kernel = Wi-Fi 드라이버 사본이 다른 Linux 커널용이에요. 케이블이나 USB로 휴대폰을 연결한 뒤 더 보기를 여세요.

# Red words when the driver didn't build. It was taken off again so updates still go in.
admin-wl-not-built = Wi-Fi 드라이버를 현재 커널용으로 만들 수 없어서 다시 제거했어요.

# Red words on the install stick with Secure Boot on: the driver's key can't be kept there.
admin-wl-stick-secure-boot = 보안 부팅이 켜져 있으면 드라이버는 Trindle을 설치한 뒤에만 작동해요. Trindle을 설치한 다음 그곳에서 드라이버를 설치하세요.

# Red words when the password for the blue screen has anything but letters and numbers, or is too long.
admin-wl-key-password = 문자와 숫자만 64자까지 쓸 수 있어요.

# Red words when the driver's key isn't there to approve.
admin-wl-key-missing = 드라이버 키가 컴퓨터에 없어요. 먼저 드라이버를 설치하세요.

# Red words in Settings, Power, when the computer has no compressed memory to switch.
admin-zram-none = Trindle이 바꿀 수 있는 압축 메모리가 없어요.

# Red words in Settings, Power, when compressed memory couldn't be switched on. { $why } is the system's reason.
admin-zram-not-started = 압축 메모리를 켜지 못했어요: { $why }

# Red words in Settings, Power, when compressed memory couldn't be switched off. { $why } is the system's reason.
admin-zram-not-stopped = 압축 메모리를 끄지 못했어요: { $why }
# Written to the system log at shut down, when a security update was still installing after the longest wait. { $seconds } is how long was waited, in seconds.
admin-security-update-still = { $seconds }초가 지나도 보안 업데이트를 설치하는 중이어서, 컴퓨터는 더 기다리지 않고 꺼졌습니다.

# Red words when Flatpak is not switched off because Flatpak apps are running; { $list } names them.
admin-flatpak-apps-open = Flatpak 앱이 열려 있어요: { $list }. 먼저 닫은 다음 Flatpak을 꺼 주세요.

# Said after Flatpak is taken off when packages are still on the computer that were not there before Flatpak was put on; { $list } names them. Not a failure.
admin-flatpak-left-behind = Flatpak을 켜기 전에는 없었던 다음 패키지가 아직 남아 있어요: { $list }

# Said after Flatpak is taken off when the kept list of what the computer had before could not be read; { $why } is the reason. Not a failure.
admin-flatpak-record-unread = Flatpak을 켜기 전의 패키지 목록을 읽지 못해서, 남아 있는 것은 확인하지 않았어요: { $why }

# Why a folder of Flatpak's was left when Flatpak was removed: it fills { $why } in "Couldn't remove { $place }: { $why }".
admin-flatpak-mounted = 안에 드라이브나 공유 폴더가 마운트되어 있습니다

# Red words in Settings and Apps when Auto update did not run because the list of where updates come from could not be read.
admin-update-sources-unknown = 아무것도 업데이트되지 않았습니다. 업데이트 출처를 읽을 수 없었습니다.

# Red words in Settings, Hardware: the new PIN for the security chip is not 6 to 12 digits.
admin-chip-pin = PIN은 6자리에서 12자리 숫자여야 해요.

# Red words in Settings when automatic login is asked for an account that cannot log in. { $name } is the login name.
admin-autologin-no-shell = { $name }은(는) 로그인할 수 없으므로 Trindle은 아무것도 바꾸지 않았습니다.

# Red words in Settings when the login screen's settings file is missing, so automatic login cannot be set.
admin-autologin-no-config = 자동 로그인을 설정하지 못했습니다. 로그인 화면 설정이 없습니다.

# Red words in Settings when the login screen's settings already start someone automatically by another route.
admin-autologin-other = 자동 로그인이 이미 다른 방식으로 설정되어 있어 Trindle은 아무것도 바꾸지 않았습니다.

admin-cache-changed = { $path }의 파일이 복사하는 동안 바뀌어서 아무것도 옮기지 않았어요.
admin-cache-kept = { $path }을(를) 그대로 두었어요: 안에 있는 모든 것이 새 폴더에 있지는 않아요.
admin-cache-refused = { $path }을(를) 그대로 두었어요: 링크이거나 마운트이거나 그 사용자의 폴더가 아니에요.
admin-cache-failed = { $name }의 캐시를 서브볼륨으로 만들지 못했어요: { $why }

# Red words in Settings, Hardware, when the PIN typed for the security chip is wrong.
admin-chip-wrong-pin = PIN이 올바르지 않습니다.

# Red words in Settings, Hardware, when a new disk password was set and works but the old password's key slot could not be told apart and removed.
admin-chip-old-password = 새 비밀번호는 작동합니다. 이전 비밀번호는 제거하지 못했습니다.
# Red words in Settings, Hardware, when a file of the packages that make the start-up files is not as installed.
admin-chip-repair-unsafe = 시작 파일이 설치된 패키지와 일치하지 않아 아무것도 복구하지 않았어요.
# Red words in Settings, Hardware, when the EFI partition's fallback folder holds another system's loader.
admin-chip-repair-fallback = 예비 시작 폴더에 다른 시스템의 로더가 있어 아무것도 복구하지 않았어요.
# Red words in Settings, Hardware, when the firmware's first boot entry is not Trindle's.
admin-chip-repair-other-first = BIOS가 Trindle이 아닌 것을 먼저 시작해서 아무것도 복구하지 않았어요.
# Red words in Settings, Hardware, when the firmware is set to load a driver or program from a disk before any system starts.
admin-chip-repair-firmware-loads = BIOS가 Trindle보다 먼저 디스크에서 드라이버나 프로그램을 불러와서 아무것도 복구하지 않았어요.
# Red words in Settings, Hardware, when the computer was started from a snapshot.
admin-chip-repair-snapshot = 스냅샷에서는 시작 파일을 복구할 수 없어요. 먼저 평소처럼 다시 시작하세요.
# Red words in Folders when a shared folder on a computer not used before was not opened, as no administrator's password was given.
admin-share-new = 이전에 사용한 적 없는 컴퓨터에는 관리자 암호가 필요합니다.

# Red words when a Bluetooth device's own name or kind changed between the password box and pairing.
admin-bt-not-as-shown = 표시된 후 장치가 바뀌었습니다. 페어링하지 않았습니다.

# Red words when pairing again would remove the only keyboard connected.
admin-bt-only-keyboard = 연결된 유일한 키보드입니다. 먼저 다른 키보드를 연결하세요.

# Red words when a device paired before is not in pairing mode, so it is not removed.
admin-bt-pairing-mode = 먼저 장치를 페어링 모드로 전환하세요. 아무것도 제거하지 않았습니다.

# Red words when a typing device would be paired again with no screen to show its code on, so it is not removed.
admin-bt-no-screen = 페어링 코드를 표시할 화면이 없습니다. 아무것도 제거하지 않았습니다.

# Red words when another file the system bus reads lets programs past Trindle's Bluetooth refusals, so nothing is paired.
admin-bt-bus-open = 블루투스가 다른 프로그램에 열려 있습니다. 아무것도 페어링하지 않았습니다.
