//! Overlays and menus: open state, placement, the toast queue and the
//! listener and timer handles they release on unmount.

use dioxus::prelude::*;
use rv2_affect::popover::{Rect, Size, place};
use rv2_shadcn::components::alert_dialog::*;
use rv2_shadcn::components::context_menu::*;
use rv2_shadcn::components::dialog::*;
use rv2_shadcn::components::drawer::{Drawer, DrawerContent, DrawerDirection, dismisses};
use rv2_shadcn::components::dropdown_menu::*;
use rv2_shadcn::components::hover_card::*;
use rv2_shadcn::components::menubar::*;
use rv2_shadcn::components::navigation_menu::*;
use rv2_shadcn::components::popover::*;
use rv2_shadcn::components::select::*;
use rv2_shadcn::components::sheet::*;
use rv2_shadcn::components::sonner::{Toast, ToastData, ToastKind, ToastQueue};
use rv2_shadcn::components::tooltip::*;
use rv2_shadcn::dom::live_handles;
use rv2_shadcn::primitives::floating::{Align, Side, style};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn a_closed_dialog_renders_its_frame_but_no_content() {
    let html = render(|| {
        rsx! {
            Dialog {
                DialogTrigger { "Open" }
                DialogContent { DialogTitle { "Title" } }
            }
        }
    });
    assert!(html.contains("<dialog"), "{html}");
    assert!(html.contains(r#"data-state="closed""#), "{html}");
    assert!(html.contains(r#"aria-haspopup="dialog""#), "{html}");
    assert!(!html.contains("Title"), "{html}");
}

#[test]
fn an_open_dialog_renders_overlay_content_and_close_button() {
    let html = render(|| {
        rsx! {
            Dialog { default_open: true,
                DialogContent {
                    DialogTitle { "Title" }
                    DialogDescription { "Body" }
                }
            }
        }
    });
    assert!(html.contains(r#"data-slot="dialog-content""#), "{html}");
    assert!(html.contains(r#"data-slot="dialog-overlay""#), "{html}");
    assert!(html.contains(r#"aria-modal="true""#), "{html}");
    assert!(
        html.contains("sh:bg-overlay/50"),
        "bridged overlay, not a raw hue: {html}"
    );
    assert!(html.contains("Close"), "{html}");
    let title_id = html
        .split(r#"aria-labelledby=""#)
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    assert!(
        html.contains(&format!(r#"id="{title_id}""#)),
        "title wired: {html}"
    );
}

#[test]
fn an_alert_dialog_is_an_alertdialog() {
    let html = render(|| {
        rsx! {
            AlertDialog { default_open: true,
                AlertDialogContent {
                    AlertDialogTitle { "Sure?" }
                    AlertDialogFooter { AlertDialogCancel { "No" } AlertDialogAction { "Yes" } }
                }
            }
        }
    });
    assert!(html.contains(r#"role="alertdialog""#), "{html}");
}

#[test]
fn a_sheet_docks_to_its_side() {
    let html = render(|| {
        rsx! { Sheet { default_open: true, SheetContent { side: SheetSide::Left, "x" } } }
    });
    assert!(html.contains("slide-in-from-left"), "{html}");
}

#[test]
fn a_drawer_dismisses_past_a_quarter_of_its_size() {
    assert!(dismisses(60.0, 200.0));
    assert!(!dismisses(40.0, 200.0));
    assert!(!dismisses(10.0, 0.0));
    assert_eq!(
        DrawerDirection::Bottom.toward_edge((0.0, 10.0), (0.0, 70.0)),
        60.0
    );
    assert_eq!(
        DrawerDirection::Left.toward_edge((50.0, 0.0), (10.0, 0.0)),
        40.0
    );
    let html = render(|| rsx! { Drawer { default_open: true, DrawerContent { "x" } } });
    assert!(
        html.contains(r#"data-vaul-drawer-direction="bottom""#),
        "{html}"
    );
}

#[test]
fn placement_comes_from_rv2_affect_and_hides_until_measured() {
    assert!(style(None).contains("visibility: hidden"));
    let at = place(
        Rect {
            left: 100.0,
            top: 100.0,
            width: 80.0,
            height: 30.0,
        },
        Size {
            width: 200.0,
            height: 100.0,
        },
        Size {
            width: 1024.0,
            height: 768.0,
        },
        Side::Bottom,
        Align::Start,
        4.0,
        false,
    );
    let css = style(Some(at));
    assert!(css.contains("position: fixed"), "{css}");
    assert!(css.contains(&format!("top: {}px", at.top)), "{css}");
    assert!(
        css.contains("visibility: visible"),
        "a placed panel must undo the hidden style explicitly: {css}"
    );
    let flipped = place(
        Rect {
            left: 100.0,
            top: 740.0,
            width: 80.0,
            height: 20.0,
        },
        Size {
            width: 200.0,
            height: 100.0,
        },
        Size {
            width: 1024.0,
            height: 768.0,
        },
        Side::Bottom,
        Align::Start,
        4.0,
        false,
    );
    assert_eq!(
        flipped.side,
        Side::Top,
        "flip_side turns it over near the bottom"
    );
}

#[test]
fn an_open_popover_is_placed_and_labelled() {
    let html = render(|| {
        rsx! { Popover { default_open: true, PopoverTrigger { "Open" } PopoverContent { "Panel" } } }
    });
    assert!(html.contains("aria-expanded=true"), "{html}");
    assert!(html.contains(r#"data-side="bottom""#), "{html}");
    assert!(
        html.contains("visibility: hidden"),
        "not measured off-wasm: {html}"
    );
}

#[test]
fn an_open_dropdown_menu_is_a_menu_of_items() {
    let html = render(|| {
        rsx! {
            DropdownMenu { default_open: true,
                DropdownMenuTrigger { "Open" }
                DropdownMenuContent {
                    DropdownMenuItem { "One" }
                    DropdownMenuCheckboxItem { checked: true, "Two" }
                    DropdownMenuRadioGroup { default_value: "a",
                        DropdownMenuRadioItem { value: "a", "A" }
                        DropdownMenuRadioItem { value: "b", "B" }
                    }
                }
            }
        }
    });
    assert!(html.contains(r#"role="menu""#), "{html}");
    assert!(html.contains(r#"role="menuitem""#), "{html}");
    assert!(html.contains(r#"role="menuitemcheckbox""#), "{html}");
    assert_eq!(html.matches(r#"role="menuitemradio""#).count(), 2, "{html}");
    assert_eq!(html.matches("aria-checked=true").count(), 2, "{html}");
}

#[test]
fn a_select_shows_its_chosen_label() {
    let html = render(|| {
        rsx! {
            Select { default_value: "b",
                SelectTrigger { SelectValue { placeholder: "Pick" } }
                SelectContent {
                    SelectItem { value: "a", text_value: "Apple", "Apple" }
                    SelectItem { value: "b", text_value: "Banana", "Banana" }
                }
            }
        }
    });
    assert!(html.contains(r#"role="combobox""#), "{html}");
    assert!(html.contains(r#"role="listbox""#), "{html}");
    assert_eq!(html.matches("aria-selected=true").count(), 1, "{html}");
}

#[test]
fn the_toast_queue_pushes_updates_and_dismisses() {
    let mut queue = ToastQueue::default();
    let a = queue.push(ToastKind::Default, "a", None);
    let b = queue.push(ToastKind::Loading, "b", None);
    let c = queue.push(ToastKind::Error, "c", Some("why".into()));
    let newest: Vec<u64> = queue.visible(2).iter().map(|toast| toast.id).collect();
    assert_eq!(newest, vec![c, b]);
    assert!(queue.update(b, ToastKind::Success, "done"));
    assert_eq!(queue.toasts[1].kind, ToastKind::Success);
    assert!(queue.dismiss(a));
    assert!(!queue.dismiss(a));
    assert_eq!(queue.toasts.len(), 2);
}

#[test]
fn a_toast_holds_one_timer_and_releases_it_on_unmount() {
    fn app() -> Element {
        rsx! {
            Toast { data: ToastData { id: 1, kind: ToastKind::Success, title: "Saved".into(), description: None, duration: 4000 } }
            Toast { data: ToastData { id: 2, kind: ToastKind::Loading, title: "Wait".into(), description: None, duration: 4000 } }
        }
    }
    let before = live_handles();
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    assert_eq!(live_handles(), before + 1, "a loading toast has no timer");
    drop(dom);
    assert_eq!(live_handles(), before);
}

#[test]
fn open_overlays_release_their_listeners_on_unmount() {
    fn app() -> Element {
        rsx! {
            Popover { default_open: true, PopoverTrigger { "p" } PopoverContent { "x" } }
            Tooltip { default_open: true, TooltipTrigger { "t" } TooltipContent { "x" } }
            HoverCard { default_open: true, HoverCardTrigger { "h" } HoverCardContent { "x" } }
            DropdownMenu { default_open: true, DropdownMenuTrigger { "d" } DropdownMenuContent { DropdownMenuItem { "i" } } }
            Select { open: Some(true), SelectTrigger { SelectValue {} } SelectContent { SelectItem { value: "a", "A" } } }
            ContextMenu { open: Some(true), ContextMenuTrigger { "c" } ContextMenuContent { ContextMenuItem { "i" } } }
            Menubar { MenubarMenu { MenubarTrigger { "m" } MenubarContent { MenubarItem { "i" } } } }
            NavigationMenu { NavigationMenuList { NavigationMenuItem { NavigationMenuTrigger { "n" } NavigationMenuContent { "x" } } } }
        }
    }
    let before = live_handles();
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    assert!(
        live_handles() > before,
        "open overlays listen for scroll and resize"
    );
    drop(dom);
    assert_eq!(live_handles(), before);
}
