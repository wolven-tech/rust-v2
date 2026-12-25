//! Demos for rv2-shadcn's overlays and menus.

use dioxus::prelude::*;
use rv2_shadcn::components::alert_dialog::*;
use rv2_shadcn::components::button::{Button, ButtonVariant};
use rv2_shadcn::components::context_menu::*;
use rv2_shadcn::components::dialog::*;
use rv2_shadcn::components::drawer::*;
use rv2_shadcn::components::dropdown_menu::*;
use rv2_shadcn::components::hover_card::*;
use rv2_shadcn::components::input::Input;
use rv2_shadcn::components::label::Label;
use rv2_shadcn::components::menubar::*;
use rv2_shadcn::components::navigation_menu::*;
use rv2_shadcn::components::popover::*;
use rv2_shadcn::components::select::*;
use rv2_shadcn::components::sheet::*;
use rv2_shadcn::components::sonner::{
    ToastKind, Toaster, toast, toast_loading, toast_success, toast_update,
};
use rv2_shadcn::components::tooltip::*;

use super::Demo;

pub fn AlertDialogDemo() -> Element {
    rsx! {
        Demo { name: "AlertDialog",
            AlertDialog {
                AlertDialogTrigger { class: "gl-btn", "Delete account" }
                AlertDialogContent {
                    AlertDialogHeader {
                        AlertDialogTitle { "Are you absolutely sure?" }
                        AlertDialogDescription { "This permanently deletes your account and its data." }
                    }
                    AlertDialogFooter {
                        AlertDialogCancel { "Cancel" }
                        AlertDialogAction { "Continue" }
                    }
                }
            }
        }
    }
}

pub fn ContextMenuDemo() -> Element {
    rsx! {
        Demo { name: "ContextMenu",
            ContextMenu {
                ContextMenuTrigger {
                    div { class: "gl-canvas", style: "display: grid; place-items: center;", "Right click here" }
                }
                ContextMenuContent {
                    ContextMenuItem { inset: true, "Back" ContextMenuShortcut { "⌘[" } }
                    ContextMenuItem { inset: true, disabled: true, "Forward" ContextMenuShortcut { "⌘]" } }
                    ContextMenuItem { inset: true, "Reload" ContextMenuShortcut { "⌘R" } }
                    ContextMenuSeparator {}
                    ContextMenuCheckboxItem { checked: true, "Show bookmarks" }
                    ContextMenuSeparator {}
                    ContextMenuRadioGroup { default_value: "pedro",
                        ContextMenuLabel { inset: true, "People" }
                        ContextMenuRadioItem { value: "pedro", "Pedro Duarte" }
                        ContextMenuRadioItem { value: "colm", "Colm Tuite" }
                    }
                }
            }
        }
    }
}

pub fn DialogDemo() -> Element {
    rsx! {
        Demo { name: "Dialog",
            Dialog {
                DialogTrigger { class: "gl-btn", "Edit profile" }
                DialogContent {
                    DialogHeader {
                        DialogTitle { "Edit profile" }
                        DialogDescription { "Make changes to your profile here. Click save when you're done." }
                    }
                    div { class: "gl-stack",
                        Label { html_for: "dialog-name", "Name" }
                        Input { id: "dialog-name", value: "Pedro Duarte" }
                    }
                    DialogFooter { show_close_button: true, Button { "Save changes" } }
                }
            }
        }
    }
}

pub fn DrawerDemo() -> Element {
    rsx! {
        Demo { name: "Drawer",
            Drawer {
                DrawerTrigger { class: "gl-btn", "Open drawer" }
                DrawerContent {
                    DrawerHeader {
                        DrawerTitle { "Move goal" }
                        DrawerDescription { "Set your daily activity goal. Drag down to dismiss." }
                    }
                    DrawerFooter {
                        Button { "Submit" }
                        DrawerClose { class: "gl-btn", "Cancel" }
                    }
                }
            }
        }
    }
}

pub fn DropdownMenuDemo() -> Element {
    let mut status = use_signal(|| true);
    rsx! {
        Demo { name: "DropdownMenu",
            DropdownMenu {
                DropdownMenuTrigger { class: "gl-btn", "Open" }
                DropdownMenuContent {
                    DropdownMenuLabel { "My account" }
                    DropdownMenuGroup {
                        DropdownMenuItem { text_value: "Profile", "Profile" DropdownMenuShortcut { "⇧⌘P" } }
                        DropdownMenuItem { text_value: "Billing", "Billing" }
                        DropdownMenuItem { text_value: "Settings", "Settings" }
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuCheckboxItem {
                        checked: status(),
                        on_checked_change: move |on| status.set(on),
                        "Status bar"
                    }
                    DropdownMenuSub {
                        DropdownMenuSubTrigger { "Invite users" }
                        DropdownMenuSubContent {
                            DropdownMenuItem { "Email" }
                            DropdownMenuItem { "Message" }
                        }
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuItem { variant: MenuItemVariant::Destructive, "Log out" }
                }
            }
        }
    }
}

pub fn HoverCardDemo() -> Element {
    rsx! {
        Demo { name: "HoverCard",
            HoverCard {
                HoverCardTrigger { href: "#", class: "gl-link", "@nextjs" }
                HoverCardContent {
                    div { class: "gl-stack",
                        strong { "@nextjs" }
                        span { "The React Framework – created and maintained by @vercel." }
                    }
                }
            }
        }
    }
}

pub fn MenubarDemo() -> Element {
    rsx! {
        Demo { name: "Menubar",
            Menubar {
                MenubarMenu {
                    MenubarTrigger { "File" }
                    MenubarContent {
                        MenubarItem { "New tab" MenubarShortcut { "⌘T" } }
                        MenubarItem { "New window" MenubarShortcut { "⌘N" } }
                        MenubarSeparator {}
                        MenubarItem { "Print…" MenubarShortcut { "⌘P" } }
                    }
                }
                MenubarMenu {
                    MenubarTrigger { "Edit" }
                    MenubarContent {
                        MenubarItem { "Undo" MenubarShortcut { "⌘Z" } }
                        MenubarItem { "Redo" MenubarShortcut { "⇧⌘Z" } }
                    }
                }
            }
        }
    }
}

pub fn NavigationMenuDemo() -> Element {
    rsx! {
        Demo { name: "NavigationMenu",
            NavigationMenu {
                NavigationMenuList {
                    NavigationMenuItem {
                        NavigationMenuTrigger { "Getting started" }
                        NavigationMenuContent {
                            ul { class: "gl-stack", style: "width: 320px; list-style: none; margin: 0; padding: 0;",
                                li { NavigationMenuLink { href: "#", "Introduction" } }
                                li { NavigationMenuLink { href: "#", "Installation" } }
                            }
                        }
                    }
                    NavigationMenuItem {
                        NavigationMenuLink { href: "#", "Docs" }
                    }
                }
            }
        }
    }
}

pub fn PopoverDemo() -> Element {
    rsx! {
        Demo { name: "Popover",
            Popover {
                PopoverTrigger { class: "gl-btn", "Open popover" }
                PopoverContent {
                    PopoverHeader {
                        PopoverTitle { "Dimensions" }
                        PopoverDescription { "Set the dimensions for the layer." }
                    }
                    div { class: "gl-stack",
                        Label { html_for: "pop-width", "Width" }
                        Input { id: "pop-width", value: "100%" }
                    }
                }
            }
        }
    }
}

pub fn SelectDemo() -> Element {
    rsx! {
        Demo { name: "Select",
            Select {
                SelectTrigger { SelectValue { placeholder: "Select a fruit" } }
                SelectContent {
                    SelectGroup {
                        SelectLabel { "Fruits" }
                        SelectItem { value: "apple", text_value: "Apple", "Apple" }
                        SelectItem { value: "banana", text_value: "Banana", "Banana" }
                        SelectItem { value: "blueberry", text_value: "Blueberry", "Blueberry" }
                        SelectItem { value: "grapes", text_value: "Grapes", disabled: true, "Grapes" }
                    }
                }
            }
        }
    }
}

pub fn SheetDemo() -> Element {
    rsx! {
        Demo { name: "Sheet",
            Sheet {
                SheetTrigger { class: "gl-btn", "Open sheet" }
                SheetContent {
                    SheetHeader {
                        SheetTitle { "Edit profile" }
                        SheetDescription { "Make changes to your profile here." }
                    }
                    SheetFooter {
                        Button { "Save changes" }
                        SheetClose { class: "gl-btn", "Close" }
                    }
                }
            }
        }
    }
}

pub fn SonnerDemo() -> Element {
    rsx! {
        Demo { name: "Toaster",
            div { class: "gl-row",
                Button { variant: ButtonVariant::Outline, onclick: move |_| { toast("Event has been created"); }, "Show toast" }
                Button {
                    variant: ButtonVariant::Outline,
                    onclick: move |_| { toast_success("Saved"); },
                    "Success"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    onclick: move |_| {
                        let id = toast_loading("Uploading…");
                        toast_update(id, ToastKind::Success, "Uploaded");
                    },
                    "Promise"
                }
            }
            Toaster {}
        }
    }
}

pub fn TooltipDemo() -> Element {
    rsx! {
        Demo { name: "Tooltip",
            TooltipProvider {
                Tooltip {
                    TooltipTrigger { class: "gl-btn", "Hover" }
                    TooltipContent { "Add to library" }
                }
            }
        }
    }
}
