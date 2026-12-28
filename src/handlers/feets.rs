use std::str::SplitWhitespace;
use tracing::info;
use twilight_model::channel::message::{AllowedMentions, MentionType};
use twilight_model::gateway::payload::incoming::MessageCreate;
use twilight_model::id::Id;
use crate::error::BotResult;
use crate::handlers::command::Command;
use crate::state::SharedAppState;

pub struct Feets {
    pub target: String
}

impl Command for Feets {
    const NAME: &'static str = "feets";

    fn parse(args: SplitWhitespace<'_>) -> Option<Self> {
        let mut target = String::new();

        for part in args {
            if !target.is_empty() {
                target.push(' ');
            }
            target.push_str(part);
        }

        if target.is_empty() {
            return None;
        }

        Some(Self { target })
    }

    async fn execute(self, state: SharedAppState, trigger: MessageCreate) -> BotResult<()> {
        let Some(nsfw) = state.config.nsfw_channel() else {
            info!("NSFW Channel not found");
            return Ok(());
        };

        if trigger.channel_id != nsfw {
            return Ok(());
        }

        let image = if trigger.author.id == Id::new(692739680143147078) {
            "https://static2.klipy.com/ii/d7aec6f6f171607374b2065c836f92f4/90/8b/FvjdF5DX.gif"
        } else {
            "https://static.klipy.com/ii/e7539ef2aad336edaa067c28ee130b3c/5b/82/5qAmEEdxGSsanGZFCtuz.gif"
        };
        let content = format!(
            "<@{}> füßelt {} ganz [dolle]({})",
            trigger.author.id, self.target, image
        );

        state.discord
            .create_message(trigger.channel_id)
            .content(&content)
            .allowed_mentions(Some(&AllowedMentions { parse: vec![MentionType::Users], ..Default::default() }))
            .await?;

        Ok(())
    }
}