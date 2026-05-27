use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Deserialize;

use crate::diagnose;
use crate::models::{UsageData, UsageSection};
use crate::providers::ProviderError;

const KIMI_USAGE_URL: &str =
    "https://www.kimi.com/apiv2/kimi.gateway.billing.v1.BillingService/GetUsages";

#[derive(Deserialize)]
struct KimiUsageResponse {
    usages: Vec<KimiUsageItem>,
}

#[derive(Deserialize)]
struct KimiUsageItem {
    scope: String,
    detail: Option<KimiUsageDetail>,
    limits: Option<Vec<KimiLimitItem>>,
}

#[derive(Deserialize)]
struct KimiLimitItem {
    window: Option<KimiLimitWindow>,
    detail: Option<KimiUsageDetail>,
}

#[derive(Deserialize)]
struct KimiLimitWindow {
    #[allow(dead_code)]
    duration: u64,
    #[serde(rename = "timeUnit")]
    time_unit: String,
}

#[derive(Deserialize)]
struct KimiUsageDetail {
    #[serde(default)]
    limit: Option<String>,
    #[serde(default)]
    used: Option<String>,
    #[serde(default)]
    remaining: Option<String>,
    #[serde(rename = "resetTime", default)]
    reset_time: Option<String>,
}

#[derive(Deserialize)]
struct JwtPayload {
    #[serde(rename = "device_id")]
    device_id: Option<String>,
    #[serde(rename = "ssid")]
    ssid: Option<String>,
    sub: Option<String>,
}

pub fn fetch_kimi_usage(token: &str) -> Result<UsageData, ProviderError> {
    let agent = build_agent().map_err(|e| ProviderError::RequestFailed(e))?;

    let jwt_fields = extract_jwt_fields(token);

    let cookie_value = format!("kimi-auth={}", token);
    let auth_header = format!("Bearer {}", token);

    let mut request = agent
        .post(KIMI_USAGE_URL)
        .set("Content-Type", "application/json")
        .set("Authorization", &auth_header)
        .set("Cookie", &cookie_value)
        .set("Origin", "https://www.kimi.com")
        .set("Referer", "https://www.kimi.com/code/console")
        .set("Accept", "*/*")
        .set("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8")
        .set(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
        )
        .set("connect-protocol-version", "1")
        .set("x-language", "zh-CN")
        .set("x-msh-platform", "web");

    if let Some(ref device_id) = jwt_fields.device_id {
        request = request.set("x-msh-device-id", device_id);
    }
    if let Some(ref ssid) = jwt_fields.ssid {
        request = request.set("x-msh-session-id", ssid);
    }
    if let Some(ref sub) = jwt_fields.sub {
        request = request.set("x-traffic-id", sub);
    }

    let body = serde_json::json!({"scope": ["FEATURE_CODING"]});

    let resp = match request.send_json(&body) {
        Ok(resp) => resp,
        Err(ureq::Error::Status(code, _)) if code == 401 || code == 403 => {
            diagnose::log(format!(
                "Kimi usage endpoint returned auth error status {}; token may be expired",
                code
            ));
            return Err(ProviderError::TokenExpired);
        }
        Err(ureq::Error::Status(code, resp)) => {
            let body_text = resp.into_string().unwrap_or_default();
            diagnose::log(format!(
                "Kimi usage endpoint returned error status {}: {}",
                code, body_text
            ));
            return Err(ProviderError::RequestFailed(format!(
                "HTTP {}: {}",
                code, body_text
            )));
        }
        Err(error) => {
            diagnose::log_error("Kimi usage endpoint request failed", error);
            return Err(ProviderError::RequestFailed(
                "network error".to_string(),
            ));
        }
    };

    let response: KimiUsageResponse = match resp.into_json() {
        Ok(response) => response,
        Err(error) => {
            diagnose::log_error("unable to parse Kimi usage response", error);
            return Err(ProviderError::RequestFailed(
                "invalid response JSON".to_string(),
            ));
        }
    };

    parse_kimi_response(response)
}

fn parse_kimi_response(response: KimiUsageResponse) -> Result<UsageData, ProviderError> {
    let coding_usage = response
        .usages
        .into_iter()
        .find(|u| u.scope == "FEATURE_CODING")
        .ok_or_else(|| {
            ProviderError::RequestFailed(
                "FEATURE_CODING scope not found in response".to_string(),
            )
        })?;

    let mut data = UsageData::default();

    // Weekly quota from usages[0].detail
    if let Some(detail) = coding_usage.detail {
        data.weekly = section_from_detail(&detail);
    }

    // Session (5-minute rate limit) from usages[0].limits[0].detail
    if let Some(limits) = coding_usage.limits {
        if let Some(first_limit) = limits.first() {
            if let Some(detail) = &first_limit.detail {
                data.session = section_from_detail(&detail);
            }
        }
    }

    Ok(data)
}

fn section_from_detail(detail: &KimiUsageDetail) -> UsageSection {
    let used = detail.used.as_deref().unwrap_or("0").parse::<f64>().unwrap_or(0.0);
    let limit = detail.limit.as_deref().unwrap_or("0").parse::<f64>().unwrap_or(0.0);

    let percentage = if limit > 0.0 {
        ((used / limit) * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };

    UsageSection {
        percentage,
        resets_at: parse_iso8601(detail.reset_time.as_deref()),
    }
}

fn extract_jwt_fields(token: &str) -> JwtPayload {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        diagnose::log("Kimi token does not appear to be a valid JWT (expected 3 parts)");
        return JwtPayload {
            device_id: None,
            ssid: None,
            sub: None,
        };
    }

    let payload_b64url = parts[1];

    // Convert base64url to standard base64
    let mut payload_b64 = payload_b64url.replace('-', "+").replace('_', "/");

    // Add padding
    let padding_needed = (4 - payload_b64.len() % 4) % 4;
    payload_b64.extend(std::iter::repeat('=').take(padding_needed));

    let decoded = match base64::Engine::decode(&base64::engine::general_purpose::STANDARD, &payload_b64) {
        Ok(bytes) => bytes,
        Err(error) => {
            diagnose::log_error("failed to decode JWT payload", error);
            return JwtPayload {
                device_id: None,
                ssid: None,
                sub: None,
            };
        }
    };

    let payload_str = match String::from_utf8(decoded) {
        Ok(s) => s,
        Err(_) => {
            diagnose::log("JWT payload is not valid UTF-8");
            return JwtPayload {
                device_id: None,
                ssid: None,
                sub: None,
            };
        }
    };

    match serde_json::from_str::<JwtPayload>(&payload_str) {
        Ok(payload) => payload,
        Err(error) => {
            diagnose::log_error("failed to parse JWT payload JSON", error);
            JwtPayload {
                device_id: None,
                ssid: None,
                sub: None,
            }
        }
    }
}

fn build_agent() -> Result<ureq::Agent, String> {
    let tls = native_tls::TlsConnector::new().map_err(|e| format!("TLS init failed: {}", e))?;
    Ok(ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(30))
        .tls_connector(std::sync::Arc::new(tls))
        .build())
}

/// Parse an ISO 8601 timestamp string into a SystemTime.
fn parse_iso8601(s: Option<&str>) -> Option<SystemTime> {
    let s = s?;
    let datetime_part = s.split('+').next().unwrap_or(s);
    let datetime_part = datetime_part.split('Z').next().unwrap_or(datetime_part);
    let formats = ["%Y-%m-%dT%H:%M:%S%.f", "%Y-%m-%dT%H:%M:%S"];
    for fmt in &formats {
        if let Ok(secs) = parse_datetime_to_unix(datetime_part, fmt) {
            return Some(UNIX_EPOCH + Duration::from_secs(secs));
        }
    }
    None
}

/// Minimal datetime parser — avoids pulling in chrono/time crates.
fn parse_datetime_to_unix(s: &str, _fmt: &str) -> Result<u64, ()> {
    let (date_str, time_str) = s.split_once('T').ok_or(())?;
    let date_parts: Vec<&str> = date_str.split('-').collect();
    if date_parts.len() != 3 {
        return Err(());
    }

    let year: u64 = date_parts[0].parse().map_err(|_| ())?;
    let month: u64 = date_parts[1].parse().map_err(|_| ())?;
    let day: u64 = date_parts[2].parse().map_err(|_| ())?;

    let time_base = time_str.split('.').next().unwrap_or(time_str);
    let time_parts: Vec<&str> = time_base.split(':').collect();
    if time_parts.len() != 3 {
        return Err(());
    }

    let hour: u64 = time_parts[0].parse().map_err(|_| ())?;
    let min: u64 = time_parts[1].parse().map_err(|_| ())?;
    let sec: u64 = time_parts[2].parse().map_err(|_| ())?;

    let mut days: u64 = 0;
    for y in 1970..year {
        days += if is_leap(y) { 366 } else { 365 };
    }

    let month_days = [0, 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    for m in 1..month {
        days += month_days[m as usize];
        if m == 2 && is_leap(year) {
            days += 1;
        }
    }
    days += day - 1;

    Ok(days * 86400 + hour * 3600 + min * 60 + sec)
}

fn is_leap(y: u64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}
