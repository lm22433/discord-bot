use async_trait::async_trait;
use poise::serenity_prelude as serenity;

pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Context<'a> = poise::Context<'a, Data, Error>;
pub type Command = poise::Command<Data, Error>;

pub struct Data {
    pub modules: Vec<Box<dyn Module>>,
}

#[async_trait]
pub trait Module: Send + Sync {
    fn name(&self) -> &'static str;

    /// Slash commands this module adds.
    fn commands(&self) -> Vec<Command> {
        vec![]
    }

    /// Called for every Discord event.
    async fn on_event(
        &self,
        _ctx: &serenity::Context,
        _event: &serenity::FullEvent,
    ) -> Result<(), Error> {
        Ok(())
    }
}
