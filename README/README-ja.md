# てんい（tenni)
English: [README.md](../README.md)
```bash
tnn
```
**GlobとRegexを定義してファイルを移動するツール**

## ⭐ 特徴 ⭐
- **3 つのマッチモード**: glob、regex、normal
- **任意のルール名**: `[bookmarks]`、`[markdown]`など自由に命名可能
- **複数ルール同時処理**: 複数の移動ルールを定義
- **dry-run対応**：実際の移動前に確認可能
- tomlによる複数の設定ファイル

## 💻 実行環境 💻
### OS
#### 検証済
- [x] Windows 11
#### 未検証
- [ ] Linux
- [ ] Mac

## 📦 インストール 📦
### cargo
#### cargo install
```bash
cargo install tenni
```
#### cargo install --git
```bash
cargo install --git https://github.com/c0b23092db/tenni
```

## 📖 コマンド 📖
```
> tnn help
CLI: Move Files based on patterns

Usage: tnn.exe [OPTIONS] [COMMAND]

Commands:
  ls     Show Register Rule
  move   Move files along the rule
  match  Show files that match the pattern
  help   Print this message or the help of the given subcommand(s)

Options:
      --config <path>  Config File Path
  -h, --help           Print help
  -V, --version        Print version
```
### サブコマンド

#### ls
```bash
tnn ls
```
使用可能なルールを表示する。
```bash
tnn ls [arguments]...
```
引数で定義したルールを詳細に表示する。

#### move
```bash
tnn
```
```bash
tnn move
```
設定ファイルで定義したルールに従って、ファイルを移動する。

```bash
tnn move [arguments]...
```
引数で定義したルールのみ使って、ファイルを移動する。

#### match
```bash
tnn match
```
設定ファイルで定義したルールに従って、マッチするファイルを表示する。

```bash
tnn match [arguments]...
```
引数で定義したルールのみ使って、マッチするファイルを表示する。

#### `help`
```bash
tnn help
```
コマンドのヘルプを表示する。

### 非表示のオプション
#### `colon-sharp-question`
```bash
tnn --colon-sharp-question
```
読み込んだ設定ファイルを`"{:#?}"`の形式で表示する。

### オプション

#### `--config`
```bash
tnn --config <path>
```
読み込む設定ファイルを指定する。

#### `--help`
```bash
tnn --help
```
コマンドのヘルプを表示する。

### `--version`
```bash
tnn --version
```
コマンドのバージョンを表示する。

## ⚙ 設定ファイル ⚙
**注意事項**
- 優先度の高い順に、指定した設定ファイル、`./tenni.toml`、`~/.config/tenni`にあるtomlを読み込む。

### 例
```toml
[markdown]
match_mode = "glob"
from = "~/Downloads"
to = "~/Documents/Obsidian/Inbox"
pattern = ["*.md"]
```
この例では、`~/Downloads`にある拡張子が`md`のファイルを、`~/Documents/Obsidian/Inbox`に移動するルールを定義している。

### 設定項目
#### **General**
##### `no_global`
trueの場合、グローバル読み込みの対象外になる。
優先度が一番に設定されている設定ファイルは常に読み込まれる。
#### **Rule**
##### `match_mode`
使用するモードを変更する。
- normal: Pathとしてそのまま扱う
- glob: Globとして扱う
- regex: Regexとして扱う
##### `from`
送信元となるファイルかディレクトリを指定する。
##### `to`
送信先となるファイルかディレクトリを指定する。
##### `pattern`
ファイルの拡張子を指定する。

## 🕹️ 使用例 🕹️
```bash
# マッチするファイルを表示
tnn match

# ファイルの移動
tnn move

# 特定のルールのみ実行
tnn move markdown pictures

# ルール一覧を表示
tnn ls
```

## 🔌 デバッグ 🔌
- **Global Configは`no_global = true`で読み込み停止を行ってください**

## 📜 LICENSE 📜
[MIT LICENSE](../LICENSE) / http://www.opensource.org/licenses/MIT

