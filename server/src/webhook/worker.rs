use std::sync::mpsc::Receiver;
use std::time::Duration;

use anyhow::Result;
use arc_swap::Cache;
use serde::Serialize;
use ureq::Agent;
use ureq::http::HeaderValue;

use crate::config::{Config, SharedConfig};
use crate::courses::SharedCourses;
use crate::http;
use crate::result_ext::ResultExt;
use crate::util;
use crate::webhook::message::Message;
use crate::webhook::race::Race;
use crate::webhook::rooms::Rooms;

pub struct Worker {
    config: SharedConfig,
    courses: SharedCourses,
    message_receiver: Receiver<Message>,
    buf: Vec<u8>,
    agent: Agent,
}

impl Worker {
    pub fn new(
        config: SharedConfig,
        courses: SharedCourses,
        message_receiver: Receiver<Message>,
    ) -> Self {
        Self { config, courses, message_receiver, buf: vec![], agent: http::agent() }
    }

    pub fn run(mut self) -> ! {
        let mut config = Cache::new(self.config.clone());
        let mut courses = Cache::new(self.courses.clone());
        loop {
            let mut message = self.message_receiver.recv().unwrap();

            let config = config.load();
            let courses = courses.load();

            match &mut message {
                Message::Race(race) => {
                    let race = Race::new(courses, &config.name, &config.url, race);
                    self.send(config, &race).log_err();
                }
                Message::Stats(stats) => {
                    let rooms = Rooms::new(&config.name, &config.url, stats);
                    self.send(config, &rooms).log_err();
                }
            }
        }
    }

    fn send(&mut self, config: &Config, x: &impl Serialize) -> Result<()> {
        self.buf.clear();
        serde_json::to_writer(&mut self.buf, x)?;

        let Some(webhook) = &config.discord_webhook else { return Ok(()) };
        util::retry(5, Duration::from_secs(1), || {
            self.agent
                .post(&webhook.0)
                .content_type(HeaderValue::from_static("application/json"))
                .send(&self.buf)
        })?;

        Ok(())
    }
}
