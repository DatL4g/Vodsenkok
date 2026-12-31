use std::str::SplitWhitespace;
use twilight_model::gateway::payload::incoming::MessageCreate;
use crate::error::BotResult;
use crate::handlers::command::Command;
use crate::state::SharedAppState;

pub struct Kraugl;

impl Command for Kraugl {
    const NAME: &'static str = "kraugl";

    fn parse(_: SplitWhitespace<'_>) -> Option<Self> {
        Some(Self)
    }

    async fn execute(self, state: SharedAppState, trigger: MessageCreate) -> BotResult<()> {
        let haha = state.emoji("hahakroko");

        state.discord
            .create_message(trigger.channel_id)
            .content(&format!("ich kraugl dir gleich mal was {haha}"))
            .await?;

        Ok(())
    }
}