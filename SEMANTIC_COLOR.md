## ファイル表示のセマンティックカラー

ファイル名の表示にセマンティックカラーを適用し
パス区切り文字で区切ったあとのslugごとに色を計算して、別のslugが別の色になるようにする
フルカラーのターミナルを前提に実装してよい

色の計算は以下のTypeScript実装を確認して移植する


```typescript
function generateSemanticColor(segment: string, isDark: boolean): string {
    // Simple hash function for consistent color generation
    let hash = 0;
    for (let i = 0; i < segment.length; i++) {
        const char = segment.charCodeAt(i);
        hash = ((hash << 5) - hash) + char;
        hash = hash & hash; // Convert to 32-bit integer
    }

    // Generate HSL color with good contrast based on theme
    const hue = Math.abs(hash) % 360;
    const saturation = 60 + (Math.abs(hash) % 20); // 60-80%

    // Adjust lightness based on theme
    let lightness;
    if (isDark) {
        // Dark theme: lighter colors (60-80%)
        lightness = 60 + (Math.abs(hash) % 20);
    } else {
        // Light theme: darker colors (30-50%)
        lightness = 30 + (Math.abs(hash) % 20);
    }

    return `hsl(${hue}, ${saturation}%, ${lightness}%)`;
}
```

cfind
この機能は --no-color オプションで抑止される

cgr
この機能は --no-file-color オプションで抑止される
--no-color でも(ヒットの強調表示と一緒に)抑止される
--json の出力には影響しない

デフォルトはライトテーマカラー
--dark-theme オプションが指定されたらダークテーマカラー

--dark-theme --no-file-color --no-color は排他とはしない。優先度低い順に並べたので前の方を無視するだけでよい

