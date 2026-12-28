use std::env::VarError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum BotError {
    #[error("Discord HTTP-Error: {0}")]
    DiscordHttp(#[from] twilight_http::Error),

    #[error("Discord Deserialization Failure: {0}")]
    DiscordDeserialization(#[from] twilight_http::response::DeserializeBodyError),

    #[error("Configuration-Error: {0}")]
    Config(#[from] VarError),
}

pub type BotResult<T> = Result<T, BotError>;