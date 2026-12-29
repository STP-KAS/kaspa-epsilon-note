//! Tight-budget admission. The default offer keeps the first scripts that fit.
//! offer_ranked spends that room on the script that covers more live rows.
use covenant_state_indexer::live::{Admission, Budget, LiveIndex};
use kaspa_consensus_core::{
    Hash,
    tx::{TransactionOutpoint, UtxoEntry},
};
use kaspa_txscript::pay_to_script_hash_script;
use std::collections::HashMap;

fn budget(bytes: usize) -> Budget {
    Budget {
        bytes,
        max_script: 8192,
        grace_steps: 8,
    }
}

fn entry(script: &[u8]) -> UtxoEntry {
    UtxoEntry::new(50_000_000, pay_to_script_hash_script(script), 1, false, None)
}

fn point(index: u32) -> TransactionOutpoint {
    TransactionOutpoint::new(Hash::from_bytes([7; 32]), index)
}

fn index_of(rows: Vec<(Vec<u8>, u32)>, bytes: usize) -> LiveIndex {
    let live = rows
        .into_iter()
        .map(|(script, index)| (point(index), entry(&script)))
        .collect::<HashMap<_, _>>();
    LiveIndex::new(Hash::from_bytes([1; 32]), live, budget(bytes))
}

#[test]
fn ranked_keeps_the_shared_script_when_unique_scripts_filled_the_budget() {
    let unique: Vec<Vec<u8>> = (0..12u8).map(|n| vec![n, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19]).collect();
    let shared = vec![9u8; 14];
    let mut rows = Vec::new();
    for (i, script) in unique.iter().enumerate() {
        rows.push((script.clone(), i as u32));
    }
    for n in 0..64u32 {
        rows.push((shared.clone(), 100 + n));
    }
    let mut first = index_of(rows.clone(), 1024);
    let mut ranked = index_of(rows, 1024);
    for script in &unique {
        assert_eq!(first.offer(script), Admission::Stored);
        assert_eq!(ranked.offer_ranked(script), Admission::Stored);
    }
    assert_eq!(first.offer(&shared), Admission::Full);
    assert_eq!(first.usage().charged_bytes, 12 * 84);
    assert_eq!(
        first.rows().filter(|row| row.redeem == Some(shared.as_slice())).count(),
        0
    );
    assert_eq!(ranked.offer_ranked(&shared), Admission::Stored);
    assert_eq!(ranked.offer_ranked(&shared), Admission::Known);
    assert_eq!(
        ranked.rows().filter(|row| row.redeem == Some(shared.as_slice())).count(),
        64
    );
    assert_eq!(
        ranked.rows().filter(|row| row.redeem.is_some() && row.redeem != Some(shared.as_slice())).count(),
        11
    );
    assert_eq!(ranked.usage().charged_bytes, 11 * 84 + 78);
}

#[test]
fn ranked_does_not_evict_an_equal_row_count() {
    let scripts: Vec<Vec<u8>> = (0..13u8)
        .map(|n| vec![n, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19])
        .collect();
    let rows = scripts.iter().enumerate().map(|(i, script)| (script.clone(), i as u32)).collect();
    let mut ranked = index_of(rows, 1024);
    for script in &scripts[..12] {
        assert_eq!(ranked.offer_ranked(script), Admission::Stored);
    }
    assert_eq!(ranked.offer_ranked(&scripts[12]), Admission::Full);
    assert_eq!(ranked.rows().filter(|row| row.redeem.is_some()).count(), 12);
    assert_eq!(ranked.usage().charged_bytes, 12 * 84);
}

#[test]
fn ranked_replaces_a_narrow_fan_with_a_wider_one() {
    let narrow = vec![1u8; 14];
    let wide = vec![2u8; 14];
    let mut rows = Vec::new();
    for n in 0..4u32 {
        rows.push((narrow.clone(), n));
    }
    for n in 0..40u32 {
        rows.push((wide.clone(), 100 + n));
    }
    let mut ranked = index_of(rows, 78);
    assert_eq!(ranked.offer_ranked(&narrow), Admission::Stored);
    assert_eq!(ranked.offer_ranked(&wide), Admission::Stored);
    assert_eq!(ranked.rows().filter(|row| row.redeem == Some(wide.as_slice())).count(), 40);
    assert_eq!(ranked.rows().filter(|row| row.redeem == Some(narrow.as_slice())).count(), 0);
    assert_eq!(ranked.usage().charged_bytes, 78);
}
