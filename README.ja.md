<div align="center">

<p><a href="README.md">English</a> · <a href="README.id.md">Bahasa Indonesia</a> · <b>日本語</b> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.th.md">ไทย</a></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/logo-on-dark.svg">
  <img src="docs/assets/logo-on-light.svg" alt="RustAim" width="340">
</picture>

<h3>自分で描けるクロスヘアオーバーレイ。</h3>

<p>1 ピクセルずつ描いても、レイヤーで組んでも、好きな画像を使ってもかまいません。ネイティブの Rust 製で、プレイ中のメモリは約 16 MB。<br>アカウント登録も広告も課金もありません。</p>

<p>
  <a href="https://github.com/handy-z1/RustAim/releases/latest"><img src="https://img.shields.io/badge/download-latest-FF5A1F?style=for-the-badge" alt="最新版をダウンロード"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-000000?style=for-the-badge" alt="Windows 10 と 11 に対応">
  <img src="https://img.shields.io/badge/price-free%20forever-000000?style=for-the-badge" alt="ずっと無料、有料版なし">
</p>
<p>
  <img src="https://img.shields.io/badge/made%20with-Rust-000000?style=flat-square&logo=rust&logoColor=white" alt="Rust 製">
  <img src="https://img.shields.io/badge/UI-GPUI-000000?style=flat-square" alt="UI は GPUI">
  <img src="https://img.shields.io/badge/no-Electron%20%C2%B7%20telemetry%20%C2%B7%20account-000000?style=flat-square" alt="Electron なし、テレメトリなし、アカウント不要">
  <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-000000?style=flat-square" alt="ライセンス: MIT または Apache-2.0"></a>
</p>
<p>
  <a href="https://github.com/handy-z1/RustAim/releases/latest"><img src="https://img.shields.io/github/v/release/handy-z1/RustAim?style=flat-square&color=000000&label=version" alt="最新バージョン"></a>
  <a href="https://github.com/handy-z1/RustAim/releases"><img src="https://img.shields.io/github/downloads/handy-z1/RustAim/total?style=flat-square&color=000000" alt="ダウンロード数"></a>
  <a href="https://github.com/handy-z1/RustAim/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/handy-z1/RustAim/ci.yml?branch=main&style=flat-square&label=build" alt="ビルド状況"></a>
  <a href="https://github.com/handy-z1/RustAim/stargazers"><img src="https://img.shields.io/github/stars/handy-z1/RustAim?style=flat-square&color=000000" alt="スター数"></a>
</p>

<p>
  <a href="https://github.com/handy-z1/RustAim/releases/latest"><b>ダウンロード</b></a> ·
  <a href="#quick-start">クイックスタート</a> ·
  <a href="#features">機能</a> ·
  <a href="#anti-cheat">アンチチート</a> ·
  <a href="#troubleshooting">トラブルシューティング</a> ·
  <a href="#faq">よくある質問</a> ·
  <a href="#keyboard-shortcuts">ショートカット</a> ·
  <a href="#config-file">設定ファイル</a> ·
  <a href="CHANGELOG.md">変更履歴</a>
</p>

<p align="center">
  <b>RustAim — Windows 用の無料クロスヘアオーバーレイ</b>
</p>

https://github.com/user-attachments/assets/36619864-6da1-434f-a55a-c218b66e3fdd

<img src="docs/screenshots/editor.png" alt="RustAim のエディター。左にプリセット、中央に拡大したグリッドとピクセルのクロスヘア、右に実寸のプレビュー" width="100%">

<sub>クロスヘアを 1 ピクセルずつ描いているところ。右の列では 6 種類の背景に実寸で表示されます。</sub>

<img src="docs/screenshots/drawing.gif" alt="RustAim でクロスヘアを 1 ピクセルずつ描く様子。左右上下の対称描画と縁取り付きで、隅に実際のクロスヘアを拡大表示" width="420">

</div>

<a id="why-rustaim"></a>
## RustAim の特長

<p align="center">プレイ中のメモリ <b>16 MB</b> · CPU 1 コアの <b>0.001%</b> · <b>12.8 MB の exe ひとつ</b> · 既製クロスヘア <b>51</b> 種類</p>

<table>
<tr>
<td width="33%" valign="top"><b>ずっと無料</b><br>すべての機能が無料です。「Pro」版も体験版もなく、ロックされたプリセットも広告もありません。</td>
<td width="33%" valign="top"><b>PC の外に出ない</b><br>サーバーもクラウド同期もアカウントもテレメトリもありません。あなたの情報が PC の外に送られることはありません。</td>
<td width="33%" valign="top"><b>軽い</b><br>変化があったときだけ描き直すので、プレイ中はほとんど負荷がかかりません（<a href="docs/PERF.md">測定結果</a>）。</td>
</tr>
<tr>
<td width="33%" valign="top"><b>ゲームに触れない</b><br>ゲームの上に重なる別のウィンドウです。ゲーム本体には一切手を出しません（<a href="#anti-cheat">やらないこと</a>）。</td>
<td width="33%" valign="top"><b>何でも描ける</b><br>ピクセルエディター、線・円・図形のレイヤー、好きな画像。Valorant や CS2 のコードを貼り付ければ、ゲーム内のクロスヘアから始められます。</td>
<td width="33%" valign="top"><b>オープンで、あなたのもの</b><br>MIT または Apache-2.0。設定はプレーンな <code>config.toml</code> ひとつなので、バックアップも共有も手での編集も簡単です。</td>
</tr>
</table>

<a id="get-rustaim"></a>
## 入手する

1. [最新リリース](https://github.com/handy-z1/RustAim/releases/latest)から `RustAim-setup-x.y.z.exe` をダウンロードします。
2. 実行します。管理者権限なしで現在のユーザーだけにインストールされ、スタートメニューに追加されます。追加のランタイムは不要です。
3. 初回はエディターが開きます。2 回目以降はトレイアイコンをクリックするか、RustAim をもう一度起動してください。

更新するには、新しいバージョンのインストーラーを実行します。先に RustAim を終了し、プリセットはそのまま残します。

> [!NOTE]
> インストーラーはまだコード署名されていないため、初回に Windows SmartScreen の警告が出ることがあります。**詳細情報**（More info）をクリックしてから **実行**（Run anyway）をクリックしてください。先にダウンロードしたファイルを確認したい場合は、[トラブルシューティング](#troubleshooting)を見てください。

> [!IMPORTANT]
> RustAim はゲームにフックしないため、本当の*排他*フルスクリーンでは表示できません。**ボーダーレス**か**ウィンドウフルスクリーン**を使ってください。

<a id="quick-start"></a>
## クイックスタート

1. タスクバーの通知領域にある RustAim のアイコンをクリックして、エディターを開きます。アイコンは **^** の矢印の中に隠れていることがあります。
2. 左の一覧でプリセットをクリックするか、**+** をクリックして 51 種類の既製クロスヘアから選ぶか、自分で描きます。編集すると画面上のクロスヘアがすぐに変わり、保存も RustAim が自動で行います。
3. ゲームのビデオ設定で、表示モードを**ボーダーレス**か**ウィンドウフルスクリーン**にします。
4. ゲームを起動します。**Ctrl+Alt+F9** でクロスヘアの表示・非表示を切り替えられます。

<a id="features"></a>
## 機能

**クロスヘアを作る**
- **1 ピクセルずつ描く**: 鉛筆、消しゴム、直線、四角形、楕円、塗りつぶし、スポイト、左右対称。
- **画像を使う**: PNG、JPG、GIF、WebP、BMP を選ぶか、エディターにドロップするか、貼り付けます。傾ける、背景を消す、色を付ける、描き足せるピクセルに変換する、といったことができます。
- **レイヤーで組む**: 好きな角度の線を 1〜12 本、外側の線、ドット、円、アウトライン、そして三角形や山形から星やハートまで 9 種類の図形。ほとんどのレイヤーに個別の色を付けられます。
- **動かす**: 回転、パルス、フェード、虹色に変化。速さは自由で、撃っている間に広がるようにもできます。
- **アニメーションにする**: 1 コマずつ描くか、GIF、アニメーション WebP、アニメーション PNG を選ぶと、画面上で再生されます。
- **ゲームのクロスヘアを持ってくる**: エディターのどこでも Ctrl+V を押すと、Valorant や CS2 のクロスヘアコードを読み込めます。
- **共有する**: どのクロスヘアも短い RustAim コードとしてコピーでき、相手はそれを貼り付けるだけです。透過 PNG としても保存できます。
- **ゲームに持ち込む**: Valorant や CS2 のクロスヘアコードとしてコピーします。円など、ゲーム側で表示できない部分は RustAim が教えてくれます。
- **古い CS2 コードを直す**: `CSGO-` で始まるコードは CS2 で使えなくなりました。RustAim が CS2 で使えるコードに変換します。
- **既製クロスヘアから始める**: 51 種類あり、RustAim のロゴ、Rust の歯車、カニもあります。

**画像編集ソフトのように使えるエディター**
- 定規、グリッド、ズーム、パン付きのピクセルキャンバス、レイヤー一覧、選択中のレイヤーのプロパティ。
- キャンバスか一覧でレイヤーをクリックし、白いハンドルを引っ張るかプロパティを変えます。変更はすぐに実際のクロスヘアに反映されます。
- 数値はドラッグで変えられ、クリックすれば入力やスクロールでも変えられます。Ctrl を押しながらホイールを回すと、どの数値でも変えられます。Shift を押しながらだと大きく、ドラッグ中に Alt を押すと細かく動きます。ダブルクリックで初期値に戻ります。
- 黒から草原、空まで、6 種類の背景に実寸で表示します。
- プリセットへの操作はすべて元に戻したりやり直したりできます。中心はピクセル単位でぴったり合わせられ、1px ずつ動かせます。
- どのクロスヘアもピクセルのまま 2 倍、3 倍、4 倍に拡大できるので、1440p や 4K のモニターでも見た目が変わりません。

**プレイ中**
- **ゲームごとにクロスヘア**: ゲームごとにプリセットを割り当てておくと、そのゲームが前面に来たとき自動で切り替わります。それ以外の場所では隠しておくこともできます。
- **ゲームごとの位置**: 画面の中央を狙わないゲームでは、そのゲームだけクロスヘアの位置をずらせます。
- **エイム中**: クロスヘアを隠す、そのときだけ表示する、別のプリセットに切り替える、のどれかを選べます。右・中・サイドボタンに対応し、押している間だけでも、1 回押すごとの切り替えでも使えます（初期設定はオフ）。
- **メニューでは消える**: メニューやマップ、インベントリなど、ゲームがマウスポインターを表示している間はクロスヘアを隠せます（初期設定はオフ）。
- **プリセットは最大 100 個**: サムネイル付きで、ドラッグで並べ替えられ、トレイアイコンかグローバルホットキー（次へ、前へ、プリセットごとのホットキー）で切り替えます。
- **どのモニターでも**: プライマリ、指定したモニター、アクティブなウィンドウがあるモニターから選べます。
- **自動で戻ってくる**: スリープから復帰したときも、モニターを抜き差ししたときも、ゲームが自分のウィンドウを再び最前面に出したときも大丈夫です。
- **Windows と一緒に起動**: オンにした場合だけです（初期設定はオフ）。
- **配信者向け**: OBS 用にクロスヘアの透過画像を保存できるので、視聴者にもクロスヘアが見えます（初期設定はオフ）。

<a id="anti-cheat"></a>
## アンチチート

RustAim は、画面の最前面に、透明でクリックが透過するウィンドウを描く、独立したプログラムです。ゲーム本体には一切触れません。

| RustAim がしないこと | つまり |
|---|---|
| ゲームへのコード注入 | DLL も DirectX や Vulkan へのフックも使いません |
| ゲームメモリの読み書き | ゲームのプロセスを開くことすらしません |
| 入力の送信 | キー入力やクリックを模倣しません |
| 画面の読み取り | どんな形のスクリーンキャプチャもしません |
| カーネルドライバーの使用 | 普通のアプリとして動きます |

使っているのは、どのデスクトップアプリでも使えるごく普通の Windows の機能だけです。

- **ホットキー**は Windows 標準の `RegisterHotKey` で登録します。キーボードフックではありません。
- **前面にあるゲーム**はウィンドウイベント（`SetWinEventHook` をアウトオブコンテキストで使うので、他のプログラムには何も読み込みません）で知り、その名前はタスクマネージャーと同じく Windows の実行中プログラム一覧から取得します。
- **マウスボタン**は、入力を受け取ることしかできない Windows の Raw Input から取得します。エイム中の動作や撃っている間の広がりなど、それを必要とするオプションがあるときだけ要求します。
- **マウスポインターが出ているかどうか**は、ゲームのメニューでクロスヘアを隠すために、スクリーンリーダーが使うのと同じウィンドウイベントから知ります。このオプションがオンのときだけです。

> [!WARNING]
> どのゲームでも使えると約束できるオーバーレイアプリはありません。アンチチートが探すのはゲームを書き換えたり読み取ったりするプログラムで、RustAim はどちらもしません。ただ、クロスヘアオーバーレイについてのルールはゲーム、リーグ、大会ごとに違います。ランクマッチやリーグ、大会で使う前に確認してください。

<a id="troubleshooting"></a>
## トラブルシューティング

<details>
<summary><b>Windows SmartScreen やウイルス対策ソフトが RustAim を警告します。安全ですか？</b></summary>

RustAim はまだコード署名されておらず、Windows はダウンロード数の少ない新しいプログラムを警告しがちです。SmartScreen では **詳細情報**（More info）、続けて **実行**（Run anyway）をクリックしてください。

手元のファイルが GitHub でビルドされたものか確かめるには、ダウンロードしたフォルダーで PowerShell から次を実行し、結果をリリースノートの **Download** にある SHA-256 と比べます。

```powershell
(Get-FileHash .\RustAim-setup-*.exe).Hash
```

[GitHub CLI](https://cli.github.com) があれば、このリポジトリから GitHub がインストーラーをビルドしたことも確認できます。v0.6 以降のリリースが対象です。ファイル名はダウンロードしたものに合わせてください。

```powershell
gh attestation verify .\RustAim-setup-x.y.z.exe --repo handy-z1/RustAim
```

それでもウイルス対策ソフトに検出される場合は、ソフトの名前を添えて [issue を作成](https://github.com/handy-z1/RustAim/issues/new/choose)してください。誤検出として報告します。[自分でビルドする](#build-it-yourself)こともできます。

</details>

<details>
<summary><b>ゲーム内でクロスヘアが表示されません。</b></summary>

- ゲームを**ボーダーレス**か**ウィンドウフルスクリーン**にしてください。本当の排他フルスクリーンでは表示できません（[理由](#get-rustaim)）。
- **Ctrl+Alt+F9** を押してみてください。クロスヘアの表示・非表示を切り替えるキーなので、うっかり隠しているのかもしれません。
- **Only in these games**（このゲームでだけ表示）がオンなら、そのゲームが Settings の Games 一覧に入っている必要があります。
- モニターが複数あるなら、Settings ページの **Monitor** を、ゲームを表示しているモニターにしてください。

</details>

<details>
<summary><b>ゲームでエイムしたり撃ったりしても、クロスヘアが反応しません。</b></summary>

ゲームが管理者として実行されていると、Windows はそのマウスボタンを管理者ではないプログラムに渡しません。その場合は RustAim も管理者として実行する必要があります。ただし本当に必要なときだけにしてください。管理者権限を持つプログラムは、何かあったときの被害も大きくなります。管理者として実行するには、スタートメニューで RustAim を右クリックし、**管理者として実行** を選びます。

</details>

<a id="faq"></a>
## よくある質問

<details>
<summary><b>ゲームが重くなりませんか？</b></summary>

小さなアプリ以上に重くなることはありません。変化があったときしか描き直さないので、プレイ中の CPU 使用率は 1 コアの 0.001% 以下です。[パフォーマンス](#performance)を見てください。

</details>

<details>
<summary><b>クロスヘアを共有したり、人のクロスヘアを使ったりするには？</b></summary>

クロスヘアを選んでエディターで **Ctrl+C** を押すと、短い `RustAim:` コードがコピーされます。受け取った人は自分のエディターで **Ctrl+V** を押すだけです。Valorant や CS2 のコードも同じように貼り付けられます。[クロスヘアギャラリー](crosshairs/README.md)には他のプレイヤーのコードがあります。

</details>

<details>
<summary><b>アンインストールするには？</b></summary>

1. Windows の **設定 > アプリ > インストールされているアプリ**（Windows 10 では **アプリと機能**）で RustAim を探し、**アンインストール** を選びます。RustAim を終了し、**Start with Windows**（Windows と一緒に起動）もオフにします。
2. プリセットは残るので、また使うときもそのままです。プリセットも消したい場合は、`%APPDATA%\RustAim` フォルダーを削除します。

</details>

<a id="keyboard-shortcuts"></a>
## キーボードショートカット

エディターのショートカットは、エディターが前面にあるときに使えます。ホットキーはゲーム中も含めてどこでも使え、Settings ページで変更できます。

<details>
<summary><b>すべてのショートカット</b></summary>

| エディター内 | |
|---|---|
| ホイール、+（または =）と - | ズーム |
| 何もない所をドラッグ、または中ボタン | キャンバスを動かす |
| F、G | クロスヘアを画面に合わせる、グリッドの表示・非表示 |
| Ctrl+Z、Ctrl+Y または Ctrl+Shift+Z | 元に戻す、やり直す |
| Ctrl+1〜Ctrl+9 | プリセットを選ぶ |
| Ctrl+D、Ctrl+Del | プリセットを複製、削除 |
| Ctrl+C | クロスヘアを RustAim コードとしてコピー |
| Ctrl+V | RustAim、Valorant、CS2 のコードを読み込む、またはコピーした画像を使う |
| V、P、E | 選択、鉛筆、消しゴム |
| L、R、O | 直線、四角形、楕円。Shift を押すと直線は水平・垂直・45° に固定され、四角形は正方形、楕円は正円になります。 |
| B、I | 範囲を塗りつぶす、色を拾う |
| 右ボタン | 描画ツールを選んでいる間は消しゴム |
| Esc | 選択に戻る |
| 数値の上で ↑、↓ | 値を変える。Shift で 10 ずつ |
| 数値の上で Enter、Esc | 入力を確定、取り消し |

| 初期設定のホットキー | |
|---|---|
| Ctrl+Alt+F9 | クロスヘアの表示・非表示 |
| Ctrl+Alt+Right、Ctrl+Alt+Left | 次のプリセット、前のプリセット |

</details>

<a id="config-file"></a>
## 設定ファイル

<details>
<summary><b><code>config.toml</code> のすべての設定</b></summary>

エディターは `%APPDATA%\RustAim\config.toml` に書き込みます。手で編集してもかまいません。保存するとすぐにクロスヘアに反映され、書いたコメントも RustAim が残します。書かなかった項目には初期値が使われます。

```toml
monitor = "primary"
only_in_games = true

[hotkeys]
toggle = "Ctrl+Alt+F9"

[[games]]
exe = "cs2.exe"
name = "Counter-Strike 2"
preset = 0

[[presets]]
name = "Classic"
color = "#00FF00"

[presets.lines]
length = 8
thickness = 2
gap = 4
```

別の設定ファイルを使うには、RustAim を `--config` 付きで起動します。設定ファイルごとに別の RustAim として動くので、いつものファイルで RustAim が起動していても使えます。

```powershell
& "$env:LOCALAPPDATA\Programs\RustAim\RustAim.exe" --config D:\crosshairs\event.toml
```

ファイルに間違いがあっても、プリセットが消えることはありません。RustAim は何が間違っているかを伝え、読める部分だけで動き続けます。間違いのあるファイルを上書きする前には、`config.toml.bak` のようなコピーを残します。問題は設定ファイルの隣の `rustaim.log` にも書かれます。このログが PC の外に出ることはありません。

プリセットの番号は 0 から数えます。最初のプリセットが `0` で、**Ctrl+1** で選ばれるものです。モニターの番号は左から右へ 1 から数えます。

| 設定 | 初期値 | 説明 |
|---|---|---|
| `active` | `0` | 使用中のプリセットの番号 |
| `monitor` | `"primary"` | `"primary"`、`"follow-foreground"`、またはモニターの番号 |
| `only_in_games` | `false` | `games` にあるゲーム以外ではクロスヘアを隠す |
| `hide_with_pointer` | `false` | ゲームのメニューなど、マウスポインターが出ている間はクロスヘアを隠す |
| `stream_picture` | `false` | OBS 用のクロスヘア画像 `crosshair-for-obs.png` を設定ファイルと同じ場所に保存する |
| `aiming.action` | `"nothing"` | エイム中の動作。`"hide"`（隠す）、`"show"`（そのときだけ表示）、`"switch"`（`aiming.preset` に切り替え） |
| `aiming.button`、`.toggle` | `"right"`、`false` | `"middle"`、`"back"`、`"forward"` も使えます。`toggle` は押し続けるのではなく 1 回押すごとに切り替え |
| `aiming.preset` | `"active"` | `"active"` またはプリセットの番号 |
| `hotkeys.toggle`、`.next_preset`、`.prev_preset` | `"Ctrl+Alt+F9"`、`"Ctrl+Alt+Right"`、`"Ctrl+Alt+Left"` | ホットキー。`""` でなし |

`[[games]]` の各項目がゲーム 1 本です。

| 設定 | 初期値 | 説明 |
|---|---|---|
| `exe` | なし | `"cs2.exe"` などのファイル名 |
| `name` | なし | エディターでの表示名 |
| `preset` | `"active"` | `"active"` またはプリセットの番号 |
| `aiming` | `true` | このゲームで `aiming` を使うかどうか |
| `offset_x`, `offset_y` | `0` | このゲームでのクロスヘアの位置。プリセットの位置に加算されます |

`[[presets]]` の各項目がクロスヘア 1 つです。サイズは物理ピクセル、色は `"#RRGGBB"` か `"#RRGGBBAA"` で書きます。

| 設定 | 初期値 | 説明 |
|---|---|---|
| `name` | `"Classic"` | |
| `hotkey` | `""` | このプリセットに切り替えるホットキー。`"Ctrl+Alt+1"` など |
| `color`、`opacity` | `"#00FF00"`、`1.0` | 不透明度は 0.0〜1.0 |
| `scale` | `1` | 各ピクセルを縦横 1〜4 倍で表示 |
| `offset_x`、`offset_y` | `0` | モニター中央からのずれ |
| `lines.length`、`.thickness`、`.gap` | `8`、`2`、`4` | |
| `lines.top`、`.bottom`、`.left`、`.right` | `true` | 線を 1 本ずつオフにできます |
| `lines.count`、`.rotation` | `4`、`0` | 均等に並ぶ線を最大 12 本、角度で回転 |
| `outer.enabled`、`.length`、`.thickness`、`.gap` | `false`、`4`、`2`、`18` | さらに外側に置く 2 組目の線 |
| `dot.enabled`、`.size` | `false`、`2` | |
| `outline.enabled`、`.thickness`、`.color` | `true`、`1`、`"#000000"` | |
| `circle.enabled`、`.radius`、`.thickness` | `false`、`12`、`2` | |
| `shape.enabled`、`.figure` | `false`、`"triangle"` | ほかに `square`、`diamond`、`hexagon`、`star`、`heart`、`chevron`、`corners`、`arcs` |
| `shape.size`、`.thickness`、`.filled`、`.rotation` | `12`、`2`、`false`、`0` | |
| `outer.color`、`dot.color`、`circle.color`、`shape.color` | `"same"` | `"same"` でクロスヘアと同じ色、または色を指定 |
| `image.enabled`、`.file`、`.size` | `false`、なし、`48` | 設定ファイルの隣にある `images` フォルダー内のファイルと、その長辺の長さ |
| `image.rotation` | `0` | 画像を角度で回転 |
| `image.recolor`、`.remove_background` | `false` | |
| `motion.kind` | `"none"` | `"spin"` と `"pulse"` は線を動かし、`"fade"` と `"rainbow"` は色を変えます |
| `motion.speed`、`.reach` | `30`、`6` | 1 分あたりの回数と、パルスの幅 |
| `spread.enabled`、`.reach` | `false`、`8` | 左ボタンを押している間、線を広げる |
| `drawing` | 空 | 1 文字が 1 ピクセルの `rows`。各文字が `colors` のどれか 1 色を表します。`left` と `top` で描き始める位置を決めます。 |
| `animation.speed` | `8` | 1 秒あたりのコマ数。1〜60 |
| `animation.frames` | 空 | `drawing` の後に続くコマ。書き方は `drawing` と同じで、最初のコマを含めて 32 まで。 |

</details>

<a id="performance"></a>
## パフォーマンス

Windows 11、1920x1080、クロスヘア表示中に測定しました。詳しくは [docs/PERF.md](docs/PERF.md) を見てください。

| | プレイ中 | エディター表示中 |
|---|---|---|
| CPU（1 コアに対する割合） | 0.001% 以下 | 1.7% |
| メモリ（ワーキングセット） | 15.7 MB | 57 MB |
| スレッド数 | 7 | 37 |

RustAim は 12.8 MB の exe ひとつです。起動からクロスヘアが出るまで約 30 ミリ秒、初回は 0.2 秒ほどです。

<a id="build-it-yourself"></a>
## 自分でビルドする

Windows 10 または 11（x64）に最新の安定版 [Rust](https://rustup.rs) と、**C++ によるデスクトップ開発**（Desktop development with C++）ワークロード付きの [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) を入れてから、次を実行します。

```sh
git clone https://github.com/handy-z1/RustAim
cd RustAim
cargo build --release
```

できあがるアプリは `target\release\rustaim.exe` です。

<a id="join-in"></a>
## 参加する

- **自分のクロスヘアを共有する**: [ギャラリー](crosshairs/README.md)へどうぞ。
- **バグを見つけた、欲しい機能がある**: [issue を作成](https://github.com/handy-z1/RustAim/issues/new/choose)してください。予定は[ロードマップ](ROADMAP.md)にあります。
- **開発を手伝いたい**: まず [CONTRIBUTING.md](CONTRIBUTING.md) を読んでください。
- **セキュリティの問題を見つけた**: issue ではなく [SECURITY.md](SECURITY.md) の手順で知らせてください。

バージョンごとの変更点は[変更履歴](CHANGELOG.md)にあります。

<a id="license"></a>
## ライセンス

[Apache License 2.0](LICENSE-APACHE) と [MIT ライセンス](LICENSE-MIT)のどちらかを選んで使えます。`crates/gamecodes` クレートは [csgo-sharecode](https://github.com/akiver/csgo-sharecode) のコードを含むため、MIT のみです（[NOTICE](crates/gamecodes/NOTICE)）。インストーラーが `RustAim.exe` の横に置く `THIRD-PARTY-NOTICES.txt` に、exe に組み込まれたすべてのもののライセンスが載っています。

既製クロスヘアの「Rust」は、Rust Foundation による Rust ロゴのピクセル版です。[Rust 商標ポリシー](https://rustfoundation.org/policy/rust-trademark-policy/)に従い、[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) のもとで使っています。RustAim は Rust Project および Rust Foundation とは関係がなく、承認も受けていません。

---

<sub>この文書は[英語版 README](README.md) の翻訳です。内容が食い違う場合は英語版が正しいものとします。</sub>
