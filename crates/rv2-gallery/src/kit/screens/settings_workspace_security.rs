use crate::kit::Item;
use crate::kit::screens::FRAME_HEIGHT;
use dioxus::prelude::*;
use rv2_kit::screens::settings_workspace_security::{
    EmailDomain, IdpValues, IpRange, SessionLength, SettingsWorkspaceSecurity,
};
use std::future::Future;
use std::pin::Pin;

#[component]
pub fn SettingsWorkspaceSecurityDemo() -> Element {
    let mut last = use_signal(|| "no action yet".to_string());
    rsx! {
        Item { slug: "settings-workspace-security", name: "SettingsWorkspaceSecurity",
            div { class: "gl-canvas", style: FRAME_HEIGHT,
                SettingsWorkspaceSecurity {
                    email_domains: vec![
                        EmailDomain { name: "northwind.example".into(), verified: true, txt_record: "rv2-verification=northwind.example".into() },
                        EmailDomain { name: "agency.example".into(), verified: false, txt_record: "rv2-verification=agency.example".into() },
                    ],
                    join_by_domain: true,
                    require_sso: true,
                    two_step_required: true,
                    session_length: SessionLength::SevenDays,
                    idp: IdpValues {
                        audience_uri: "urn:rv2:northwind".into(),
                        acs_url: "https://rv2.example/sso/acs".into(),
                        entity_id: "urn:rv2:northwind:sp".into(),
                        metadata_url: String::new(),
                    },
                    ip_ranges: vec![
                        IpRange { id: "r1".into(), range: "10.0.0.0/24".into(), label: None },
                        IpRange { id: "r2".into(), range: "192.168.10.0/24".into(), label: None },
                    ],
                    on_verify_domain: Callback::new(|domain: String| -> Pin<Box<dyn Future<Output = bool>>> {
                        Box::pin(async move { domain == "agency.example" })
                    }),
                    on_save: move |values: rv2_kit::screens::settings_workspace_security::SecurityValues| last.set(format!("on_save session={}", values.session_length.as_str())),
                    on_sign_out_all: move |_| last.set("on_sign_out_all".to_string()),
                    on_navigate: move |label: String| last.set(format!("navigate {label}")),
                }
            }
            p { class: "gl-out", "data-out": "settings-workspace-security", "{last()}" }
        }
    }
}
