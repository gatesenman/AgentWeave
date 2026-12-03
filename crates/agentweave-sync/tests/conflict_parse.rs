use agentweave_sync::conflict::LockStrategy;

#[test]
fn lock_strategy_is_case_insensitive_and_accepts_lww_alias() {
    assert_eq!(LockStrategy::from_str("MERGE"), LockStrategy::Merge);
    assert_eq!(LockStrategy::from_str("Lock"), LockStrategy::Lock);
    assert_eq!(
        LockStrategy::from_str("last-write-wins"),
        LockStrategy::LastWriteWins
    );
    assert_eq!(
        LockStrategy::from_str("Last_Write_Wins"),
        LockStrategy::LastWriteWins
    );
}
