use std::env::{var, VarError};

#[derive(Clone)]
pub struct Config {
    discord_token: String
}

impl Config {
    pub fn from_env() -> Result<Self, VarError> {
        let _ = dotenvy::dotenv();

        Ok(Self {
            discord_token: var("DISCORD_TOKEN")?,
        })
    }

    pub(crate) fn token(&self) -> String {
        self.discord_token.clone()
    }
}
