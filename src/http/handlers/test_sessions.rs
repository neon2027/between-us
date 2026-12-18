use laravel::auth::Auth;
use laravel::config::app::Environment;
use laravel::model::create;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::http::handlers::account;
use crate::models::User;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TestPerson {
    You,
    Partner,
}

#[laravel::input]
#[validate(anyone)]
pub struct TestLogin {
    #[validate(required)]
    person: TestPerson,
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<TestLogin>) -> laravel::Result<Redirect> {
    laravel::abort_unless(is_enabled(), 404)?;

    let (name, email) = match form.person {
        TestPerson::You => ("Test User", "test@example.com"),
        TestPerson::Partner => ("Test Partner", "partner@example.com"),
    };

    let user = User::first_or_create(
        User::email.eq(email),
        create!(User {
            name,
            email_verified_at: laravel::now(),
            ..
        }),
    )
    .await?;

    auth.login(&user).await?;

    Ok(redirect!(account::show))
}

pub fn is_enabled() -> bool {
    matches!(laravel::config().app.env, Environment::Local | Environment::Testing)
}
