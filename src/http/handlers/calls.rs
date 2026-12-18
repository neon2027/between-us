use laravel::auth::Authenticated;
use laravel::config::Section;
use laravel::model::create;
use laravel::prelude::*;
use laravel::str;
use laravel::view::View;

use crate::config::services::CallServer;
use crate::http::handlers::account;
use crate::models::{Call, CallKind, CallUsage, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewCall {
    #[validate(required)]
    kind: CallKind,
}

pub async fn store(Authenticated(user): Authenticated<User>, Valid(form): Valid<NewCall>) -> laravel::Result<Redirect> {
    if !user.plan.can_call(form.kind) {
        return Ok(redirect!(account::show).with("status", upgrade_message(&user, form.kind)));
    }

    if CallUsage::minutes_left(&user, form.kind).await? == 0 {
        return Ok(redirect!(account::show).with("status", used_up_message(&user, form.kind)));
    }

    let call = create!(Call {
        code: str::random(12),
        kind: form.kind,
        host_id: user.id,
    })
    .await?;

    Ok(redirect!(show, &call))
}

pub async fn show(
    call: Call,
    Authenticated(user): Authenticated<User>,
    server: Section<CallServer>,
) -> laravel::Result<View> {
    let used = CallUsage::minutes_used(&user, call.kind).await?;
    let minutes = user.plan.minutes(call.kind);

    let denied = if !user.plan.can_call(call.kind) {
        Some(upgrade_message(&user, call.kind))
    } else if used >= minutes {
        Some(used_up_message(&user, call.kind))
    } else {
        None
    };

    Ok(view(
        "between-us.call",
        data! {
            call,
            kind => call.kind.name(),
            allowed => denied.is_none(),
            denied,
            used,
            minutes,
            plan => user.plan.name(),
            server => &*server,
            user,
        },
    ))
}

fn upgrade_message(user: &User, kind: CallKind) -> String {
    let needed = match kind {
        CallKind::Audio => "Plus or Together",
        CallKind::Video => "Together",
    };

    format!(
        "{} calls aren’t included in {}. They need {}.",
        kind.name(),
        user.plan.name(),
        needed
    )
}

fn used_up_message(user: &User, kind: CallKind) -> String {
    format!(
        "You’ve used all {} {} minutes in {} this month.",
        user.plan.minutes(kind),
        kind.name().to_lowercase(),
        user.plan.name()
    )
}
