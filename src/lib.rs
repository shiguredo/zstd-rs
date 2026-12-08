//! # shiguredo_zstd
//!
//! 依存なしの Zstandard (RFC 8878) ライブラリ。
//!
//! 性能より軽量さと堅牢性を優先した実装である。
//! エラー型は `core::error::Error` を実装する。
//! RFC 8878 の節番号は本実装時点のものを指す。RFC は将来改訂される
//! 可能性があるため、仕様に追随するときは節番号を確認すること。
//! 現時点の対応範囲は以下のとおり。
//!
//! - 復号: Zstandard フレーム / skippable フレーム / 辞書
//! - 圧縮: 生 / Huffman リテラルと RLE ブロック、既定分布と独自分布の
//!   FSE シーケンス、リピートオフセット、辞書の内容を過去として参照する圧縮
//!
//! ## 使い方
//!
//! ```rust
//! use shiguredo_zstd::decoder;
//!
//! // zstd CLI v1.6.0 で再現できる "hello" の圧縮データ
//! let compressed: &[u8] = &[
//!     0x28, 0xB5, 0x2F, 0xFD, 0x24, 0x05, 0x29, 0x00, 0x00, 0x68, 0x65, 0x6C,
//!     0x6C, 0x6F, 0xA3, 0x6D, 0x9F, 0x88,
//! ];
//! let decoded = decoder::decode(compressed).expect("復号できる");
//! assert_eq!(decoded, b"hello");
//! ```
//!
//! ## 低レベル API
//!
//! `bit_reader` / `fse` / `huffman` / `xxhash` は、本ライブラリの内部で使う
//! 低レベル API として公開している。高レベル API と同様に、クレートの
//! バージョン方針に従う。

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod spec;

pub mod bit_reader;
pub mod decoder;
pub mod dictionary;
pub mod encoder;
pub mod error;
pub mod fse;
pub mod huffman;
pub mod xxhash;
