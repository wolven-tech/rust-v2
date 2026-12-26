//! `/ready` checks Core at most once per `ReadyCache::TTL`, however many hits
//! arrive, and the first hit after expiry is the one that checks.

use std::{sync::Arc, time::Duration};

use api::infrastructure::state::ReadyCache;

#[test]
fn the_first_hit_checks_and_the_rest_inside_the_ttl_do_not() {
    let cache = ReadyCache::default();
    assert!(cache.claim_at(Duration::ZERO), "a cold cache must check");
    cache.store(true);
    for ms in [1, 100, 4_999] {
        assert!(
            !cache.claim_at(Duration::from_millis(ms)),
            "checked again at {ms} ms"
        );
    }
    assert!(cache.reachable());
    assert!(
        cache.claim_at(ReadyCache::TTL),
        "an expired cache must check"
    );
}

#[test]
fn a_failed_check_is_cached_like_a_success() {
    let cache = ReadyCache::default();
    assert!(cache.claim_at(Duration::ZERO));
    cache.store(false);
    assert!(!cache.claim_at(Duration::from_secs(1)));
    assert!(!cache.reachable());
}

#[test]
fn a_concurrent_burst_past_expiry_makes_exactly_one_check() {
    let cache = Arc::new(ReadyCache::default());
    assert!(cache.claim_at(Duration::ZERO));
    let at = ReadyCache::TTL + Duration::from_millis(1);
    let claims: usize = (0..64)
        .map(|_| {
            let cache = Arc::clone(&cache);
            std::thread::spawn(move || cache.claim_at(at))
        })
        .collect::<Vec<_>>()
        .into_iter()
        .map(|h| usize::from(h.join().unwrap()))
        .sum();
    assert_eq!(claims, 1);
}
