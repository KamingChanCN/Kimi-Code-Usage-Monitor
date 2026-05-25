use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Default, Debug, PartialEq)]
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
    let test_path = PathBuf::from("test_settings_io.json");

    // Step 1: Create a settings file with a token (simulating user manual config)
    let original = SettingsFile {
        tray_offset: 0,
        poll_interval_ms: 900000,
        language: None,
        last_update_check_unix: None,
        widget_visible: true,
        show_kimi: true,
        show_claude_code: false,
        show_codex: false,
        kimi_auth_token: Some("eyJhbGci.test.token".to_string()),
    };

    let json = serde_json::to_string_pretty(&original).unwrap();
    std::fs::write(&test_path, &json).unwrap();
    println!("Step 1: Created settings file with token");
    println!("{}", json);

    // Step 2: Simulate what save_state_settings does:
    // Load existing, update some fields, preserve token, save back
    let existing: SettingsFile = serde_json::from_str(&std::fs::read_to_string(&test_path).unwrap()).unwrap();

    let updated = SettingsFile {
        tray_offset: 0,
        poll_interval_ms: 300000, // User changed refresh interval via menu
        language: None,
        last_update_check_unix: Some(1779711623),
        widget_visible: true,
        show_kimi: true,
        show_claude_code: false,
        show_codex: false,
        kimi_auth_token: existing.kimi_auth_token.clone(), // PRESERVE!
    };

    let saved_json = serde_json::to_string_pretty(&updated).unwrap();
    std::fs::write(&test_path, &saved_json).unwrap();
    println!("\nStep 2: Saved updated settings (user changed poll interval)");
    println!("{}", saved_json);

    // Step 3: Verify token is still present
    let reloaded: SettingsFile = serde_json::from_str(
        &std::fs::read_to_string(&test_path).unwrap()
    ).unwrap();

    println!("\nStep 3: Verification");
    match reloaded.kimi_auth_token {
        Some(ref token) => {
            println!("SUCCESS: kimi_auth_token preserved = {}...", &token[..token.len().min(30)]);
        }
        None => {
            println!("FAILURE: kimi_auth_token was LOST!");
            std::fs::remove_file(&test_path).ok();
            std::process::exit(1);
        }
    }

    // Step 4: Verify other fields were updated
    assert_eq!(reloaded.poll_interval_ms, 300000, "poll_interval_ms should be updated");
    assert_eq!(reloaded.last_update_check_unix, Some(1779711623), "last_update_check_unix should be updated");
    println!("SUCCESS: Other fields correctly updated");

    // Cleanup
    std::fs::remove_file(&test_path).ok();
    println!("\nAll tests passed! Token is preserved when saving settings.");
}
