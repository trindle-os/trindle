store-driver-head = { $name } にはドライバーまたはバックグラウンドサービスが含まれているため、サンドボックス内では実行できません。
store-driver-install = インストール
store-driver-ask = { $name } をコンピューター全体にインストールしますか？
store-driver-warning-driver = ドライバーが含まれているため、サンドボックス内では実行できません。システムの一部になり、このコンピューター上のすべてを読み取り、変更、削除できます。ドライバーに不具合があると、コンピューターが起動しなくなることがあります。
store-driver-warning-service = バックグラウンドサービスが含まれているため、サンドボックス内では実行できません。システムの一部になり、このコンピューター上のすべてを読み取り、変更、削除できます。
store-driver-warning-both = ドライバーとバックグラウンドサービスが含まれているため、サンドボックス内では実行できません。システムの一部になり、このコンピューター上のすべてを読み取り、変更、削除できます。ドライバーに不具合があると、コンピューターが起動しなくなることがあります。
store-driver-row-file = ファイル
store-driver-row-holds = 内容
store-driver-row-also = 追加でインストール
store-driver-row-removes = 削除
store-driver-row-snapshot = スナップショット
store-driver-row-updates = アップデート
store-driver-updates-none = なし
store-driver-updates-source = 独自の配布元から
store-driver-also =
    { $count ->
        [0] なし
       *[other] Debian のパッケージ { $count } 個
    }
store-driver-nothing = なし
store-driver-snapshot-made = 先に作成
store-driver-snapshot-none = 利用できません
store-driver-holds-driver = ドライバー
store-driver-holds-service = バックグラウンドサービス
store-driver-holds-startup = 起動時のスクリプト
store-driver-holds-kernel = カーネルの部品
store-driver-holds-source = ソフトウェアの提供元
store-driver-holds-key = 署名鍵
store-driver-holds-setuid = 管理者権限のプログラム: { $file }
store-driver-holds-sudo = sudo のルール: { $file }
store-driver-holds-polkit = 権限のルール: { $file }
store-driver-holds-cron = 定期実行のタスク: { $file }
store-driver-holds-more = ほか { $count } 件
store-driver-cancel = キャンセル
store-driver-go = インストール
store-driver-reading = パッケージを読み込んでいます…
store-driver-installing = インストール中
store-driver-installed = { $name } はコンピューター全体にインストールされました。
store-driver-restart = 完了するには再起動してください。
store-driver-secure-key = Secure Boot が有効なため、このコンピューターのドライバー鍵を承認するまで、このドライバーは読み込まれません。
store-driver-secure-module = Secure Boot が有効なため、このドライバーは読み込まれない可能性があります。
store-driver-no-snapshot = スナップショットを作成できませんでした。作成せずにインストールしますか？
store-driver-changed = インストールの内容が変わりました。もう一度確認してください。
store-driver-row-driver = ドライバー、コンピューター全体
store-driver-row-service = サービス、コンピューター全体
store-driver-row-both = ドライバーとサービス、コンピューター全体
store-driver-row-half = 未完了
store-driver-uninstall = アンインストール
store-driver-stays = 残るもの: { $what }
store-driver-stays-headers = Linux ヘッダー
store-driver-removed = 削除済み: { $what }
store-driver-un-ask = { $name } をアンインストールしますか？
store-driver-un-driver =
    { $count ->
        [0] ドライバーを削除します。その後、コンピューターの再起動が必要です。
       *[other] ドライバーと、一緒にインストールされた { $count } 個のパッケージを削除します。その後、コンピューターの再起動が必要です。
    }
store-driver-un-both =
    { $count ->
        [0] ドライバーとそのバックグラウンドサービスを削除します。その後、コンピューターの再起動が必要です。
       *[other] ドライバー、そのバックグラウンドサービス、一緒にインストールされた { $count } 個のパッケージを削除します。その後、コンピューターの再起動が必要です。
    }
store-driver-un-service =
    { $count ->
        [0] バックグラウンドサービスを削除します。
       *[other] バックグラウンドサービスと、一緒にインストールされた { $count } 個のパッケージを削除します。
    }
store-driver-not-offered = ファイルにドライバーもバックグラウンドサービスも含まれていません。
store-driver-unreadable = パッケージを読み込めませんでした。
store-driver-bad-path = パッケージに、所定の場所の外を指すファイルパスが含まれています。
store-driver-arch = パッケージは { $arch } のコンピューター向けです。
store-driver-trindle = パッケージは Trindle の一部です。
store-driver-essential = このパッケージは自身を必須と宣言しています。
store-driver-debian-name = Debian に { $name } という名前のパッケージがあります。
store-driver-no-lists = Debian のパッケージ一覧がありません。先にアップデートを確認してください。
store-driver-removes-needed = コンピューターに必要な { $name } が削除されます。
store-driver-changes-needed = より新しい { $name } が必要です。先にコンピューターを更新してください。
store-driver-replaces = { $name } に置き換わります。
store-driver-downgrade = 古いバージョンのパッケージがインストールされます。
store-driver-elsewhere = Debian のものではない { $name } が必要です。
store-driver-overwrites = { $file } が上書きされます。
store-driver-diverts = ほかのパッケージのファイルをよけます。
store-driver-apt = インストールできません: { $why }
store-driver-not-regular = ファイルを引き渡せませんでした。
store-driver-too-big = パッケージが大きすぎます。
store-driver-not-same = 表示されたファイルとは違います。
store-driver-snapshot-failed = スナップショットを作成できませんでした。
store-driver-failed = { $name } はインストールできず、取り除かれました。
store-driver-build = このコンピューター向けにドライバーを作成できなかったため、取り除かれました。
store-driver-stuck = { $name } は一部だけインストールされています。「インストール済み」からアンインストールしてください。
store-driver-diverted = { $name } がシステムファイルをよけたため、取り除かれました。
store-driver-not-listed = それはファイルからインストールされたものではありません。
store-driver-other-version = インストールされているバージョンが変わったため、削除しませんでした。
store-driver-takes-more = 削除すると { $name } も削除されます。
store-driver-left = パッケージ自身の削除手順は失敗したため、省略されました。ファイルの一部が残ることがあります。
polkit-step-driver-take = ドライバーのパッケージを読み込む
polkit-step-driver-install = { $file } から { $name } をコンピューター全体にインストール ({ $code })
polkit-step-driver-remove = { $name } をコンピューター全体からアンインストール
store-driver-snapshot-name = { $name } のインストール前
