//! RFC 8878 の仕様定数。
//!
//! フレーム・ブロック・リテラル・シーケンスの定数を、復号器・圧縮器・辞書で
//! 共有する。RFC 8878 の節番号は本実装時点のものを指し、RFC は将来
//! 改訂される可能性がある。

/// ブロックの最大サイズ (RFC 8878 Section 3.1.1.2.4)。
pub(crate) const BLOCK_MAX_SIZE: usize = 128 * 1024;

/// リテラル長コードの最大値 (RFC 8878 Section 3.1.1.3.2.1.1)。
pub(crate) const MAX_LITERALS_LENGTH_CODE: usize = 35;
/// 一致長コードの最大値 (RFC 8878 Section 3.1.1.3.2.1.1)。
pub(crate) const MAX_MATCH_LENGTH_CODE: usize = 52;
/// オフセットコードの最大値。
///
/// RFC 8878 Section 3.1.1.3.2.1.1 は参照デコーダが 31 まで対応すると
/// 明記しており、これに合わせる。
pub(crate) const MAX_OFFSET_CODE: usize = 31;

/// FSE のシンボル数 (`u8` で表せる範囲)。
pub(crate) const MAX_FSE_SYMBOLS: usize = 1 << 8;

/// シーケンス種別ごとの FSE accuracy log 上限
/// (RFC 8878 Section 3.1.1.3.2.1: LL / ML は 9、OF は 8)。
pub(crate) const MAX_LITERALS_LENGTH_ACCURACY_LOG: u8 = 9;
pub(crate) const MAX_OFFSET_ACCURACY_LOG: u8 = 8;
pub(crate) const MAX_MATCH_LENGTH_ACCURACY_LOG: u8 = 9;

/// Zstandard フレームのマジックナンバー (RFC 8878 Section 3.1.1)。
pub(crate) const FRAME_MAGIC: u32 = 0xFD2F_B528;

/// 相互運用のために推奨されるウィンドウサイズの上限
/// (RFC 8878 Section 3.1.1.1.2)。
pub(crate) const RECOMMENDED_MAX_WINDOW_SIZE: u64 = 8 * 1024 * 1024;

/// リテラル長コードのベース値 (RFC 8878 Section 3.1.1.3.2.1.1 Table 16)。
pub(crate) const LITERALS_LENGTH_BASE: [u32; 36] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, //
    16, 18, 20, 22, 24, 28, 32, 40, 48, 64, 128, 256, 512, 1024, 2048, 4096, //
    8192, 16384, 32768, 65536,
];

/// リテラル長コードの追加ビット数 (RFC 8878 Section 3.1.1.3.2.1.1 Table 16)。
pub(crate) const LITERALS_LENGTH_EXTRA_BITS: [u8; 36] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, //
    1, 1, 1, 1, 2, 2, 3, 3, 4, 6, 7, 8, 9, 10, 11, 12, //
    13, 14, 15, 16,
];

/// 一致長コードのベース値 (RFC 8878 Section 3.1.1.3.2.1.1 Table 17)。
pub(crate) const MATCH_LENGTH_BASE: [u32; 53] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, //
    19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, //
    35, 37, 39, 41, 43, 47, 51, 59, 67, 83, 99, 131, 259, 515, 1027, 2051, //
    4099, 8195, 16387, 32771, 65539,
];

/// 一致長コードの追加ビット数 (RFC 8878 Section 3.1.1.3.2.1.1 Table 17)。
pub(crate) const MATCH_LENGTH_EXTRA_BITS: [u8; 53] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, //
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, //
    1, 1, 1, 1, 2, 2, 3, 3, 4, 4, 5, 7, 8, 9, 10, 11, //
    12, 13, 14, 15, 16,
];
