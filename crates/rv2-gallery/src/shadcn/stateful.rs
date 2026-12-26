//! Demos for rv2-shadcn's stateful inline components.

use dioxus::prelude::*;
use rv2_shadcn::components::accordion::*;
use rv2_shadcn::components::button::{Button, ButtonVariant};
use rv2_shadcn::components::card::{Card, CardContent};
use rv2_shadcn::components::carousel::*;
use rv2_shadcn::components::checkbox::*;
use rv2_shadcn::components::collapsible::*;
use rv2_shadcn::components::form::*;
use rv2_shadcn::components::input::Input;
use rv2_shadcn::components::input_otp::*;
use rv2_shadcn::components::label::Label;
use rv2_shadcn::components::message_scroller::*;
use rv2_shadcn::components::radio_group::*;
use rv2_shadcn::components::resizable::*;
use rv2_shadcn::components::scroll_area::*;
use rv2_shadcn::components::slider::Slider;
use rv2_shadcn::components::switch::Switch;
use rv2_shadcn::components::tabs::*;
use rv2_shadcn::components::toggle::*;
use rv2_shadcn::components::toggle_group::*;
use rv2_shadcn::icons::ChevronsUpDownIcon;

use super::Demo;

pub fn AccordionDemo() -> Element {
    rsx! {
        Demo { name: "Accordion",
            Accordion { collapsible: true, default_value: vec!["item-1".to_string()],
                AccordionItem { value: "item-1",
                    AccordionTrigger { "Product information" }
                    AccordionContent { "Our flagship product combines cutting-edge technology with sleek design." }
                }
                AccordionItem { value: "item-2",
                    AccordionTrigger { "Shipping details" }
                    AccordionContent { "We offer worldwide shipping through trusted courier partners." }
                }
                AccordionItem { value: "item-3",
                    AccordionTrigger { "Return policy" }
                    AccordionContent { "We stand behind our products with a 30-day return policy." }
                }
            }
        }
    }
}

pub fn CarouselDemo() -> Element {
    rsx! {
        Demo { name: "Carousel",
            div { class: "gl-box", style: "padding: 0 48px;",
                Carousel {
                    CarouselContent {
                        for n in 1..=5 {
                            CarouselItem { key: "{n}",
                                Card {
                                    CardContent {
                                        div { class: "gl-canvas", style: "display: grid; place-items: center; font-size: 32px;", "{n}" }
                                    }
                                }
                            }
                        }
                    }
                    CarouselPrevious {}
                    CarouselNext {}
                }
            }
        }
    }
}

pub fn CheckboxDemo() -> Element {
    rsx! {
        Demo { name: "Checkbox",
            div { class: "gl-stack",
                div { class: "gl-row",
                    Checkbox { id: "terms" }
                    Label { html_for: "terms", "Accept terms and conditions" }
                }
                div { class: "gl-row",
                    Checkbox { id: "mixed", default_checked: CheckedState::Indeterminate }
                    Label { html_for: "mixed", "Some items selected" }
                }
                div { class: "gl-row",
                    Checkbox { id: "off", disabled: true }
                    Label { html_for: "off", "Disabled" }
                }
            }
        }
    }
}

pub fn CollapsibleDemo() -> Element {
    rsx! {
        Demo { name: "Collapsible",
            Collapsible {
                div { class: "gl-row",
                    span { "@peduarte starred 3 repositories" }
                    CollapsibleTrigger { aria_label: "Toggle", ChevronsUpDownIcon {} }
                }
                div { class: "gl-page-row", "@radix-ui/primitives" }
                CollapsibleContent {
                    div { class: "gl-page-row", "@radix-ui/colors" }
                    div { class: "gl-page-row", "@stitches/react" }
                }
            }
        }
    }
}

pub fn FormDemo() -> Element {
    let mut username = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    rsx! {
        Demo { name: "Form",
            Form {
                onsubmit: move |_| {
                    if username().chars().count() < 2 {
                        error.set(Some("Username must be at least 2 characters.".to_string()));
                    } else {
                        error.set(None);
                    }
                },
                div { class: "gl-stack",
                    FormField { name: "username", error: error(),
                        FormItem {
                            FormLabel { "Username" }
                            FormControl {
                                Input {
                                    placeholder: "shadcn",
                                    value: username(),
                                    oninput: move |event: FormEvent| username.set(event.value()),
                                }
                            }
                            FormDescription { "This is your public display name." }
                            FormMessage {}
                        }
                    }
                    Button { r#type: "submit", "Submit" }
                }
            }
        }
    }
}

pub fn InputOtpDemo() -> Element {
    rsx! {
        Demo { name: "InputOTP",
            InputOTP { max_length: 6,
                InputOTPGroup {
                    InputOTPSlot { index: 0 }
                    InputOTPSlot { index: 1 }
                    InputOTPSlot { index: 2 }
                }
                InputOTPSeparator {}
                InputOTPGroup {
                    InputOTPSlot { index: 3 }
                    InputOTPSlot { index: 4 }
                    InputOTPSlot { index: 5 }
                }
            }
        }
    }
}

pub fn MessageScrollerDemo() -> Element {
    let mut count = use_signal(|| 6usize);
    rsx! {
        Demo { name: "MessageScroller",
            div { class: "gl-stack",
                div { style: "height: 240px; border-radius: 8px; overflow: hidden;",
                    MessageScroller {
                        MessageScrollerViewport {
                            MessageScrollerContent {
                                for n in 1..=count() {
                                    MessageScrollerItem { key: "{n}", div { class: "gl-page-row", "Message {n}" } }
                                }
                            }
                        }
                        MessageScrollerButton {}
                    }
                }
                Button { variant: ButtonVariant::Outline, onclick: move |_| count += 1, "Add a message" }
            }
        }
    }
}

pub fn RadioGroupDemo() -> Element {
    rsx! {
        Demo { name: "RadioGroup",
            RadioGroup { default_value: "comfortable",
                for (value , label) in [("default", "Default"), ("comfortable", "Comfortable"), ("compact", "Compact")] {
                    div { key: "{value}", class: "gl-row",
                        RadioGroupItem { value, id: "rg-{value}" }
                        Label { html_for: "rg-{value}", "{label}" }
                    }
                }
            }
        }
    }
}

pub fn ResizableDemo() -> Element {
    rsx! {
        Demo { name: "ResizablePanelGroup",
            div { class: "gl-box", style: "height: 200px; border: 1px solid #0000001a; border-radius: 8px;",
                ResizablePanelGroup {
                    ResizablePanel { default_size: 50.0,
                        div { style: "display: grid; place-items: center; height: 100%;", "One" }
                    }
                    ResizableHandle { with_handle: true }
                    ResizablePanel { default_size: 50.0,
                        ResizablePanelGroup { orientation: Orientation::Vertical,
                            ResizablePanel { default_size: 25.0,
                                div { style: "display: grid; place-items: center; height: 100%;", "Two" }
                            }
                            ResizableHandle {}
                            ResizablePanel { default_size: 75.0,
                                div { style: "display: grid; place-items: center; height: 100%;", "Three" }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn ScrollAreaDemo() -> Element {
    rsx! {
        Demo { name: "ScrollArea",
            div { style: "height: 200px; width: 200px; border: 1px solid #0000001a; border-radius: 6px;",
                ScrollArea { style: "height: 100%;",
                    div { style: "padding: 12px;",
                        for n in (1..=40).rev() {
                            div { key: "{n}", class: "gl-tag", "v1.2.0-beta.{n}" }
                        }
                    }
                }
            }
        }
    }
}

pub fn SliderDemo() -> Element {
    rsx! {
        Demo { name: "Slider",
            div { class: "gl-stack",
                Slider { default_value: vec![50.0], max: 100.0, step: 1.0 }
                Slider { default_value: vec![25.0, 75.0] }
            }
        }
    }
}

pub fn SwitchDemo() -> Element {
    rsx! {
        Demo { name: "Switch",
            div { class: "gl-row",
                Switch { id: "airplane" }
                Label { html_for: "airplane", "Airplane mode" }
            }
        }
    }
}

pub fn TabsDemo() -> Element {
    rsx! {
        Demo { name: "Tabs",
            Tabs { default_value: "account",
                TabsList {
                    TabsTrigger { value: "account", "Account" }
                    TabsTrigger { value: "password", "Password" }
                }
                TabsContent { value: "account", "Make changes to your account here." }
                TabsContent { value: "password", "Change your password here." }
            }
        }
    }
}

pub fn ToggleDemo() -> Element {
    rsx! {
        Demo { name: "Toggle",
            div { class: "gl-row",
                Toggle { aria_label: "Toggle bold", "B" }
                Toggle { variant: ToggleVariant::Outline, aria_label: "Toggle italic", "I" }
            }
        }
    }
}

pub fn ToggleGroupDemo() -> Element {
    rsx! {
        Demo { name: "ToggleGroup",
            div { class: "gl-stack",
                ToggleGroup { r#type: ToggleGroupType::Multiple, variant: ToggleVariant::Outline,
                    ToggleGroupItem { value: "bold", aria_label: "Bold", "B" }
                    ToggleGroupItem { value: "italic", aria_label: "Italic", "I" }
                    ToggleGroupItem { value: "underline", aria_label: "Underline", "U" }
                }
                ToggleGroup { default_value: vec!["center".to_string()], spacing: 2,
                    ToggleGroupItem { value: "left", "Left" }
                    ToggleGroupItem { value: "center", "Center" }
                    ToggleGroupItem { value: "right", "Right" }
                }
            }
        }
    }
}
