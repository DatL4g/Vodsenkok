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
        let content = if Utils::from_mina(&trigger) {
            match Self::roll_outcome() {
                Outcome::GoodBoy => Some("https://static2.klipy.com/ii/a15b48460c436e1e92c85ffc680932cc/49/a5/uUXsBwDE.gif".to_string()),
                Outcome::Daddy => {
                    let gooning = state.emoji("GOONING");
                    Some(format!("Daddy {gooning}"))
                }
                Outcome::Nerd => None
            }
        } else if Utils::from_cole(&trigger) {
            if Utils::random() {
                Some("https://static2.klipy.com/ii/4493325008d34b7bf8cd6813cd5c1619/2b/a4/jBg87SJGauhzRefCgh.gif".to_string())
            } else {
                None
            }
        } else {
            None
        };

        let outcome = content.unwrap_or("https://static2.klipy.com/ii/d7aec6f6f171607374b2065c836f92f4/4e/56/9H0AwIxa.gif".to_string());

        state.discord
            .create_message(trigger.channel_id)
            .content(&outcome)
            .await?;

        Ok(())
    }
}

trait JeffExt {
    fn roll_outcome() -> Outcome;
}

impl JeffExt for Jeff {
    fn roll_outcome() -> Outcome {
        let roll = Utils::random_range(0, 99);
        let (w1, w2) = (60, 20);

        if roll < w1 {
            Outcome::GoodBoy
        } else if roll < w1 + w2 {
            Outcome::Daddy
        } else {
            Outcome::Nerd
        }
    }
}

enum Outcome {
    GoodBoy,
    Daddy,
    Nerd
}