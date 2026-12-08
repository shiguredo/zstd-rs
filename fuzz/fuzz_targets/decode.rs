//! decoder::decode のファズターゲット。
//!
//! 任意バイト列を入力してパニックしないことを確認する。
//! 加えて、有効なフレームを入力でビット反転・切り詰めして、
//! フレームヘッダ以降の深い経路も fuzz する。
//! エラーが返ること自体は正常系である。

#![no_main]

use libfuzzer_sys::fuzz_target;

/// 1 ブロックの Compressed ブロックを含む有効なフレーム。
const BASE_FRAME: &[u8] = include_bytes!("../../tests/fixtures/lorem_l19.zst");
/// 2 ブロックで、2 ブロック目が Treeless リテラルの有効なフレーム。
const TREELESS_FRAME: &[u8] = include_bytes!("../../tests/fixtures/craft_treeless.zst");

fuzz_target!(|data: &[u8]| {
    // 任意バイト列をそのまま復号する
    let _ = shiguredo_zstd::decoder::decode(data);

    // 既知の有効なフレームが復号できることを固定する
    shiguredo_zstd::decoder::decode(BASE_FRAME).expect("既知の有効なフレームは復号できるはず");
    shiguredo_zstd::decoder::decode(TREELESS_FRAME)
        .expect("Treeless を含む既知の有効なフレームは復号できるはず");

    // 有効なフレームを入力でビット反転する
    let mut frame = BASE_FRAME.to_vec();
    for (target, &byte) in frame.iter_mut().zip(data) {
        *target ^= byte;
    }
    let _ = shiguredo_zstd::decoder::decode(&frame);

    let mut treeless = TREELESS_FRAME.to_vec();
    for (target, &byte) in treeless.iter_mut().zip(data) {
        *target ^= byte;
    }
    let _ = shiguredo_zstd::decoder::decode(&treeless);

    // 入力の先頭バイトで切り詰め位置を決め、切り詰め復号も fuzz する
    if let Some(&first) = data.first() {
        let cut = usize::from(first) % (BASE_FRAME.len() + 1);
        let _ = shiguredo_zstd::decoder::decode(&BASE_FRAME[..cut]);
        let cut = usize::from(first) % (TREELESS_FRAME.len() + 1);
        let _ = shiguredo_zstd::decoder::decode(&TREELESS_FRAME[..cut]);
    }
});
