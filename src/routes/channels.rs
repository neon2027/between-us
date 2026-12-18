use laravel::auth::Authenticated;
use laravel::broadcast::{Channels, Member};
use serde_json::json;

use crate::models::{Call, CallUsage, User};

pub fn routes(channel: &mut Channels) {
    channel.presence("calls.{call}", call);
}

async fn call(call: Call, user: Authenticated<User>) -> laravel::Result<Option<Member>> {
    if CallUsage::minutes_left(&user, call.kind).await? == 0 {
        return Ok(None);
    }

    Ok(Some(Member::new(
        user.id.to_string(),
        json!({ "id": user.id, "name": user.name }),
    )?))
}
