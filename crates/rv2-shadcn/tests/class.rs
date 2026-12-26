//! `cn` drops a base class when the override names the same utility group under
//! the same variant chain, as `tailwind-merge` does, comparing classes with
//! their `sh:` prefix removed so an unprefixed app override wins over the
//! crate's prefixed base.

use rv2_shadcn::class::{cn, group_of, join};

#[test]
fn each_group_lets_an_unprefixed_override_replace_the_prefixed_base() {
    let rows: [(&str, &str, &str); 24] = [
        // spacing
        ("sh:px-4 sh:py-2", "px-2", "sh:py-2 px-2"),
        ("sh:p-4", "p-0", "p-0"),
        ("sh:px-4 sh:py-2", "p-1", "p-1"),
        ("sh:mt-2", "mt-4", "mt-4"),
        // sizing
        ("sh:w-9 sh:h-9", "w-full", "sh:h-9 w-full"),
        ("sh:size-9", "size-4", "size-4"),
        ("sh:max-w-sm", "max-w-lg", "max-w-lg"),
        // colour
        (
            "sh:bg-primary sh:text-primary-foreground",
            "bg-card",
            "sh:text-primary-foreground bg-card",
        ),
        (
            "sh:text-muted-foreground",
            "text-foreground",
            "text-foreground",
        ),
        ("sh:border-input", "border-ring", "border-ring"),
        // typography: size and colour are separate groups
        (
            "sh:text-sm sh:text-muted-foreground",
            "text-lg",
            "sh:text-muted-foreground text-lg",
        ),
        ("sh:font-medium", "font-bold", "font-bold"),
        ("sh:leading-none", "leading-6", "leading-6"),
        // radius
        ("sh:rounded-md", "rounded-full", "rounded-full"),
        // border width is not border colour
        (
            "sh:border sh:border-input",
            "border-2",
            "sh:border-input border-2",
        ),
        // display
        (
            "sh:inline-flex sh:items-center",
            "hidden",
            "sh:items-center hidden",
        ),
        ("sh:flex", "grid", "grid"),
        // position
        ("sh:relative", "absolute", "absolute"),
        // gap
        ("sh:gap-2", "gap-4", "gap-4"),
        ("sh:gap-x-2", "gap-x-1", "gap-x-1"),
        // a prefixed override works the same way
        ("sh:h-9", "sh:h-8", "sh:h-8"),
        // arbitrary values sit in their group
        ("sh:w-9", "w-[120px]", "w-[120px]"),
        // opacity modifiers do not change the group
        ("sh:bg-primary", "bg-primary/90", "bg-primary/90"),
        // important flag keeps the group
        ("sh:h-9", "!h-4", "!h-4"),
    ];
    for (base, over, want) in rows {
        assert_eq!(cn(base, Some(over)), want, "cn({base:?}, {over:?})");
    }
}

#[test]
fn a_different_variant_chain_is_not_a_conflict() {
    assert_eq!(
        cn("sh:hover:bg-primary/90 sh:bg-primary", Some("bg-card")),
        "sh:hover:bg-primary/90 bg-card"
    );
    assert_eq!(
        cn(
            "sh:dark:bg-input/30 sh:bg-transparent",
            Some("dark:bg-card")
        ),
        "sh:bg-transparent dark:bg-card"
    );
    assert_eq!(
        cn("sh:md:flex sh:hidden", Some("md:grid")),
        "sh:hidden md:grid"
    );
    assert_eq!(
        cn(
            "sh:data-[state=open]:bg-accent sh:bg-muted",
            Some("data-[state=open]:bg-card")
        ),
        "sh:bg-muted data-[state=open]:bg-card"
    );
}

#[test]
fn an_override_outside_the_groups_is_appended() {
    assert_eq!(
        cn("sh:inline-flex sh:h-9", Some("col-span-2 shadow-lg")),
        "sh:inline-flex sh:h-9 col-span-2 shadow-lg"
    );
    assert_eq!(group_of("col-span-2"), None);
    assert_eq!(group_of("sh:[&_svg]:size-4"), Some("size"));
}

#[test]
fn no_override_returns_the_base_unchanged() {
    assert_eq!(cn("sh:h-9  sh:px-4", None), "sh:h-9 sh:px-4");
    assert_eq!(cn("sh:h-9", Some("")), "sh:h-9");
}

#[test]
fn join_drops_empty_parts() {
    assert_eq!(join(&["sh:a", "", "sh:b"]), "sh:a sh:b");
}

#[test]
fn text_colour_and_text_size_are_told_apart() {
    assert_eq!(group_of("sh:text-sm"), Some("font-size"));
    assert_eq!(group_of("sh:text-2xl"), Some("font-size"));
    assert_eq!(group_of("sh:text-primary-foreground"), Some("text-color"));
    assert_eq!(group_of("text-[13px]"), Some("font-size"));
    assert_eq!(group_of("sh:text-center"), Some("text-align"));
}
