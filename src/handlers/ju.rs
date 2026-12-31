use std::str::SplitWhitespace;
use twilight_model::gateway::payload::incoming::MessageCreate;
use crate::error::BotResult;
use crate::handlers::command::Command;
use crate::state::SharedAppState;
use crate::utils::Utils;

pub struct Ju;

impl Command for Ju {
    const NAME: &'static str = "ju";

    fn parse(_: SplitWhitespace<'_>) -> Option<Self> {
        Some(Self)
    }

    async fn execute(self, state: SharedAppState, trigger: MessageCreate) -> BotResult<()> {
        let content = if Utils::random() {
            "Doppel Alpha https://klipy.com/gifs/tom-mc-nair-as-a-werewolf".to_string()
        } else {
            let stefan = state.emoji("Stefan");
            format!("ICH HASSE JEFF {stefan}")
        };

        state.discord
            .create_message(trigger.channel_id)
            .content(&content)
            .await?;

        Ok(())
    }
}