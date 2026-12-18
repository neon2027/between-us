use app::models::{Call, CallKind, CallUsage, Plan, User};
use laravel::model::create;
use laravel::testing::prelude::*;

fn production_app() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("APP_ENV", "production"), ("SESSION_DRIVER", "memory")])
        .create()
}

fn reverb_app() -> Application {
    app::testing::configure()
        .with_envs([
            ("BROADCAST_CONNECTION", "reverb"),
            ("REVERB_APP_ID", "between-us"),
            ("REVERB_APP_KEY", "test-key"),
            ("REVERB_APP_SECRET", "test-secret"),
        ])
        .create()
}

async fn user_on(plan: Plan) -> laravel::Result<User> {
    create!(User::factory() { plan }).await
}

async fn used_up(user: &User, kind: CallKind) -> laravel::Result<CallUsage> {
    create!(CallUsage {
        user_id: user.id,
        month: laravel::now().format("%Y-%m").to_string(),
        kind,
        minutes: user.plan.minutes(kind) as i32,
        last_counted_at: None::<laravel::time::Timestamp>,
    })
    .await
}

async fn call_by(host: &User, kind: CallKind) -> laravel::Result<Call> {
    create!(Call {
        code: "room-123",
        kind,
        host_id: host.id
    })
    .await
}

#[laravel::test]
async fn each_package_unlocks_its_calls(app: Application) -> laravel::Result<()> {
    for (plan, audio, video) in [
        (Plan::Free, false, false),
        (Plan::Plus, true, false),
        (Plan::Together, true, true),
    ] {
        let user = user_on(plan).await?;

        for (kind, name, allowed) in [(CallKind::Audio, "audio", audio), (CallKind::Video, "video", video)] {
            let response = app.post("/calls").acting_as(&user).form([("kind", name)]).await;

            if allowed {
                let call = Call::first_where(Call::host_id.eq(user.id) & Call::kind.eq(kind))
                    .await?
                    .expect("the call was created");
                response.assert_redirect_to(format!("/calls/{}", call.code));
            } else {
                response.assert_redirect_to("/account");
                app.assert_database_missing("calls", json!({ "host_id": user.id, "kind": name }))
                    .await;
            }
        }
    }

    Ok(())
}

#[laravel::test]
async fn the_account_page_shows_what_the_package_includes(app: Application) -> laravel::Result<()> {
    app.get("/account")
        .acting_as(&user_on(Plan::Free).await?)
        .await
        .assert_see_text_in_order(&[
            "Package",
            "Free",
            "Audio calls",
            "Not included",
            "Video calls",
            "Not included",
        ])
        .assert_see_text("Needs Together");

    app.get("/account")
        .acting_as(&user_on(Plan::Together).await?)
        .await
        .assert_see_text_in_order(&[
            "Together",
            "0 of 600 min used this month",
            "HD · 0 of 600 min used this month",
        ])
        .assert_dont_see_text("Needs Together");

    Ok(())
}

#[laravel::test]
async fn partners_join_the_call_room_by_its_link(app: Application) -> laravel::Result<()> {
    let host = user_on(Plan::Together).await?;
    let partner = user_on(Plan::Together).await?;
    call_by(&host, CallKind::Video).await?;

    app.get("/calls/room-123")
        .acting_as(&partner)
        .await
        .assert_ok()
        .assert_see_text("Call with your partner")
        .assert_see_html(r#"data-code="room-123""#)
        .assert_see_html(r#"data-kind="video""#)
        .assert_see_html(r#"id="camera""#)
        .assert_see_html(r#"src="/between-us-assets/call.js?v="#);

    app.get("/calls/missing").acting_as(&partner).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_partner_without_the_package_is_told_to_upgrade(app: Application) -> laravel::Result<()> {
    let host = user_on(Plan::Together).await?;
    call_by(&host, CallKind::Video).await?;

    app.get("/calls/room-123")
        .acting_as(&user_on(Plan::Plus).await?)
        .await
        .assert_ok()
        .assert_see_text("You can’t join this call")
        .assert_see_text("Video calls aren’t included in Plus. They need Together.")
        .assert_dont_see_html("call.js")
        .assert_dont_see_html(r#"id="call""#);

    Ok(())
}

#[laravel::test(app = reverb_app)]
async fn only_packages_with_the_call_may_join_its_channel(app: Application) -> laravel::Result<()> {
    let host = user_on(Plan::Plus).await?;
    call_by(&host, CallKind::Audio).await?;

    let join = |user: &User| {
        app.post("/broadcasting/auth")
            .acting_as(user)
            .form([("socket_id", "1234.5678"), ("channel_name", "presence-calls.room-123")])
    };

    join(&host)
        .await
        .assert_ok()
        .assert_see(r#"\"name\":"#)
        .assert_see("test-key:");
    join(&user_on(Plan::Together).await?).await.assert_ok();
    join(&user_on(Plan::Free).await?).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn testers_can_switch_packages(app: Application) -> laravel::Result<()> {
    let user = user_on(Plan::Free).await?;

    app.put("/account/plan")
        .acting_as(&user)
        .form([("plan", "together")])
        .await
        .assert_redirect_to("/account");

    app.assert_database_has("users", json!({ "id": user.id, "plan": "together" }))
        .await;

    Ok(())
}

#[laravel::test(app = production_app)]
async fn the_package_switcher_is_off_in_production(app: Application) {
    app.put("/account/plan")
        .form([("plan", "together")])
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn connected_calls_count_one_minute_at_a_time(app: Application) -> laravel::Result<()> {
    let user = user_on(Plan::Plus).await?;
    call_by(&user, CallKind::Audio).await?;
    let beat = || app.post("/calls/room-123/minutes").acting_as(&user);

    beat()
        .await
        .assert_ok()
        .assert_json(json!({ "counted": true, "used": 1, "allowance": 300, "remaining": 299 }));
    beat()
        .await
        .assert_json(json!({ "counted": false, "used": 1, "allowance": 300, "remaining": 299 }));

    app.travel(1.minute());
    beat()
        .await
        .assert_json(json!({ "counted": true, "used": 2, "allowance": 300, "remaining": 298 }));

    assert_eq!(CallUsage::minutes_used(&user, CallKind::Audio).await?, 2);
    assert_eq!(CallUsage::minutes_used(&user, CallKind::Video).await?, 0);

    app.get("/account")
        .acting_as(&user)
        .await
        .assert_see_text("2 of 300 min used this month");

    Ok(())
}

#[laravel::test]
async fn minutes_start_again_each_month(app: Application) -> laravel::Result<()> {
    let user = user_on(Plan::Plus).await?;
    used_up(&user, CallKind::Audio).await?;
    assert_eq!(CallUsage::minutes_left(&user, CallKind::Audio).await?, 0);

    app.travel(1.month());

    assert_eq!(CallUsage::minutes_left(&user, CallKind::Audio).await?, 300);

    Ok(())
}

#[laravel::test]
async fn packages_without_the_call_cannot_count_minutes(app: Application) -> laravel::Result<()> {
    let host = user_on(Plan::Together).await?;
    call_by(&host, CallKind::Video).await?;

    app.post("/calls/room-123/minutes")
        .acting_as(&user_on(Plan::Plus).await?)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test(app = reverb_app)]
async fn used_up_minutes_block_new_calls(app: Application) -> laravel::Result<()> {
    let user = user_on(Plan::Plus).await?;
    call_by(&user, CallKind::Audio).await?;
    used_up(&user, CallKind::Audio).await?;

    app.post("/calls")
        .acting_as(&user)
        .form([("kind", "audio")])
        .await
        .assert_redirect_to("/account")
        .assert_session_has("status", "You’ve used all 300 audio minutes in Plus this month.");

    app.get("/calls/room-123")
        .acting_as(&user)
        .await
        .assert_see_text("You’ve used all 300 audio minutes in Plus this month.")
        .assert_dont_see_html(r#"id="call""#);

    app.post("/broadcasting/auth")
        .acting_as(&user)
        .form([("socket_id", "1234.5678"), ("channel_name", "presence-calls.room-123")])
        .await
        .assert_forbidden();

    app.post("/calls/room-123/minutes")
        .acting_as(&user)
        .await
        .assert_json(json!({ "counted": false, "used": 300, "allowance": 300, "remaining": 0 }));

    Ok(())
}
