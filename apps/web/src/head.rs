//! The `<head>` every public page sets: title, description, canonical URL,
//! social cards and JSON-LD.

use dioxus::prelude::*;

use crate::{PUBLIC_PRODUCT_NAME, PUBLIC_SITE_URL, PUBLIC_SOCIAL_IMAGE_URL};

const FAVICON: Asset = asset!("/assets/favicon.svg");

#[component]
pub(crate) fn DiscoveryHead(title: String, description: String, path: String) -> Element {
    let origin = PUBLIC_SITE_URL.trim_end_matches('/');
    let canonical = if path == "/" {
        format!("{origin}/")
    } else {
        format!("{origin}{path}")
    };
    let website_id = format!("{origin}/#website");
    let social_image_alt = format!("{PUBLIC_PRODUCT_NAME} product preview");
    let schema = serde_json::json!({
        "@context": "https://schema.org",
        "@graph": [
            {
                "@type": "WebSite",
                "@id": website_id,
                "name": PUBLIC_PRODUCT_NAME,
                "url": format!("{origin}/"),
                "inLanguage": "en-GB"
            },
            {
                "@type": "WebPage",
                "@id": format!("{canonical}#webpage"),
                "name": title,
                "url": canonical,
                "description": description,
                "isPartOf": { "@id": format!("{origin}/#website") },
                "inLanguage": "en-GB"
            }
        ]
    })
    .to_string();

    rsx! {
        document::Title { "{title}" }
        document::Meta { name: "description", content: description.clone() }
        document::Meta { name: "application-name", content: PUBLIC_PRODUCT_NAME }
        document::Meta { property: "og:title", content: title.clone() }
        document::Meta { property: "og:description", content: description.clone() }
        document::Meta { property: "og:type", content: "website" }
        document::Meta { property: "og:site_name", content: PUBLIC_PRODUCT_NAME }
        document::Meta { property: "og:locale", content: "en_GB" }
        document::Meta { property: "og:url", content: canonical.clone() }
        document::Meta { property: "og:image", content: PUBLIC_SOCIAL_IMAGE_URL }
        document::Meta { property: "og:image:alt", content: social_image_alt.clone() }
        document::Meta { name: "twitter:card", content: "summary_large_image" }
        document::Meta { name: "twitter:title", content: title }
        document::Meta { name: "twitter:description", content: description }
        document::Meta { name: "twitter:image", content: PUBLIC_SOCIAL_IMAGE_URL }
        document::Meta { name: "twitter:image:alt", content: social_image_alt }
        document::Link { rel: "canonical", href: canonical }
        document::Link { rel: "icon", r#type: "image/svg+xml", href: FAVICON }
        document::Script { r#type: "application/ld+json", "{schema}" }
    }
}
