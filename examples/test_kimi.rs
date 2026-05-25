use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn main() {
    println!("=== Kimi API Test ===\n");

    // 1. Read token from settings
    let token = read_token();
    match &token {
        Some(t) => println!("Token loaded: {}...\n", &t[..t.len().min(20)]),
        None => {
            println!("ERROR: No token found!");
            println!("Please create: %APPDATA%\\KimiCodeUsageMonitor\\settings.json");
            println!("With content: {{\"kimi_auth_token\": \"eyJ...\"}}");
            std::process::exit(1);
        }
    }

    let token = token.unwrap();

    // 2. Decode JWT payload
    println!("Decoding JWT payload...");
    let jwt_info = decode_jwt(&token);
    println!("  device_id: {:?}", jwt_info.device_id);
    println!("  session_id: {:?}", jwt_info.session_id);
    println!("  traffic_id: {:?}", jwt_info.traffic_id);
    println!();

    // 3. Build HTTP agent
    println!("Building HTTP agent...");
    let agent = build_agent().expect("Failed to build HTTP agent");

    // 4. Make API request
    println!("Calling Kimi usage API...");
    let url = "https://www.kimi.com/apiv2/kimi.gateway.billing.v1.BillingService/GetUsages";

    let mut request = agent
        .post(url)
        .set("Content-Type", "application/json")
        .set("Authorization", &format!("Bearer {token}"))
        .set("Cookie", &format!("kimi-auth={token}"))
        .set("Origin", "https://www.kimi.com")
        .set("Referer", "https://www.kimi.com/code/console")
        .set("Accept", "*/*")
        .set("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8")
        .set("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .set("connect-protocol-version", "1")
        .set("x-language", "zh-CN")
        .set("x-msh-platform", "web");

    if let Some(ref device_id) = jwt_info.device_id {
        request = request.set("x-msh-device-id", device_id);
    }
    if let Some(ref session_id) = jwt_info.session_id {
        request = request.set("x-msh-session-id", session_id);
    }
    if let Some(ref traffic_id) = jwt_info.traffic_id {
        request = request.set("x-traffic-id", traffic_id);
    }

    let body = serde_json::json!({"scope": ["FEATURE_CODING"]});

    println!("  POST {url}");
    println!("  Body: {}", body.to_string());
    println!();

    // 5. Handle response
    match request.send_json(&body) {
        Ok(response) => {
            let status = response.status();
            println!("  Response status: {status}");

            let body_text = response.into_string().unwrap_or_default();
            println!("  Response body (first 2000 chars):");
            println!("{}", &body_text[..body_text.len().min(2000)]);
            println!();

            // Parse and display
            match serde_json::from_str::<serde_json::Value>(&body_text) {
                Ok(json) => {
                    println!("=== Parsed Usage Data ===");
                    if let Some(usages) = json.get("usages").and_then(|u| u.as_array()) {
                        for (i, usage) in usages.iter().enumerate() {
                            println!("\nUsage[{}]:", i);
                            println!("  scope: {}", usage.get("scope").and_then(|v| v.as_str()).unwrap_or("N/A"));

                            if let Some(detail) = usage.get("detail") {
                                println!("  Weekly Quota:");
                                println!("    limit: {}", detail.get("limit").and_then(|v| v.as_str()).unwrap_or("N/A"));
                                println!("    used: {}", detail.get("used").and_then(|v| v.as_str()).unwrap_or("N/A"));
                                println!("    remaining: {}", detail.get("remaining").and_then(|v| v.as_str()).unwrap_or("N/A"));
                                println!("    resetTime: {}", detail.get("resetTime").and_then(|v| v.as_str()).unwrap_or("N/A"));
                            }

                            if let Some(limits) = usage.get("limits").and_then(|l| l.as_array()) {
                                for (j, limit) in limits.iter().enumerate() {
                                    println!("  Rate Limit[{}]:", j);
                                    if let Some(window) = limit.get("window") {
                                        println!("    duration: {}", window.get("duration").and_then(|v| v.as_i64()).unwrap_or(0));
                                        println!("    timeUnit: {}", window.get("timeUnit").and_then(|v| v.as_str()).unwrap_or("N/A"));
                                    }
                                    if let Some(detail) = limit.get("detail") {
                                        println!("    limit: {}", detail.get("limit").and_then(|v| v.as_str()).unwrap_or("N/A"));
                                        println!("    used: {}", detail.get("used").and_then(|v| v.as_str()).unwrap_or("N/A"));
                                        println!("    remaining: {}", detail.get("remaining").and_then(|v| v.as_str()).unwrap_or("N/A"));
                                        println!("    resetTime: {}", detail.get("resetTime").and_then(|v| v.as_str()).unwrap_or("N/A"));
                                    }
                                }
                            }
                        }
                    }
                }
                Err(e) => {
                    println!("ERROR: Failed to parse JSON: {e}");
                }
            }
        }
        Err(ureq::Error::Status(code, response)) => {
            println!("ERROR: HTTP {code}");
            println!("Body: {}", response.into_string().unwrap_or_default());
            if code == 401 || code == 403 {
                println!("\nToken appears to be expired or invalid.");
            }
        }
        Err(e) => {
            println!("ERROR: Request failed: {e}");
        }
    }

    println!("\n=== Test Complete ===");
}

fn read_token() -> Option<String> {
    let appdata = std::env::var("APPDATA").unwrap_or_else(|_| ".".to_string());
    let path = PathBuf::from(appdata)
        .join("KimiCodeUsageMonitor")
        .join("settings.json");

    println!("Looking for settings at: {}", path.display());

    let content = std::fs::read_to_string(&path).ok()?;
    let settings: serde_json::Value = serde_json::from_str(&content).ok()?;
    let token = settings.get("kimi_auth_token")?.as_str()?;
    let cleaned = token.trim();
    if cleaned.is_empty() { None } else { Some(cleaned.to_string()) }
}

struct JwtInfo {
    device_id: Option<String>,
    session_id: Option<String>,
    traffic_id: Option<String>,
}

fn decode_jwt(jwt: &str) -> JwtInfo {
    let parts: Vec<&str> = jwt.split('.').collect();
    if parts.len() != 3 {
        return JwtInfo { device_id: None, session_id: None, traffic_id: None };
    }

    let mut payload = parts[1].replace('-', "+").replace('_', "/");
    let padding_needed = (4 - payload.len() % 4) % 4;
    payload.extend(std::iter::repeat('=').take(padding_needed));

    let decoded = match base64::Engine::decode(&base64::engine::general_purpose::STANDARD, &payload) {
        Ok(bytes) => bytes,
        Err(_) => return JwtInfo { device_id: None, session_id: None, traffic_id: None },
    };

    let payload_str = match String::from_utf8(decoded) {
        Ok(s) => s,
        Err(_) => return JwtInfo { device_id: None, session_id: None, traffic_id: None },
    };

    let json: serde_json::Value = match serde_json::from_str(&payload_str) {
        Ok(v) => v,
        Err(_) => return JwtInfo { device_id: None, session_id: None, traffic_id: None },
    };

    JwtInfo {
        device_id: json.get("device_id").and_then(|v| v.as_str()).map(String::from),
        session_id: json.get("ssid").and_then(|v| v.as_str()).map(String::from),
        traffic_id: json.get("sub").and_then(|v| v.as_str()).map(String::from),
    }
}

fn build_agent() -> Result<ureq::Agent, Box<dyn std::error::Error>> {
    let tls = native_tls::TlsConnector::new()?;
    Ok(ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(30))
        .tls_connector(std::sync::Arc::new(tls))
        .build())
}
