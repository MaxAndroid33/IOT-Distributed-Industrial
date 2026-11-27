#[test]
#[ignore = "requires the offline grant domain implementation"]
fn expired_offline_grant_rejected() {
    todo!("create an expired signed grant and assert local verification rejects it before side effects")
}

#[test]
#[ignore = "requires the offline grant domain implementation"]
fn tampered_offline_grant_rejected() {
    todo!("tamper the payload or signature and assert every resource action is denied")
}

#[test]
#[ignore = "requires the resource authorization implementation"]
fn wrong_tenant_resource_denied() {
    todo!("verify grant tenant and resource tenant mismatch is denied without data leakage")
}

#[test]
#[ignore = "requires SQLx command reservation implementation"]
fn same_actuator_race_has_one_winner() {
    todo!("race two reservations in PostgreSQL and assert one winner plus one deterministic busy result")
}

#[test]
#[ignore = "requires the feedback correlation state machine"]
fn mismatched_feedback_remains_indeterminate() {
    todo!("deliver feedback for the wrong actuator/state and assert the command is not succeeded")
}

#[test]
#[ignore = "requires the command timeout state machine"]
fn missing_feedback_remains_indeterminate() {
    todo!("expire a command without physical feedback and assert indeterminate plus reconciliation_required")
}

#[test]
#[ignore = "requires the feedback listener implementation"]
fn listener_lag_does_not_confirm_old_feedback() {
    todo!("deliver old feedback after newer physical state and assert state/command reconciliation is safe")
}

#[test]
#[ignore = "requires inbox/outbox persistence and restart reconciliation"]
fn restart_reconciliation_replays_pending_records_once() {
    todo!(
        "restart the process with pending inbox/outbox records and assert deduplicated convergence"
    )
}
