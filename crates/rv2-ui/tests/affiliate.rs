use dioxus::prelude::*;
use rv2_ui::{AffiliateLink, AffiliateOffer};

fn offer() -> AffiliateOffer {
    AffiliateOffer {
        label: "Example merchant".into(),
        url: "https://example.com/offer".into(),
        merchant_approved: true,
        placement_approved: true,
        product_verified: true,
    }
}

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn approved_offer_renders_sponsored_link_and_disclosure() {
    let html = render(|| rsx! { AffiliateLink { offer: offer() } });
    assert!(html.contains("We may earn a commission"), "{html}");
    assert!(
        html.contains(r#"href="https://example.com/offer""#),
        "{html}"
    );
    assert!(
        html.contains(r#"rel="noopener noreferrer sponsored""#),
        "{html}"
    );
}

#[test]
fn unapproved_or_unsafe_offers_are_not_rendered() {
    let mut candidate = offer();
    candidate.merchant_approved = false;
    assert!(!candidate.eligible());
    candidate = offer();
    candidate.placement_approved = false;
    assert!(!candidate.eligible());
    candidate = offer();
    candidate.product_verified = false;
    assert!(!candidate.eligible());
    for url in [
        "javascript:alert(1)",
        "http://example.com",
        "https://user@example.com",
    ] {
        candidate = offer();
        candidate.url = url.into();
        assert!(!candidate.eligible(), "{url}");
    }
    let html = render(|| {
        let mut candidate = offer();
        candidate.placement_approved = false;
        rsx! { AffiliateLink { offer: candidate } }
    });
    assert!(!html.contains("href="), "{html}");
    assert!(!html.contains("commission"), "{html}");
}
