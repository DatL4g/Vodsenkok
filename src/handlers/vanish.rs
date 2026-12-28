use std::str::SplitWhitespace;
use twilight_model::gateway::payload::incoming::MessageCreate;
use twilight_model::id::Id;
use twilight_model::id::marker::MessageMarker;
use crate::error::BotResult;
use crate::handlers::command::Command;
use crate::state::SharedAppState;

const SEARCH_LIMIT: u16 = 20;
const MAX_DELETE_COUNT: usize = 5;

pub struct Vanish {
    pub count: usize,
}

impl Command for Vanish {
    const NAME: &'static str = "v";

    fn parse(mut args: SplitWhitespace<'_>) -> Option<Self> {
        let count = match args.next() {
            None => 1,
            Some(num) if args.next().is_none() => num
            .parse::<isize>()
            .ok()?
            .clamp(1, MAX_DELETE_COUNT as isize) as usize,
            _ => return None,
        };

        Some(Self { count })
    }

    async fn execute(self, state: SharedAppState, trigger: MessageCreate) -> BotResult<()> {
        let target_count = self.count.clamp(1, MAX_DELETE_COUNT);
        let channel_id = trigger.channel_id;
        let author_id = trigger.author.id;

        let mut to_delete: Vec<Id<MessageMarker>> = Vec::with_capacity(target_count + 1);
        to_delete.push(trigger.id);

        if let Some(msg_ids) = state.message_cache.channel_messages(channel_id) {
            let iter = msg_ids.iter()
                .copied()
                .filter(|id| *id < trigger.id)
                .filter(|id| {
                    state.message_cache.message(*id).is_some_and(|m| m.author() == author_id)
                });

            if target_count == 1 {
                if let Some(id) = iter.max() {
                    to_delete.push(id);
                }
            } else {
                let mut cached_ids: Vec<Id<MessageMarker>> = iter.collect();
                cached_ids.sort_unstable_by(|a, b| b.cmp(a));
                to_delete.extend(cached_ids.into_iter().take(target_count));
            }
        }

        if to_delete.len() - 1 < target_count {
            let messages = state.discord
                .channel_messages(channel_id)
                .before(trigger.id)
                .limit(SEARCH_LIMIT)
                .await?
                .models()
                .await?;

            for msg in messages {
                if to_delete.len() - 1 >= target_count {
                    break;
                }
                if msg.author.id == author_id && !to_delete.contains(&msg.id) {
                    to_delete.push(msg.id);
                }
            }
        }

        if to_delete.len() >= 2 {
            state.discord.delete_messages(channel_id, &to_delete).await?;
        } else {
            state.discord.delete_message(channel_id, trigger.id).await?;
        }

        Ok(())
    }
}