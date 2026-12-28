use std::str::SplitWhitespace;
use twilight_model::gateway::payload::incoming::MessageCreate;
use crate::error::BotResult;
use crate::state::SharedAppState;

pub trait Command: Sized + Send + 'static {
    const NAME: &'static str;

    fn prefix() -> &'static str {
        "!"
    }

    fn matches(cmd: &str) -> bool {
        let prefix = Self::prefix();

        cmd.len() == prefix.len() + Self::NAME.len()
            && cmd.is_ascii()
            && cmd.starts_with(prefix)
            && cmd[prefix.len()..].eq_ignore_ascii_case(Self::NAME)
    }

    fn parse(args: SplitWhitespace<'_>) -> Option<Self>;

    fn execute(self, state: SharedAppState, msg: MessageCreate) -> impl Future<Output = BotResult<()>> + Send;
}
