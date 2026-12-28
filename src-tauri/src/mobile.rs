use crate::policy;
use tauri::{WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;
use url::Url;

fn origin(config: &tauri::Config) -> Option<&'static str> {
    let mobile = config.plugins.0.get("mobile")?;
    match (
        config.identifier.as_str(),
        mobile["channel"].as_str(),
        mobile["origin"].as_str(),
    ) {
        ("com.cognuum.mobile", Some("production"), Some("https://access.cognuum.com")) => {
            Some("https://access.cognuum.com")
        }
        (
            "com.cognuum.mobile.staging",
            Some("staging"),
            Some("https://staging-access.cognuum.com"),
        ) => Some("https://staging-access.cognuum.com"),
        _ => None,
    }
}

fn builder() -> tauri::Builder<tauri::Wry> {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let origin = origin(app.config()).ok_or("Invalid mobile environment")?;
            let metadata = serde_json::json!({
                "version": app.package_info().version.to_string(),
                "platform": std::env::consts::OS,
            });
            let script = format!(
                "{}({metadata}, {origin:?});",
                include_str!("mobile-runtime.js")
            );
            let handle = app.handle().clone();
            let url = Url::parse(&format!("{origin}/console"))?;
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .initialization_script(script)
                .on_navigation(move |url| {
                    if policy::same_origin(url, origin) {
                        return true;
                    }
                    if policy::external_url(url) {
                        let _ = handle.opener().open_url(url.as_str(), None::<&str>);
                    }
                    false
                })
                .build()?;
            Ok(())
        })
}

#[cfg(mobile)]
#[tauri::mobile_entry_point]
pub fn run() {
    builder()
        .run(tauri::generate_context!())
        .expect("Could not start Cognuum mobile");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mobile_environment_is_bound_to_the_installation() {
        let _ = builder();
        let mut config: tauri::Config =
            serde_json::from_str(include_str!("../tauri.ios.conf.json")).unwrap();
        assert_eq!(origin(&config), Some("https://access.cognuum.com"));
        config.plugins.0.get_mut("mobile").unwrap()["origin"] =
            "https://staging-access.cognuum.com".into();
        assert_eq!(origin(&config), None);
        config.plugins.0.get_mut("mobile").unwrap()["channel"] = "staging".into();
        assert_eq!(origin(&config), None);
        config.identifier = "com.cognuum.mobile.staging".into();
        assert_eq!(origin(&config), Some("https://staging-access.cognuum.com"));
    }
}
