//! `/motion`: the `rv2_ui::motion` showcase.

use dioxus::prelude::*;
use rv2_ui::{
    Blob, Button, Card, Container, Crumple, Divider, Eyebrow, Foil, Fur, GradientBuilder, Grid,
    Heading, HeadingSize, Hologram, Mood, PullCord, Section, Size, Text, TextField, Tone, Vacuum,
    Variant, Width,
};

use crate::PUBLIC_PRODUCT_NAME;
use crate::head::DiscoveryHead;
use crate::shell::Shell;

/// The `rv2_ui::motion` showcase, and the reason that module is allowed to
/// exist at all.
///
/// Same argument as `Home`: this is a **coverage fixture**, not decoration. Every
/// motion component is mounted here with real props, so removing one or changing
/// its signature stops this page compiling. For components whose whole output is
/// visual, a page that must keep compiling is the cheapest test there is — and
/// for the rest, look at it. Nothing in CI renders a page.
#[component]
pub(crate) fn Motion() -> Element {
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
