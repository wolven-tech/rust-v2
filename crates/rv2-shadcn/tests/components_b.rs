//! Server-rendered state of the stateful inline components, and the handle
//! count after unmount.

use dioxus::prelude::*;
use rv2_shadcn::components::accordion::*;
use rv2_shadcn::components::carousel::*;
use rv2_shadcn::components::checkbox::{Checkbox, CheckedState};
use rv2_shadcn::components::collapsible::*;
use rv2_shadcn::components::form::*;
use rv2_shadcn::components::input_otp::*;
use rv2_shadcn::components::message_scroller::*;
use rv2_shadcn::components::radio_group::*;
use rv2_shadcn::components::resizable::*;
use rv2_shadcn::components::scroll_area::*;
use rv2_shadcn::components::slider::Slider;
use rv2_shadcn::components::switch::Switch;
use rv2_shadcn::components::tabs::*;
use rv2_shadcn::components::toggle::*;
use rv2_shadcn::components::toggle_group::*;
use rv2_shadcn::dom::live_handles;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn an_accordion_opens_its_default_item_only() {
    let html = render(|| {
        rsx! {
            Accordion { default_value: vec!["a".to_string()],
                AccordionItem { value: "a", AccordionTrigger { "A" } AccordionContent { "Body A" } }
                AccordionItem { value: "b", AccordionTrigger { "B" } AccordionContent { "Body B" } }
            }
        }
    });
    assert_eq!(html.matches("aria-expanded=true").count(), 1, "{html}");
    assert_eq!(html.matches("aria-expanded=false").count(), 1, "{html}");
    assert!(html.contains(r#"role="region""#), "{html}");
    assert!(html.contains(r#"data-state="open""#), "{html}");
    assert!(html.contains(r#"data-state="closed""#), "{html}");
}

#[test]
fn a_controlled_accordion_follows_its_value() {
    let html = render(|| {
        rsx! {
            Accordion { r#type: AccordionType::Multiple, value: Some(vec!["b".to_string()]),
                AccordionItem { value: "a", AccordionTrigger { "A" } AccordionContent { "x" } }
                AccordionItem { value: "b", AccordionTrigger { "B" } AccordionContent { "y" } }
            }
        }
    });
    let b = html.find(">B<").expect("trigger B");
    let open = html.find("aria-expanded=true").expect("one open");
    assert!(open < b && open > html.find(">A<").unwrap(), "{html}");
}

#[test]
fn a_collapsible_hides_its_content_when_closed() {
    let html = render(|| {
        rsx! { Collapsible { CollapsibleTrigger { "T" } CollapsibleContent { "C" } } }
    });
    assert!(html.contains("aria-expanded=false"), "{html}");
    assert!(html.contains("hidden"), "{html}");
    let open = render(|| {
        rsx! { Collapsible { default_open: true, CollapsibleTrigger { "T" } CollapsibleContent { "C" } } }
    });
    assert!(open.contains(r#"data-state="open""#), "{open}");
}

#[test]
fn tabs_mark_the_selected_tab_and_panel() {
    let html = render(|| {
        rsx! {
            Tabs { default_value: "b",
                TabsList {
                    TabsTrigger { value: "a", "A" }
                    TabsTrigger { value: "b", "B" }
                }
                TabsContent { value: "a", "Panel A" }
                TabsContent { value: "b", "Panel B" }
            }
        }
    });
    assert!(html.contains(r#"role="tablist""#), "{html}");
    assert_eq!(html.matches("aria-selected=true").count(), 1, "{html}");
    assert_eq!(
        html.matches(r#"tabindex="-1""#).count(),
        1,
        "roving tab order: {html}"
    );
    assert!(html.contains("Panel B"), "{html}");
    assert!(
        !html.contains("Panel A"),
        "inactive panel content not rendered: {html}"
    );
    assert!(html.contains(r#"data-state="active""#), "{html}");
}

/// Hydration keeps the server's attributes, and the client looks elements up
/// by the ids it derives itself, so a second render of the same tree (another
/// page on the SSG server, or the browser) must produce the same ids.
#[test]
fn the_same_tree_renders_the_same_ids_every_time() {
    fn app() -> Element {
        rsx! {
            Tabs { default_value: "a",
                TabsList { TabsTrigger { value: "a", "A" } }
                TabsContent { value: "a", "Panel A" }
            }
            Collapsible { CollapsibleContent { "More" } }
        }
    }
    let first = render(app);
    let _other_page = render(
        || rsx! { Tabs { default_value: "x", TabsList { TabsTrigger { value: "x", "X" } } } },
    );
    let again = render(app);
    assert!(first.contains(r#"id="sh-tabs-"#), "{first}");
    assert_eq!(first, again);
}

#[test]
fn a_toggle_reports_pressed() {
    let html = render(|| rsx! { Toggle { default_pressed: true, "B" } });
    assert!(html.contains("aria-pressed=true"), "{html}");
    assert!(html.contains(r#"data-state="on""#), "{html}");
}

#[test]
fn a_single_toggle_group_uses_radios_with_one_tab_stop() {
    let html = render(|| {
        rsx! {
            ToggleGroup { default_value: vec!["b".to_string()],
                ToggleGroupItem { value: "a", "A" }
                ToggleGroupItem { value: "b", "B" }
                ToggleGroupItem { value: "c", "C" }
            }
        }
    });
    assert_eq!(html.matches(r#"role="radio""#).count(), 3, "{html}");
    assert_eq!(html.matches("aria-checked=true").count(), 1, "{html}");
    assert_eq!(html.matches(r#"tabindex="0""#).count(), 1, "{html}");
}

#[test]
fn a_multiple_toggle_group_uses_pressed_buttons() {
    let html = render(|| {
        rsx! {
            ToggleGroup { r#type: ToggleGroupType::Multiple, default_value: vec!["a".to_string(), "c".to_string()],
                ToggleGroupItem { value: "a", "A" }
                ToggleGroupItem { value: "b", "B" }
                ToggleGroupItem { value: "c", "C" }
            }
        }
    });
    assert_eq!(html.matches("aria-pressed=true").count(), 2, "{html}");
    assert!(!html.contains(r#"role="radio""#), "{html}");
}

#[test]
fn a_radio_group_checks_its_default_and_submits_by_name() {
    let html = render(|| {
        rsx! {
            RadioGroup { default_value: "b", name: "size",
                RadioGroupItem { value: "a" }
                RadioGroupItem { value: "b" }
            }
        }
    });
    assert!(html.contains(r#"role="radiogroup""#), "{html}");
    assert_eq!(html.matches("aria-checked=true").count(), 1, "{html}");
    assert!(
        html.contains(r#"data-slot="radio-group-indicator""#),
        "{html}"
    );
    assert!(html.contains(r#"name="size""#), "{html}");
    assert_eq!(html.matches(r#"tabindex="0""#).count(), 1, "{html}");
}

#[test]
fn a_checkbox_has_three_states() {
    let html = render(|| {
        rsx! {
            Checkbox {}
            Checkbox { default_checked: CheckedState::Checked }
            Checkbox { default_checked: CheckedState::Indeterminate }
        }
    });
    assert!(html.contains(r#"aria-checked="false""#), "{html}");
    assert!(html.contains(r#"aria-checked="true""#), "{html}");
    assert!(html.contains(r#"aria-checked="mixed""#), "{html}");
    assert!(html.contains(r#"data-state="indeterminate""#), "{html}");
}

#[test]
fn a_switch_is_a_role_switch() {
    let html = render(|| rsx! { Switch { default_checked: true } });
    assert!(html.contains(r#"role="switch""#), "{html}");
    assert!(html.contains(r#"data-state="checked""#), "{html}");
}

#[test]
fn a_slider_renders_one_thumb_per_value() {
    let html = render(|| rsx! { Slider { default_value: vec![25.0, 75.0] } });
    assert_eq!(html.matches(r#"role="slider""#).count(), 2, "{html}");
    assert!(html.contains(r#"aria-valuenow="25""#), "{html}");
    assert!(html.contains("left: 25%; right: 25%;"), "{html}");
}

#[test]
fn a_scroll_area_scrolls_horizontally_only_with_a_horizontal_bar() {
    let html = render(|| rsx! { ScrollArea { "x" } });
    assert!(html.contains("overflow-x: hidden"), "{html}");
}

#[test]
fn a_form_wires_label_description_and_message_ids() {
    let html = render(|| {
        rsx! {
            Form {
                FormField { name: "email", error: Some("Required".to_string()),
                    FormItem {
                        FormLabel { "Email" }
                        FormDescription { "Work email." }
                        FormMessage {}
                    }
                }
            }
        }
    });
    assert!(html.contains("data-error=true"), "{html}");
    assert!(html.contains("-form-item\""), "{html}");
    assert!(html.contains("-form-item-description"), "{html}");
    assert!(html.contains("Required"), "{html}");
}

#[test]
fn a_form_message_hides_without_an_error() {
    let html = render(|| {
        rsx! { FormField { name: "x", FormItem { FormMessage {} } } }
    });
    assert!(!html.contains("form-message"), "{html}");
}

#[test]
fn an_input_otp_draws_its_slots_over_one_input() {
    let html = render(|| {
        rsx! {
            InputOTP { max_length: 4, default_value: "12",
                InputOTPGroup {
                    InputOTPSlot { index: 0 }
                    InputOTPSlot { index: 1 }
                    InputOTPSlot { index: 2 }
                    InputOTPSlot { index: 3 }
                }
            }
        }
    });
    assert_eq!(html.matches("<input").count(), 1, "{html}");
    assert!(html.contains(r#"autocomplete="one-time-code""#), "{html}");
    assert!(html.contains(r#"inputmode="numeric""#), "{html}");
    assert_eq!(
        html.matches(r#"data-slot="input-otp-slot""#).count(),
        4,
        "{html}"
    );
}

#[test]
fn resizable_panels_split_evenly_with_a_separator() {
    let html = render(|| {
        rsx! {
            ResizablePanelGroup {
                ResizablePanel { "A" }
                ResizableHandle { with_handle: true }
                ResizablePanel { default_size: 50.0, "B" }
            }
        }
    });
    assert!(html.contains(r#"role="separator""#), "{html}");
    assert!(
        html.contains(r#"aria-orientation="vertical""#),
        "separator is vertical in a row: {html}"
    );
    assert!(
        html.contains("flex: 100 1 0px") || html.contains("flex: 50 1 0px"),
        "{html}"
    );
}

#[test]
fn a_carousel_is_a_region_of_slides() {
    let html = render(|| {
        rsx! {
            Carousel {
                CarouselContent { CarouselItem { "1" } CarouselItem { "2" } }
                CarouselPrevious {}
                CarouselNext {}
            }
        }
    });
    assert!(
        html.contains(r#"aria-roledescription="carousel""#),
        "{html}"
    );
    assert_eq!(
        html.matches(r#"aria-roledescription="slide""#).count(),
        2,
        "{html}"
    );
    assert!(html.contains("scroll-snap-type: x mandatory"), "{html}");
}

#[test]
fn a_message_scroller_hides_its_button_while_pinned() {
    let html = render(|| {
        rsx! {
            MessageScroller {
                MessageScrollerViewport { MessageScrollerContent { MessageScrollerItem { "m" } } }
                MessageScrollerButton {}
            }
        }
    });
    assert!(html.contains("data-active=false"), "{html}");
    assert!(is_pinned(92.0, 400.0, 300.0));
    assert!(!is_pinned(10.0, 400.0, 300.0));
}

#[test]
fn stateful_components_without_overlays_take_no_window_handles() {
    fn app() -> Element {
        rsx! {
            Accordion { AccordionItem { value: "a", AccordionTrigger { "A" } AccordionContent { "x" } } }
            Tabs { default_value: "a", TabsList { TabsTrigger { value: "a", "A" } } TabsContent { value: "a", "x" } }
            ToggleGroup { ToggleGroupItem { value: "a", "A" } }
            RadioGroup { RadioGroupItem { value: "a" } }
            Slider { default_value: vec![10.0] }
            InputOTP { max_length: 2, InputOTPGroup { InputOTPSlot { index: 0 } } }
            ResizablePanelGroup { ResizablePanel { "a" } ResizableHandle {} ResizablePanel { "b" } }
            Carousel { CarouselContent { CarouselItem { "1" } } }
            MessageScroller { MessageScrollerViewport { MessageScrollerItem { "m" } } }
        }
    }
    let before = live_handles();
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    assert_eq!(
        live_handles(),
        before,
        "these listen on their own elements only; a window listener or timer here needs a release test"
    );
    drop(dom);
    assert_eq!(live_handles(), before);
}
