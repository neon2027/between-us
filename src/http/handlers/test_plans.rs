use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;

use crate::http::handlers::{account, test_sessions};
use crate::models::{Plan, User};

#[laravel::input]
#[validate(authenticated)]
pub struct PlanSwitch {
    #[validate(required)]
    plan: Plan,
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<PlanSwitch>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(test_sessions::is_enabled(), 404)?;

    update!(user { plan: form.plan }).await?;

    Ok(redirect!(account::show).with(
        "status",
        format!("You’re now testing the {} package.", form.plan.name()),
    ))
}
