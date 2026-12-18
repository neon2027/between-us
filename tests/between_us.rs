use laravel::testing::prelude::*;

#[laravel::test]
async fn visitors_can_play_and_download_the_guide_without_signing_in(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "text/html")
        .assert_see_text_in_order(&[
            "Today’s question",
            "Answer together",
            "Surprise us",
            "Mood check-in",
            "This or that",
            "Date roulette",
            "Seven Little Dates",
            "Download guide",
        ])
        .assert_see_html(r#"href="/between-us-assets/main.css?v="#)
        .assert_see_html(r#"src="/between-us-assets/main.js?v="#)
        .assert_see_html(r#"src="/between-us-assets/cover.png""#)
        .assert_see_html(r#"href="/guide/download""#)
        .assert_see_html(r#"href="/pricing""#)
        .assert_see_html(r#"href="/login""#)
        .assert_dont_see_text("₱");
}

#[laravel::test]
async fn the_pricing_page_compares_the_packages(app: Application) {
    app.get("/pricing")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "text/html")
        .assert_see_text_in_order(&[
            "Free",
            "₱0",
            "Plus",
            "₱249",
            "Audio calls · 300 min / month",
            "Together",
            "₱499",
            "HD video calls · 600 min / month",
            "More time together for every peso",
            "Compare packages",
        ])
        .assert_see_html(r#"href="/between-us-assets/pricing.css?v="#)
        .assert_see_html(r#"role="img""#)
        .assert_dont_see_html("main.js");
}

#[laravel::test]
async fn the_browser_can_load_the_activity_assets(app: Application) {
    for name in [
        "main.js",
        "main.css",
        "pricing.css",
        "auth.css",
        "love.svg",
        "bay.png",
        "cover.png",
        "DMSans_400Regular.ttf",
        "DMSans_700Bold.ttf",
        "Fraunces_700Bold.ttf",
    ] {
        let response = app.get(format!("/between-us-assets/{name}")).await;
        response.assert_ok();
        assert!(!response.bytes().is_empty(), "{name} is empty");
    }
}

#[laravel::test]
async fn the_download_always_returns_the_original_workbook(app: Application) {
    let workbook = std::fs::read("resources/between-us/BetweenUs-Guide.pdf").unwrap();
    assert!(workbook.starts_with(b"%PDF-"));

    for url in ["/guide/download", "/guide/download?file=other.pdf"] {
        let response = app.get(url).await;
        response
            .assert_ok()
            .assert_download("BetweenUs-Guide.pdf")
            .assert_header("content-type", "application/pdf")
            .assert_header("x-content-type-options", "nosniff")
            .assert_header_missing("set-cookie");
        assert!(response.bytes() == workbook.as_slice());
    }

    app.get("/guide/download/other.pdf").await.assert_not_found();
    app.get("/BetweenUs-Guide.pdf").await.assert_not_found();
    app.get("/resources/between-us/BetweenUs-Guide.pdf")
        .await
        .assert_not_found();
}
