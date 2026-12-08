//! テスト間で共有するサンプル生成ヘルパー。
//!
//! 整形済み辞書の学習用サンプルを、相互運用テストと辞書の単体テストで
//! 同じ内容にするために使う。

/// 決定的な乱数で、圧縮が効きにくいデータを作る。
pub fn incompressible(len: usize, seed: u64) -> Vec<u8> {
    let mut state = seed | 1;
    (0..len)
        .map(|_| {
            // xorshift64
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 33) as u8
        })
        .collect()
}

/// 整形済み辞書の学習に使うサンプルを作る。
pub fn dictionary_samples() -> Vec<Vec<u8>> {
    (0..64u64)
        .map(|index| {
            let mut sample = format!("user{index}: ").into_bytes();
            sample.extend_from_slice(&incompressible(64, index + 1));
            sample.extend_from_slice(b" status=ok path=/api/v1/items\n");
            sample
        })
        .collect()
}

/// サンプルから `zstd --train` 相当の整形済み辞書を作る。
pub fn trained_dictionary(samples: &[Vec<u8>]) -> Vec<u8> {
    zstd::dict::from_samples(samples, 4096).expect("辞書を作れるはず")
}
