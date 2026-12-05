# テスト用フィクスチャーの生成

[デコーダーのテスト](../tests/test_decoder.rs) が読み込む [圧縮済みフィクスチャー](../tests/fixtures/) を再生成するためのスクリプト。通常の `cargo test` や CI では実行しない。

- [gen_test_fixtures.py](gen_test_fixtures.py): 固定の入力データを `zstd` CLI で圧縮し、テスト用の `.zst` ファイルを生成する
- [craft_test_frames.py](craft_test_frames.py): `zstd` CLI では出力を指定しにくいフレームを組み立てる。RLE リテラル、Huffman テーブルの再利用、4 ストリーム Huffman を扱う。`gen_test_fixtures.py` から呼ばれる

再生成する場合は、Python 3 と [`zstd` CLI v1.6.0](https://github.com/meta/zstd/releases/tag/v1.6.0) を用意して、リポジトリのルートで実行する。既存の `.zst` ファイルは上書きされる。

```bash
python3 scripts/gen_test_fixtures.py
```

## 辞書フィクスチャー

`tests/fixtures/dictionary_formatted.bin` と `tests/fixtures/dictionary_frame.zst` は
辞書あり復号のテストと fuzz 用の固定フィクスチャーであり、上記のスクリプトの
生成対象外である。

- `dictionary_formatted.bin`: [tests/helpers/common.rs](../tests/helpers/common.rs) の
  `dictionary_samples()` から `zstd` クレートの `dict::from_samples()` で生成した
  4096 バイトの整形済み辞書
- `dictionary_frame.zst`: 同じ辞書を使い、`dictionary_samples()` の先頭 16 件を
  連結したデータを libzstd のレベル 1 で圧縮したフレーム

どちらも [tests/test_dictionary.rs](../tests/test_dictionary.rs) でパースと復号を
確認している。
