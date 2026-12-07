//! fse モジュールの単体テスト。
//!
//! 既定分布から構築した復号テーブルを RFC 8878 Appendix A の表と
//! 突き合わせて検証する (テーブル構築アルゴリズムの正しさの直接証拠)。

use shiguredo_zstd::error::Error;
use shiguredo_zstd::fse;

/// RFC 8878 Appendix A.1 の復号テーブル (state, symbol, nb_bits, baseline)。
const EXPECTED_LITERALS_LENGTH: [(u8, u8, u32); 64] = [
    (0, 4, 0),
    (0, 4, 16),
    (1, 5, 32),
    (3, 5, 0),
    (4, 5, 0),
    (6, 5, 0),
    (7, 5, 0),
    (9, 5, 0),
    (10, 5, 0),
    (12, 5, 0),
    (14, 6, 0),
    (16, 5, 0),
    (18, 5, 0),
    (19, 5, 0),
    (21, 5, 0),
    (22, 5, 0),
    (24, 5, 0),
    (25, 5, 32),
    (26, 5, 0),
    (27, 6, 0),
    (29, 6, 0),
    (31, 6, 0),
    (0, 4, 32),
    (1, 4, 0),
    (2, 5, 0),
    (4, 5, 32),
    (5, 5, 0),
    (7, 5, 32),
    (8, 5, 0),
    (10, 5, 32),
    (11, 5, 0),
    (13, 6, 0),
    (16, 5, 32),
    (17, 5, 0),
    (19, 5, 32),
    (20, 5, 0),
    (22, 5, 32),
    (23, 5, 0),
    (25, 4, 0),
    (25, 4, 16),
    (26, 5, 32),
    (28, 6, 0),
    (30, 6, 0),
    (0, 4, 48),
    (1, 4, 16),
    (2, 5, 32),
    (3, 5, 32),
    (5, 5, 32),
    (6, 5, 32),
    (8, 5, 32),
    (9, 5, 32),
    (11, 5, 32),
    (12, 5, 32),
    (15, 6, 0),
    (17, 5, 32),
    (18, 5, 32),
    (20, 5, 32),
    (21, 5, 32),
    (23, 5, 32),
    (24, 5, 32),
    (35, 6, 0),
    (34, 6, 0),
    (33, 6, 0),
    (32, 6, 0),
];

/// RFC 8878 Appendix A.2 の復号テーブル (state, symbol, nb_bits, baseline)。
const EXPECTED_MATCH_LENGTH: [(u8, u8, u32); 64] = [
    (0, 6, 0),
    (1, 4, 0),
    (2, 5, 32),
    (3, 5, 0),
    (5, 5, 0),
    (6, 5, 0),
    (8, 5, 0),
    (10, 6, 0),
    (13, 6, 0),
    (16, 6, 0),
    (19, 6, 0),
    (22, 6, 0),
    (25, 6, 0),
    (28, 6, 0),
    (31, 6, 0),
    (33, 6, 0),
    (35, 6, 0),
    (37, 6, 0),
    (39, 6, 0),
    (41, 6, 0),
    (43, 6, 0),
    (45, 6, 0),
    (1, 4, 16),
    (2, 4, 0),
    (3, 5, 32),
    (4, 5, 0),
    (6, 5, 32),
    (7, 5, 0),
    (9, 6, 0),
    (12, 6, 0),
    (15, 6, 0),
    (18, 6, 0),
    (21, 6, 0),
    (24, 6, 0),
    (27, 6, 0),
    (30, 6, 0),
    (32, 6, 0),
    (34, 6, 0),
    (36, 6, 0),
    (38, 6, 0),
    (40, 6, 0),
    (42, 6, 0),
    (44, 6, 0),
    (1, 4, 32),
    (1, 4, 48),
    (2, 4, 16),
    (4, 5, 32),
    (5, 5, 32),
    (7, 5, 32),
    (8, 5, 32),
    (11, 6, 0),
    (14, 6, 0),
    (17, 6, 0),
    (20, 6, 0),
    (23, 6, 0),
    (26, 6, 0),
    (29, 6, 0),
    (52, 6, 0),
    (51, 6, 0),
    (50, 6, 0),
    (49, 6, 0),
    (48, 6, 0),
    (47, 6, 0),
    (46, 6, 0),
];

/// RFC 8878 Appendix A.3 の復号テーブル (state, symbol, nb_bits, baseline)。
const EXPECTED_OFFSET: [(u8, u8, u32); 32] = [
    (0, 5, 0),
    (6, 4, 0),
    (9, 5, 0),
    (15, 5, 0),
    (21, 5, 0),
    (3, 5, 0),
    (7, 4, 0),
    (12, 5, 0),
    (18, 5, 0),
    (23, 5, 0),
    (5, 5, 0),
    (8, 4, 0),
    (14, 5, 0),
    (20, 5, 0),
    (2, 5, 0),
    (7, 4, 16),
    (11, 5, 0),
    (17, 5, 0),
    (22, 5, 0),
    (4, 5, 0),
    (8, 4, 16),
    (13, 5, 0),
    (19, 5, 0),
    (1, 5, 0),
    (6, 4, 16),
    (10, 5, 0),
    (16, 5, 0),
    (28, 5, 0),
    (27, 5, 0),
    (26, 5, 0),
    (25, 5, 0),
    (24, 5, 0),
];

/// 構築したテーブルが期待値と一致することを確認する
fn assert_table_matches(expected: &[(u8, u8, u32)], distribution: &[i16], accuracy_log: u8) {
    let table =
        fse::build_decode_table(distribution, accuracy_log).expect("テーブルを構築できるはず");
    assert_eq!(
        table.entries().len(),
        expected.len(),
        "テーブルサイズが一致しない"
    );
    for (state, (symbol, nb_bits, baseline)) in expected.iter().enumerate() {
        let entry = &table.entries()[state];
        assert_eq!(
            entry.symbol(),
            *symbol,
            "state {state} のシンボルが一致しない"
        );
        assert_eq!(
            entry.nb_bits(),
            *nb_bits,
            "state {state} の nb_bits が一致しない"
        );
        assert_eq!(
            entry.baseline(),
            *baseline,
            "state {state} の baseline が一致しない"
        );
    }
}

#[test]
fn builds_predefined_literals_length_table() {
    // RFC 8878 Appendix A.1 (accuracy log 6)
    assert_table_matches(
        &EXPECTED_LITERALS_LENGTH,
        &fse::LITERALS_LENGTH_DEFAULT_DISTRIBUTION,
        6,
    );
}

#[test]
fn builds_predefined_match_length_table() {
    // RFC 8878 Appendix A.2 (accuracy log 6)
    assert_table_matches(
        &EXPECTED_MATCH_LENGTH,
        &fse::MATCH_LENGTH_DEFAULT_DISTRIBUTION,
        6,
    );
}

#[test]
fn builds_predefined_offset_table() {
    // RFC 8878 Appendix A.3 (accuracy log 5)
    assert_table_matches(&EXPECTED_OFFSET, &fse::OFFSET_CODES_DEFAULT_DISTRIBUTION, 5);
}

#[test]
fn builds_rle_table() {
    // RLE テーブルは単一シンボルを返し続ける
    let table = fse::FseTable::new_rle(7);
    assert_eq!(table.entries().len(), 1);
    assert_eq!(table.symbol(0), 7);
}

#[test]
fn rejects_inconsistent_distribution() {
    // 合計が 1 << accuracy_log に一致しない分布は不正
    let result = fse::build_decode_table(&[4, 4], 5);
    assert!(result.is_err(), "合計不足の分布でエラーになるはず");
    // 非ゼロシンボルが 1 つだけの分布は不正 (RFC 8878 Section 4.1.1)
    let result = fse::build_decode_table(&[32], 5);
    assert!(result.is_err(), "単一シンボルの分布でエラーになるはず");
}

#[test]
fn rejects_accuracy_log_out_of_range() {
    // accuracy log は 5..=9 の範囲である (RFC 8878 Section 4.1.1)
    assert!(
        fse::build_decode_table(&[16, 16], 4).is_err(),
        "小さすぎる accuracy log でエラーになるはず"
    );
    assert!(
        fse::build_decode_table(&[512, 512], 10).is_err(),
        "大きすぎる accuracy log でエラーになるはず"
    );
    // 正規化でも同じ範囲を検査する
    assert!(
        fse::normalize_counts(&[1, 1], 1, 4).is_err(),
        "小さすぎる accuracy log でエラーになるはず"
    );
    assert!(
        fse::normalize_counts(&[1, 1], 1, 10).is_err(),
        "大きすぎる accuracy log でエラーになるはず"
    );
}

#[test]
fn rejects_distributions_with_more_than_256_symbols() {
    // FSE のシンボルは u8 なので、257 個以上の分布は受け付けない。
    let mut probabilities = vec![1i16; 257];
    probabilities[255] = 0;
    let result = fse::build_decode_table(&probabilities, 8);
    assert!(
        matches!(result, Err(Error::BadFseTable)),
        "257 シンボルの分布はエラーになるはず"
    );
}

#[test]
fn accepts_256_symbol_distribution() {
    // 256 シンボルは u8 の全範囲であり、上限ちょうどとして受理する。
    let result = fse::build_decode_table(&[2i16; 256], 9);
    assert!(result.is_ok(), "256 シンボルの分布は受理されるはず");
}

#[test]
fn rejects_huge_max_symbol_in_normalize_counts() {
    // u8 の範囲を超える max_symbol は、加算の成否によらず panic せずエラーにする。
    for max_symbol in [usize::MAX, usize::MAX - 1, (isize::MAX as usize) / 2 + 1] {
        let result = fse::normalize_counts(&[1, 1], max_symbol, 8);
        assert!(
            matches!(result, Err(Error::BadFseTable)),
            "max_symbol = {max_symbol} はエラーになるはず"
        );
    }
}

#[test]
fn rejects_max_symbol_at_or_above_256_in_parse_normalized_counts() {
    // 有効な 2 シンボルの記述を使い、max_symbol の上限だけを検証する。
    let description =
        fse::write_normalized_counts(&[31, 1], 5).expect("有効な分布は書き出せるはず");
    let (accepted, consumed) = fse::parse_normalized_counts(&description, 255, 9)
        .expect("max_symbol = 255 は受理するはず");
    assert_eq!(accepted.probabilities, vec![31i16, 1]);
    assert_eq!(accepted.accuracy_log, 5);
    assert_eq!(consumed, description.len());
    for max_symbol in [256, 257] {
        assert!(
            matches!(
                fse::parse_normalized_counts(&description, max_symbol, 9),
                Err(Error::BadFseTable)
            ),
            "max_symbol = {max_symbol} は拒否するはず"
        );
    }
}

#[test]
fn rejects_too_many_symbols_in_write_normalized_counts() {
    // 合計をテーブルサイズに合わせ、長さガードだけが拒否理由になるようにする。
    let mut probabilities = [2i16; 257];
    probabilities[256] = 0;
    let result = fse::write_normalized_counts(&probabilities, 9);
    assert!(
        matches!(result, Err(Error::BadFseTable)),
        "257 シンボルの分布は書き出せないはず"
    );
}

#[test]
fn round_trips_normalized_counts_with_256_symbols() {
    // 256 シンボルちょうどの write -> parse 往復を固定する。
    let probabilities = [2i16; 256];
    let description =
        fse::write_normalized_counts(&probabilities, 9).expect("256 シンボルは書き出せるはず");
    let (parsed, consumed) =
        fse::parse_normalized_counts(&description, 255, 9).expect("256 シンボルは読めるはず");
    assert_eq!(parsed.probabilities, probabilities);
    assert_eq!(consumed, description.len());
}

#[test]
fn returns_none_for_out_of_range_encode_symbols() {
    let table = fse::build_decode_table(&[16, 16, 16, 16], 6).expect("テーブルを構築できるはず");
    let encode_table = fse::FseEncodeTable::from_decode_table(&table, 3);
    let valid_state = encode_table
        .first_state(0)
        .expect("有効なシンボルの state があるはず");
    assert!(encode_table.encode_transition(0, valid_state).is_some());
    assert_eq!(encode_table.first_state(4), None);
    assert_eq!(encode_table.encode_transition(4, valid_state), None);
}

#[test]
fn from_decode_table_preserves_valid_symbols_with_huge_max_symbol() {
    // usize::MAX でも巨大な Vec を確保せず、表にないシンボルは None になる。
    let table = fse::build_decode_table(&[16, 16, 16, 16], 6).expect("テーブルを構築できるはず");
    let encode_table = fse::FseEncodeTable::from_decode_table(&table, usize::MAX);
    let valid_state = encode_table
        .first_state(0)
        .expect("有効なシンボルの state は残るはず");
    assert!(encode_table.encode_transition(0, valid_state).is_some());
    assert_eq!(encode_table.first_state(255), None);
    assert_eq!(encode_table.encode_transition(255, 0), None);
}

#[test]
fn accepts_256_symbol_encode_table() {
    // 256 シンボルちょうどの表でも、最後のシンボル 255 が落ちない。
    let table = fse::build_decode_table(&[2i16; 256], 9).expect("テーブルを構築できるはず");
    let encode_table = fse::FseEncodeTable::from_decode_table(&table, 255);
    let valid_state = encode_table
        .first_state(255)
        .expect("シンボル 255 の state があるはず");
    assert!(
        encode_table.encode_transition(255, valid_state).is_some(),
        "シンボル 255 の遷移を逆算できるはず"
    );
}

#[test]
fn encode_transition_rejects_next_state_above_u32() {
    // u32 に収まらない next_state を u32 に切り詰めて誤って受理しない。
    let table = fse::build_decode_table(&[16, 16, 16, 16], 6).expect("テーブルを構築できるはず");
    let encode_table = fse::FseEncodeTable::from_decode_table(&table, 3);
    if let Ok(huge) = usize::try_from(u64::from(u32::MAX) + 1) {
        assert_eq!(encode_table.encode_transition(0, huge), None);
    }
}

#[test]
fn encode_two_state_symbols_rejects_out_of_range_symbols() {
    // 公開 API は範囲外シンボルで panic せず BadFseTable を返す。
    let table = fse::build_decode_table(&[16, 16, 16, 16], 6).expect("テーブルを構築できるはず");
    let encode_table = fse::FseEncodeTable::from_decode_table(&table, 3);
    assert_eq!(
        fse::encode_two_state_symbols(&encode_table, &[4, 4]),
        Err(Error::BadFseTable)
    );
}
