use std::sync::Arc;
use twilight_cache_inmemory::{InMemoryCache};
use crate::config::Config;
use twilight_http::Client as DiscordHttpClient;
use twilight_standby::Standby;
use crate::error::BotResult;

pub struct AppState {
    pub config: Config,
    pub discord: DiscordHttpClient,
    pub standby: Standby,
    pub message_cache: InMemoryCache
}

pub type SharedAppState = Arc<AppState>;

impl AppState {

    const MESSAGE_CACHE_SIZE: usize = 50;

    pub async fn init(config: Config) -> BotResult<SharedAppState> {
        let discord = DiscordHttpClient::new(config.token());
        let standby = Standby::new();
        let message_cache = InMemoryCache::builder().message_cache_size(Self::MESSAGE_CACHE_SIZE).build();

        Ok(Arc::new(AppState { config, discord, standby, message_cache }))
    }
}