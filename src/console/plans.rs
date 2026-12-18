use laravel::console::{Console, command};
use laravel::model::update;

use crate::models::{Plan, User};

/// Show or change the package of the account with the given email address.
#[command("users:plan")]
async fn assign_plan(
    /// The email address of the account.
    email: String,
    /// The package to give the account. Leave it out to show the current one.
    #[arg(value_enum)]
    plan: Option<Plan>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let email = email.trim().to_lowercase();

    let Some(mut user) = User::first_where(User::email.eq(&email)).await? else {
        console.error(format!("No account uses `{email}`."));

        return Ok(1);
    };

    let Some(plan) = plan else {
        console.info(format!("{} ({email}) is on {}.", user.name, user.plan.name()));

        return Ok(0);
    };

    if user.plan == plan {
        console.info(format!("{} ({email}) is already on {}.", user.name, plan.name()));

        return Ok(0);
    }

    let previous = user.plan;
    update!(user { plan }).await?;

    console.success(format!(
        "{} ({email}) moved from {} to {}.",
        user.name,
        previous.name(),
        plan.name()
    ));

    Ok(0)
}
