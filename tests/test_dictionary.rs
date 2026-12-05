//! dictionary モジュールの単体テスト。
//!
//! 生の内容辞書と整形済み辞書のパース、および壊れた辞書の拒否を確認する。
//! 整形済み辞書は `zstd --train` と同じ形式の辞書を libzstd で生成する。

use shiguredo_zstd::dictionary::Dictionary;
use shiguredo_zstd::error::Error;

/// `zstd --train` 相当の整形済み辞書を作る。
fn trained_dictionary() -> Vec<u8> {
    let samples: Vec<Vec<u8>> = (0..64u64)
        .map(|index| {
            let mut sample = format!("user{index}: ").into_bytes();
            let mut state = index + 1;
            for _ in 0..64 {
                // xorshift64 で決定的な疑似乱数を作る
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                sample.push((state >> 33) as u8);
            }
            sample.extend_from_slice(b" status=ok path=/api/v1/items\n");
            sample
        })
        .collect();
    zstd::dict::from_samples(&samples, 4096).expect("辞書を作れるはず")
}

/// 整形済み辞書のヘッダ長 (マジックナンバー 4 バイト + Dictionary_ID 4 バイト)。
const FORMATTED_HEADER_LEN: usize = 8;

#[test]
fn parses_raw_content_dictionary() {
    // 8 バイト以上の生の内容辞書は ID 0 の辞書として読める
    let data = b"raw content dictionary";
    let dictionary = Dictionary::parse(data).expect("生の内容辞書を読めるはず");
    assert_eq!(dictionary.id(), 0);
    assert_eq!(dictionary.content(), data);
}

#[test]
fn parses_short_raw_content_dictionary() {
    // v1.6.0 と同じく 8 バイト未満も生の内容辞書として受け入れる
    let data = b"short";
    let dictionary = Dictionary::parse(data).expect("短い生の内容辞書を読めるはず");
    assert_eq!(dictionary.id(), 0);
    assert_eq!(dictionary.content(), data);
}

#[test]
fn treats_unknown_magic_as_raw_content() {
    // マジックナンバーが一致しない列は生の内容辞書として扱う
    let data = b"not a formatted dictionary";
    let dictionary = Dictionary::parse(data).expect("生の内容辞書として読めるはず");
    assert_eq!(dictionary.id(), 0);
    assert_eq!(dictionary.content(), data);
}

#[test]
fn parses_trained_dictionary() {
    // 整形済み辞書は ID と内容を読み出せる
    let data = trained_dictionary();
    let dictionary = Dictionary::parse(&data).expect("整形済み辞書を読めるはず");
    assert_ne!(dictionary.id(), 0, "整形済み辞書の ID が 0 になっている");
    assert!(
        !dictionary.content().is_empty(),
        "整形済み辞書の内容が空になっている"
    );
}

#[test]
fn rejects_formatted_dictionary_without_content() {
    // マジックナンバーと ID だけで、エントロピー表も内容もない辞書は拒否する
    let data = trained_dictionary();
    let truncated = &data[..FORMATTED_HEADER_LEN];
    assert!(
        matches!(Dictionary::parse(truncated), Err(Error::BadDictionary)),
        "ヘッダだけの整形済み辞書は拒否するはず"
    );
}

#[test]
fn rejects_zero_repeat_offsets() {
    // 整形済み辞書のリピートオフセットは 0 であってはならない
    let mut data = trained_dictionary();
    let parsed = Dictionary::parse(&data).expect("整形済み辞書を読めるはず");
    let content_len = parsed.content().len();
    let repeat_start = data.len() - content_len - 12;
    data[repeat_start..repeat_start + 12].fill(0);
    assert!(
        matches!(Dictionary::parse(&data), Err(Error::BadDictionary)),
        "リピートオフセットが 0 の辞書は拒否するはず"
    );
}

#[test]
fn rejects_repeat_offset_larger_than_content() {
    // リピートオフセットは内容のサイズ以下でなければならない
    let mut data = trained_dictionary();
    let parsed = Dictionary::parse(&data).expect("整形済み辞書を読めるはず");
    let content_len = parsed.content().len();
    let repeat_start = data.len() - content_len - 12;
    let too_large = u32::try_from(content_len + 1).expect("内容サイズは u32 に収まる");
    data[repeat_start..repeat_start + 4].copy_from_slice(&too_large.to_le_bytes());
    assert!(
        matches!(Dictionary::parse(&data), Err(Error::BadDictionary)),
        "内容サイズを超えるリピートオフセットは拒否するはず"
    );
}

#[test]
fn rejects_bad_huffman_tree_description() {
    // 整形済み辞書の先頭は Huffman 表の記述である。
    // 先頭バイトを 0 にすると FSE 圧縮のサイズが 0 になり不正になる。
    let mut data = trained_dictionary();
    data[FORMATTED_HEADER_LEN] = 0;
    assert!(
        matches!(Dictionary::parse(&data), Err(Error::BadDictionary)),
        "Huffman 表の記述が壊れた辞書は拒否するはず"
    );
}

#[test]
fn truncated_formatted_dictionary_never_panics() {
    // 8 バイト以上の任意の位置で切り詰めてもパニックしないことを確認する。
    // 内容が残っていれば Ok になることもあるため、Err の場合だけ
    // BadDictionary であることを確かめる。
    let data = trained_dictionary();
    for len in FORMATTED_HEADER_LEN..data.len() {
        let truncated = &data[..len];
        if let Err(error) = Dictionary::parse(truncated) {
            assert_eq!(
                error,
                Error::BadDictionary,
                "整形済み辞書の切り詰めエラーが BadDictionary でない (len = {len})"
            );
        }
    }
}
