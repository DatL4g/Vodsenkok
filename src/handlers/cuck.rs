use std::str::SplitWhitespace;
use tracing::info;
use twilight_model::gateway::payload::incoming::MessageCreate;
use crate::error::BotResult;
use crate::handlers::command::Command;
use crate::state::SharedAppState;

pub struct Cuck;

impl Command for Cuck {
    const NAME: &'static str = "cuckstoel";

    fn parse(_: SplitWhitespace<'_>) -> Option<Self> {
        Some(Cuck)
    }

    async fn execute(self, state: SharedAppState, trigger: MessageCreate) -> BotResult<()> {
        let Some(nsfw) = state.config.nsfw_channel() else {
            info!("NSFW Channel not found");
            return Ok(());
        };

        if trigger.channel_id != nsfw {
            return Ok(());
        }

        state.discord
            .create_message(trigger.channel_id)
            .content("https://static2.klipy.com/ii/9294a2e836d178ddc22430dd7765727e/22/f7/PV8dOYJAKQgIdxsLqW.gif")
            .await?;

        Ok(())
    }
}