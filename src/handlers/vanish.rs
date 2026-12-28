use std::str::SplitWhitespace;
use twilight_model::channel::message::Embed;
use twilight_model::gateway::payload::incoming::MessageCreate;
use twilight_model::id::Id;
use twilight_model::id::marker::MessageMarker;
use twilight_util::builder::embed::{EmbedBuilder, EmbedFieldBuilder, EmbedFooterBuilder};
use crate::error::BotResult;
use crate::handlers::command::Command;
use crate::state::SharedAppState;

const SEARCH_LIMIT: u16 = 20;
const MAX_DELETE_COUNT: usize = 5;
const EMBED_COLOR_DELETE: u32 = 0xE74C3C;
const MAX_DESCRIPTION_CHARS: usize = 4000;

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

        let mut deleted_entries: Vec<(Id<MessageMarker>, String)> = Vec::with_capacity(target_count);

        if let Some(msg_ids) = state.message_cache.channel_messages(channel_id) {
            let iter = msg_ids.iter()
                .copied()
                .filter(|id| *id < trigger.id)
                .filter_map(|id| {
                    let msg = state.message_cache.message(id)?;
                    (msg.author() == author_id).then(|| (id, msg.content().to_owned()))
                });

            if target_count == 1 {
                if let Some(entry) = iter.max_by_key(|(id, _)| *id) {
                    deleted_entries.push(entry)
                }
            } else {
                let mut cached_entries: Vec<(Id<MessageMarker>, String)> = iter.collect();
                cached_entries.sort_unstable_by(|a, b| b.0.cmp(&a.0));
                deleted_entries.extend(cached_entries.into_iter().take(target_count));
            }
        }

        if deleted_entries.len() < target_count {
            let messages = state.discord
                .channel_messages(channel_id)
                .before(trigger.id)
                .limit(SEARCH_LIMIT)
                .await?
                .models()
                .await?;

            for msg in messages {
                if deleted_entries.len() >= target_count {
                    break;
                }

                if msg.author.id == author_id && !deleted_entries.iter().any(|(id, _)| *id == msg.id) {
                    deleted_entries.push((msg.id, msg.content));
                }
            }
        }

        let mut to_delete: Vec<Id<MessageMarker>> = Vec::with_capacity(deleted_entries.len() + 1);
        to_delete.push(trigger.id);
        to_delete.extend(deleted_entries.iter().map(|(id, _)| *id));

        if to_delete.len() >= 2 {
            state.discord.delete_messages(channel_id, &to_delete).await?;
        } else {
            state.discord.delete_message(channel_id, trigger.id).await?;
        }

        if !deleted_entries.is_empty() {
            match state.config.log_channel() {
                Some(channel) => {
                    if let Some(embed) = build_log_embed(&trigger, &deleted_entries) {
                        state.discord.create_message(channel).embeds(&[embed]).await?;
                    }
                }
                _ => {}
            }
        }

        Ok(())
    }
}

fn build_log_embed(
    trigger: &MessageCreate,
    deleted: &[(Id<MessageMarker>, String)],
) -> Option<Embed> {
    let mut description = String::new();

    for (id, content) in deleted.iter().rev() {
        if content.is_empty() {
            continue;
        }

        description.push_str(content);
        description.push_str("\n\n");
    }

    if description.is_empty() {
        return None;
    }

    if let Some((byte_idx, _)) = description.char_indices().nth(MAX_DESCRIPTION_CHARS) {
        description.truncate(byte_idx);
        description.push_str("...")
    }

    Some(
        EmbedBuilder::new()
            .title(format!("{} Nachricht(en) mit !v gelöscht", deleted.len()))
            .color(EMBED_COLOR_DELETE)
            .description(description)
            .field(
                EmbedFieldBuilder::new("Channel", format!("<#{}>", trigger.channel_id)).inline()
            )
            .field(
                EmbedFieldBuilder::new("Autor", format!("<@{}>", trigger.author.id)).inline()
            )
            .footer(
                EmbedFooterBuilder::new(format!("User: {}", trigger.author.name))
            )
            .build()
    )
}