//! HTML rewrites and checks applied to every staged page: the script policy,
//! the app title, and the template-placeholder scan.

use crate::Fallible;
use std::{collections::BTreeMap, path::Path};

pub fn strip_runtime(html: &str) -> Fallible<String> {
    if has_client_handler(html) {
        return Err(
            "static discovery runtime selected, but SSG HTML contains a client event handler"
                .into(),
        );
    }
    let without_plain = replace_exact_scripts(html, "<script>", |_| String::new());
    let without_modules = replace_module_scripts(&without_plain, String::new);
    // The staged release drops the runtime bundle, so a preload left behind costs
    // every page view a 404 and a console warning.
    let without_preloads = remove_script_preloads(&without_modules);
    if without_preloads.contains("<script>")
        || without_preloads.contains("type=\"module\"")
        || has_script_preload(&without_preloads)
    {
        return Err("static release still contains executable Dioxus runtime".into());
    }
    Ok(without_preloads)
}

fn remove_script_preloads(html: &str) -> String {
    let mut output = String::with_capacity(html.len());
    let mut remaining = html;
    while let Some(start) = remaining.find("<link") {
        let Some(len) = remaining[start..].find('>') else {
            break;
        };
        let tag = &remaining[start..start + len + 1];
        output.push_str(&remaining[..start]);
        if !is_script_preload(tag) {
            output.push_str(tag);
        }
        remaining = &remaining[start + len + 1..];
    }
    output.push_str(remaining);
    output
}

fn has_script_preload(html: &str) -> bool {
    html.match_indices("<link").any(|(start, _)| {
        html[start..]
            .find('>')
            .is_some_and(|len| is_script_preload(&html[start..start + len + 1]))
    })
}

fn is_script_preload(tag: &str) -> bool {
    tag.contains("rel=\"modulepreload\"")
        || (tag.contains("rel=\"preload\"") && tag.contains("as=\"script\""))
}

pub fn externalize_runtime(html: &str, assets: &mut BTreeMap<String, String>) -> String {
    replace_exact_scripts(html, "<script>", |source| {
        let name = format!(
            "runtime-inline-{}.js",
            crate::discovery::short_hash(source.as_bytes())
        );
        assets
            .entry(name.clone())
            .or_insert_with(|| source.to_string());
        format!("<script src=\"/assets/{name}\"></script>")
    })
}

fn replace_exact_scripts(
    html: &str,
    opening: &str,
    mut replacement: impl FnMut(&str) -> String,
) -> String {
    let mut output = String::with_capacity(html.len());
    let mut remaining = html;
    while let Some(start) = remaining.find(opening) {
        output.push_str(&remaining[..start]);
        let body = &remaining[start + opening.len()..];
        let Some(end) = body.find("</script>") else {
            output.push_str(&remaining[start..]);
            return output;
        };
        output.push_str(&replacement(&body[..end]));
        remaining = &body[end + "</script>".len()..];
    }
    output.push_str(remaining);
    output
}

fn replace_module_scripts(html: &str, replacement: impl Fn() -> String) -> String {
    let marker = "<script type=\"module\"";
    let mut output = String::with_capacity(html.len());
    let mut remaining = html;
    while let Some(start) = remaining.find(marker) {
        output.push_str(&remaining[..start]);
        let Some(tag_end) = remaining[start..].find('>') else {
            output.push_str(&remaining[start..]);
            return output;
        };
        let body = &remaining[start + tag_end + 1..];
        let Some(end) = body.find("</script>") else {
            output.push_str(&remaining[start..]);
            return output;
        };
        output.push_str(&replacement());
        remaining = &body[end + "</script>".len()..];
    }
    output.push_str(remaining);
    output
}

fn has_client_handler(html: &str) -> bool {
    let mut remaining = html;
    let marker = "data-node-hydration=\"";
    while let Some(start) = remaining.find(marker) {
        let value = &remaining[start + marker.len()..];
        if let Some(end) = value.find('"') {
            if value[..end].contains(':') {
                return true;
            }
            remaining = &value[end + 1..];
        } else {
            break;
        }
    }
    false
}

pub fn replace_title(html: &str, title: &str) -> Fallible<String> {
    let Some(start) = html.find("<title>") else {
        return Err("app HTML has no title element".into());
    };
    let body = &html[start + "<title>".len()..];
    let Some(end) = body.find("</title>") else {
        return Err("app HTML has an unclosed title element".into());
    };
    let mut output = String::with_capacity(html.len() + title.len());
    output.push_str(&html[..start + "<title>".len()]);
    output.push_str(&html_escape(title));
    output.push_str(&body[end..]);
    Ok(output)
}

fn html_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn reject_template_placeholders(path: &Path, html: &str) -> Fallible {
    let rendered = without_html_comments(html)?;
    for placeholder in [
        "{app_title}",
        "{style_include}",
        "{script}",
        "{script_include}",
    ] {
        if rendered.contains(placeholder) {
            return Err(format!(
                "{} contains unresolved template placeholder `{placeholder}`",
                path.display()
            )
            .into());
        }
    }
    Ok(())
}

/// `html` with every `<!-- … -->` comment removed. An unclosed comment is an
/// error rather than a comment running to the end: a browser would hide the
/// rest of the page, so the release checks must not pass it silently.
pub fn without_html_comments(mut html: &str) -> Fallible<String> {
    let mut result = String::with_capacity(html.len());
    while let Some((before, rest)) = html.split_once("<!--") {
        result.push_str(before);
        html = rest.split_once("-->").ok_or("unclosed HTML comment")?.1;
    }
    result.push_str(html);
    Ok(result)
}
