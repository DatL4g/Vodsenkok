use std::collections::HashMap;
use std::sync::RwLock;
use twilight_model::guild::Emoji;

#[derive(Default)]
pub struct EmojiCache {
    map: RwLock<HashMap<String, String>>
}

impl EmojiCache {

    pub fn format_emoji(emoji: &Emoji) -> String {
        let prefix = if emoji.animated { "a" } else { "" };
        format!("<{prefix}:{}:{}>", emoji.name, emoji.id)
    }

    pub fn replace_all(&self, emojis: &[Emoji]) {
        let mut map = self.map.write().unwrap_or_else(|e| e.into_inner());
        map.clear();
        map.reserve(emojis.len());
        for emoji in emojis {
            map.insert(emoji.name.to_ascii_lowercase(), Self::format_emoji(&emoji));
        }
    }

    pub fn get(&self, name: &str) -> String {
        let map = self.map.read().unwrap_or_else(|e| e.into_inner());

        map.get(&name.to_ascii_lowercase())
            .cloned()
            .unwrap_or_else(|| format!(":{name}:"))
    }
}