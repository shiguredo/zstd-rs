//! decoder::decode のファズターゲット。
//!
//! 任意バイト列を入力してパニックしないことを確認する。
//! 加えて、有効なフレームを入力でビット反転・切り詰めして、
//! フレームヘッダ以降の深い経路も fuzz する。
//! エラーが返ること自体は正常系である。

#![no_main]

use std::cell::RefCell;

use libfuzzer_sys::fuzz_target;

/// 深い経路を fuzz するための有効なフレーム。
///
/// 複数ブロックと Treeless リテラル・FSE シーケンスを含む
/// `lorem_l19.zst` を使う。
const BASE_FRAME: &[u8] = include_bytes!("../../tests/fixtures/lorem_l19.zst");

thread_local! {
    /// fuzz の入力ごとに `Vec` を確保しないよう、ミューテーション用の
    /// フレームをスレッドローカルで再利用する。
    static MUTATED_FRAME: RefCell<Vec<u8>> = RefCell::new(BASE_FRAME.to_vec());
}

fuzz_target!(|data: &[u8]| {
    // 任意バイト列をそのまま復号する
    let _ = shiguredo_zstd::decoder::decode(data);

    // 有効なフレームをそのまま復号する
    let _ = shiguredo_zstd::decoder::decode(BASE_FRAME);

    // 有効なフレームを入力でビット反転する
    MUTATED_FRAME.with(|buffer| {
        let mut frame = buffer.borrow_mut();
        frame.clear();
        frame.extend_from_slice(BASE_FRAME);
        for (index, &byte) in data.iter().enumerate() {
            let position = index % frame.len();
            frame[position] ^= byte;
        }
        let _ = shiguredo_zstd::decoder::decode(&frame);
    });

    // 入力の先頭バイトで切り詰め位置を決め、切り詰め復号も fuzz する
    if let Some(&first) = data.first() {
        let cut = usize::from(first) % (BASE_FRAME.len() + 1);
        let _ = shiguredo_zstd::decoder::decode(&BASE_FRAME[..cut]);
    }
});
