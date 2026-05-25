use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Default, Debug)]
struct SettingsFile {
    #[serde(default)]
    tray_offset: i32,
    #[serde(default)]
    poll_interval_ms: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_update_check_unix: Option<u64>,
    #[serde(default)]
    widget_visible: bool,
    #[serde(default)]
    show_kimi: bool,
    #[serde(default)]
    show_claude_code: bool,
    #[serde(default)]
    show_codex: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    kimi_auth_token: Option<String>,
}

fn main() {
    // Simulate a settings.json with a user-added token
    let original_json = r#"{
  "kimi_auth_token": "eyJhbGciOiJIUzUxMiIs.test.token",
  "poll_interval_ms": 900000,
  "widget_visible": true,
  "show_kimi": true,
  "show_claude_code": false,
  "show_codex": false
}"#;

    println!("=== Original settings.json ===");
    println!("{}", original_json);

    // Load settings
    let existing: SettingsFile = serde_json::from_str(original_json).unwrap();
    println!("\n=== Parsed SettingsFile ===");
    println!("kimi_auth_token = {:?}", existing.kimi_auth_token);

    // Simulate AppState updating some fields and then saving
    let updated = SettingsFile {
        tray_offset: 0,
        poll_interval_ms: 300000, // User changed to 5 min
        language: None,
        last_update_check_unix: None,
        widget_visible: true,
        show_kimi: true,
        show_claude_code: false,
        show_codex: false,
        kimi_auth_token: existing.kimi_auth_token.clone(), // Preserve!
    };

    let saved_json = serde_json::to_string_pretty(&updated).unwrap();
    println!("\n=== Saved settings.json ===");
    println!("{}", saved_json);

    // Verify token is still present
    let reloaded: SettingsFile = serde_json::from_str(&saved_json).unwrap();
    println!("\n=== Verification ===");
    match reloaded.kimi_auth_token {
        Some(token) => {
            println!("SUCCESS: kimi_auth_token preserved: {}...", &token[..token.len().min(30)]);
        }
        None => {
            println!("FAILURE: kimi_auth_token was LOST!");
            std::process::exit(1);
        }
    }
}
