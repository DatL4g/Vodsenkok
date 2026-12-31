use std::str::SplitWhitespace;
use twilight_model::gateway::payload::incoming::MessageCreate;
use crate::error::BotResult;
use crate::handlers::command::Command;
use crate::state::SharedAppState;

pub struct Nick;

impl Command for Nick {
    const NAME: &'static str = "nick";

    fn parse(_: SplitWhitespace<'_>) -> Option<Self> {
        Some(Self)
    }

    async fn execute(self, state: SharedAppState, trigger: MessageCreate) -> BotResult<()> {
        state.discord
            .create_message(trigger.channel_id)
            .content("https://static2.klipy.com/ii/c3a19a0b747a76e98651f2b9a3cca5ff/2f/8f/NdlMVaeP.gif")
            .await?;

        Ok(())
    }
}