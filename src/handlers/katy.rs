use std::str::SplitWhitespace;
use twilight_model::gateway::payload::incoming::MessageCreate;
use crate::error::BotResult;
use crate::handlers::command::Command;
use crate::state::SharedAppState;

pub struct Katy;

impl Command for Katy {
    const NAME: &'static str = "katy";

    fn parse(_: SplitWhitespace<'_>) -> Option<Self> {
        Some(Self)
    }

    async fn execute(self, state: SharedAppState, trigger: MessageCreate) -> BotResult<()> {
        let poro_pls = state.emoji("poroPls");

        state.discord
            .create_message(trigger.channel_id)
            .content(&format!("{poro_pls}{poro_pls}{poro_pls}{poro_pls}{poro_pls}"))
            .await?;

        Ok(())
    }
}