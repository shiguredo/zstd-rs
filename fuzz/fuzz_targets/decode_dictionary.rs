//! 辞書あり復号のファズターゲット。
//!
//! 入力の先頭 64 バイトまでを辞書、残りをフレームとして、
//! 任意の辞書と任意のフレームの組合せでパニックしないことを確認する。
//! 加えて、辞書を参照する有効なフレームを入力で壊し、深い経路も fuzz する。

#![no_main]

use libfuzzer_sys::fuzz_target;

/// libzstd で固定の整形済み辞書を使って圧縮した、辞書を参照するフレーム。
const BASE_FRAME: &[u8] = include_bytes!("../../tests/fixtures/dictionary_frame.zst");
/// `zstd` クレートの `from_samples` で生成した整形済み辞書。
const BASE_DICTIONARY: &[u8] = include_bytes!("../../tests/fixtures/dictionary_formatted.bin");

fuzz_target!(|data: &[u8]| {
    // 任意の辞書と任意のフレームの組合せ
    let split = data.len().min(64);
    let (dictionary, frame) = data.split_at(split);
    let _ = shiguredo_zstd::decoder::decode_using_dictionary(frame, dictionary);

    // 任意バイト列を整形済み辞書としてパースする経路も fuzz する
    let _ = shiguredo_zstd::dictionary::Dictionary::parse(data);

    // 既知の辞書とフレームの組合せが復号できることを固定する
    shiguredo_zstd::decoder::decode_using_dictionary(BASE_FRAME, BASE_DICTIONARY)
        .expect("既知の辞書付きフレームは復号できるはず");

    // 有効なフレームを入力でビット反転し、固定の辞書で復号する
    let mut mutated = BASE_FRAME.to_vec();
    for (target, &byte) in mutated.iter_mut().zip(data) {
        *target ^= byte;
    }
    let _ = shiguredo_zstd::decoder::decode_using_dictionary(&mutated, BASE_DICTIONARY);

    // 入力の先頭バイトで切り詰め位置を決め、切り詰め復号も fuzz する
    if let Some(&first) = data.first() {
        let cut = usize::from(first) % (BASE_FRAME.len() + 1);
        let _ =
            shiguredo_zstd::decoder::decode_using_dictionary(&BASE_FRAME[..cut], BASE_DICTIONARY);
    }
});
