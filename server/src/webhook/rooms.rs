use std::fmt::{Display, Formatter, Result};
use std::time::Instant;

use heapless::Vec;
use serde::Serialize;

use crate::formats::online::*;
use crate::formats::version;
use crate::ser;
use crate::storage::Stats;
use crate::webhook::parts::{AvatarUrl, Footer, PlayersValue, RoomName, RoomUrl};
use crate::website::Duration;

#[derive(Serialize)]
pub struct Rooms<'a> {
    username: &'a str,
    #[serde(serialize_with = "ser::serialize_display")]
    avatar_url: AvatarUrl<'a>,
    embeds: Vec<Embed<'a>, 10>,
}

impl<'a> Rooms<'a> {
    pub fn new(username: &'a str, url: &'a str, stats: &Stats) -> Self {
        let avatar_url = AvatarUrl { base_url: url };
        let player_count_field = Field::new("Players", stats.player_count);
        let room_count_field = Field::new("Rooms", stats.room_count);
        let version_field = Field::new("Version", version::VERSION);
        let stats_embed =
            StatsEmbed { fields: (player_count_field, room_count_field, version_field) };
        let embeds = Vec::from_array([Embed::Stats(stats_embed)]);
        Self { username, avatar_url, embeds }
    }
}

#[derive(Serialize)]
#[serde(untagged)]
enum Embed<'a> {
    Stats(StatsEmbed),
    Room(RoomEmbed<'a>),
}

#[derive(Serialize)]
struct StatsEmbed {
    fields: (Field<u64>, Field<u64>, Field<&'static str>),
}

#[derive(Serialize)]
struct RoomEmbed<'a> {
    #[serde(serialize_with = "ser::serialize_display")]
    title: RoomName,
    #[serde(serialize_with = "ser::serialize_display")]
    url: RoomUrl<'a>,
    fields: (Field<PlayersValue>,),
    footer: Footer<RoomFooterText>,
}

struct RoomFooterText {
    frame_rate: FrameRate,
    mode: ModeIndex,
    start: Instant,
}

impl Display for RoomFooterText {
    fn fmt(&self, f: &mut Formatter) -> Result {
        let uptime = Duration(self.start.elapsed());
        write!(f, "{} · {} · {}", self.frame_rate, self.mode, uptime)
    }
}

#[derive(Serialize)]
struct Field<T: Display> {
    name: &'static str,
    #[serde(serialize_with = "ser::serialize_display")]
    value: T,
    inline: bool,
}

impl<T: Display> Field<T> {
    const fn new(name: &'static str, value: T) -> Self {
        Self { name, value, inline: true }
    }
}
