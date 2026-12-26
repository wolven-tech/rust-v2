//! shadcn's `avatar` (Radix Avatar).
//!
//! The image stays hidden until it loads; until then, or when it fails, the
//! fallback shows. Radix preloads the image in JS and mounts it only once
//! loaded; here the `<img>` is in the DOM from the start, `hidden`.

use dioxus::prelude::*;

use crate::class::merge;

/// `size` of [`Avatar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AvatarSize {
    #[default]
    Default,
    Sm,
    Lg,
}

impl AvatarSize {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
            Self::Lg => "lg",
        }
    }
}

/// Where the avatar's image is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageStatus {
    #[default]
    Loading,
    Loaded,
    Error,
}

/// A person's picture in a circle, with a fallback while it loads or fails.
#[component]
pub fn Avatar(
    #[props(default)] size: AvatarSize,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    use_context_provider(|| Signal::new(ImageStatus::Loading));
    rsx! {
        span {
            "data-slot": "avatar",
            "data-size": size.as_str(),
            class: merge(
                "sh:group/avatar sh:relative sh:flex sh:size-8 sh:shrink-0 sh:overflow-hidden sh:rounded-full sh:select-none sh:data-[size=lg]:size-10 sh:data-[size=sm]:size-6",
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// The avatar's picture, shown once it has loaded.
#[component]
pub fn AvatarImage(
    src: String,
    #[props(default)] alt: String,
    #[props(default)] class: Option<String>,
) -> Element {
    let mut status = use_context::<Signal<ImageStatus>>();
    rsx! {
        img {
            "data-slot": "avatar-image",
            src,
            alt,
            hidden: status() != ImageStatus::Loaded,
            class: merge("sh:aspect-square sh:size-full", &class),
            onload: move |_| status.set(ImageStatus::Loaded),
            onerror: move |_| status.set(ImageStatus::Error),
        }
    }
}

/// What the avatar shows until its picture loads, usually initials.
#[component]
pub fn AvatarFallback(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let status = try_use_context::<Signal<ImageStatus>>();
    if status.is_some_and(|status| status() == ImageStatus::Loaded) {
        return rsx! {};
    }
    rsx! {
        span {
            "data-slot": "avatar-fallback",
            class: merge(
                "sh:flex sh:size-full sh:items-center sh:justify-center sh:rounded-full sh:bg-muted sh:text-sm sh:text-muted-foreground sh:group-data-[size=sm]/avatar:text-xs",
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// A small status dot on the avatar's corner.
#[component]
pub fn AvatarBadge(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        span {
            "data-slot": "avatar-badge",
            class: merge(
                "sh:absolute sh:right-0 sh:bottom-0 sh:z-10 sh:inline-flex sh:items-center sh:justify-center sh:rounded-full sh:bg-primary sh:text-primary-foreground sh:ring-2 sh:ring-background sh:select-none sh:group-data-[size=sm]/avatar:size-2 sh:group-data-[size=sm]/avatar:[&>svg]:hidden sh:group-data-[size=default]/avatar:size-2.5 sh:group-data-[size=default]/avatar:[&>svg]:size-2 sh:group-data-[size=lg]/avatar:size-3 sh:group-data-[size=lg]/avatar:[&>svg]:size-2",
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// A row of overlapping avatars.
#[component]
pub fn AvatarGroup(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "avatar-group",
            class: merge(
                "sh:group/avatar-group sh:flex sh:-space-x-2 sh:*:data-[slot=avatar]:ring-2 sh:*:data-[slot=avatar]:ring-background",
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// The "+N" chip at the end of an avatar group.
#[component]
pub fn AvatarGroupCount(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "avatar-group-count",
            class: merge(
                "sh:relative sh:flex sh:size-8 sh:shrink-0 sh:items-center sh:justify-center sh:rounded-full sh:bg-muted sh:text-sm sh:text-muted-foreground sh:ring-2 sh:ring-background sh:group-has-data-[size=lg]/avatar-group:size-10 sh:group-has-data-[size=sm]/avatar-group:size-6 sh:[&>svg]:size-4 sh:group-has-data-[size=lg]/avatar-group:[&>svg]:size-5 sh:group-has-data-[size=sm]/avatar-group:[&>svg]:size-3",
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}
