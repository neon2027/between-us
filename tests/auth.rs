use app::models::User;
use laravel::auth::social::{self, Provider};
use laravel::model::create;
use laravel::testing::prelude::*;

fn production_app() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("APP_ENV", "production"), ("SESSION_DRIVER", "memory")])
        .create()
}

#[laravel::test]
async fn visitors_see_the_google_sign_in(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_see_text("Sign in to BetweenUs")
        .assert_see_html(r#"href="/auth/google/redirect""#);

    app.get("/").await.assert_ok().assert_see_html(r#"href="/login""#);
}

#[laravel::test]
async fn people_can_sign_up_with_google(app: Application) {
    let social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123")
            .name("Rosa Diaz")
            .verified_email("Rosa@Example.com"),
    );

    app.get("/auth/google/redirect").await.assert_redirect();
    social.assert_redirected(Provider::GOOGLE);

    let response = app.get("/auth/google/callback").await;
    response.assert_redirect_to("/account").assert_authenticated();

    app.get("/account")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_see_text("Hi, Rosa Diaz")
        .assert_see_text("rosa@example.com")
        .assert_see_text("Google");

    app.assert_database_has(
        "users",
        json!({ "email": "rosa@example.com", "provider": "google", "provider_id": "google-123" }),
    )
    .await;
}

#[laravel::test]
async fn returning_google_users_are_found_by_their_google_id(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        email: "old@example.com",
        provider: Provider::GOOGLE,
        provider_id: "google-123",
    })
    .await?;
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").verified_email("new@example.com"),
    );

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/account")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn google_accounts_without_a_verified_email_are_turned_away(app: Application) {
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").unverified_email("rosa@example.com"),
    );

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/login")
        .assert_guest();
}

#[laravel::test]
async fn cancelling_google_returns_to_the_login_page(app: Application) {
    let _social = social::fake().denied(Provider::GOOGLE);

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/login")
        .assert_guest();
}

#[laravel::test]
async fn the_account_page_is_for_signed_in_users(app: Application) -> laravel::Result<()> {
    app.get("/account").await.assert_redirect_to("/login");

    let user = User::factory().create().await?;

    app.get("/account")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see_text(&format!("Hi, {}", user.name))
        .assert_see_text(&user.email);

    app.get("/")
        .acting_as(&user)
        .await
        .assert_see_html(r#"href="/account""#)
        .assert_dont_see_html(r#"href="/login""#);

    app.get("/login").acting_as(&user).await.assert_redirect_to("/account");

    Ok(())
}

#[laravel::test]
async fn signing_out_ends_the_session(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test(app = production_app)]
async fn the_test_login_shortcut_is_off_in_production(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_dont_see_text("Sign in as test user");

    app.post("/login/test")
        .form([("person", "you")])
        .await
        .assert_not_found()
        .assert_guest();
}

#[laravel::test]
async fn the_test_login_shortcut_skips_google(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_see_text("Sign in as test user")
        .assert_see_html(r#"action="/login/test""#);

    let response = app.post("/login/test").form([("person", "you")]).await;
    response.assert_redirect_to("/account").assert_authenticated();

    app.get("/account")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_see_text("Hi, Test User")
        .assert_see_text("test@example.com")
        .assert_see_text("Test login");
}

#[laravel::test]
async fn the_test_partner_is_a_separate_account(app: Application) {
    let response = app.post("/login/test").form([("person", "partner")]).await;
    response.assert_redirect_to("/account").assert_authenticated();

    app.get("/account")
        .with_cookies_from(&response)
        .await
        .assert_see_text("Hi, Test Partner")
        .assert_see_text("partner@example.com");
}
