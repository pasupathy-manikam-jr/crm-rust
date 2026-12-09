use laravel::config::Section;

/// OricCRM's own settings (PHP `config/app.php` additions).
#[derive(Debug, Clone, Section)]
pub struct Crm {
    /// The subfolder the app is served from (`crm-rust` on staging), without slashes; empty at the domain root.
    #[env("APP_PATH_PREFIX", default = "")]
    pub path_prefix: String,
    /// Business time zone: "today", due dates and SLA hours follow it.
    #[env("APP_TIMEZONE", default = "Asia/Kuala_Lumpur")]
    pub timezone: String,
    /// ISO 4217 code every amount is recorded in.
    #[env("APP_CURRENCY", default = "MYR")]
    pub currency: String,
    /// Offer the seeded logins on the sign-in page. Never on a live server.
    #[env("DEMO_LOGINS", default = false)]
    pub demo_logins: bool,
    /// Let webhooks call private and local network addresses (local testing only).
    #[env("WEBHOOKS_ALLOW_PRIVATE", default = false)]
    pub webhooks_allow_private: bool,
}

impl Crm {
    /// `/crm-rust`, or an empty string at the domain root.
    pub fn base_path(&self) -> String {
        let prefix = self.path_prefix.trim_matches('/');
        if prefix.is_empty() {
            String::new()
        } else {
            format!("/{prefix}")
        }
    }
}

pub fn crm() -> Crm {
    laravel::config().section::<Crm>().clone()
}
