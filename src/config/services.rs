use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct AuthSettings {
    #[env(
        "JWT_SECRET",
        default = "defaultSecretKeyThatIsAtLeast256BitsLongForHS256AlgorithmSecurity"
    )]
    pub jwt_secret: String,

    #[env("JWT_ACCESS_TOKEN_EXPIRATION", default = 900000)]
    pub access_token_expiration: i64,

    #[env("JWT_REFRESH_TOKEN_EXPIRATION", default = 604800000)]
    pub refresh_token_expiration: i64,
}
