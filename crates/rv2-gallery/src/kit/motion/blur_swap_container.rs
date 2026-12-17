use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn BlurSwapContainerDemo() -> Element {
    use rv2_kit::motion::blur_swap_container::{BlurSwapStepCard, StepBody, next_step};
    let mut step = use_signal(|| 0usize);
    let steps = vec![
        StepBody {
            tag: "Live".into(),
            sentence: "Offline mode now works on phones.".into(),
        },
        StepBody {
            tag: "Up next".into(),
            sentence: "Bulk export is ready for review. Check the file format before you publish."
                .into(),
        },
        StepBody {
            tag: "Done".into(),
            sentence: "Every change in this version has a named owner.".into(),
        },
    ];
    rsx! {
        Item { slug: "blur-swap-container", name: "BlurSwapContainer",
            BlurSwapStepCard {
                title: "Version 3.1",
                status: "2 changes · draft",
                primary_label: "Publish",
                steps,
                current: step(),
                on_next: move |_| step.set(next_step(step(), 3)),
            }
        }
    }
}
