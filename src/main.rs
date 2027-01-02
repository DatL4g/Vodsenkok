mod config;
mod state;
mod error;
mod handlers;
pub mod emoji;
pub mod utils;

use std::error::Error;
use std::sync::Arc;
use tracing::{error, info};
use tracing_subscriber::EnvFilter;
use twilight_gateway::{EventTypeFlags, Shard, StreamExt};
use twilight_model::gateway::{Intents, ShardId};
use twilight_model::gateway::event::Event;
use twilight_model::gateway::payload::incoming::GuildCreate;
use crate::config::Config;
use crate::handlers::reaction::Reaction;
use crate::state::{AppState, SharedAppState};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config = Config::from_env()?;
    let state = AppState::init(config).await?;
    info!("State initialized.");

    let intents = Intents::GUILDS
        | Intents::GUILD_EMOJIS_AND_STICKERS
        | Intents::GUILD_MESSAGES
        | Intents::GUILD_MESSAGE_REACTIONS
        | Intents::MESSAGE_CONTENT;
    let mut shard = Shard::new(ShardId::ONE, state.config.token(), intents);

    let shutdown = tokio::signal::ctrl_c();
    tokio::pin!(shutdown);

    let flags = EventTypeFlags::READY
        | EventTypeFlags::GUILD_CREATE
        | EventTypeFlags::GUILD_EMOJIS_AND_STICKERS
        | EventTypeFlags::MESSAGE_CREATE
        | EventTypeFlags::MESSAGE_DELETE
        | EventTypeFlags::MESSAGE_DELETE_BULK
        | EventTypeFlags::REACTION_REMOVE;

    loop {
        tokio::select! {
            _ = &mut shutdown => {
                info!("Shutting down...");
                break;
            }
            maybe_event = shard.next_event(flags) => {
                let Some(item) = maybe_event else {
                    info!("Gateway-Stream ended");
                    break;
                };

                match item {
                    Ok(event) => {
                        state.standby.process(&event);
                        state.message_cache.update(&event);
                        dispatch_event(Arc::clone(&state), event);
                    }
                    Err(error) => error!(?error, "Gateway-Error"),
                }
            }
        }
    }

    info!("Shutdown complete");
    Ok(())
}

fn dispatch_event(state: SharedAppState, event: Event) {
    match event {
        Event::Ready(ready) => {
            info!(user = %ready.user.name, "Bot ist online");
        }
        Event::GuildCreate(guild_create) => {
            if let GuildCreate::Available(guild) = *guild_create {
                state.update_emotes(&guild.emojis);
            }
        }
        Event::GuildEmojisUpdate(guild_emojis) => {
            state.update_emotes(&guild_emojis.emojis);
        }
        Event::MessageCreate(msg) => {
            if msg.author.bot {
                return;
            }

            handlers::dispatch_message_create(state, *msg);
        }
        Event::ReactionRemove(reaction_remove) => {
            let reaction = *reaction_remove;
            Reaction::removed(state, reaction);
        }
        _ => {}
    }
}
