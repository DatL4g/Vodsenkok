use std::hash::{BuildHasher, RandomState};
use std::str::SplitWhitespace;
use twilight_model::channel::message::{AllowedMentions, MentionType};
use twilight_model::gateway::payload::incoming::MessageCreate;
use twilight_model::id::Id;
use twilight_model::id::marker::UserMarker;
use crate::error::BotResult;
use crate::handlers::command::Command;
use crate::state::SharedAppState;

const MIN_PRICE: u64 = 100;
const MAX_PRICE: u64 = 10_000;

pub struct Washing {
    pub target: Id<UserMarker>
}

impl Command for Washing {
    const NAME: &'static str = "waschmaschine";

    fn parse(mut args: SplitWhitespace<'_>) -> Option<Self> {
        let arg = args.next()?;
        if args.next().is_some() {
            return None;
        }

        let target = parse_user_mention(arg)?;
        Some(Self { target })
    }

    async fn execute(self, state: SharedAppState, trigger: MessageCreate) -> BotResult<()> {
        if !trigger.mentions.iter().any(|m| m.id == self.target) {
            return Ok(());
        }

        let price = random_range(MIN_PRICE, MAX_PRICE);
        let content = format!("<@{}> Das macht dann bitte {price} Euro", self.target);

        state.discord
            .create_message(trigger.channel_id)
            .content(&content)
            .allowed_mentions(Some(&AllowedMentions { parse: vec![MentionType::Users], ..Default::default() }))
            .await?;

        Ok(())
    }
}

fn parse_user_mention(s: &str) -> Option<Id<UserMarker>> {
    let inner = s.strip_prefix("<@")?.strip_suffix('>')?;
    let id_str = inner.strip_prefix('!').unwrap_or(inner);
    let raw: u64 = id_str.parse().ok()?;
    Id::new_checked(raw)
}

fn random_range(min: u64, max: u64) -> u64 {
    let span = max - min + 1;
    let hash = RandomState::new().hash_one(min ^ max);
    min + (hash % span)
}