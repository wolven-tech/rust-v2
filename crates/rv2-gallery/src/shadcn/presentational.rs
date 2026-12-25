//! Demos for rv2-shadcn's presentational components.

use dioxus::prelude::*;
use rv2_shadcn::components::alert::*;
use rv2_shadcn::components::aspect_ratio::AspectRatio;
use rv2_shadcn::components::attachment::*;
use rv2_shadcn::components::avatar::*;
use rv2_shadcn::components::badge::*;
use rv2_shadcn::components::breadcrumb::*;
use rv2_shadcn::components::bubble::*;
use rv2_shadcn::components::button::*;
use rv2_shadcn::components::button_group::*;
use rv2_shadcn::components::card::*;
use rv2_shadcn::components::direction::*;
use rv2_shadcn::components::empty::*;
use rv2_shadcn::components::field::*;
use rv2_shadcn::components::input::Input;
use rv2_shadcn::components::input_group::*;
use rv2_shadcn::components::item::*;
use rv2_shadcn::components::kbd::*;
use rv2_shadcn::components::label::Label;
use rv2_shadcn::components::marker::*;
use rv2_shadcn::components::message::*;
use rv2_shadcn::components::native_select::*;
use rv2_shadcn::components::pagination::*;
use rv2_shadcn::components::progress::Progress;
use rv2_shadcn::components::separator::Separator;
use rv2_shadcn::components::skeleton::Skeleton;
use rv2_shadcn::components::spinner::Spinner;
use rv2_shadcn::components::table::*;
use rv2_shadcn::components::textarea::Textarea;
use rv2_shadcn::icons::{CircleAlertIcon, FileIcon, InfoIcon, SearchIcon};

use super::Demo;

pub fn AlertDemo() -> Element {
    rsx! {
        Demo { name: "Alert",
            div { class: "gl-stack",
                Alert {
                    InfoIcon {}
                    AlertTitle { "Your trial ends in 3 days" }
                    AlertDescription { "Add a payment method to keep your workspace." }
                }
                Alert { variant: AlertVariant::Destructive,
                    CircleAlertIcon {}
                    AlertTitle { "Payment failed" }
                    AlertDescription { "Check your card details and try again." }
                }
            }
        }
    }
}

pub fn AspectRatioDemo() -> Element {
    rsx! {
        Demo { name: "AspectRatio",
            div { class: "gl-box",
                AspectRatio { ratio: 16.0 / 9.0,
                    div { class: "gl-canvas", "16 : 9" }
                }
            }
        }
    }
}

pub fn AttachmentDemo() -> Element {
    rsx! {
        Demo { name: "Attachment",
            AttachmentGroup {
                Attachment {
                    AttachmentMedia { FileIcon {} }
                    AttachmentContent {
                        AttachmentTitle { "q3-report.pdf" }
                        AttachmentDescription { "2.4 MB" }
                    }
                }
                Attachment { state: AttachmentState::Uploading,
                    AttachmentMedia { Spinner {} }
                    AttachmentContent {
                        AttachmentTitle { "roadmap.key" }
                        AttachmentDescription { "Uploading…" }
                    }
                }
                Attachment { state: AttachmentState::Error,
                    AttachmentMedia { CircleAlertIcon {} }
                    AttachmentContent {
                        AttachmentTitle { "huge.mov" }
                        AttachmentDescription { "Too large" }
                    }
                }
            }
        }
    }
}

pub fn AvatarDemo() -> Element {
    rsx! {
        Demo { name: "Avatar",
            div { class: "gl-row",
                Avatar { AvatarFallback { "AL" } }
                Avatar { size: AvatarSize::Lg, AvatarFallback { "GH" } }
                AvatarGroup {
                    Avatar { AvatarFallback { "A" } }
                    Avatar { AvatarFallback { "B" } }
                    AvatarGroupCount { "+3" }
                }
            }
        }
    }
}

pub fn BadgeDemo() -> Element {
    rsx! {
        Demo { name: "Badge",
            div { class: "gl-row",
                Badge { "Default" }
                Badge { variant: BadgeVariant::Secondary, "Secondary" }
                Badge { variant: BadgeVariant::Destructive, "Destructive" }
                Badge { variant: BadgeVariant::Outline, "Outline" }
            }
        }
    }
}

pub fn BreadcrumbDemo() -> Element {
    rsx! {
        Demo { name: "Breadcrumb",
            Breadcrumb {
                BreadcrumbList {
                    BreadcrumbItem { BreadcrumbLink { href: "#", "Home" } }
                    BreadcrumbSeparator {}
                    BreadcrumbItem { BreadcrumbEllipsis {} }
                    BreadcrumbSeparator {}
                    BreadcrumbItem { BreadcrumbLink { href: "#", "Components" } }
                    BreadcrumbSeparator {}
                    BreadcrumbItem { BreadcrumbPage { "Breadcrumb" } }
                }
            }
        }
    }
}

pub fn BubbleDemo() -> Element {
    rsx! {
        Demo { name: "Bubble",
            BubbleGroup {
                Bubble { variant: BubbleVariant::Muted, BubbleContent { "Can you send the deck?" } }
                Bubble { align: MessageAlign::End, BubbleContent { "Sent it a minute ago." } }
                Bubble { variant: BubbleVariant::Outline, BubbleContent { "Got it, thanks." } }
            }
        }
    }
}

pub fn ButtonDemo() -> Element {
    rsx! {
        Demo { name: "Button",
            div { class: "gl-row",
                Button { "Default" }
                Button { variant: ButtonVariant::Secondary, "Secondary" }
                Button { variant: ButtonVariant::Outline, "Outline" }
                Button { variant: ButtonVariant::Ghost, "Ghost" }
                Button { variant: ButtonVariant::Destructive, "Delete" }
                Button { variant: ButtonVariant::Link, "Link" }
                Button { size: ButtonSize::Sm, "Small" }
                Button { size: ButtonSize::Lg, "Large" }
                Button { size: ButtonSize::Icon, aria_label: "Search", SearchIcon {} }
                Button { disabled: true, "Disabled" }
            }
        }
    }
}

pub fn ButtonGroupDemo() -> Element {
    rsx! {
        Demo { name: "ButtonGroup",
            div { class: "gl-row",
                ButtonGroup {
                    Button { variant: ButtonVariant::Outline, "Archive" }
                    Button { variant: ButtonVariant::Outline, "Report" }
                    Button { variant: ButtonVariant::Outline, "Snooze" }
                }
                ButtonGroup { orientation: Orientation::Vertical,
                    Button { variant: ButtonVariant::Outline, "Top" }
                    Button { variant: ButtonVariant::Outline, "Bottom" }
                }
                ButtonGroup {
                    ButtonGroupText { "https://" }
                    Input { placeholder: "example.com" }
                }
            }
        }
    }
}

pub fn CardDemo() -> Element {
    rsx! {
        Demo { name: "Card",
            Card {
                CardHeader {
                    CardTitle { "Login to your account" }
                    CardDescription { "Enter your email below to log in." }
                    CardAction { Button { variant: ButtonVariant::Link, "Sign up" } }
                }
                CardContent {
                    FieldGroup {
                        Field {
                            FieldLabel { html_for: "card-email", "Email" }
                            Input { id: "card-email", r#type: "email", placeholder: "m@example.com" }
                        }
                    }
                }
                CardFooter { Button { "Login" } }
            }
        }
    }
}

pub fn DirectionDemo() -> Element {
    rsx! {
        Demo { name: "DirectionProvider",
            DirectionProvider { direction: Direction::Rtl,
                Breadcrumb {
                    BreadcrumbList {
                        BreadcrumbItem { BreadcrumbLink { href: "#", "الرئيسية" } }
                        BreadcrumbSeparator {}
                        BreadcrumbItem { BreadcrumbPage { "المكونات" } }
                    }
                }
            }
        }
    }
}

pub fn EmptyDemo() -> Element {
    rsx! {
        Demo { name: "Empty",
            Empty {
                EmptyHeader {
                    EmptyMedia { variant: EmptyMediaVariant::Icon, FileIcon {} }
                    EmptyTitle { "No projects yet" }
                    EmptyDescription { "Create your first project to get started." }
                }
                EmptyContent { Button { "Create project" } }
            }
        }
    }
}

pub fn FieldDemo() -> Element {
    rsx! {
        Demo { name: "Field",
            FieldSet {
                FieldLegend { "Profile" }
                FieldDescription { "This appears on invoices." }
                FieldGroup {
                    Field {
                        FieldLabel { html_for: "field-name", "Full name" }
                        Input { id: "field-name", placeholder: "Ada Lovelace" }
                        FieldDescription { "As on your ID." }
                    }
                    FieldSeparator { "Or" }
                    Field { invalid: true,
                        FieldLabel { html_for: "field-user", "Username" }
                        Input { id: "field-user", aria_invalid: "true" }
                        FieldError { errors: vec!["That username is taken.".to_string()] }
                    }
                }
            }
        }
    }
}

pub fn InputDemo() -> Element {
    rsx! {
        Demo { name: "Input",
            div { class: "gl-stack",
                Input { r#type: "email", placeholder: "Email" }
                Input { r#type: "file" }
                Input { disabled: true, placeholder: "Disabled" }
            }
        }
    }
}

pub fn InputGroupDemo() -> Element {
    rsx! {
        Demo { name: "InputGroup",
            div { class: "gl-stack",
                InputGroup {
                    InputGroupInput { placeholder: "Search…" }
                    InputGroupAddon { SearchIcon {} }
                    InputGroupAddon { align: InputGroupAlign::InlineEnd, "12 results" }
                }
                InputGroup {
                    InputGroupAddon { InputGroupText { "https://" } }
                    InputGroupInput { placeholder: "example.com" }
                    InputGroupAddon { align: InputGroupAlign::InlineEnd,
                        InputGroupButton { "Copy" }
                    }
                }
            }
        }
    }
}

pub fn ItemDemo() -> Element {
    rsx! {
        Demo { name: "Item",
            ItemGroup {
                Item { variant: ItemVariant::Outline,
                    ItemMedia { variant: ItemMediaVariant::Icon, FileIcon {} }
                    ItemContent {
                        ItemTitle { "Quarterly report" }
                        ItemDescription { "Shared with the finance team yesterday." }
                    }
                    ItemActions { Button { size: ButtonSize::Sm, variant: ButtonVariant::Outline, "Open" } }
                }
                ItemSeparator {}
                Item { size: ItemSize::Sm,
                    ItemContent { ItemTitle { "Your profile is complete" } }
                }
            }
        }
    }
}

pub fn KbdDemo() -> Element {
    rsx! {
        Demo { name: "Kbd",
            div { class: "gl-row",
                KbdGroup { Kbd { "⌘" } Kbd { "K" } }
                Kbd { "Esc" }
            }
        }
    }
}

pub fn LabelDemo() -> Element {
    rsx! {
        Demo { name: "Label",
            div { class: "gl-stack",
                Label { html_for: "label-demo", "Email address" }
                Input { id: "label-demo" }
            }
        }
    }
}

pub fn MarkerDemo() -> Element {
    rsx! {
        Demo { name: "Marker",
            div { class: "gl-stack",
                Marker { MarkerContent { "Ada joined the thread" } }
                Marker { variant: MarkerVariant::Separator, MarkerContent { "Today" } }
                Marker { variant: MarkerVariant::Border, MarkerContent { "Earlier" } }
            }
        }
    }
}

pub fn MessageDemo() -> Element {
    rsx! {
        Demo { name: "Message",
            MessageGroup {
                Message {
                    MessageAvatar { Avatar { AvatarFallback { "AL" } } }
                    MessageContent {
                        MessageHeader { "Ada" }
                        Bubble { variant: BubbleVariant::Muted, BubbleContent { "Draft is ready for review." } }
                    }
                }
                Message { align: MessageAlign::End,
                    MessageContent {
                        Bubble { BubbleContent { "Reading it now." } }
                        MessageFooter { "Seen" }
                    }
                }
            }
        }
    }
}

pub fn NativeSelectDemo() -> Element {
    rsx! {
        Demo { name: "NativeSelect",
            NativeSelect { name: "plan",
                NativeSelectOption { value: "free", "Free" }
                NativeSelectOptGroup { label: "Paid",
                    NativeSelectOption { value: "pro", "Pro" }
                    NativeSelectOption { value: "team", "Team" }
                }
            }
        }
    }
}

pub fn PaginationDemo() -> Element {
    rsx! {
        Demo { name: "Pagination",
            Pagination {
                PaginationContent {
                    PaginationItem { PaginationPrevious { href: "#" } }
                    PaginationItem { PaginationLink { href: "#", "1" } }
                    PaginationItem { PaginationLink { href: "#", is_active: true, "2" } }
                    PaginationItem { PaginationLink { href: "#", "3" } }
                    PaginationItem { PaginationEllipsis {} }
                    PaginationItem { PaginationNext { href: "#" } }
                }
            }
        }
    }
}

pub fn ProgressDemo() -> Element {
    rsx! {
        Demo { name: "Progress",
            div { class: "gl-box", Progress { value: 66.0 } }
        }
    }
}

pub fn SeparatorDemo() -> Element {
    rsx! {
        Demo { name: "Separator",
            div { class: "gl-stack",
                div { "Radix Primitives" }
                Separator {}
                div { class: "gl-row",
                    span { "Blog" }
                    Separator { orientation: Orientation::Vertical }
                    span { "Docs" }
                }
            }
        }
    }
}

pub fn SkeletonDemo() -> Element {
    rsx! {
        Demo { name: "Skeleton",
            div { class: "gl-row",
                Skeleton { style: "width: 48px; height: 48px; border-radius: 9999px;" }
                div { class: "gl-stack",
                    Skeleton { style: "width: 250px; height: 16px;" }
                    Skeleton { style: "width: 200px; height: 16px;" }
                }
            }
        }
    }
}

pub fn SpinnerDemo() -> Element {
    rsx! {
        Demo { name: "Spinner",
            div { class: "gl-row",
                Spinner {}
                Button { disabled: true, Spinner {} "Saving" }
            }
        }
    }
}

pub fn TableDemo() -> Element {
    let rows = [
        ("INV001", "Paid", "$250.00"),
        ("INV002", "Pending", "$150.00"),
        ("INV003", "Unpaid", "$350.00"),
    ];
    rsx! {
        Demo { name: "Table",
            Table {
                TableCaption { "A list of your recent invoices." }
                TableHeader {
                    TableRow {
                        TableHead { "Invoice" }
                        TableHead { "Status" }
                        TableHead { "Amount" }
                    }
                }
                TableBody {
                    for (invoice , status , amount) in rows {
                        TableRow { key: "{invoice}",
                            TableCell { "{invoice}" }
                            TableCell { "{status}" }
                            TableCell { "{amount}" }
                        }
                    }
                }
                TableFooter {
                    TableRow {
                        TableCell { "Total" }
                        TableCell {}
                        TableCell { "$750.00" }
                    }
                }
            }
        }
    }
}

pub fn TextareaDemo() -> Element {
    rsx! {
        Demo { name: "Textarea",
            div { class: "gl-box", Textarea { placeholder: "Type your message here." } }
        }
    }
}
