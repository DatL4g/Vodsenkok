use std::str::SplitWhitespace;
use twilight_model::gateway::payload::incoming::MessageCreate;
use crate::error::BotResult;
use crate::handlers::command::Command;
use crate::state::SharedAppState;
use crate::utils::Utils;

pub struct Jeff;

impl Command for Jeff {
    const NAME: &'static str = "jeff";

    fn parse(_: SplitWhitespace<'_>) -> Option<Self> {
        Some(Self {})
    }

    async fn execute(self, state: SharedAppState, trigger: MessageCreate) -> BotResult<()> {
        let content = if Utils::from_cole(&trigger) {
            if Utils::random() {
                "https://static2.klipy.com/ii/4493325008d34b7bf8cd6813cd5c1619/2b/a4/jBg87SJGauhzRefCgh.gif"
            } else {
                "https://static2.klipy.com/ii/d7aec6f6f171607374b2065c836f92f4/4e/56/9H0AwIxa.gif"
            }
        } else {
            "https://static2.klipy.com/ii/d7aec6f6f171607374b2065c836f92f4/4e/56/9H0AwIxa.gif"
        };

        state.discord
            .create_message(trigger.channel_id)
            .content(&content)
            .await?;

        Ok(())
    }
}
