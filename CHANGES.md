# 変更履歴

- CHANGE
  - 後方互換のない変更
- ADD
  - 後方互換がある追加
- UPDATE
  - 後方互換がある変更
- FIX
  - バグ修正

## develop

- [ADD] WebAssembly を前提とした Zstandard (RFC 8878) の圧縮・復号ライブラリを追加する
  - 圧縮レベルは指定できず、圧縮速度・圧縮率・メモリ使用量のバランスを優先する
  - 辞書を使った圧縮と復号、展開後サイズの上限指定に対応する
  - 既存の出力にフレームを追記する `append_frame`、内容サイズとチェックサムの有無を選ぶ `EncoderOptions`、推奨ウィンドウ上限 `RECOMMENDED_MAX_WINDOW_SIZE` を公開する
  - @voluntas
