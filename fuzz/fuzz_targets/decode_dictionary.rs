//! 辞書あり復号のファズターゲット。
//!
//! 入力の先頭 64 バイトまでを辞書、残りをフレームとして、
//! 任意の辞書と任意のフレームの組合せでパニックしないことを確認する。
//! 加えて、有効なフレームを入力で壊し、辞書あり復号の深い経路も fuzz する。

#![no_main]

use std::cell::RefCell;

use libfuzzer_sys::fuzz_target;

/// 深い経路を fuzz するための有効なフレーム。
const BASE_FRAME: &[u8] = include_bytes!("../../tests/fixtures/lorem_l3.zst");
/// 辞書として使う固定の生の内容。
const BASE_DICTIONARY: &[u8] = b"the quick brown fox jumps over the lazy dog";
/// 整形済み辞書のパース経路を fuzz するための固定フィクスチャ。
///
/// `zstd` クレートの `from_samples` (zstd 1.6.0) で生成した。
const BASE_FORMATTED_DICTIONARY: &[u8] =
    include_bytes!("../../tests/fixtures/dictionary_formatted.bin");

thread_local! {
    /// fuzz の入力ごとに `Vec` を確保しないよう、ミューテーション用の
    /// フレームをスレッドローカルで再利用する。
    static MUTATED_FRAME: RefCell<Vec<u8>> = RefCell::new(BASE_FRAME.to_vec());
}

fuzz_target!(|data: &[u8]| {
    // 任意の辞書と任意のフレームの組合せ
    let split = data.len().min(64);
    let (dictionary, frame) = data.split_at(split);
    let _ = shiguredo_zstd::decoder::decode_using_dictionary(frame, dictionary);

    // 有効なフレームを固定の辞書でそのまま復号する
    let _ = shiguredo_zstd::decoder::decode_using_dictionary(BASE_FRAME, BASE_DICTIONARY);

    // 整形済み辞書のパース経路も通す
    let _ = shiguredo_zstd::decoder::decode_using_dictionary(BASE_FRAME, BASE_FORMATTED_DICTIONARY);

    // 有効なフレームを入力でビット反転し、固定の辞書で復号する
    MUTATED_FRAME.with(|buffer| {
        let mut mutated = buffer.borrow_mut();
        mutated.clear();
        mutated.extend_from_slice(BASE_FRAME);
        for (index, &byte) in data.iter().enumerate() {
            let position = index % mutated.len();
            mutated[position] ^= byte;
        }
        let _ = shiguredo_zstd::decoder::decode_using_dictionary(&mutated, BASE_DICTIONARY);
        let _ =
            shiguredo_zstd::decoder::decode_using_dictionary(&mutated, BASE_FORMATTED_DICTIONARY);
    });

    // 入力の先頭バイトで切り詰め位置を決め、切り詰め復号も fuzz する
    if let Some(&first) = data.first() {
        let cut = usize::from(first) % (BASE_FRAME.len() + 1);
        let _ =
            shiguredo_zstd::decoder::decode_using_dictionary(&BASE_FRAME[..cut], BASE_DICTIONARY);
    }
});
