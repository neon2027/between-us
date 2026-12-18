use app::models::{Call, CallKind, Plan, User};
use laravel::http::{Method, client};
use laravel::model::create;
use laravel::testing::prelude::*;

const ENDPOINT: &str = "https://rtc.live.cloudflare.com/v1/turn/keys/turn-key/credentials/generate-ice-servers";

fn cloudflare_app() -> Application {
    app::testing::configure()
        .with_envs([
            ("CLOUDFLARE_TURN_KEY_ID", "turn-key"),
            ("CLOUDFLARE_TURN_KEY_SECRET", "turn-secret"),
        ])
        .create()
}

async fn together_call() -> laravel::Result<User> {
    let user = create!(User::factory() { plan: Plan::Together }).await?;
    create!(Call {
        code: "room-123",
        kind: CallKind::Video,
        host_id: user.id
    })
    .await?;

    Ok(user)
}

fn stun_only() -> serde_json::Value {
    json!({ "iceServers": [{ "urls": ["stun:stun.cloudflare.com:3478", "stun:stun.cloudflare.com:443"] }] })
}

#[laravel::test(app = cloudflare_app)]
async fn callers_get_short_lived_cloudflare_turn_credentials(app: Application) -> laravel::Result<()> {
    let servers = json!([
        { "urls": ["stun:stun.cloudflare.com:3478"] },
        {
            "urls": ["turns:turn.cloudflare.com:443?transport=tcp"],
            "username": "temporary-user",
            "credential": "temporary-password",
        },
    ]);
    let http = client::fake()
        .with(
            "rtc.live.cloudflare.com/*",
            client::response().status(201).json(json!({ "iceServers": servers })),
        )
        .prevent_stray_requests();
    let user = together_call().await?;

    app.post("/calls/room-123/ice-servers")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(json!({ "iceServers": servers }))
        .assert_dont_see("turn-secret");

    http.assert_sent(|request| {
        request.method() == Method::POST
            && request.url() == ENDPOINT
            && request.has_header("authorization", "Bearer turn-secret")
            && request.data()["ttl"] == 43200
    });

    Ok(())
}

#[laravel::test(app = cloudflare_app)]
async fn calls_fall_back_to_stun_when_cloudflare_fails(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("rtc.live.cloudflare.com/*", 500);
    let user = together_call().await?;

    app.post("/calls/room-123/ice-servers")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(stun_only());

    Ok(())
}

#[laravel::test]
async fn calls_use_stun_when_turn_is_not_configured(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let user = together_call().await?;

    app.post("/calls/room-123/ice-servers")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(stun_only());

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test(app = cloudflare_app)]
async fn only_people_who_can_join_get_credentials(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    together_call().await?;
    let plus = create!(User::factory() { plan: Plan::Plus }).await?;

    app.post("/calls/room-123/ice-servers")
        .acting_as(&plus)
        .await
        .assert_forbidden();
    app.post("/calls/room-123/ice-servers")
        .await
        .assert_redirect_to("/login");

    http.assert_nothing_sent();

    Ok(())
}
