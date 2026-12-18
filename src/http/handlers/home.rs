use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::User;

pub async fn show(auth: Auth<User>) -> laravel::Result<View> {
    Ok(view("between-us.home", data! { user => auth.user().await? }))
}
