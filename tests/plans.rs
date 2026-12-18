use app::models::{Plan, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_account_can_be_moved_to_any_package(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { name: "Rosa Diaz", email: "rosa@example.com" }).await?;

    for (plan, name) in [("plus", "Plus"), ("together", "Together"), ("free", "Free")] {
        app.command(&format!("users:plan Rosa@Example.com {plan}"))
            .await
            .assert_successful()
            .assert_error_output_contains(&format!("to {name}."));

        app.assert_database_has("users", json!({ "id": user.id, "plan": plan }))
            .await;
    }

    Ok(())
}

#[laravel::test]
async fn the_current_package_is_shown_without_a_plan(app: Application) -> laravel::Result<()> {
    create!(User::factory() { name: "Rosa Diaz", email: "rosa@example.com", plan: Plan::Plus }).await?;

    app.command("users:plan rosa@example.com")
        .await
        .assert_successful()
        .assert_error_output_contains("Rosa Diaz (rosa@example.com) is on Plus.");

    Ok(())
}

#[laravel::test]
async fn unknown_accounts_and_packages_are_refused(app: Application) -> laravel::Result<()> {
    app.command("users:plan nobody@example.com plus")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("No account uses `nobody@example.com`.");

    let user = User::factory().create().await?;

    app.command(&format!("users:plan {} premium", user.email))
        .await
        .assert_failed();

    app.assert_database_has("users", json!({ "id": user.id, "plan": "free" }))
        .await;

    Ok(())
}
