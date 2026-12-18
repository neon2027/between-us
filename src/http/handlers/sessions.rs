use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::view::View;

use crate::http::handlers::test_sessions;
use crate::models::User;

#[laravel::auth::page(login)]
pub async fn create() -> View {
    view(
        "between-us.login",
        data! { user => None::<User>, test_login => test_sessions::is_enabled() },
    )
}

pub async fn destroy(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/"))
}
