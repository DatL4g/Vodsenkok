use std::collections::HashMap;
use std::sync::RwLock;
use twilight_model::channel::message::EmojiReactionType;
use twilight_model::guild::Emoji;
use twilight_model::id::Id;
use twilight_model::id::marker::EmojiMarker;

#[derive(Default)]
struct EmojiMaps {
    by_name: HashMap<String, String>,
    by_id: HashMap<Id<EmojiMarker>, String>
}

#[derive(Default)]
pub struct EmojiCache {
    maps: RwLock<EmojiMaps>,
}

impl EmojiCache {

    pub fn format_emoji(emoji: &Emoji) -> String {
        Self::build_emoji(emoji.animated, emoji.id, &emoji.name)
    }

    pub fn format_reaction(&self, emoji: &EmojiReactionType) -> String {
        match emoji {
            EmojiReactionType::Unicode { name } => name.clone(),
            EmojiReactionType::Custom { animated, id, name } => {
                let resolved_name = match name.as_deref() {
                    Some(n) => n.to_string(),
                    None => self.get_name_by_id(*id).unwrap_or_else(|| "emoji".to_string())
                };
                Self::build_emoji(*animated, *id, &resolved_name)
            }
        }
    }

    fn build_emoji(animated: bool, id: Id<EmojiMarker>, name: &str) -> String {
        let prefix = if animated { "a" } else { "" };
        format!("<{prefix}:{name}:{id}>")
    }

    pub fn replace_all(&self, emojis: &[Emoji]) {
        let mut maps = self.maps.write().unwrap_or_else(|e| e.into_inner());
        maps.by_name.clear();
        maps.by_id.clear();

        maps.by_name.reserve(emojis.len());
        maps.by_id.reserve(emojis.len());

        for emoji in emojis {
            maps.by_name.insert(emoji.name.to_ascii_lowercase(), Self::format_emoji(&emoji));
            maps.by_id.insert(emoji.id, emoji.name.clone());
        }
    }

    pub fn get(&self, name: &str) -> String {
        let maps = self.maps.read().unwrap_or_else(|e| e.into_inner());

        maps.by_name.get(&name.to_ascii_lowercase())
            .cloned()
            .unwrap_or_else(|| format!(":{name}:"))
    }

    fn get_name_by_id(&self, id: Id<EmojiMarker>) -> Option<String> {
        let maps = self.maps.read().ok()?;
        maps.by_id.get(&id).cloned()
    }
}