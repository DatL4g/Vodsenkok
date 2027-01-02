use twilight_model::channel::message::{AllowedMentions};
use twilight_model::gateway::payload::incoming::ReactionRemove;
use twilight_util::builder::embed::{EmbedBuilder, EmbedFieldBuilder};
use crate::state::SharedAppState;

const EMBED_COLOR_REMOVE: u32 = 0xE74C3C;
const MAX_DESCRIPTION_CHARS: usize = 4000;

pub struct Reaction;
impl Reaction {
    pub fn removed(state: SharedAppState, reaction: ReactionRemove) {
        let Some(log_channel) = state.config.log_channel() else {
            return;
        };
        let url = match reaction.guild_id {
            Some(guild_id) => format!(
                "https://discord.com/channels/{guild_id}/{}/{}",
                reaction.channel_id, reaction.message_id
            ),
            None => { return; }
        };
        let title = if reaction.burst {
            "Super-Reaction entfernt"
        } else {
            "Reaction entfernt"
        };
        let emoji = state.emojis.format_reaction(&reaction.emoji);
        let mut description = state.message_cache
            .message(reaction.message_id)
            .map(|msg| msg.content().to_owned())
            .filter(|content| !content.is_empty());

        if let Some(ref mut text) = description && let Some((byte_idx, _)) = text.char_indices().nth(MAX_DESCRIPTION_CHARS) {
            text.truncate(byte_idx);
            text.push_str("...");
        }

        let mut builder = EmbedBuilder::new()
            .title(title)
            .color(EMBED_COLOR_REMOVE)
            .field(EmbedFieldBuilder::new("Emoji", emoji))
            .field(EmbedFieldBuilder::new("User", format!("<@{}>", reaction.user_id)).inline())
            .field(EmbedFieldBuilder::new("Channel", format!("<#{}>", reaction.channel_id)).inline())
            .url(url);

        if let Some(text) = description {
            builder = builder.description(text);
        }

        let embed = builder.build();

        tokio::spawn(async move {
            state.discord
                .create_message(log_channel)
                .embeds(&[embed])
                .allowed_mentions(Some(&AllowedMentions::default()))
                .await
        });
    }
}