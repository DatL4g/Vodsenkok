use std::str::SplitWhitespace;
use twilight_model::gateway::payload::incoming::MessageCreate;
use crate::config::Config;
use crate::error::BotResult;
use crate::handlers::command::Command;
use crate::state::SharedAppState;
use crate::utils::Utils;

pub struct Aki;

impl Command for Aki {
    const NAME: &'static str = "aki";

    fn parse(_: SplitWhitespace<'_>) -> Option<Self> {
        Some(Aki)
    }

    async fn execute(self, state: SharedAppState, trigger: MessageCreate) -> BotResult<()> {
        let content = match Self::roll_outcome() {
            Outcome::Mommy => {
                let aki = state.emoji("Aki");
                let gooning = state.emoji("GOONING");
                format!("Mommy {aki}{gooning}")
            },
            Outcome::Detektivki => {
                let akihide = state.emoji("akihide");
                format!("Detektivki {akihide}")
            },
            Outcome::Gemeiniki => {
                let gemeini = state.emoji("gemeini");
                format!("Gemeiniki {gemeini}")
            },
        };

        state.discord
            .create_message(trigger.channel_id)
            .content(&content)
            .await?;

        Ok(())
    }
}

trait AkiExt {
    fn roll_outcome() -> Outcome;
}

impl AkiExt for Aki {
    fn roll_outcome() -> Outcome {
        let roll = Utils::random_range(0, 99);
        let (w1, w2) = (33, 33);

        if roll < w1 {
            Outcome::Mommy
        } else if roll < w1 + w2 {
            Outcome::Detektivki
        } else {
            Outcome::Gemeiniki
        }
    }
}

enum Outcome {
    Mommy,
    Detektivki,
    Gemeiniki,
}