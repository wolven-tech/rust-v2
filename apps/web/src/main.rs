//! The public marketing site.
//!
//! **D8: Dioxus fullstack in SSG mode**, built with `dx build --web --ssg` and
//! deployed as static files. It is different from `apps/app` because it is
//! public and needs crawlable HTML — a CSR SPA hands a search engine an empty
//! `<div>`.
//!
//! ## Why this page looks like a product site
//!
//! The home page is a deliberate **coverage fixture** for `rv2-ui`. The kit's
//! scope was fixed by auditing a real marketing page
//! (chargewindow-web.fly.dev), and this page renders every element that audit
//! found: nav with a call-to-action, hero with dual actions, numbered feature
//! grid, how-it-works steps, an itemised cost breakdown, a pricing block, an
//! FAQ, and a multi-column footer.
//!
//! It is a fixture, not decoration. If a component regresses or a prop is
//! removed, this page stops compiling — which is the cheapest possible test for
//! a component library whose output is otherwise only checkable by eye.
//!
//! OQ-10 is resolved: exact workspace invocation, static route discovery, and
//! release staging are exercised by `cargo xtask stage-web`.

#![allow(non_snake_case)]

mod collection;
use collection::Collection;
mod kit_catalogue;
mod kit_records;
mod kit_templates;
mod library;

use dioxus::prelude::*;
use library::{ComponentDetail, ComponentsIndex};
use rv2_ui::{
    ArrowLink, Blob, Button, Callout, Card, Chip, ChipGroup, Container, Crumple, Density, Divider,
    Eyebrow, Fact, FactList, Faq, FeatureCard, Foil, Footer, FooterColumn, Fur, GradientBuilder,
    Grid, Heading, HeadingSize, Hero, Hologram, Lean, LinkButton, Masthead, MediaCard, Meter, Mood,
    NavLink, NavigationRail, Pad, PageEntrance, Part, Press, PressButton, PressLink, PricingCard,
    ProcessRail, ProcessStep, ProductHeader, PullCord, QandA, Receipt, ResultPanel, SaveToggle,
    Section, SegmentedControl, Size, Space, Sparkle, SplitBar, Stat, StatStrip, Step, StepList,
    Text, TextField, Tone, UnitField, Vacuum, Variant, Verdict, Width,
};

const TAILWIND: Asset = asset!("/assets/tailwind.css");
const FAVICON: Asset = asset!("/assets/favicon.svg");
const STAR_ICON: Asset = asset!("/assets/action-star-icon.png");
const HEART_ICON: Asset = asset!("/assets/save-heart-icon.png");
const SCENES: [Asset; 3] = [
    asset!("/assets/kit-scene-sun.svg"),
    asset!("/assets/kit-scene-blocks.svg"),
    asset!("/assets/kit-scene-star.svg"),
];
const PUBLIC_SITE_URL: &str = match option_env!("PUBLIC_SITE_URL") {
    Some(url) => url,
    None => "http://localhost:4401",
};
const PUBLIC_APP_URL: &str = match option_env!("PUBLIC_APP_URL") {
    Some(url) => url,
    None => "http://localhost:4402",
};
const PUBLIC_PRODUCT_NAME: &str = match option_env!("PUBLIC_PRODUCT_NAME") {
    Some(name) => name,
    None => "rust-v2",
};
const PUBLIC_PRODUCT_SUMMARY: &str = match option_env!("PUBLIC_PRODUCT_SUMMARY") {
    Some(summary) => summary,
    None => "All-Rust product foundation with Dioxus, Axum, and AllSource.",
};
const PUBLIC_SOCIAL_IMAGE_URL: &str = match option_env!("PUBLIC_SOCIAL_IMAGE_URL") {
    Some(url) => url,
    None => "http://localhost:4401/og.png",
};

#[derive(Clone, Debug, PartialEq, Routable)]
enum Route {
    #[route("/")]
    Home {},
    #[route("/about")]
    About {},
    #[route("/motion")]
    Motion {},
    #[route("/kit")]
    Kit {},
    #[route("/a2ui")]
    Collection {},
    #[route("/components")]
    ComponentsIndex {},
    #[route("/components/:slug")]
    ComponentDetail { slug: String },
}

fn main() {
    dioxus::LaunchBuilder::new()
        .with_cfg(server_only! {
            dioxus::server::ServeConfig::builder()
                .incremental(
                    dioxus::server::IncrementalRendererConfig::new()
                        .static_dir(
                            std::env::current_exe()
                                .expect("SSG build has a current executable")
                                .parent()
                                .expect("SSG executable has a parent directory")
                                .join("public"),
                        )
                        .clear_cache(false),
                )
                .enable_out_of_order_streaming()
        })
        .launch(App);
}

#[server(endpoint = "static_routes", output = server_fn::codec::Json)]
async fn static_routes() -> Result<Vec<String>, ServerFnError> {
    let mut routes: Vec<String> = Route::static_routes()
        .iter()
        .map(ToString::to_string)
        .collect();
    routes.extend(
        rv2_gallery::registry::ENTRIES
            .iter()
            .map(|entry| format!("/components/{}", entry.slug)),
    );
    Ok(routes)
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: TAILWIND }
        Router::<Route> {}
    }
}

#[component]
fn DiscoveryHead(title: String, description: String, path: String) -> Element {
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

#[component]
fn Shell(current: &'static str, children: Element) -> Element {
    rsx! {
        div { class: "min-h-screen bg-surface text-ink",
            ProductHeader {
                brand: PUBLIC_PRODUCT_NAME,
                brand_subtitle: "Rust product foundation",
                items: vec![
                    NavLink::route("home", "Home", "/"),
                    NavLink::route("motion", "Motion", "/motion"),
                    NavLink::route("kit", "Kit", "/kit"),
                    NavLink::route("components", "Components", "/components"),
                    NavLink::route("about", "About", "/about"),
                ],
                current: current,
                action: NavLink::new("Open app", PUBLIC_APP_URL),
            }
            main { PageEntrance { {children} } }
            Footer {
                columns: vec![
                    FooterColumn::new(
                        "Product",
                        vec![
                            NavLink::new("How it works", "/#how-it-works"),
                            NavLink::new("Pricing", "/#pricing"),
                            NavLink::new("FAQ", "/#faq"),
                        ],
                    ),
                    FooterColumn::new(
                        "Legal",
                        vec![
                            NavLink::new("Privacy", "/privacy"),
                            NavLink::new("Terms", "/terms"),
                        ],
                    ),
                    FooterColumn::new(
                        "Elsewhere",
                        vec![NavLink::new("AllSource", "https://github.com/all-source-os/all-source").external()],
                    ),
                ],
                note: rsx! {
                    p { "Built on AllSource. One datastore, one language, no TypeScript in the data path." }
                },
            }
        }
    }
}

#[component]
fn Home() -> Element {
    rsx! {
        DiscoveryHead {
            title: PUBLIC_PRODUCT_NAME.to_string(),
            description: PUBLIC_PRODUCT_SUMMARY.to_string(),
            path: "/".to_string(),
        }
        Shell { current: "home",
            Section { space: Space::Loose,
                Container {
                    Hero {
                        eyebrow: "Event-sourced by default",
                        headline: "See every fact before it reaches your read model",
                        subheadline: "One datastore, one language. Every write is an event; every \
                                      read is a fold you can replay.",
                        actions: rsx! {
                            LinkButton { href: "/#pricing", size: Size::Large, "Get started" }
                            ArrowLink { href: "/#how-it-works", "See how it works" }
                        },
                    }
                }
            }

            Divider {}

            Section { id: "how-it-works",
                Container {
                    Eyebrow { "How it works" }
                    Heading { "From request to read model" }
                    div { class: "mt-8",
                        StepList {
                            steps: vec![
                                Step::new("Append", "A command validates, then appends one immutable event to AllSource."),
                                Step::new("Fold", "A projection worker folds the stream into a read model, checkpointed as it goes."),
                                Step::new("Read", "The API serves the folded state. Rebuild it any time by replaying from zero."),
                            ],
                        }
                    }
                }
            }

            Section {
                Container {
                    Heading { "What you get" }
                    div { class: "mt-8",
                        Grid { columns: 3,
                            FeatureCard {
                                step: 1,
                                title: "Complete history",
                                body: "Nothing is overwritten. Every state the system has ever been in is still queryable.",
                                action: rsx! {
                                    ArrowLink { href: "/#faq", "Read more" }
                                },
                            }
                            FeatureCard {
                                step: 2,
                                title: "Rebuildable reads",
                                body: "A read model is a pure fold. Change its shape and replay — no migration, no downtime.",
                                action: rsx! {
                                    ArrowLink { href: "/#faq", "Read more" }
                                },
                            }
                            FeatureCard {
                                step: 3,
                                title: "One dependency",
                                body: "WAL, Parquet and an in-memory index. No external database in the event path at all.",
                                action: rsx! {
                                    ArrowLink { href: "/#faq", "Read more" }
                                },
                            }
                        }
                    }
                }
            }

            Section { class: "bg-ground",
                Container { width: Width::Prose,
                    Heading { "What a write actually costs" }
                    Text { tone: Tone::Muted, class: "mt-2",
                        "Measured on the reference deployment, single node."
                    }
                    Card { pad: Pad::Roomy, class: "mt-6",
                        FactList {
                            facts: vec![
                                Fact::new("Append throughput", "469,000 events/sec"),
                                Fact::new("Direct query latency", "11.9 µs"),
                                Fact::new("Durability", "WAL, CRC32 + fsync"),
                                Fact::total("External databases", "0"),
                            ],
                        }
                    }
                }
            }

            Section { id: "pricing",
                Container { width: Width::Prose,
                    Heading { "Pricing" }
                    div { class: "mt-6",
                        PricingCard {
                            title: "Community",
                            price: "£0",
                            cadence: "forever",
                            features: vec![
                                "Full event store".to_string(),
                                "Projections and replay".to_string(),
                                "Vector and keyword search".to_string(),
                                "Apache 2.0".to_string(),
                            ],
                            action: rsx! {
                                LinkButton {
                                    href: "https://github.com/all-source-os/all-source",
                                    external: true,
                                    size: Size::Large,
                                    class: "w-full",
                                    "Read the source",
                                }
                            },
                            note: "Replication and multi-tenancy are BSL 1.1, converting to Apache 2.0 in 2029.",
                        }
                    }
                }
            }

            Section { id: "faq",
                Container { width: Width::Prose,
                    Heading { "Direct answers" }
                    div { class: "mt-6",
                        Faq {
                            items: vec![
                                QandA::new(
                                    "Is everything event-sourced?",
                                    "No. Rate-limit counters, session caches, blob bytes and search \
                                     indexes are not. AllSource has no unique index and no \
                                     cross-entity transaction, so uniqueness is enforced elsewhere.",
                                ),
                                QandA::new(
                                    "What happens when a read model changes shape?",
                                    "Rename the worker's durable consumer id and it replays from \
                                     zero. Run old and new in parallel, cut reads over, delete the old state.",
                                ),
                                QandA::new(
                                    "Can an old event stop deserializing?",
                                    "Not if evolution stays additive. Every post-v1 field carries a \
                                     serde default, and a golden-JSON corpus test proves it.",
                                ),
                            ],
                        }
                    }
                }
            }
        }
    }
}

/// The `rv2_ui::tactile` gallery, in the playful theme it was drawn in.
///
/// A coverage fixture like `Home`: every tactile component is mounted with
/// real props and real state, so a removed prop stops this page compiling.
#[component]
fn Kit() -> Element {
    const FILTERS: [&str; 4] = ["All", "Indoor", "Outdoor", "Quiet"];
    let ideas = [
        (
            "Sun catcher",
            "Outdoor",
            "Tissue paper, a lid and a sunny window.",
        ),
        (
            "Block tower",
            "Indoor",
            "How tall before it wobbles? Count each level.",
        ),
        (
            "Star hunt",
            "Quiet",
            "Hide five paper stars; find them by torchlight.",
        ),
    ];
    let mut filter = use_signal(|| "All");
    let mut saved = use_signal(Vec::<&'static str>::new);
    let mut price = use_signal(|| "28.5".to_string());
    let mut fee = use_signal(|| "1.20".to_string());
    let mut period = use_signal(|| "month".to_string());

    rsx! {
        DiscoveryHead {
            title: format!("Tactile component kit | {PUBLIC_PRODUCT_NAME}"),
            description: "Tactile Dioxus buttons, chips, save toggles and media cards in the playful theme, plus dialogs, toasts, gate lists, redlines and comparison tables.".to_string(),
            path: "/kit".to_string(),
        }
        Shell { current: "kit",
            div { class: "rv2-theme-playful pb-16",
                Masthead {
                    brand: "The Play Desk",
                    mark: STAR_ICON.to_string(),
                    subtitle: "Tactile controls, in the palette they were drawn in",
                    strap: ("rv2-ui · tactile".to_string(), "Theme: playful".to_string()),
                    items: vec![
                        NavLink::route("press", "Buttons", "#press"),
                        NavLink::route("chips", "Chips", "#chips"),
                        NavLink::route("cards", "Cards", "#cards"),
                        NavLink::route("collection", "A2UI collection", "/a2ui"),
                    ],
                    current: "press",
                }

                Section { id: "press",
                    Container {
                        div { class: "relative",
                            Sparkle {}
                            Heading { level: 1, size: HeadingSize::Display, "Buttons with a ledge" }
                            Text { class: "mt-4 max-w-xl", tone: Tone::Lead,
                                "They lift when you hover, press into the ledge when you click, and \
                                 tilt their icon on keyboard focus as well as on hover."
                            }
                            div { class: "mt-6 flex flex-wrap gap-4",
                                PressLink { href: "#cards", icon: STAR_ICON.to_string(), "Find an activity" }
                                PressButton { press: Press::Soft, icon: STAR_ICON.to_string(), "Reset filters" }
                                PressButton { press: Press::Soft, "No icon" }
                                PressButton { disabled: true, "Disabled" }
                            }
                        }
                    }
                }

                Section { id: "chips",
                    Container {
                        Heading { "Filter chips" }
                        ChipGroup { label: "Filter activities", class: "mt-6",
                            for name in FILTERS {
                                Chip {
                                    active: filter() == name,
                                    icon: (name == "All").then(|| STAR_ICON.to_string()),
                                    onclick: move |_| filter.set(name),
                                    "{name}"
                                }
                            }
                        }
                    }
                }

                Section { id: "cards",
                    Container {
                        Heading { "Media cards" }
                        Text { class: "mt-2", tone: Tone::Muted, "{saved.read().len()} saved" }
                        Grid { columns: 3, class: "mt-6",
                            for (i, (title, kind, body)) in ideas.into_iter().enumerate() {
                                if filter() == "All" || filter() == kind {
                                    MediaCard {
                                        key: "{title}",
                                        href: "#cards",
                                        image: SCENES[i].to_string(),
                                        title,
                                        label: format!("{kind} · Activity idea"),
                                        actions: rsx! {
                                            SaveToggle {
                                                saved: saved.read().contains(&title),
                                                icon: HEART_ICON.to_string(),
                                                ontoggle: move |next: bool| {
                                                    let mut list = saved.write();
                                                    if next { list.push(title) } else { list.retain(|t| *t != title) }
                                                },
                                                if saved.read().contains(&title) { "Saved" } else { "Save" }
                                            }
                                        },
                                        Text { tone: Tone::Muted, "{body}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            Section { id: "ledger",
                Container {
                    Eyebrow { "Default theme" }
                    Heading { "Ledger and calculator pieces" }
                    Text { class: "mt-2", tone: Tone::Muted,
                        "Shapes every calculator and ledger bet drew by hand, in the kit's own registers."
                    }
                    div { class: "mt-6",
                        StatStrip {
                            density: Density::Hero,
                            stats: vec![
                                Stat::new("Sessions", "14"),
                                Stat::new("Spent", "£212").note("this month"),
                                Stat::new("Budget left", "+£38").lean(Lean::Good),
                                Stat::new("Fees", "£41").lean(Lean::Close),
                            ],
                        }
                    }
                    Grid { columns: 2, class: "mt-8 items-start gap-8",
                        div { class: "space-y-4",
                            UnitField { label: "Price per kWh, pence", value: price(), suffix: "p/kWh", oninput: move |e: FormEvent| price.set(e.value()) }
                            UnitField { label: "Session fee, pounds", value: fee(), prefix: "£", oninput: move |e: FormEvent| fee.set(e.value()) }
                            SegmentedControl {
                                label: "Period",
                                options: vec![("week".to_string(), "Week".to_string()), ("month".to_string(), "Month".to_string())],
                                value: period(),
                                onchange: move |next| period.set(next),
                            }
                            Meter { label: "Monthly budget", value: 212.0, max: 250.0, readout: "£212 of £250", warn_at: 0.8, critical_at: 0.95, ticks: 10 }
                            PressButton { press: Press::Offset, "Recalculate" }
                        }
                        ResultPanel { label: "True cost", value: "£18.40", context: format!("per session, {}", period()),
                            SplitBar {
                                label: "Session cost",
                                parts: vec![
                                    Part::new("Energy", 14.2, "£14.20", "var(--color-ink)"),
                                    Part::new("Fees", 4.2, "£4.20", "var(--color-caution)"),
                                ],
                            }
                        }
                    }
                    Grid { columns: 2, class: "mt-8 items-start gap-8",
                        Receipt {
                            title: "Scope sent to client",
                            status: "SENT",
                            verdict: Verdict::Clear,
                            facts: vec![
                                ("Hours".to_string(), "12".to_string()),
                                ("Rate".to_string(), "£65".to_string()),
                                ("Total".to_string(), "£780".to_string()),
                            ],
                            actions: rsx! {
                                Button { variant: Variant::Outline, size: Size::Small, "Open receipt" }
                            },
                            "Logged with the client's reply attached."
                        }
                        div { class: "space-y-3",
                            Callout { verdict: Verdict::Clear, title: "Applies", "The offer clears the floor by £38." }
                            Callout { verdict: Verdict::Caution, title: "Evidence missing", "No meter photo for 3 of 14 sessions." }
                            Callout { verdict: Verdict::Stop, title: "Does not apply", "Below the published floor." }
                        }
                    }
                }
            }

            kit_records::KitRecords {}
            kit_catalogue::KitCatalogue {}
            kit_templates::KitTemplates {}
        }
    }
}

/// The `rv2_ui::motion` showcase, and the reason that module is allowed to
/// exist at all.
///
/// Same argument as `Home`: this is a **coverage fixture**, not decoration. Every
/// motion component is mounted here with real props, so removing one or changing
/// its signature stops this page compiling. For components whose whole output is
/// visual, a page that must keep compiling is the cheapest test there is — and
/// for the rest, look at it. Nothing in CI renders a page.
#[component]
fn Motion() -> Element {
    // Blob state: the form companion. Where the blob looks, and whether its eyes
    // are shut, follows the focused field.
    let mut mood = use_signal(|| Mood::Neutral);
    let mut gaze = use_signal(|| (0.0_f32, 0.0_f32));
    let mut fed_up = use_signal(|| false);
    // Held only so the demo fields are controlled, like every `TextField`.
    let mut demo_email = use_signal(String::new);
    let mut demo_password = use_signal(String::new);

    // Dismissal demos.
    let mut crumpled = use_signal(|| false);
    let mut vacuumed = use_signal(|| false);

    // The cord toggles the foil card between two skins, so its effect is
    // visible on the page rather than being a console message.
    let mut lights_on = use_signal(|| true);

    rsx! {
        DiscoveryHead {
            title: format!("Motion component coverage | {PUBLIC_PRODUCT_NAME}"),
            description: "Interactive Dioxus motion components used to verify starter rendering, input behaviour, and reduced-motion support.".to_string(),
            path: "/motion".to_string(),
        }
        Shell { current: "motion",
            Section {
                Container { width: Width::Prose,
                    Eyebrow { "Component kit" }
                    Heading { level: 1, size: HeadingSize::Display, "Things that move" }
                    Text { class: "mt-4", tone: Tone::Muted,
                        "Reimplementations of ideas from FeralUI, in Dioxus. No React, no npm, \
                         and no render loop — every one of these is CSS animation driven by \
                         signals. Where that costs fidelity, the component's docs say so."
                    }
                }
            }

            Divider {}

            // ── Blob ─────────────────────────────────────────────────────────
            Section {
                Container {
                    Heading { level: 2, size: HeadingSize::Section, "Blob" }
                    Text { class: "mt-2", tone: Tone::Muted,
                        "Poke it. Five pokes and it has had enough. Focus a field and it \
                         reads along — then shuts its eyes for the password, which is the \
                         one mood here with a behavioural contract rather than a cosmetic one."
                    }
                    Grid { columns: 2, class: "mt-6 items-center gap-8",
                        div { class: "flex flex-col items-center gap-3",
                            Blob {
                                mood: mood(),
                                gaze: gaze(),
                                size: 160,
                                on_overpoke: move |()| fed_up.set(true),
                            }
                            if fed_up() {
                                Text { tone: Tone::Muted, "“That is enough, thank you.”" }
                            }
                        }
                        form {
                            class: "space-y-3",
                            aria_label: "Blob mood demonstration",
                            onsubmit: move |event| event.prevent_default(),
                            // `TextField`, not hand-made inputs: the copies these
                            // replaced had dropped the field's focus ring, on a
                            // demo whose whole point is reacting to focus.
                            TextField {
                                label: "Email",
                                r#type: "email",
                                name: "demo_email",
                                autocomplete: "email",
                                value: demo_email(),
                                oninput: move |event: FormEvent| demo_email.set(event.value()),
                                onfocusin: move |_| {
                                    mood.set(Mood::Hmm);
                                    gaze.set((6.0, 3.0));
                                },
                            }
                            TextField {
                                label: "Password",
                                r#type: "password",
                                name: "demo_password",
                                autocomplete: "current-password",
                                value: demo_password(),
                                oninput: move |event: FormEvent| demo_password.set(event.value()),
                                onfocusin: move |_| {
                                    mood.set(Mood::Password);
                                    gaze.set((0.0, 0.0));
                                },
                            }
                            div { class: "flex flex-wrap gap-2 pt-2",
                                for (label , value) in [
                                    ("Neutral", Mood::Neutral),
                                    ("Happy", Mood::Happy),
                                    ("Sad", Mood::Sad),
                                    ("Angry", Mood::Angry),
                                    ("Hmm", Mood::Hmm),
                                    ("Side eye", Mood::SideEye),
                                ] {
                                    Button {
                                        variant: Variant::Outline,
                                        size: Size::Small,
                                        onclick: move |_| mood.set(value),
                                        "{label}"
                                    }
                                }
                            }
                        }
                    }
                }
            }

            Divider {}

            // ── Hologram + PullCord ──────────────────────────────────────────
            Section {
                Container {
                    Heading { level: 2, size: HeadingSize::Section, "Hologram, and a pull-cord" }
                    Text { class: "mt-2", tone: Tone::Muted,
                        "Point at the card and it tilts, the sheen follows, the border glows \
                         where the light is. Leave it alone and the light keeps sweeping. \
                         Pull the cord to change the foil — it actuates mid-pull, at the \
                         detent, not on release."
                    }
                    Grid { columns: 2, class: "mt-6 items-start gap-8",
                        div { class: "max-w-[320px]",
                            // The card is a dark surface inside a light app, so
                            // its contents take the on-ink scale. `Heading` and
                            // `Text` set their own page-scale colour, which beats
                            // whatever the card inherits and once rendered this
                            // dark-on-dark, so the body takes `Tone::OnInk` — the
                            // operand that was missing — and the two lines above
                            // it stay plain: one card is not yet a reason for an
                            // on-ink eyebrow and heading in the kit (UI8).
                            Hologram {
                                foil: if lights_on() { Foil::Sunburst } else { Foil::Cosmos },
                                intensity: 0.45,
                                p {
                                    class: "text-xs font-semibold uppercase tracking-widest text-on-ink-faint",
                                    "AllSource"
                                }
                                p { class: "mt-1 text-xl font-semibold text-on-ink", "Event, holo rare" }
                                Text { tone: Tone::OnInk, class: "mt-2",
                                    "Append-only. Folds on read. Never overwrites."
                                }
                            }
                        }
                        div { class: "flex flex-col items-center",
                            PullCord {
                                label: "Change the foil",
                                on_pull: move |()| lights_on.toggle(),
                            }
                            Text { class: "mt-4", tone: Tone::Muted,
                                if lights_on() { "Sunburst foil." } else { "Cosmos foil." }
                            }
                        }
                    }
                }
            }

            Divider {}

            // ── Crumple, Vacuum, Fur ─────────────────────────────────────────
            Section {
                Container {
                    Heading { level: 2, size: HeadingSize::Section, "Getting rid of things" }
                    Text { class: "mt-2", tone: Tone::Muted,
                        "Two ways to dismiss something, and a surface with a coat on it."
                    }
                    Grid { columns: 3, class: "mt-6 items-start gap-6",
                        div { class: "space-y-3",
                            Crumple { crumpled: crumpled(),
                                Card {
                                    Text { "Screw this one up and throw it away." }
                                }
                            }
                            Button {
                                variant: Variant::Outline,
                                size: Size::Small,
                                onclick: move |_| crumpled.toggle(),
                                if crumpled() { "Un-crumple" } else { "Crumple" }
                            }
                        }
                        div { class: "space-y-3",
                            Vacuum {
                                active: vacuumed(),
                                target: ("40px".to_string(), "180px".to_string()),
                                Card {
                                    Text { "Sucked toward a point you choose." }
                                }
                            }
                            Button {
                                variant: Variant::Outline,
                                size: Size::Small,
                                onclick: move |_| vacuumed.toggle(),
                                if vacuumed() { "Put it back" } else { "Vacuum" }
                            }
                        }
                        // Light text on an OPAQUE chip, not directly on the coat.
                        //
                        // Same reason as the hologram's plate: text on a
                        // repeating-gradient has no computable contrast ratio, so
                        // a checker refuses to certify it — and here it was a
                        // real risk, because the fur's strand highlights swing
                        // several stops of lightness under the text as it
                        // ruffles. A caption whose legibility depends on which
                        // strand it lands on is not AA at any moment.
                        //
                        // A plain `p`, not `Text`: this is a filled chip — an
                        // `ink` plate with `on-ink` text — not body copy, and
                        // `Text`'s tone colour once left it dark-on-brown.
                        Fur { tint: "#a16207".to_string(),
                            p {
                                class: "inline-block rounded-md bg-ink px-3 py-1.5 \
                                        text-sm font-medium text-on-ink",
                                "Hover to ruffle the coat."
                            }
                        }
                    }
                }
            }

            Divider {}

            // ── GradientBuilder ──────────────────────────────────────────────
            Section {
                Container { width: Width::Prose,
                    Heading { level: 2, size: HeadingSize::Section, "Gradient builder" }
                    Text { class: "mt-2 mb-6", tone: Tone::Muted,
                        "The one component reproduced in full, because it is pure state — \
                         there is no simulation to approximate, so nothing is lost."
                    }
                    GradientBuilder {}
                }
            }
        }
    }
}

#[component]
fn About() -> Element {
    rsx! {
        DiscoveryHead {
            title: format!("About | {PUBLIC_PRODUCT_NAME}"),
            description: format!("Architecture and boundaries of the {PUBLIC_PRODUCT_NAME} AllSource, Axum, and Dioxus product foundation."),
            path: "/about".to_string(),
        }
        Shell { current: "about",
            Section {
                Container { width: Width::Prose,
                    Eyebrow { "Product foundation" }
                    Heading { level: 1, size: HeadingSize::Display, "About {PUBLIC_PRODUCT_NAME}" }
                    Text { class: "mt-4", tone: Tone::Muted,
                        "One Cargo workspace: Axum API, public Dioxus site, browser app, and \
                         AllSource underneath. Product identity stays outside shared crates."
                    }
                    NavigationRail {
                        label: "About sections",
                        items: vec![
                            NavLink::new("01 Foundation", "#foundation"),
                            NavLink::new("02 Browser boundary", "#boundary"),
                            NavLink::new("03 Release gate", "#release"),
                        ],
                    }
                }
            }
            Divider {}
            Section { id: "foundation",
                Container { width: Width::Prose,
                    Heading { level: 2, size: HeadingSize::Section, "Foundation" }
                    Text { class: "mt-3", tone: Tone::Muted,
                        "Events are immutable, read models are replayable, and one Rust type \
                         graph crosses server and browser boundaries."
                    }
                }
            }
            Section { id: "boundary", class: "bg-ground",
                Container { width: Width::Prose,
                    Heading { level: 2, size: HeadingSize::Section, "Browser boundary" }
                    Text { class: "mt-3", tone: Tone::Muted,
                        "UI, domain, API types, client, and grounded AI contracts compile to \
                         wasm32. Server-only transport remains unreachable from both apps."
                    }
                }
            }
            Section { id: "release",
                Container {
                    Heading { level: 2, size: HeadingSize::Section, "Release gate" }
                    Text { class: "mt-3 mb-6", tone: Tone::Muted,
                        "Starter release moves through explicit build, stage, and production proof."
                    }
                    ProcessRail {
                        label: "Release process",
                        steps: vec![
                            ProcessStep::new("Build", "Compile Rust and CSS"),
                            ProcessStep::new("Stage", "Validate product identity"),
                            ProcessStep::new("Deploy", "Use checked-in provider config"),
                            ProcessStep::new("Prove", "Check routes and real task"),
                        ],
                    }
                }
            }
        }
    }
}
