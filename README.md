# cfind & cgr

`find` と `grep` の代替となるコマンドラインツールです。セマンティックカラー機能を持ち、ファイルパスを見やすく色分けして表示します。

## 機能

- **cfind**: セマンティックカラー機能付きfindコマンド
- **cgr**: セマンティックカラー機能付きgrepコマンド
- パス表示にセマンティックカラーを適用
- .gitignoreファイルに対応
- 高速な検索（ripgrepのクレートを活用）

## インストール

```bash
cargo build --release
```

## 使用方法

### cfind

```bash
Usage: cfind [OPTIONS] <files>...

Arguments:
  <files>...  File patterns to search for

Options:
  -d, --max-depth <NUM>  Maximum directory depth
      --base-dir <DIR>   Base directory for relative paths (default: current directory)
      --absolute-paths   Always show absolute paths
      --dark-theme       Use dark theme colors for file paths
      --no-color         Disable colored output
      --no-ignore        Don't respect .gitignore and other ignore files
      --sort-files       Sort files within each directory for deterministic output
  -h, --help             Print help
  -V, --version          Print version
```

### cgr

```bash
Usage: cgr [OPTIONS] <pattern> <files>...

Arguments:
  <pattern>   Pattern to search for
  <files>...  File patterns to search in (use '.' for current directory)

Options:
  -E                           Treat pattern as regex (default)
  -e                           Treat pattern as literal string
  -i, --ignore-case            Ignore case
  -v, --invert-match           Invert match
  -d, --max-depth <NUM>        Maximum directory depth
  -n, --line-number            Show line numbers (default)
  -N, --no-line-number         Don't show line numbers
  -C, --context <NUM>          Show context lines
      --base-dir <DIR>         Base directory for relative paths (default: current directory)
      --absolute-paths         Always show absolute paths
  -m, --max-count <NUM>        Limit the number of matching lines
      --max-file-size <SIZE>   Skip files larger than SIZE bytes (default: 10MB)
  -w, --word-regexp            Match only whole words (bounded by word boundaries)
      --no-color               Disable colored output for machine processing or non-terminal usage
  -M, --max-columns <NUM>      Limit line output to NUM characters
      --skip-long-lines <NUM>  Skip lines longer than NUM characters (useful for minified JS/JSON)
      --output-limit <NUM>     Stop after outputting NUM matching lines across all files
      --dark-theme             Use dark theme colors for file paths
      --no-file-color          Disable semantic coloring for file paths
      --no-ignore              Don't respect .gitignore and other ignore files
      --sort-files             Sort files within each directory for deterministic output
  -h, --help                   Print help
  -V, --version                Print version
```

<files>の仕様はFILE_PATTERNS.md 参照

## セマンティックカラー

パス区切り文字で区切られた各セグメントに対して、一意の色を生成します。これにより、ファイルパスが見やすく色分けされます。

SEMANTIC_COLOR.md 参照

- デフォルト: ライトテーマカラー
- `--dark-theme`: ダークテーマカラー使用
- `--no-color` / `--no-file-color`: カラー出力を無効化
