use std::hash::{BuildHasher, RandomState};
use twilight_model::gateway::payload::incoming::MessageCreate;
use twilight_model::id::Id;
use twilight_model::id::marker::UserMarker;
use crate::config::Config;

pub struct Utils;

impl Utils {
    pub fn random_range(min: u64, max: u64) -> u64 {
        let span = max - min + 1;
        let hash = RandomState::new().hash_one(min ^ max);
        min + (hash % span)
    }

    pub fn random() -> bool {
        RandomState::new().hash_one(0u8) & 1 == 0
    }

    pub fn parse_user_mention(s: &str) -> Option<Id<UserMarker>> {
        let inner = s.strip_prefix("<@")?.strip_suffix('>')?;
        let id_str = inner.strip_prefix('!').unwrap_or(inner);
        let raw: u64 = id_str.parse().ok()?;

        Id::new_checked(raw)
    }

    pub fn from_user_id(user: Id<UserMarker>, msg: &MessageCreate) -> bool {
        msg.author.id == user
    }

    pub fn from_user(user: u64, msg: &MessageCreate) -> bool {
        let Some(user_id) = Id::new_checked(user) else {
            return false;
        };

        Self::from_user_id(user_id, msg)
    }

    pub fn from_jeff(msg: &MessageCreate) -> bool {
        Self::from_user(Config::jeff(), msg)
    }

    pub fn from_nick(msg: &MessageCreate) -> bool {
        Self::from_user(Config::nick(), msg)
    }

    pub fn from_mina(msg: &MessageCreate) -> bool {
        Self::from_user(Config::mina(), msg)
    }

    pub fn from_cole(msg: &MessageCreate) -> bool {
        Self::from_user(Config::cole(), msg)
    }

    pub fn from_aki(msg: &MessageCreate) -> bool {
        Self::from_user(Config::aki(), msg)
    }

    pub fn mentions_user_id(user: Id<UserMarker>, msg: &MessageCreate) -> bool {
        msg.mentions.iter().any(|u| u.id == user)
    }

    pub fn mentions_user(user: u64, msg: &MessageCreate) -> bool {
        let Some(user_id) = Id::new_checked(user) else {
            return false;
        };

        Self::mentions_user_id(user_id, msg)
    }

    pub fn mentions_jeff(msg: &MessageCreate) -> bool {
        Self::mentions_user(Config::jeff(), msg)
    }

    pub fn mentions_nick(msg: &MessageCreate) -> bool {
        Self::mentions_user(Config::nick(), msg)
    }

    pub fn mentions_mina(msg: &MessageCreate) -> bool {
        Self::mentions_user(Config::mina(), msg)
    }

    pub fn mentions_cole(msg: &MessageCreate) -> bool {
        Self::mentions_user(Config::cole(), msg)
    }

    pub fn mentions_aki(msg: &MessageCreate) -> bool {
        Self::mentions_user(Config::aki(), msg)
    }
}