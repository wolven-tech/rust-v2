//! The home page, and why it looks like a product site.
//!
//! It is a deliberate **coverage fixture** for `rv2-ui`. The kit's
//! scope was fixed by auditing a real marketing page
//! (chargewindow-web.fly.dev), and this page renders every element that audit
//! found: nav with a call-to-action, hero with dual actions, numbered feature
//! grid, how-it-works steps, an itemised cost breakdown, a pricing block, an
//! FAQ, and a multi-column footer.
//!
//! It is a fixture, not decoration. If a component regresses or a prop is
//! removed, this page stops compiling — which is the cheapest possible test for
//! a component library whose output is otherwise only checkable by eye.

use dioxus::prelude::*;
use rv2_ui::{
    ArrowLink, Card, Container, Divider, Eyebrow, Fact, FactList, Faq, FeatureCard, Grid, Heading,
    Hero, LinkButton, Pad, PricingCard, QandA, Section, Size, Space, Step, StepList, Text, Tone,
    Width,
};

use crate::head::DiscoveryHead;
use crate::shell::Shell;
use crate::{PUBLIC_PRODUCT_NAME, PUBLIC_PRODUCT_SUMMARY};

#[component]
pub(crate) fn Home() -> Element {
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
