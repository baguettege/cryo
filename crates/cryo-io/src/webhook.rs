use anyhow::Result;
use reqwest::{Url, IntoUrl, blocking::Client};
use serde::Serialize;

/// A Discord webhook endpoint.
pub struct Webhook {
    url: Url,
    client: Client,
}

impl Webhook {
    /// Creates a new [`Webhook`] from a Discord webhook URL.
    ///
    /// Returns [`Err`] if `url` is not a valid URL.
    pub fn new(url: impl IntoUrl) -> Result<Self> {
        Ok(Self {
            url: url.into_url()?,
            client: Client::new(),
        })
    }

    /// Sends a message as a Discord embed, blocking until completion.
    ///
    /// Returns [`Err`] if the request fails or the webhook returns an error response.
    pub fn send(&self, message: impl AsRef<str>) -> Result<()> {
        let payload = Payload {
            embeds: [
                Embed {
                    description: message.as_ref(),
                    color: 0xF5CBF4, // Pink
                },
            ],
        };

        self.client
            .post(self.url.clone())
            .json(&payload)
            .send()?
            .error_for_status()?;
        Ok(())
    }
}

#[derive(Debug, Serialize)]
struct Payload<'a> {
    embeds: [Embed<'a>; 1],
}

#[derive(Debug, Serialize)]
struct Embed<'a> {
    description: &'a str,
    color: u32,
}