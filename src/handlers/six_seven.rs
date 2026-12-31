use std::str::SplitWhitespace;
use twilight_model::gateway::payload::incoming::MessageCreate;
use crate::error::BotResult;
use crate::handlers::command::Command;
use crate::state::SharedAppState;
use crate::utils::Utils;

pub struct SixSeven;

impl Command for SixSeven {
    const NAME: &'static str = "67";

    fn parse(_: SplitWhitespace<'_>) -> Option<Self> {
        Some(Self)
    }

    async fn execute(self, state: SharedAppState, trigger: MessageCreate) -> BotResult<()> {
        let content = if Utils::random() {
            "https://klipy.com/gifs/oot-remake-link-67-1"
        } else {
            "https://klipy.com/gifs/tung-tung-tung-sahur-67"
        };

        state.discord
            .create_message(trigger.channel_id)
            .content(content)
            .await?;

        Ok(())
    }
}