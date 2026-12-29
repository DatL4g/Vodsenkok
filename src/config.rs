use std::env::{var, VarError};
use twilight_model::id::Id;
use twilight_model::id::marker::ChannelMarker;

#[derive(Clone)]
pub struct Config {
    discord_token: String,
    log_channel: Option<u64>,
    nsfw_channel: Option<u64>,
}

impl Config {
    pub fn from_env() -> Result<Self, VarError> {
        let _ = dotenvy::dotenv();

        Ok(Self {
            discord_token: var("DISCORD_TOKEN")?,
            log_channel: var("LOG_CHANNEL").ok().and_then(|s| s.parse().ok()),
            nsfw_channel: var("NSFW_CHANNEL").ok().and_then(|s| s.parse().ok()),
        })
    }

    pub(crate) fn token(&self) -> String {
        self.discord_token.clone()
    }

    pub(crate) fn log_channel(&self) -> Option<Id<ChannelMarker>> {
        self.log_channel.and_then(|v| Id::new_checked(v))
    }

    pub(crate) fn nsfw_channel(&self) -> Option<Id<ChannelMarker>> {
        self.nsfw_channel.and_then(|v| Id::new_checked(v))
    }

    pub fn nick() -> u64 { 692739680143147078 }
    pub fn jeff() -> u64 { 656511085020708904 }
    pub fn mina() -> u64 { 773976581352980542 }
    pub fn cole() -> u64 { 771785311323553824 }
    pub fn aki() -> u64 { 953963771469131776 }
}
