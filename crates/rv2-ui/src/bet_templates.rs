use dioxus::prelude::*;

use crate::{
    Card, CompareRow, CompareTable, Container, Grid, Heading, Hero, Section, Step, StepList, Text,
    TextLink,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArticleSection {
    pub heading: String,
    pub paragraphs: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectoryEntry {
    pub title: String,
    pub description: String,
    pub href: String,
}

fn safe_destination(href: &str) -> bool {
    if href.starts_with('/') {
        return !href.starts_with("//")
            && !href.contains('\\')
            && !href.chars().any(char::is_control);
    }
    url::Url::parse(href).is_ok_and(|url| {
        url.scheme() == "https"
            && url.host_str().is_some()
            && url.username().is_empty()
            && url.password().is_none()
    })
}

/// A guide with optional product-owned advertising and partner placements.
#[component]
pub fn ArticleTemplate(
    title: String,
    summary: String,
    sections: Vec<ArticleSection>,
    /// The title's heading level; a page that shows several templates under
    /// its own `h1` passes 2. Headings inside the template sit one below it.
    #[props(default = 1)]
    level: u8,
    #[props(default)] ad: Option<Element>,
    #[props(default)] affiliate: Option<Element>,
) -> Element {
    rsx! {
        Section { Container {
            Heading { level, "{title}" }
            Text { "{summary}" }
            for section in sections {
                section {
                    Heading { level: level + 1, "{section.heading}" }
                    for paragraph in section.paragraphs { Text { "{paragraph}" } }
                }
            }
            if let Some(ad) = ad { {ad} }
            if let Some(affiliate) = affiliate { {affiliate} }
        } }
    }
}

/// A directory or marketplace discovery page; the product owns its entries.
#[component]
pub fn DirectoryTemplate(
    title: String,
    summary: String,
    entries: Vec<DirectoryEntry>,
    /// The title's heading level; a page that shows several templates under
    /// its own `h1` passes 2. Headings inside the template sit one below it.
    #[props(default = 1)]
    level: u8,
) -> Element {
    rsx! {
        Section { Container {
            Heading { level, "{title}" }
            Text { "{summary}" }
            Grid { columns: 3,
                for entry in entries {
                    Card {
                        Heading { level: level + 1, "{entry.title}" }
                        Text { "{entry.description}" }
                        if safe_destination(&entry.href) {
                            TextLink { href: entry.href, "View details" }
                        }
                    }
                }
            }
        } }
    }
}

/// A sourced comparison with a responsive row per criterion.
#[component]
pub fn ComparisonTemplate(
    title: String,
    summary: String,
    columns: Vec<String>,
    rows: Vec<CompareRow>,
    /// The title's heading level; a page that shows several templates under
    /// its own `h1` passes 2. Headings inside the template sit one below it.
    #[props(default = 1)]
    level: u8,
    #[props(default)] affiliate: Option<Element>,
) -> Element {
    rsx! {
        Section { Container {
            Heading { level, "{title}" }
            Text { "{summary}" }
            CompareTable { caption: title, columns, rows }
            if let Some(affiliate) = affiliate { {affiliate} }
        } }
    }
}

/// A tool or paid product landing page; the product supplies its action.
#[component]
pub fn ToolTemplate(
    title: String,
    summary: String,
    steps: Vec<Step>,
    action: Element,
    /// The title's heading level; a page that shows several templates under
    /// its own `h1` passes 2. Headings inside the template sit one below it.
    #[props(default = 1)]
    level: u8,
) -> Element {
    rsx! {
        Section { Container {
            Hero { headline: title, subheadline: summary, actions: action, level }
            StepList { steps }
        } }
    }
}
