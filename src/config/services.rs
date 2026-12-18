use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section, serde::Serialize)]
pub struct CallServer {
    #[env("REVERB_APP_KEY", default = "")]
    pub key: String,
    #[env("REVERB_HOST", default = "localhost")]
    pub host: String,
    #[env("REVERB_PORT", default = 8080)]
    pub port: u16,
    #[env("REVERB_SCHEME", default = "http")]
    pub scheme: String,
}

#[derive(Clone, Section)]
pub struct CloudflareTurn {
    #[env("CLOUDFLARE_TURN_KEY_ID")]
    pub key_id: Option<String>,
    #[env("CLOUDFLARE_TURN_KEY_SECRET")]
    pub key_secret: Option<String>,
}
