use std::hash::{BuildHasher, RandomState};
use std::str::SplitWhitespace;
use twilight_model::gateway::payload::incoming::MessageCreate;
use twilight_model::id::Id;
use crate::error::BotResult;
use crate::handlers::command::Command;
use crate::state::SharedAppState;

pub struct Aki;

impl Command for Aki {
    const NAME: &'static str = "aki";

    fn parse(_: SplitWhitespace<'_>) -> Option<Self> {
        Some(Aki)
    }

    async fn execute(self, state: SharedAppState, trigger: MessageCreate) -> BotResult<()> {
        let content = match roll_outcome(trigger.author.id == Id::new(656511085020708904)) {
            Outcome::Mommy(c) => c,
            Outcome::Detektivki(c) => c,
            Outcome::Gemeiniki(c) => c,
        };

        state.discord
            .create_message(trigger.channel_id)
            .content(&content)
            .await?;

        Ok(())
    }
}

enum Outcome {
    Mommy(String),
    Detektivki(String),
    Gemeiniki(String),
}

fn random_range(min: u64, max: u64) -> u64 {
    let span = max - min + 1;
    let hash = RandomState::new().hash_one(min ^ max);
    min + (hash % span)
}

fn roll_outcome(boost_mommy: bool) -> Outcome {
    let roll = random_range(0, 99);
    let (w1, w2) = if boost_mommy {
        (60, 20)
    } else {
        (33, 33)
    };

    if roll < w1 {
        Outcome::Mommy("Mommy <a:Aki:1587172359318798389><:GOONING:1587050189313802362>".to_string())
    } else if roll < w1 + w2 {
        Outcome::Detektivki("Detektivki <a:akihide:1587166038066335834>".to_string())
    } else {
        // \<:gemeini:1587491943997374585>
        // https://cdn.discordapp.com/emojis/1587491943997374585.webp?size=32
        Outcome::Gemeiniki("Gemeiniki <:gemeini:1587491943997374585>".to_string())
    }
}