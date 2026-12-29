use dioxus::prelude::*;

use crate::{Text, TextLink};

/// An offer whose merchant, placement, and destination have been reviewed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AffiliateOffer {
    pub label: String,
    pub url: String,
    pub merchant_approved: bool,
    pub placement_approved: bool,
    pub product_verified: bool,
}

impl AffiliateOffer {
    #[must_use]
    pub fn eligible(&self) -> bool {
        self.merchant_approved
            && self.placement_approved
            && self.product_verified
            && !self.label.trim().is_empty()
            && https_url(&self.url)
    }
}

/// An absolute `https` URL with a host and no credentials in it.
pub(crate) fn https_url(href: &str) -> bool {
    url::Url::parse(href).is_ok_and(|url| {
        url.scheme() == "https"
            && url.host_str().is_some()
            && url.username().is_empty()
            && url.password().is_none()
    })
}

/// Displays an eligible offer with its commission disclosure.
#[component]
pub fn AffiliateLink(offer: AffiliateOffer) -> Element {
    if !offer.eligible() {
        return rsx! {};
    }
    rsx! {
        div {
            Text { "Ad: We may earn a commission if you buy through this link." }
            TextLink { href: offer.url, external: true, sponsored: true, "{offer.label}" }
        }
    }
}
