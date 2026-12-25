//! Server-rendered markup of the presentational components: roles, ARIA,
//! the `data-*` contract shadcn's classes key off, and variant classes.

use dioxus::prelude::*;
use rv2_shadcn::components::alert::{Alert, AlertDescription, AlertTitle, AlertVariant};
use rv2_shadcn::components::aspect_ratio::AspectRatio;
use rv2_shadcn::components::attachment::{Attachment, AttachmentState, AttachmentTitle};
use rv2_shadcn::components::avatar::{Avatar, AvatarFallback, AvatarImage, AvatarSize};
use rv2_shadcn::components::badge::{Badge, BadgeVariant};
use rv2_shadcn::components::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use rv2_shadcn::components::bubble::{Bubble, BubbleContent, BubbleVariant, MessageAlign};
use rv2_shadcn::components::button::{Button, ButtonSize, ButtonVariant};
use rv2_shadcn::components::button_group::{ButtonGroup, ButtonGroupSeparator, Orientation};
use rv2_shadcn::components::card::{Card, CardContent, CardHeader, CardTitle};
use rv2_shadcn::components::direction::{Direction, DirectionProvider};
use rv2_shadcn::components::empty::{Empty, EmptyMedia, EmptyMediaVariant, EmptyTitle};
use rv2_shadcn::components::field::{Field, FieldError, FieldLabel, FieldSeparator};
use rv2_shadcn::components::input::Input;
use rv2_shadcn::components::input_group::{
    InputGroup, InputGroupAddon, InputGroupAlign, InputGroupInput,
};
use rv2_shadcn::components::item::{Item, ItemContent, ItemTitle};
use rv2_shadcn::components::kbd::Kbd;
use rv2_shadcn::components::label::Label;
use rv2_shadcn::components::marker::{Marker, MarkerVariant};
use rv2_shadcn::components::message::Message;
use rv2_shadcn::components::native_select::{NativeSelect, NativeSelectOption};
use rv2_shadcn::components::pagination::{
    Pagination, PaginationContent, PaginationItem, PaginationLink,
};
use rv2_shadcn::components::progress::Progress;
use rv2_shadcn::components::separator::Separator;
use rv2_shadcn::components::skeleton::Skeleton;
use rv2_shadcn::components::spinner::Spinner;
use rv2_shadcn::components::table::{Table, TableBody, TableCell, TableRow};
use rv2_shadcn::components::textarea::Textarea;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn a_button_carries_its_variant_size_and_prefixed_classes() {
    let html = render(|| {
        rsx! { Button { variant: ButtonVariant::Destructive, size: ButtonSize::Sm, "Delete" } }
    });
    assert!(html.contains("<button"), "{html}");
    assert!(html.contains(r#"data-slot="button""#), "{html}");
    assert!(html.contains(r#"data-variant="destructive""#), "{html}");
    assert!(html.contains(r#"data-size="sm""#), "{html}");
    assert!(html.contains(r#"type="button""#), "{html}");
    assert!(html.contains("sh:bg-destructive"), "{html}");
    assert!(html.contains("sh:h-8"), "{html}");
    assert!(
        html.contains("sh:text-primary-foreground"),
        "bridged, not a raw hue: {html}"
    );
}

#[test]
fn an_app_override_replaces_the_conflicting_base_class() {
    let html = render(|| rsx! { Button { class: "w-full h-12", "Go" } });
    assert!(html.contains("w-full"), "{html}");
    assert!(html.contains("h-12"), "{html}");
    assert!(!html.contains("sh:h-9"), "{html}");
}

#[test]
fn a_button_with_href_is_a_link() {
    let html = render(|| rsx! { Button { href: "/docs", variant: ButtonVariant::Link, "Docs" } });
    assert!(html.contains(r#"<a data-slot="button""#), "{html}");
    assert!(html.contains(r#"href="/docs""#), "{html}");
}

#[test]
fn an_alert_is_a_role_alert_with_slots() {
    let html = render(|| {
        rsx! {
            Alert { variant: AlertVariant::Destructive,
                AlertTitle { "Heads up" }
                AlertDescription { "Something failed." }
            }
        }
    });
    assert!(html.contains(r#"role="alert""#), "{html}");
    assert!(html.contains(r#"data-slot="alert-title""#), "{html}");
    assert!(html.contains("sh:text-destructive"), "{html}");
}

#[test]
fn an_aspect_ratio_pads_to_its_ratio() {
    let html = render(|| rsx! { AspectRatio { ratio: 2.0, "x" } });
    assert!(html.contains("padding-bottom: 50%"), "{html}");
}

#[test]
fn an_avatar_shows_its_fallback_until_the_image_loads() {
    let html = render(|| {
        rsx! {
            Avatar { size: AvatarSize::Lg,
                AvatarImage { src: "/a.png", alt: "Ada" }
                AvatarFallback { "AL" }
            }
        }
    });
    assert!(html.contains(r#"data-size="lg""#), "{html}");
    assert!(html.contains("hidden"), "image hidden before load: {html}");
    assert!(html.contains(r#"data-slot="avatar-fallback""#), "{html}");
    assert!(html.contains("AL"), "{html}");
}

#[test]
fn a_badge_with_href_is_a_link_and_variants_set_data() {
    let html = render(|| {
        rsx! {
            Badge { variant: BadgeVariant::Outline, "New" }
            Badge { href: "/x", "Link" }
        }
    });
    assert!(
        html.contains(r#"<span data-slot="badge" data-variant="outline""#),
        "{html}"
    );
    assert!(html.contains(r#"<a data-slot="badge""#), "{html}");
}

#[test]
fn a_breadcrumb_marks_the_current_page_and_hides_separators() {
    let html = render(|| {
        rsx! {
            Breadcrumb {
                BreadcrumbList {
                    BreadcrumbItem { BreadcrumbLink { href: "/", "Home" } }
                    BreadcrumbSeparator {}
                    BreadcrumbItem { BreadcrumbPage { "Docs" } }
                }
            }
        }
    });
    assert!(html.contains(r#"aria-label="breadcrumb""#), "{html}");
    assert!(html.contains(r#"aria-current="page""#), "{html}");
    assert!(html.contains(r#"role="presentation""#), "{html}");
    assert!(html.contains("<svg"), "default chevron: {html}");
}

#[test]
fn a_bubble_sets_variant_and_align() {
    let html = render(|| {
        rsx! { Bubble { variant: BubbleVariant::Muted, align: MessageAlign::End, BubbleContent { "hi" } } }
    });
    assert!(html.contains(r#"data-variant="muted""#), "{html}");
    assert!(html.contains(r#"data-align="end""#), "{html}");
}

#[test]
fn a_button_group_is_a_group_with_orientation() {
    let html = render(|| {
        rsx! {
            ButtonGroup { orientation: Orientation::Vertical,
                Button { "A" }
                ButtonGroupSeparator {}
                Button { "B" }
            }
        }
    });
    assert!(html.contains(r#"role="group""#), "{html}");
    assert!(html.contains(r#"data-orientation="vertical""#), "{html}");
}

#[test]
fn a_card_renders_its_slots() {
    let html = render(|| {
        rsx! { Card { CardHeader { CardTitle { "Title" } } CardContent { "Body" } } }
    });
    for slot in ["card", "card-header", "card-title", "card-content"] {
        assert!(
            html.contains(&format!(r#"data-slot="{slot}""#)),
            "{slot}: {html}"
        );
    }
}

#[test]
fn a_direction_provider_sets_dir() {
    let html = render(|| rsx! { DirectionProvider { direction: Direction::Rtl, "x" } });
    assert!(html.contains(r#"dir="rtl""#), "{html}");
}

#[test]
fn an_empty_state_renders_icon_media() {
    let html = render(|| {
        rsx! { Empty { EmptyMedia { variant: EmptyMediaVariant::Icon } EmptyTitle { "Nothing" } } }
    });
    assert!(html.contains(r#"data-variant="icon""#), "{html}");
    assert!(html.contains("sh:size-10"), "{html}");
}

#[test]
fn a_field_error_lists_distinct_errors_and_hides_when_empty() {
    let html = render(|| {
        rsx! {
            Field { invalid: true,
                FieldLabel { html_for: "email", "Email" }
                FieldError { errors: vec!["Required".into(), "Required".into(), "Too short".into()] }
            }
            FieldError {}
        }
    });
    assert!(html.contains(r#"data-invalid="true""#), "{html}");
    assert!(html.contains(r#"for="email""#), "{html}");
    assert_eq!(html.matches("<li>").count(), 2, "{html}");
    assert_eq!(
        html.matches(r#"data-slot="field-error""#).count(),
        1,
        "{html}"
    );
}

#[test]
fn a_field_separator_shows_its_content() {
    let html = render(|| rsx! { FieldSeparator { "Or" } });
    assert!(html.contains("data-content=true"), "{html}");
    assert!(html.contains("Or"), "{html}");
}

#[test]
fn an_input_and_textarea_render_their_attributes() {
    let html = render(|| {
        rsx! {
            Input { r#type: "email", name: "email", placeholder: "you@example.com" }
            Textarea { name: "notes" }
        }
    });
    assert!(html.contains(r#"type="email""#), "{html}");
    assert!(html.contains(r#"name="email""#), "{html}");
    assert!(html.contains(r#"data-slot="textarea""#), "{html}");
}

#[test]
fn an_input_group_ties_its_control_to_an_id() {
    let html = render(|| {
        rsx! {
            InputGroup {
                InputGroupInput { placeholder: "Search" }
                InputGroupAddon { align: InputGroupAlign::InlineEnd, "⌘K" }
            }
        }
    });
    assert!(
        html.contains(r#"data-slot="input-group-control""#),
        "{html}"
    );
    assert!(html.contains("-control\""), "control id: {html}");
    assert!(html.contains(r#"data-align="inline-end""#), "{html}");
}

#[test]
fn an_item_with_href_is_a_link() {
    let html = render(|| rsx! { Item { href: "/p", ItemContent { ItemTitle { "Row" } } } });
    assert!(html.contains(r#"<a data-slot="item""#), "{html}");
}

#[test]
fn kbd_label_marker_message_and_skeleton_render() {
    let html = render(|| {
        rsx! {
            Kbd { "⌘" }
            Label { html_for: "x", "Name" }
            Marker { variant: MarkerVariant::Separator, "Today" }
            Message { "m" }
            Skeleton { class: "h-4 w-20" }
        }
    });
    assert!(html.contains("<kbd"), "{html}");
    assert!(html.contains(r#"for="x""#), "{html}");
    assert!(html.contains(r#"data-variant="separator""#), "{html}");
    assert!(html.contains(r#"data-align="start""#), "{html}");
    assert!(html.contains("sh:animate-pulse"), "{html}");
}

#[test]
fn a_native_select_renders_its_options() {
    let html = render(|| {
        rsx! {
            NativeSelect { name: "plan",
                NativeSelectOption { value: "a", "A" }
                NativeSelectOption { value: "b", "B" }
            }
        }
    });
    assert!(html.contains("<select"), "{html}");
    assert_eq!(html.matches("<option").count(), 2, "{html}");
}

#[test]
fn pagination_marks_the_active_page() {
    let html = render(|| {
        rsx! {
            Pagination {
                PaginationContent {
                    PaginationItem { PaginationLink { href: "#1", "1" } }
                    PaginationItem { PaginationLink { href: "#2", is_active: true, "2" } }
                }
            }
        }
    });
    assert!(html.contains(r#"aria-label="pagination""#), "{html}");
    assert_eq!(html.matches(r#"aria-current="page""#).count(), 1, "{html}");
}

#[test]
fn progress_reports_its_value_and_offsets_the_indicator() {
    let html = render(|| rsx! { Progress { value: 40.0 } });
    assert!(html.contains(r#"role="progressbar""#), "{html}");
    assert!(html.contains(r#"aria-valuenow="40""#), "{html}");
    assert!(html.contains(r#"data-state="loading""#), "{html}");
    assert!(html.contains("translateX(-60%)"), "{html}");
}

#[test]
fn a_separator_is_decorative_unless_told_otherwise() {
    let html = render(|| {
        rsx! {
            Separator {}
            Separator { orientation: Orientation::Vertical, decorative: false }
        }
    });
    assert!(html.contains(r#"role="none""#), "{html}");
    assert!(html.contains(r#"role="separator""#), "{html}");
    assert!(html.contains(r#"aria-orientation="vertical""#), "{html}");
}

#[test]
fn a_spinner_is_a_status() {
    let html = render(|| rsx! { Spinner {} });
    assert!(html.contains(r#"role="status""#), "{html}");
    assert!(html.contains("sh:animate-spin"), "{html}");
}

#[test]
fn a_table_sits_in_a_scroll_container() {
    let html = render(|| rsx! { Table { TableBody { TableRow { TableCell { "c" } } } } });
    assert!(html.contains(r#"data-slot="table-container""#), "{html}");
    assert!(html.contains("<td"), "{html}");
}

#[test]
fn an_attachment_sets_its_state() {
    let html = render(|| {
        rsx! { Attachment { state: AttachmentState::Uploading, AttachmentTitle { "a.pdf" } } }
    });
    assert!(html.contains(r#"data-state="uploading""#), "{html}");
    assert!(html.contains(r#"data-orientation="horizontal""#), "{html}");
}
