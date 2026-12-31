# machine translated (Japanese), not yet reviewed by a person.

# Settings: the AI programs page (src/settings/panels/ai_programs.rs).

## The AI programs page (src/settings/panels/ai_programs.rs)

# Name of the AI programs page, in the page list, as its heading and on the card listing the programs.
settings-ai-title = AIプログラム
# Words people may search for to find the AI programs page, separated by spaces.
settings-ai-keywords = ai programs claude codex cursor gemini aider agent fence sandbox private folders share ssh keys token sudo
# Headline of the AI programs page.
settings-ai-note = フェンスは、AIプログラムを個人のファイルから遠ざけます。たとえば、だまされたプログラムが銀行の明細を集めて外へ送ることを防ぎます。保護には限界があり、保証ではありません。プログラムが執拗に試みた場合、コンピューターのソフトウェアに欠陥がある場合、要求を承認したりフォルダを共有したりした場合は、すり抜けることがあります。
# Red words when a change to the fence could not be made.
settings-ai-not-changed = 設定を変更できませんでした。もう一度試してください。
# Said beside a setting on the AI programs page once it is saved.
settings-ai-saved = 保存しました
# Title of the window for choosing a folder to share with AI programs.
settings-ai-choose-folder = 共有するフォルダを選ぶ
# Red words when the key for AI programs to reach computers by ssh could not be made.
settings-ai-key-not-made = キーを作れませんでした。もう一度試してください。
# Label of the switch that limits the network of AI programs, and heading of its line.
settings-ai-limit-net = 一覧のサイトのみ
# Tip of the button that removes a site from the list AI programs may reach.
settings-ai-stop-site = サイトを外す
# Example in the box for typing a site AI programs may reach.
settings-ai-eg-site = api.anthropic.com
# Tip of the button that adds a site AI programs may reach.
settings-ai-let-site = サイトを追加
# Heading of the line for adding a site.
settings-ai-add-site = サイトを追加
# Heading of the card that limits the network of AI programs.
settings-ai-network = ネットワーク
# Help text of the Network card (the information button).
settings-ai-network-about = オフのときは、AIプログラムは通常どおりネットワークを使います。オンのときは、下のサイトにだけ https で接続し、フェンスには専用のネットワークはありません。プログラムのツールは、渡されたプロキシ設定を使う必要があります。AIサービスのサイトと、インストールに必要なパッケージの入手先を追加してください。
# Label of the switch that keeps AI programs inside the fence, and heading of its line.
settings-ai-keep-inside = フェンス内に留める
# Under the fence switch when it is off.
settings-ai-fence-off = フェンスはオフです。AIプログラムは、ユーザーに見えるものをすべて見られます。
# Heading of the card with the fence switch.
settings-ai-the-fence = フェンス
# Help text of The fence card (the information button).
settings-ai-fence-about = AIプログラムはシステムを使えます。ホームフォルダの代わりに、実行をまたいで残る空の専用フォルダが渡されます。その中に現れるのは共有したフォルダだけです。ほかのプログラム、セッション、キー、パスワードは見えません。一覧の名前以外の方法で起動したプログラムは、フェンスの中に入りません。
# Label of the switch that fences one AI program: its name is { $name }.
settings-ai-fence-name = { $name } をフェンスに入れる
# Tip of the button that takes one program off the list: its name is { $name }.
settings-ai-take-off = { $name } を外す
# Label of the switch for using a program's existing settings folder: its name is { $name }.
settings-ai-own-for = { $name } に既存のフォルダを使う
# Heading of the line with the switch for using a program's existing settings folder.
settings-ai-own = 既存のフォルダを使う
# Example in the box for typing the name of an AI program.
settings-ai-eg-program = claude
# Tip of the button that adds an AI program, and heading of its line.
settings-ai-add-program = プログラムを追加
# Help text of the AI programs card (the information button).
settings-ai-programs-about = プログラムはフェンスの中で起動します。「既存のフォルダを使う」がオフのときは、新しい専用フォルダで始まります。各プログラムは、フェンスの中で個別にログインします。
# Heading of the line shown when no folder is shared with AI programs.
settings-ai-nothing-shared = 共有しているものはありません
# Label of the switch that lets AI programs only read a shared folder.
settings-ai-only-read = 読み取り専用
# Tip of the button that stops sharing a folder with AI programs.
settings-ai-make-private = フォルダを外す
# Under a shared folder's path, beside the switch that makes it read only.
settings-ai-only-read-short = 読み取り専用
# Tip of the button that shares a folder, and heading of its line.
settings-ai-share-folder = フォルダを追加
# Heading of the card listing folders shared with AI programs.
settings-ai-shared = 共有フォルダ
# Help text of the shared folders card (the information button).
settings-ai-shared-about = ホームフォルダのほかのフォルダは非公開のままです。隠しフォルダや、キー、パスワード、メールが入ったフォルダは共有できません。共有したフォルダは、次にプログラムを起動したときから使えます。
# Tip of the button that removes a computer from the list AI programs may reach by ssh.
settings-ai-stop-computer = コンピューターを外す
# Example in the box for typing a computer AI programs may reach by ssh.
settings-ai-eg-computer = nas.local
# Tip of the button that adds a computer AI programs may reach by ssh.
settings-ai-let-computer = コンピューターを追加
# Heading of the line for adding a computer.
settings-ai-add-computer = コンピューターを追加
# Note showing the public key to put on each computer: the key is { $key }.
settings-ai-put-key = 各コンピューターにキーを置く: { $key }
# Tip of the button that makes a key for AI programs.
settings-ai-make-key = キーを作る
# Heading of the line for making a key for AI programs.
settings-ai-make-key-for = キーを作る
# Heading of the card listing computers AI programs may reach by ssh.
settings-ai-ssh = コンピューター (ssh)
# Help text of the ssh card (the information button).
settings-ai-ssh-about = フェンスの中では、ssh は Trindle を通して接続します。Trindle は専用のキーを使い、一覧のコンピューターにだけ接続します。AIプログラムに個人のキーは見えません。
# Tip of the button that stops giving AI programs a key.
settings-ai-stop-key = キーを外す
# Example in the box for typing a key to give AI programs: a name, an equals sign and the value.
settings-ai-eg-key = NAME=value
# Tip of the button that gives AI programs a key.
settings-ai-give-key = キーを追加
# Heading of the line for adding a key.
settings-ai-add-key = キーを追加
# Heading of the card listing keys given to AI programs.
settings-ai-keys = キー
# Help text of the keys card (the information button).
settings-ai-keys-about = セッションにあるキーやトークンは、AIプログラムには渡りません。渡るのは一覧に追加したキーだけです。
# Under the AI programs card, greyed, when none of the listed AI programs is on this computer.
settings-ai-none-installed = AIプログラムはインストールされていません
# Under the box, when the program typed in to add is not on this computer.
settings-ai-not-installed = プログラムがインストールされていません。名前を確認してください。

# Heading of the card that saves and puts back Claude's files.
settings-ai-copy-title = Claude のコピー

# Help text of the Copy of Claude card (the information button).
settings-ai-copy-about = Claude のフォルダと設定、追加したプロジェクトフォルダを、日付つきの 1 つのファイルとして Claude のバックアップフォルダに保存します。ログイン情報は含まれません。Claude が動いていないことが必要です。置き換えられるファイルは、新しいファイルの横に残されます。

# Tip of the button that saves a copy of Claude, and heading of its line.
settings-ai-copy-save = コピーを保存

# Tip of the button that puts the newest copy of Claude back, and heading of its line.
settings-ai-copy-back = 最新のコピーを戻す

# Tip of the button that adds a project folder to the copy, and heading of its line.
settings-ai-copy-add = プロジェクトフォルダを追加

# Tip of the button that takes a project folder out of the copy.
settings-ai-copy-forget = 外す

# Title of the window for choosing a project folder for the copy.
settings-ai-copy-choose = プロジェクトフォルダを選択

# Said beside the button while the copy is saved or put back.
settings-ai-copy-working = 処理中

# Red words when the copy could not be saved or put back and no cause is known.
settings-ai-copy-not-done = 完了できませんでした。もう一度試してください。

# Under the button when some files were left out: { $count } is how many.
settings-ai-copy-left-out = 完了しました。{ $count } 個のファイルは含まれませんでした。

# Red words when Claude is running.
settings-ai-backup-running = Claude が動いています。閉じてからもう一度お試しください。

# Red words when another copy of Trindle is saving or putting back.
settings-ai-backup-busy = 別のコピーを保存中、または戻し中です。後でもう一度試してください。

# Red words when there is nothing to save, or no saved copy to put back.
settings-ai-backup-nothing = 保存または復元するものがありません

# Red words when a saved copy can't be trusted and nothing was put back.
settings-ai-backup-bad = そのコピーは使えません。何も変更されませんでした。

# Red words when there is too much to save.
settings-ai-backup-too-much = 保存するものが多すぎます。プロジェクトフォルダをいくつか外してから、もう一度試してください。

# Red words when the folder chosen can't be used as a project folder.
settings-ai-backup-folder = フォルダを追加できませんでした。別のフォルダを選んでください。
