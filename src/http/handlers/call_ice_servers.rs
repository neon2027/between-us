use laravel::auth::Authenticated;
use laravel::config::Section;
use laravel::http::client;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::config::services::CloudflareTurn;
use crate::models::{Call, CallUsage, User};

const CREDENTIALS_TTL_SECONDS: u32 = 12 * 60 * 60;

pub async fn store(
    call: Call,
    Authenticated(user): Authenticated<User>,
    turn: Section<CloudflareTurn>,
) -> laravel::Result<Json<Value>> {
    laravel::abort_if(CallUsage::minutes_left(&user, call.kind).await? == 0, 403)?;

    let ice_servers = match (&turn.key_id, &turn.key_secret) {
        (Some(id), Some(secret)) => cloudflare_ice_servers(id, secret).await,
        _ => stun_only(),
    };

    Ok(Json(json!({ "iceServers": ice_servers })))
}

// A failed credential request should still let calls on friendly networks connect over STUN...
async fn cloudflare_ice_servers(id: &str, secret: &str) -> Value {
    let response = client::post(format!(
        "https://rtc.live.cloudflare.com/v1/turn/keys/{id}/credentials/generate-ice-servers"
    ))
    .token(secret)
    .json(json!({ "ttl": CREDENTIALS_TTL_SECONDS }))
    .timeout(5.seconds())
    .ensure_successful()
    .await
    .and_then(|response| response.json::<Value>());

    match response {
        Ok(body) if body["iceServers"].is_array() => body["iceServers"].clone(),
        Ok(_) => {
            tracing::warn!("Cloudflare TURN returned no iceServers; falling back to STUN");
            stun_only()
        }
        Err(error) => {
            laravel::report(laravel::Error::from(error));
            stun_only()
        }
    }
}

fn stun_only() -> Value {
    json!([{ "urls": ["stun:stun.cloudflare.com:3478", "stun:stun.cloudflare.com:443"] }])
}
