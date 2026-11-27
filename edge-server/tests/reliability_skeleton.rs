#[ignore = "requires disposable PostgreSQL and JetStream reliability fixtures"]
#[actix_web::test]
async fn edge_outage_keeps_local_operation() {
    todo!("inject Edge/Central partition and assert local readiness and control continue")
}

#[ignore = "requires pending outbox/inbox records and process restart"]
#[actix_web::test]
async fn reconnect_replay_preserves_order_and_ack_semantics() {
    todo!("restart the Edge, replay pending records, and assert one final projected state")
}

#[ignore = "requires a deduplicated inbox/outbox fixture"]
#[actix_web::test]
async fn duplicate_delivery_has_one_external_effect() {
    todo!("deliver the same event ID repeatedly and assert one physical/persisted effect")
}

#[ignore = "requires two disposable Edge routes and ownership fixtures"]
#[actix_web::test]
async fn split_horizon_routes_preserve_resource_ownership() {
    todo!("verify local and external routes keep tenant, edge, and device ownership")
}

#[ignore = "requires primary and alternate Toxiproxy routes"]
#[actix_web::test]
async fn alternate_route_unreachable_is_explicit() {
    todo!("partition both routes and assert no stale success or false high availability")
}
