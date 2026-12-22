use std::sync::mpsc::Receiver;
use std::time::Duration;

use anyhow::Result;
use arc_swap::Cache;
use ureq::Agent;
use ureq::http::HeaderValue;

use crate::config::{Config, SharedConfig};
use crate::courses::{Courses, SharedCourses};
use crate::http;
use crate::result_ext::ResultExt;
use crate::storage;
use crate::util;
use crate::webhook::message::Message;
use crate::webhook::race::Race;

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

            if let Message::Race(race) = &mut message {
                self.send_race(config, courses, race).log_err();
            }
        }
    }

    fn send_race(
        &mut self,
        config: &Config,
        courses: &Courses,
        race: &mut storage::Race,
    ) -> Result<()> {
        self.buf.clear();
        let race = Race::new(courses, &config.name, &config.url, race);
        serde_json::to_writer(&mut self.buf, &race)?;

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
