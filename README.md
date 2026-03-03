# cfind & cgr

`find` と `grep` の代替となるコマンドラインツールです。セマンティックカラー機能を持ち、ファイルパスを見やすく色分けして表示します。

## 機能

- **cfind**: セマンティックカラー機能付きfindコマンド
- **cgr**: セマンティックカラー機能付きgrepコマンド
- パス表示にセマンティックカラーを適用
- .gitignoreファイルに対応
- 高速な検索（ignoreクレートを活用）
- ripgrep準拠のパス引数処理

## インストール

```bash
cargo build --release
```

## 使用方法

### cfind

```bash
Usage: cfind [OPTIONS] [PATH]...

Arguments:
  [PATH]...  ファイルまたはディレクトリのパス（省略時はエラー、'.' で現在のディレクトリ）

Options:
  -d, --max-depth <NUM>      Maximum directory depth
  -g, --glob <GLOB>          検索するファイルのパターン（例: "*.rs", "test*"）
  -., --hidden               Search hidden files and directories
  -L, --follow               Follow symbolic links
      --one-file-system      Don't cross filesystem boundaries
      --max-filesize <SIZE>  Skip files larger than SIZE bytes
      --base-dir <DIR>       Base directory for relative paths (default: current directory)
      --absolute-paths       Always show absolute paths
      --dark-theme           Use dark theme colors for file paths
      --no-color             Disable colored output
      --no-ignore            Don't respect .gitignore and other ignore files
      --sort [<SORT>]        Sort results by path [possible values: path]
  -h, --help                 Print help
  -V, --version              Print version
```

**使用例:**
```bash
# カレントディレクトリのすべてのファイルを列挙
cfind .

# target/debugディレクトリのすべてのファイルを列挙（末尾スラッシュは不要）
cfind target/debug

# src/ディレクトリから.rsファイルのみを検索
cfind -g "*.rs" src/

# 複数のディレクトリを検索
cfind src/ tests/

# 隠しファイルも含めて検索
cfind -. .

# .gitignoreを無視して検索
cfind --no-ignore target/
```

### cgr

```bash
Usage: cgr [OPTIONS] <pattern> [PATH]...

Arguments:
  <pattern>  検索パターン（デフォルトは正規表現）
  [PATH]...  検索対象のファイルまたはディレクトリ（省略時はエラー、'.' で現在のディレクトリ）

Options:
  -E                           Treat pattern as regex (default)
  -e                           Treat pattern as literal string
  -i, --ignore-case            Ignore case
  -v, --invert-match           Invert match
  -d, --max-depth <NUM>        Maximum directory depth
  -g, --glob <GLOB>            検索対象のファイルパターン（例: "*.rs"）
  -., --hidden                 Search hidden files and directories
  -L, --follow                 Follow symbolic links
      --one-file-system        Don't cross filesystem boundaries
      --max-filesize <SIZE>    Skip files larger than SIZE bytes
  -n, --line-number            Show line numbers (default)
  -N, --no-line-number         Don't show line numbers
  -C, --context <NUM>          Show context lines
  -G, --group-context <NUM>    Show context lines with rg-style grouping
      --base-dir <DIR>         Base directory for relative paths (default: current directory)
      --absolute-paths         Always show absolute paths
  -m, --max-count <NUM>        Limit the number of matching lines
  -w, --word-regexp            Match only whole words (bounded by word boundaries)
      --no-color               Disable colored output for machine processing or non-terminal usage
  -M, --max-columns <NUM>      Limit line output to NUM characters
      --skip-long-lines <NUM>  Skip lines longer than NUM characters (useful for minified JS/JSON)
      --output-limit <NUM>     Stop after outputting NUM matching lines across all files
      --fit-terminal-width     Fit each output line to current terminal width to avoid wrapping
      --dark-theme             Use dark theme colors for file paths
      --no-file-color          Disable semantic coloring for file paths
      --no-ignore              Don't respect .gitignore and other ignore files
      --sort [<SORT>]          Sort results by path [possible values: path]
  -h, --help                   Print help
  -V, --version                Print version
```

**使用例:**
```bash
# 特定のファイルで検索
cgr "use" src/lib.rs

# src/ディレクトリ全体を検索
cgr "Config" src/

# .rsファイルのみを対象に検索
cgr -g "*.rs" "pattern" .

# 大文字小文字を区別せずに検索
cgr -i "error" src/

# リテラル文字列として検索（正規表現ではない）
cgr -e "fn main()" src/

# コンテキスト付きで検索
cgr -C 3 "TODO" src/
```

## パス引数の仕様（ripgrep準拠）

cfindとcgrは、ripgrepと同じパス引数の仕様に従います：

- **`[PATH]...`** はファイルまたはディレクトリのパスを指定します
- ディレクトリを指定すると、再帰的に検索されます
- **末尾のスラッシュ（`/`）の有無は関係ありません**
  - `cfind target/debug` と `cfind target/debug/` は同じ動作
- ファイルパターンは **`-g/--glob`** オプションで指定します
  - 例: `cfind -g "*.rs" src/`
- コマンドラインで指定されたパスは、.gitignoreなどのignoreルールを上書きします

### ファイルパターンの指定方法

```bash
# ❌ 古い仕様（サポートされていません）
cfind "*.rs" src/

# ✅ 正しい仕様
cfind -g "*.rs" src/
```

## セマンティックカラー

パス区切り文字で区切られた各セグメントに対して、一意の色を生成します。これにより、ファイルパスが見やすく色分けされます。

SEMANTIC_COLOR.md 参照

- デフォルト: ライトテーマカラー
- `--dark-theme`: ダークテーマカラー使用
- `--no-color` / `--no-file-color`: カラー出力を無効化
