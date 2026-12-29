use rv2_gallery::kit::components::policy_gate_funnel::stages_for;

#[test]
fn every_range_splits_the_masked_count_across_its_parts() {
    for range in ["1h", "24h", "7d"] {
        let stages = stages_for(range);
        let mask = stages.iter().find(|s| s.id == "mask").expect("mask stage");
        let parts: u64 = mask.parts.iter().map(|p| p.value).sum();
        assert_eq!(Some(parts), mask.changed, "{range}");
        assert!(mask.parts.iter().all(|p| p.value > 0), "{range}");
    }
}
