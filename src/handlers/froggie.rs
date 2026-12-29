use std::str::SplitWhitespace;
use twilight_model::gateway::payload::incoming::MessageCreate;
use crate::error::BotResult;
use crate::handlers::command::Command;
use crate::state::SharedAppState;

pub struct Froggie;

impl Command for Froggie {
    const NAME: &'static str = "froggie";

    fn parse(_: SplitWhitespace<'_>) -> Option<Self> {
        Some(Self)
    }

    async fn execute(self, state: SharedAppState, trigger: MessageCreate) -> BotResult<()> {
        let kok = state.emoji("kok");

        state.discord
            .create_message(trigger.channel_id)
            .content(&format!("Jetzt gebt mir all eure {kok}s"))
            .await?;

        Ok(())
    }
}