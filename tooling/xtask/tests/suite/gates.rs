use xtask::gates::{NATIVE, SERVER_ONLY, WASM_SAFE, unclassified};

#[test]
fn a_member_on_no_boundary_list_is_reported() {
    assert_eq!(
        unclassified(["rv2-events", "api", "rv2-jobs", "rv2-new"]),
        ["rv2-new"].into()
    );
}

#[test]
fn no_member_sits_on_two_boundary_lists() {
    let all = [WASM_SAFE, SERVER_ONLY, NATIVE].concat();
    let unique: std::collections::BTreeSet<_> = all.iter().collect();
    assert_eq!(unique.len(), all.len());
}
