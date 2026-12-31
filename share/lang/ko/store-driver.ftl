store-driver-head = { $name }에는 드라이버나 백그라운드 서비스가 들어 있어서 샌드박스에서 실행할 수 없어요.
store-driver-install = 설치
store-driver-ask = { $name }을(를) 컴퓨터 전체에 설치할까요?
store-driver-warning-driver = 드라이버가 들어 있어서 샌드박스에서 실행할 수 없어요. 시스템의 일부가 되며, 이 컴퓨터의 모든 것을 읽고, 바꾸고, 삭제할 수 있어요. 결함 있는 드라이버는 컴퓨터가 켜지지 않게 만들 수 있어요.
store-driver-warning-service = 백그라운드 서비스가 들어 있어서 샌드박스에서 실행할 수 없어요. 시스템의 일부가 되며, 이 컴퓨터의 모든 것을 읽고, 바꾸고, 삭제할 수 있어요.
store-driver-warning-both = 드라이버와 백그라운드 서비스가 들어 있어서 샌드박스에서 실행할 수 없어요. 시스템의 일부가 되며, 이 컴퓨터의 모든 것을 읽고, 바꾸고, 삭제할 수 있어요. 결함 있는 드라이버는 컴퓨터가 켜지지 않게 만들 수 있어요.
store-driver-row-file = 파일
store-driver-row-holds = 포함 항목
store-driver-row-also = 함께 설치
store-driver-row-removes = 제거 항목
store-driver-row-snapshot = 스냅샷
store-driver-row-updates = 업데이트
store-driver-updates-none = 없음
store-driver-updates-source = 자체 소스에서
store-driver-also =
    { $count ->
        [0] 없음
       *[other] Debian 패키지 { $count }개
    }
store-driver-nothing = 없음
store-driver-snapshot-made = 먼저 만듦
store-driver-snapshot-none = 사용할 수 없음
store-driver-holds-driver = 드라이버
store-driver-holds-service = 백그라운드 서비스
store-driver-holds-startup = 시작 스크립트
store-driver-holds-kernel = 커널 구성 요소
store-driver-holds-source = 소프트웨어 소스
store-driver-holds-key = 서명 키
store-driver-holds-setuid = 관리자 권한 프로그램: { $file }
store-driver-holds-sudo = Sudo 규칙: { $file }
store-driver-holds-polkit = 권한 규칙: { $file }
store-driver-holds-cron = 예약 작업: { $file }
store-driver-holds-more = { $count }개 더
store-driver-cancel = 취소
store-driver-go = 설치
store-driver-reading = 패키지를 읽는 중…
store-driver-installing = 설치 중
store-driver-installed = { $name }이(가) 컴퓨터 전체에 설치되었어요.
store-driver-restart = 마치려면 다시 시작하세요.
store-driver-secure-key = Secure Boot가 켜져 있어서, 이 컴퓨터의 드라이버 키를 승인하기 전에는 이 드라이버가 로드되지 않아요.
store-driver-secure-module = Secure Boot가 켜져 있어서, 이 드라이버가 로드되지 않을 수 있어요.
store-driver-no-snapshot = 스냅샷을 만들지 못했어요. 스냅샷 없이 설치할까요?
store-driver-changed = 설치 내용이 바뀌었어요. 다시 확인하세요.
store-driver-row-driver = 드라이버, 컴퓨터 전체용
store-driver-row-service = 서비스, 컴퓨터 전체용
store-driver-row-both = 드라이버 및 서비스, 컴퓨터 전체용
store-driver-row-half = 완료되지 않음
store-driver-uninstall = 제거
store-driver-stays = 남는 항목: { $what }
store-driver-stays-headers = Linux 헤더
store-driver-removed = 제거됨: { $what }
store-driver-un-ask = { $name }을(를) 제거할까요?
store-driver-un-driver =
    { $count ->
        [0] 드라이버를 제거해요. 그 뒤에 컴퓨터를 다시 시작해야 해요.
       *[other] 드라이버와 함께 설치된 패키지 { $count }개를 제거해요. 그 뒤에 컴퓨터를 다시 시작해야 해요.
    }
store-driver-un-both =
    { $count ->
        [0] 드라이버와 그 백그라운드 서비스를 제거해요. 그 뒤에 컴퓨터를 다시 시작해야 해요.
       *[other] 드라이버, 그 백그라운드 서비스, 함께 설치된 패키지 { $count }개를 제거해요. 그 뒤에 컴퓨터를 다시 시작해야 해요.
    }
store-driver-un-service =
    { $count ->
        [0] 백그라운드 서비스를 제거해요.
       *[other] 백그라운드 서비스와 함께 설치된 패키지 { $count }개를 제거해요.
    }
store-driver-not-offered = 파일에 드라이버나 백그라운드 서비스가 없어요.
store-driver-unreadable = 패키지를 읽을 수 없었어요.
store-driver-bad-path = 패키지에 정해진 위치 밖으로 나가는 파일 경로가 들어 있어요.
store-driver-arch = 패키지가 { $arch } 컴퓨터용이에요.
store-driver-trindle = 패키지가 Trindle의 일부예요.
store-driver-essential = 패키지가 스스로를 필수로 표시합니다.
store-driver-debian-name = Debian에 { $name }(이)라는 패키지가 있어요.
store-driver-no-lists = Debian 패키지 목록이 없어요. 먼저 업데이트를 확인하세요.
store-driver-removes-needed = 컴퓨터에 필요한 { $name }이(가) 제거돼요.
store-driver-changes-needed = 더 새로운 { $name }이(가) 필요해요. 먼저 컴퓨터를 업데이트하세요.
store-driver-replaces = { $name }을(를) 대신해요.
store-driver-downgrade = 더 오래된 버전의 패키지가 설치돼요.
store-driver-elsewhere = Debian에서 온 것이 아닌 { $name }이(가) 필요해요.
store-driver-overwrites = { $file }을(를) 덮어써요.
store-driver-diverts = 다른 패키지의 파일을 옆으로 치워요.
store-driver-apt = 설치할 수 없음: { $why }
store-driver-not-regular = 파일을 넘겨줄 수 없었어요.
store-driver-too-big = 패키지가 너무 커요.
store-driver-not-same = 표시된 파일이 아니에요.
store-driver-snapshot-failed = 스냅샷을 만들지 못했어요.
store-driver-failed = { $name }이(가) 설치되지 않아서 다시 제거했어요.
store-driver-build = 이 컴퓨터용으로 드라이버를 빌드할 수 없어서 다시 제거했어요.
store-driver-stuck = { $name }이(가) 일부만 설치되었어요. 설치됨에서 제거하세요.
store-driver-diverted = { $name }이(가) 시스템 파일을 옆으로 치워서 다시 제거했어요.
store-driver-not-listed = 그것은 파일에서 설치한 것이 아니에요.
store-driver-other-version = 설치된 버전이 바뀌어서 제거하지 않았어요.
store-driver-takes-more = 제거하면 { $name }도 함께 제거돼요.
store-driver-left = 자체 제거 단계가 실패해서 건너뛰었어요. 일부 파일이 남아 있을 수 있어요.
polkit-step-driver-take = 드라이버 패키지 읽기
polkit-step-driver-install = { $file }에서 { $name }을(를) 컴퓨터 전체에 설치 ({ $code })
polkit-step-driver-remove = 컴퓨터 전체에서 { $name } 제거
store-driver-snapshot-name = { $name } 설치 전
