# zstd-rs

[![crates.io](https://img.shields.io/crates/v/shiguredo_zstd.svg)](https://crates.io/crates/shiguredo_zstd)
[![docs.rs](https://docs.rs/shiguredo_zstd/badge.svg)](https://docs.rs/shiguredo_zstd)
[![License](https://img.shields.io/badge/License-Apache%202.0-blue.svg)](https://opensource.org/licenses/Apache-2.0)
[![Discord](https://img.shields.io/badge/Discord-%235865F2.svg?logo=discord&logoColor=white)](https://discord.gg/shiguredo)

## About Shiguredo's open source software

We will not respond to PRs or issues that have not been discussed on Discord. Also, Discord is only available in Japanese.

Please read <https://github.com/shiguredo/oss> before use.

## 時雨堂のオープンソースソフトウェアについて

利用前に <https://github.com/shiguredo/oss> をお読みください。

## zstd-rs について

zstd-rs は WebAssembly での利用を前提とした [Zstandard (Zstd)](https://facebook.github.io/zstd/) ([RFC 8878](https://www.rfc-editor.org/rfc/rfc8878)) ライブラリです。

## WebAssembly での利用について

zstd-rs は Rust ライブラリとしてのみ提供します。zstd-rs の WebAssembly 版を npm パッケージとして提供する予定はありません。

## 特徴

- WebAssembly 向けに最適化した圧縮
  - 圧縮速度、圧縮率、メモリ使用量のバランスを優先する
  - 圧縮レベルの設定はない
- WebAssembly でのコードサイズが小さい
  - 圧縮・復号・辞書を含むモジュールで約 107 KiB（109,620 バイト）
- 圧縮が効かないときもサイズの増加を抑える
  - 小さくならない部分は、圧縮せずに格納する
- 展開後のサイズを制限できる
  - 指定した上限を超える場合はエラーを返す
- 辞書を使った圧縮と復号
  - 形式が似た短いログを 1 件ずつ圧縮するときなどに、共通の辞書を使える
- 依存ライブラリ 0
- [`no_std`](https://docs.rust-embedded.org/book/intro/no-std.html) 対応
- `unsafe` 不使用

## 動作環境

- Rust 1.95 以降

## 使い方

### 圧縮と復号

```rust
use shiguredo_zstd::{decoder, encoder};

let input = b"hello hello hello";
let compressed = encoder::encode(input).expect("圧縮できる");
let decoded = decoder::decode(&compressed).expect("復号できる");
assert_eq!(decoded, input);
```

### フレームの付加情報を選ぶ

`EncoderOptions` を使うと、フレームに含める `Frame_Content_Size` と
`Content_Checksum` を選べます。

```rust
use shiguredo_zstd::{decoder, encoder};

let options = encoder::EncoderOptions {
    write_content_size: false,
    write_checksum: false,
};
let compressed = encoder::encode_with_options(b"hello", options).expect("圧縮できる");
let decoded = decoder::decode(&compressed).expect("復号できる");
assert_eq!(decoded, b"hello");
```

### 辞書を使う

```rust
use shiguredo_zstd::{decoder, encoder};

let dictionary = b"temperature: 23 C; humidity: 68%; status: normal\n";
let input = b"temperature: 24 C; humidity: 68%; status: normal\n";
let compressed = encoder::encode_using_dictionary(input, dictionary).expect("圧縮できる");

// 復号には圧縮時と同じ辞書を渡す
let decoded = decoder::decode_using_dictionary(&compressed, dictionary).expect("復号できる");
assert_eq!(decoded, input);
```

### 展開時に上限を設ける

```rust
use shiguredo_zstd::{decoder, encoder};

let input = b"hello hello hello";
let compressed = encoder::encode(input).expect("圧縮できる");
let mut decompressor = decoder::Decoder::new();
let mut output = Vec::new();

// 復号時にさかのぼって参照できる範囲を 8 MiB に制限する
decompressor.set_max_window_size(decoder::RECOMMENDED_MAX_WINDOW_SIZE);

// 展開後のサイズが 1 MiB を超える入力はエラーになる
decompressor
    .decompress(&compressed, &mut output, 1024 * 1024)
    .expect("上限内で復号できる");
assert_eq!(output, input);
```

### 既存の出力に圧縮データを追記する

```rust
use shiguredo_zstd::{decoder, encoder};

let mut output = b"header".to_vec();
let start = output.len();
let input = b"hello hello hello";

// 既存のバイト列は残したまま、その後ろへ追記する
encoder::append_frame(input, &mut output).expect("追記できる");

// 追記した部分だけを復号する
let decoded = decoder::decode(&output[start..]).expect("復号できる");
assert_eq!(&output[..start], b"header");
assert_eq!(decoded, input);
```

### 低レベル API

`bit_reader` / `fse` / `huffman` / `xxhash` は、本ライブラリの内部で使う
低レベル API として公開しています。高レベル API と同様に、クレートの
バージョン方針に従います。

## 性能

GitHub Actions のベンチマークでは、`ubuntu-26.04` イメージ (x86_64、4 vCPU) 上の Chromium 159.0.8154.6 で、[Silesia コーパス](https://sun.aei.polsl.pl/~sdeor/index.php?page=silesia) の 6 ファイルを使って計測しました。

比較対象の [bokuweb/zstd-wasm](https://github.com/bokuweb/zstd-wasm) は、Zstandard の公式 C 実装を Emscripten で WebAssembly 化した npm パッケージです。計測にはバージョン 0.0.28 を使い、圧縮レベルは 1 に設定しました。復号速度は、両実装で同じ圧縮フレームを復号して計測しました。

> [!NOTE]
> 性能値は GitHub ホストのランナーで計測したもので、ランナーの CPU やイメージの更新によって変動します。参考程度に考えてください。

| 項目                     | `shiguredo/zstd-rs` | `bokuweb/zstd-wasm` |
| ------------------------ | ------------------: | ------------------: |
| 圧縮速度 (MiB/s)         |               328.6 |               357.2 |
| 圧縮率 (出力 / 入力)     |               0.336 |               0.365 |
| 復号速度 (MiB/s)         |               749.8 |               813.9 |
| 集約復号後のメモリ (MiB) |              63.375 |             107.563 |

計測方法とビルド条件は [ベンチマークガイド](https://github.com/shiguredo/zstd-rs/blob/develop/wasm-bench/README.md)、線形メモリを含む結果の詳細は [計測記録](https://github.com/shiguredo/zstd-rs/blob/develop/wasm-bench/MEASUREMENTS.md) を参照してください。

## パフォーマンスコントリビューター

zstd-rs は性能を優先していないライブラリですが、性能改善提案は受け付けています。

時雨堂コミュニティの Discord https://discord.gg/shiguredo で改善提案を共有いただいた方々です。

- [@cp-20](https://github.com/cp-20)
- [@serinuntius](https://github.com/serinuntius)
- [@conao3](https://github.com/conao3)

## Zstandard ライセンス

https://github.com/meta/zstd/blob/dev/LICENSE

```text
BSD License

For Zstandard software

Copyright (c) Meta Platforms, Inc. and affiliates. All rights reserved.

Redistribution and use in source and binary forms, with or without modification,
are permitted provided that the following conditions are met:

 * Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

 * Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

 * Neither the name Facebook, nor Meta, nor the names of its contributors may
   be used to endorse or promote products derived from this software without
   specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR
ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON
ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

## xxHash ライセンス

https://github.com/Cyan4973/xxHash/blob/dev/LICENSE

```text
xxHash Library
Copyright (c) 2012-2021 Yann Collet
All rights reserved.

BSD 2-Clause License (https://www.opensource.org/licenses/bsd-license.php)

Redistribution and use in source and binary forms, with or without modification,
are permitted provided that the following conditions are met:

* Redistributions of source code must retain the above copyright notice, this
  list of conditions and the following disclaimer.

* Redistributions in binary form must reproduce the above copyright notice, this
  list of conditions and the following disclaimer in the documentation and/or
  other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR
ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON
ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

## ライセンス

Apache License 2.0

```text
Copyright 2026 Shiguredo Inc.

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
```
