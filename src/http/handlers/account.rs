use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::view::View;
use serde_json::json;

use crate::http::handlers::test_sessions;
use crate::models::{CallKind, CallUsage, Plan, User};

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<View> {
    let plans: Vec<_> = Plan::ALL
        .iter()
        .map(|plan| json!({ "value": plan, "name": plan.name(), "current": *plan == user.plan }))
        .collect();

    Ok(view(
        "between-us.account",
        data! {
            plan => user.plan.name(),
            audio_minutes => user.plan.minutes(CallKind::Audio),
            video_minutes => user.plan.minutes(CallKind::Video),
            audio_used => CallUsage::minutes_used(&user, CallKind::Audio).await?,
            video_used => CallUsage::minutes_used(&user, CallKind::Video).await?,
            plans,
            test_tools => test_sessions::is_enabled(),
            user,
        },
    ))
}
