## 探索パターン

cfindの引数群 cgrの第2引数以降 について
noglobで使う前提で * パターンがそのまま渡ってくるので自分で展開する。


- バターンに / が含まれない場合、それはファイルパターンと見なす。ripgrep の -g オプションに渡すのと同じ
    - 複数の場合それぞれが -g オプションに渡されるのと同等。 *.md *.txt は -g "*.md" -g "*.txt" と同等
- パターンが / で終わっている場合、そのパターンで **ディレクトリを** 探索する。見たかったディレクトリそれぞれに対してファイルを再帰的に探索
- パターンに / が含まれていて、かつ / で終わっていない場合、普通のglob的展開
- 例外事項
    - . は ./ と見なして/で終わるものと扱う
    - .. は ../ と見なして/で終わるものと扱う
    - /. で 終わるパターンは . を削除して/で終わるものと扱う
    - /.. で終わるパターンは / を追加して/で終わるものと扱う
- パターンに / も * も含まれず、. でも .. でもない、ファイルパターンとも探索パターンとも区別できない場合は、その名前でファイルの存在チェックを試みる。ファイルが見つかったらそのファイルを対象にする。ディレクトリが見つかったら、その ディレクトリ/ の指定と見なす
- ファイルパターンがディレクトリパターンの後ろに来てはいけない
    - この仕様により、ripgrep の -g の使用を回避しつつ同等の検索性を確保する
- ファイルパターン と ディレクトリパターンとの矛盾はヒット0 件の可能性あり


--bas-dir を基準とする。指定がなければカレントディレクトリが基準

--max-depth は rg のヘルプに準拠しつつ、無理のない実装でよい


## --explain-args テスト結果

以下は `cfind --explain-args` による各種パターンの解釈結果:

### ファイルパターンのみ
```
$ cfind --explain-args "*.md"
[file-pattern] "*.md"
[search-path] "./"

$ cfind --explain-args "*.md" "*.txt"
[file-pattern] "*.md"
[file-pattern] "*.txt"
[search-path] "./"
```

### ファイルパターン + 探索パス
```
$ cfind --explain-args "*.md" "src/"
[file-pattern] "*.md"
[search-path] "src/"

$ cfind --explain-args "*.md" "*.txt" "src/" "test_file/"
[file-pattern] "*.md"
[file-pattern] "*.txt"
[search-path] "src/"
[search-path] "test_file/"
```

### 探索パスのみ
```
$ cfind --explain-args "."
[search-path] "./"

$ cfind --explain-args ".."
[search-path] "../"
```

### 既存ファイル/ディレクトリ
```
$ cfind --explain-args "test.md"
[exact-file] "/Users/k.yamaguchi/Workspace/projects/cgr_t/test.md"

$ cfind --explain-args "src"
[exact-dir] "/Users/k.yamaguchi/Workspace/projects/cgr_t/src"
```

### Globパターン
```
$ cfind --explain-args "src/**/*.rs"
[glob-pattern] "src/**/*.rs"

$ cfind --explain-args "src/lib.rs"
[glob-pattern] "src/lib.rs"

$ cfind --explain-args "src/nonexistent.rs"
[glob-pattern] "src/nonexistent.rs"
```

### 存在しないファイル/ディレクトリ
```
$ cfind --explain-args "nonexistent"
[file-pattern] "nonexistent"
[search-path] "./"

$ cfind --explain-args "*.md" "nonexistent" "src/"
[file-pattern] "*.md"
[file-pattern] "nonexistent"
[search-path] "src/"
```

### 動作ルール
1. `/` を含まないパターンは最初にファイルパターンとして扱われる
2. 一度探索パス（`/`を含む、既存ファイル/ディレクトリ）が見つかると、それ以降はすべて探索パスとして扱われる
3. 存在しないファイル/ディレクトリで `/` を含まないものはファイルパターンとして扱われる
4. 探索パスが指定されない場合は自動的に `./` が追加される

### パターン配置ルール
5. **制約**: ファイルパターンがディレクトリパターンの後ろに来てはいけない（エラー）
6. **制約**: 既存ディレクトリ（exact-dir）はファイルパターンの後でなければならない（エラー）
7. **柔軟**: 既存ファイル（exact-file）と Glob パターンはどこに配置してもよい

### パターン順序の制約例

#### 有効なパターン順序
```
$ cfind --explain-args "*.md" "*.txt" "src/"
[file-pattern] "*.md"
[file-pattern] "*.txt"
[search-path] "src/"

$ cfind --explain-args "*.md" "src"
[file-pattern] "*.md"
[exact-dir] "/Users/k.yamaguchi/Workspace/projects/cgr_t/src"

$ cfind --explain-args "test.md" "*.txt"
[exact-file] "/Users/k.yamaguchi/Workspace/projects/cgr_t/test.md"
[file-pattern] "*.txt"
[search-path] "./"

$ cfind --explain-args "src/**/*.rs" "*.md"
[glob-pattern] "src/**/*.rs"
[file-pattern] "*.md"
[search-path] "./"
```

#### 無効なパターン順序（エラー）
```
$ cfind --explain-args "*.md" "src/" "*.txt"
Error: File pattern '*.txt' cannot appear after directory patterns. File patterns must come before directory patterns.

$ cfind --explain-args "src"
Error: Directory 'src' cannot appear before file patterns. Directories must come after file patterns.
```

この制約により、ripgrep の -g オプションの使用を回避しつつ、引数の順序を明確化している。
