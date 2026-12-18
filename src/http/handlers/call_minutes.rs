use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Call, CallUsage, User};

#[derive(Serialize)]
pub struct Minutes {
    counted: bool,
    used: u32,
    allowance: u32,
    remaining: u32,
}

pub async fn store(call: Call, Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Minutes>> {
    laravel::abort_unless(user.plan.can_call(call.kind), 403)?;

    let counted =
        CallUsage::minutes_left(&user, call.kind).await? > 0 && CallUsage::count_minute(&user, call.kind).await?;

    let used = CallUsage::minutes_used(&user, call.kind).await?;
    let allowance = user.plan.minutes(call.kind);

    Ok(Json(Minutes {
        counted,
        used,
        allowance,
        remaining: allowance.saturating_sub(used),
    }))
}
