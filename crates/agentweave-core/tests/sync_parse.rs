use agentweave_core::sync::{LockStrategy, SyncMode};

#[test]
fn sync_mode_parses_aliases_case_insensitively() {
    assert_eq!(SyncMode::from_str("ON-SAVE"), SyncMode::OnSave);
    assert_eq!(SyncMode::from_str("Manual"), SyncMode::Manual);
    assert_eq!(SyncMode::from_str("realtime"), SyncMode::Realtime);
}

#[test]
fn lock_strategy_parses_lww_and_is_case_insensitive() {
    assert_eq!(LockStrategy::from_str("MERGE"), LockStrategy::Merge);
    assert_eq!(LockStrategy::from_str("lock"), LockStrategy::Lock);
    assert_eq!(
        LockStrategy::from_str("Last-Write-Wins"),
        LockStrategy::LastWriteWins
    );
}
