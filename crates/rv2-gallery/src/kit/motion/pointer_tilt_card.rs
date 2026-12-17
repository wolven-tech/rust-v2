use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn PointerTiltCardDemo() -> Element {
    use rv2_kit::motion::pointer_tilt_card::{MembershipCard, TiltStrength};
    rsx! {
        Item { slug: "pointer-tilt-card", name: "PointerTiltCard",
            MembershipCard {
                name: "Ledger Plus",
                holder: "Jamie Rivera",
                since: "03/24",
                last_four: "2750",
                caption: "Move the pointer over the card",
                max_tilt: TiltStrength::Strong,
            }
        }
    }
}
