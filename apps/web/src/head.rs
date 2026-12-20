//! The `<head>` every public page sets: title, description, canonical URL,
//! social cards and JSON-LD. A `noindex` page sets only its title, description,
//! icon and the robots tag.

use dioxus::prelude::*;

use crate::router::Route;
use crate::{PUBLIC_PRODUCT_NAME, PUBLIC_SITE_URL, PUBLIC_SOCIAL_IMAGE_URL};

const FAVICON: Asset = asset!("/assets/favicon.svg");
/// The site's language as BCP 47 (JSON-LD) and as Open Graph spells it.
/// `index.html` sets the same `lang`.
const LANGUAGE: &str = "en-GB";
const OG_LOCALE: &str = "en_GB";

/// `document::Title` is implemented with an eval in dioxus-web, so every page's
/// title goes through this one call site (tooling/xtask/kit-eval-ratchet.txt).
#[component]
pub(crate) fn DiscoveryHead(
    title: String,
    description: String,
    #[props(default)] noindex: bool,
) -> Element {
    let path = use_route::<Route>().to_string();
    let origin = PUBLIC_SITE_URL.trim_end_matches('/');
    let canonical = format!("{origin}{path}");
    let website_id = format!("{origin}/#website");
    let social_image_alt = format!("{PUBLIC_PRODUCT_NAME} product preview");
    let schema = serde_json::json!({
        "@context": "https://schema.org",
        "@graph": [
            {
                "@type": "WebSite",
                "@id": &website_id,
                "name": PUBLIC_PRODUCT_NAME,
                "url": format!("{origin}/"),
                "inLanguage": LANGUAGE
            },
            {
                "@type": "WebPage",
                "@id": format!("{canonical}#webpage"),
                "name": title,
                "url": canonical,
                "description": description,
                "isPartOf": { "@id": website_id },
                "inLanguage": LANGUAGE
            }
        ]
    })
    .to_string();

    rsx! {
        document::Title { "{title}" }
        document::Link { rel: "icon", r#type: "image/svg+xml", href: FAVICON }
        if noindex {
            document::Meta { name: "robots", content: "noindex" }
            document::Meta { name: "description", content: description }
        } else {
            document::Meta { name: "description", content: description.clone() }
            document::Meta { name: "application-name", content: PUBLIC_PRODUCT_NAME }
            document::Meta { property: "og:title", content: title.clone() }
            document::Meta { property: "og:description", content: description.clone() }
            document::Meta { property: "og:type", content: "website" }
            document::Meta { property: "og:site_name", content: PUBLIC_PRODUCT_NAME }
            document::Meta { property: "og:locale", content: OG_LOCALE }
            document::Meta { property: "og:url", content: canonical.clone() }
            document::Meta { property: "og:image", content: PUBLIC_SOCIAL_IMAGE_URL }
            document::Meta { property: "og:image:alt", content: social_image_alt.clone() }
            document::Meta { name: "twitter:card", content: "summary_large_image" }
            document::Meta { name: "twitter:title", content: title.clone() }
            document::Meta { name: "twitter:description", content: description }
            document::Meta { name: "twitter:image", content: PUBLIC_SOCIAL_IMAGE_URL }
            document::Meta { name: "twitter:image:alt", content: social_image_alt }
            document::Link { rel: "canonical", href: canonical }
            document::Script { r#type: "application/ld+json", "{schema}" }
        }
    }
}
