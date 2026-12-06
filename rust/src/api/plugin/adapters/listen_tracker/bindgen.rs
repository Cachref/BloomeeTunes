// AUTO-GENERATED WIT BINDINGS for wasm-component-layer
// DO NOT EDIT - Regenerate using wit-bindgen-wcl

#![allow(dead_code, unused_imports, unused_variables, ambiguous_glob_reexports)]

use anyhow::*;
use waclay::*;
use wasm_runtime_layer::{backend};


// ========== Type Definitions ==========

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Delete,
    Head,
    Patch,
    Options,
}

impl ComponentType for HttpMethod {
    fn ty() -> ValueType {
        ValueType::Enum(EnumType::new(None, [
            "get",
            "post",
            "put",
            "delete",
            "head",
            "patch",
            "options",
        ]).unwrap())
    }

    fn from_value(value: &Value) -> Result<Self> {
        if let Value::Enum(enum_val) = value {
            let discriminant = enum_val.discriminant();
            match discriminant {
                0 => Ok(HttpMethod::Get),
                1 => Ok(HttpMethod::Post),
                2 => Ok(HttpMethod::Put),
                3 => Ok(HttpMethod::Delete),
                4 => Ok(HttpMethod::Head),
                5 => Ok(HttpMethod::Patch),
                6 => Ok(HttpMethod::Options),
                _ => bail!("Invalid enum discriminant: {}", discriminant),
            }
        } else {
            bail!("Expected Enum value")
        }
    }

    fn into_value(self) -> Result<Value> {
        let enum_type = EnumType::new(None, [
            "get",
            "post",
            "put",
            "delete",
            "head",
            "patch",
            "options",
        ]).unwrap();

        let discriminant = match self {
            HttpMethod::Get => 0,
            HttpMethod::Post => 1,
            HttpMethod::Put => 2,
            HttpMethod::Delete => 3,
            HttpMethod::Head => 4,
            HttpMethod::Patch => 5,
            HttpMethod::Options => 6,
        };

        Ok(Value::Enum(Enum::new(enum_type, discriminant)?))
    }
}

impl UnaryComponentType for HttpMethod {}




#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl ComponentType for HttpResponse {
    fn ty() -> ValueType {
        ValueType::Record(
            RecordType::new(
                None,
                [
                    ("status", ValueType::U16),
                    ("headers", ValueType::List(ListType::new(ValueType::Tuple(TupleType::new(None, [ValueType::String, ValueType::String]))))),
                    ("body", ValueType::List(ListType::new(ValueType::U8))),
                ],
            ).unwrap(),
        )
    }

    fn from_value(value: &Value) -> Result<Self> {
        if let Value::Record(record) = value {
            let status = record
                .field("status")
                .ok_or_else(|| anyhow!("Missing 'status' field"))?;
            let headers = record
                .field("headers")
                .ok_or_else(|| anyhow!("Missing 'headers' field"))?;
            let body = record
                .field("body")
                .ok_or_else(|| anyhow!("Missing 'body' field"))?;

            let status = if let Value::U16(x) = status { x } else { bail!("Expected u16") };
            let headers = Vec::<(String, String)>::from_value(&headers)?;
            let body = Vec::<u8>::from_value(&body)?;

            Ok(HttpResponse {
                status,
                headers,
                body,
            })
        } else {
            bail!("Expected Record value")
        }
    }

    fn into_value(self) -> Result<Value> {
        let record = Record::new(
            RecordType::new(
                None,
                [
                    ("status", ValueType::U16),
                    ("headers", ValueType::List(ListType::new(ValueType::Tuple(TupleType::new(None, [ValueType::String, ValueType::String]))))),
                    ("body", ValueType::List(ListType::new(ValueType::U8))),
                ],
            ).unwrap(),
            [
                ("status", Value::U16(self.status)),
                ("headers", self.headers.into_value()?),
                ("body", self.body.into_value()?),
            ],
        )?;
        Ok(Value::Record(record))
    }
}

impl UnaryComponentType for HttpResponse {}




#[derive(Debug, Clone)]
pub struct RequestOptions {
    pub method: HttpMethod,
    pub headers: Option<Vec<(String, String)>>,
    pub body: Option<Vec<u8>>,
    pub timeout_seconds: Option<u32>,
}

impl ComponentType for RequestOptions {
    fn ty() -> ValueType {
        ValueType::Record(
            RecordType::new(
                None,
                [
                    ("method", HttpMethod::ty()),
                    ("headers", ValueType::Option(OptionType::new(ValueType::List(ListType::new(ValueType::Tuple(TupleType::new(None, [ValueType::String, ValueType::String]))))))),
                    ("body", ValueType::Option(OptionType::new(ValueType::List(ListType::new(ValueType::U8))))),
                    ("timeout-seconds", ValueType::Option(OptionType::new(ValueType::U32))),
                ],
            ).unwrap(),
        )
    }

    fn from_value(value: &Value) -> Result<Self> {
        if let Value::Record(record) = value {
            let method = record
                .field("method")
                .ok_or_else(|| anyhow!("Missing 'method' field"))?;
            let headers = record
                .field("headers")
                .ok_or_else(|| anyhow!("Missing 'headers' field"))?;
            let body = record
                .field("body")
                .ok_or_else(|| anyhow!("Missing 'body' field"))?;
            let timeout_seconds = record
                .field("timeout-seconds")
                .ok_or_else(|| anyhow!("Missing 'timeout-seconds' field"))?;

            let method = HttpMethod::from_value(&method)?;
            let headers = Option::<Vec::<(String, String)>>::from_value(&headers)?;
            let body = Option::<Vec::<u8>>::from_value(&body)?;
            let timeout_seconds = Option::<u32>::from_value(&timeout_seconds)?;

            Ok(RequestOptions {
                method,
                headers,
                body,
                timeout_seconds,
            })
        } else {
            bail!("Expected Record value")
        }
    }

    fn into_value(self) -> Result<Value> {
        let record = Record::new(
            RecordType::new(
                None,
                [
                    ("method", HttpMethod::ty()),
                    ("headers", ValueType::Option(OptionType::new(ValueType::List(ListType::new(ValueType::Tuple(TupleType::new(None, [ValueType::String, ValueType::String]))))))),
                    ("body", ValueType::Option(OptionType::new(ValueType::List(ListType::new(ValueType::U8))))),
                    ("timeout-seconds", ValueType::Option(OptionType::new(ValueType::U32))),
                ],
            ).unwrap(),
            [
                ("method", self.method.into_value()?),
                ("headers", self.headers.into_value()?),
                ("body", self.body.into_value()?),
                ("timeout-seconds", self.timeout_seconds.into_value()?),
            ],
        )?;
        Ok(Value::Record(record))
    }
}

impl UnaryComponentType for RequestOptions {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListenSource {
    Streamed,
    Offline,
}

impl ComponentType for ListenSource {
    fn ty() -> ValueType {
        ValueType::Enum(EnumType::new(None, [
            "streamed",
            "offline",
        ]).unwrap())
    }

    fn from_value(value: &Value) -> Result<Self> {
        if let Value::Enum(enum_val) = value {
            let discriminant = enum_val.discriminant();
            match discriminant {
                0 => Ok(ListenSource::Streamed),
                1 => Ok(ListenSource::Offline),
                _ => bail!("Invalid enum discriminant: {}", discriminant),
            }
        } else {
            bail!("Expected Enum value")
        }
    }

    fn into_value(self) -> Result<Value> {
        let enum_type = EnumType::new(None, [
            "streamed",
            "offline",
        ]).unwrap();

        let discriminant = match self {
            ListenSource::Streamed => 0,
            ListenSource::Offline => 1,
        };

        Ok(Value::Enum(Enum::new(enum_type, discriminant)?))
    }
}

impl UnaryComponentType for ListenSource {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubmitOutcome {
    Accepted,
    Retry,
    Rejected,
    AuthFailed,
}

impl ComponentType for SubmitOutcome {
    fn ty() -> ValueType {
        ValueType::Enum(EnumType::new(None, [
            "accepted",
            "retry",
            "rejected",
            "auth-failed",
        ]).unwrap())
    }

    fn from_value(value: &Value) -> Result<Self> {
        if let Value::Enum(enum_val) = value {
            let discriminant = enum_val.discriminant();
            match discriminant {
                0 => Ok(SubmitOutcome::Accepted),
                1 => Ok(SubmitOutcome::Retry),
                2 => Ok(SubmitOutcome::Rejected),
                3 => Ok(SubmitOutcome::AuthFailed),
                _ => bail!("Invalid enum discriminant: {}", discriminant),
            }
        } else {
            bail!("Expected Enum value")
        }
    }

    fn into_value(self) -> Result<Value> {
        let enum_type = EnumType::new(None, [
            "accepted",
            "retry",
            "rejected",
            "auth-failed",
        ]).unwrap();

        let discriminant = match self {
            SubmitOutcome::Accepted => 0,
            SubmitOutcome::Retry => 1,
            SubmitOutcome::Rejected => 2,
            SubmitOutcome::AuthFailed => 3,
        };

        Ok(Value::Enum(Enum::new(enum_type, discriminant)?))
    }
}

impl UnaryComponentType for SubmitOutcome {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatsRange {
    Week,
    Month,
    SixMonths,
    Year,
    AllTime,
}

impl ComponentType for StatsRange {
    fn ty() -> ValueType {
        ValueType::Enum(EnumType::new(None, [
            "week",
            "month",
            "six-months",
            "year",
            "all-time",
        ]).unwrap())
    }

    fn from_value(value: &Value) -> Result<Self> {
        if let Value::Enum(enum_val) = value {
            let discriminant = enum_val.discriminant();
            match discriminant {
                0 => Ok(StatsRange::Week),
                1 => Ok(StatsRange::Month),
                2 => Ok(StatsRange::SixMonths),
                3 => Ok(StatsRange::Year),
                4 => Ok(StatsRange::AllTime),
                _ => bail!("Invalid enum discriminant: {}", discriminant),
            }
        } else {
            bail!("Expected Enum value")
        }
    }

    fn into_value(self) -> Result<Value> {
        let enum_type = EnumType::new(None, [
            "week",
            "month",
            "six-months",
            "year",
            "all-time",
        ]).unwrap();

        let discriminant = match self {
            StatsRange::Week => 0,
            StatsRange::Month => 1,
            StatsRange::SixMonths => 2,
            StatsRange::Year => 3,
            StatsRange::AllTime => 4,
        };

        Ok(Value::Enum(Enum::new(enum_type, discriminant)?))
    }
}

impl UnaryComponentType for StatsRange {}

#[derive(Debug, Clone)]
pub struct StatsItem {
    pub name: String,
    pub subtitle: Option<String>,
    pub plays: u32,
    pub minutes: u32,
    pub image_url: Option<String>,
}

impl ComponentType for StatsItem {
    fn ty() -> ValueType {
        ValueType::Record(
            RecordType::new(
                None,
                [
                    ("name", ValueType::String),
                    ("subtitle", ValueType::Option(OptionType::new(ValueType::String))),
                    ("plays", ValueType::U32),
                    ("minutes", ValueType::U32),
                    ("image-url", ValueType::Option(OptionType::new(ValueType::String))),
                ],
            ).unwrap(),
        )
    }

    fn from_value(value: &Value) -> Result<Self> {
        if let Value::Record(record) = value {
            let name = record
                .field("name")
                .ok_or_else(|| anyhow!("Missing 'name' field"))?;
            let subtitle = record
                .field("subtitle")
                .ok_or_else(|| anyhow!("Missing 'subtitle' field"))?;
            let plays = record
                .field("plays")
                .ok_or_else(|| anyhow!("Missing 'plays' field"))?;
            let minutes = record
                .field("minutes")
                .ok_or_else(|| anyhow!("Missing 'minutes' field"))?;
            let image_url = record
                .field("image-url")
                .ok_or_else(|| anyhow!("Missing 'image-url' field"))?;

            let name = if let Value::String(x) = name { x.to_string() } else { bail!("Expected string") };
            let subtitle = Option::<String>::from_value(&subtitle)?;
            let plays = if let Value::U32(x) = plays { x } else { bail!("Expected u32") };
            let minutes = if let Value::U32(x) = minutes { x } else { bail!("Expected u32") };
            let image_url = Option::<String>::from_value(&image_url)?;

            Ok(StatsItem {
                name,
                subtitle,
                plays,
                minutes,
                image_url,
            })
        } else {
            bail!("Expected Record value")
        }
    }

    fn into_value(self) -> Result<Value> {
        let record = Record::new(
            RecordType::new(
                None,
                [
                    ("name", ValueType::String),
                    ("subtitle", ValueType::Option(OptionType::new(ValueType::String))),
                    ("plays", ValueType::U32),
                    ("minutes", ValueType::U32),
                    ("image-url", ValueType::Option(OptionType::new(ValueType::String))),
                ],
            ).unwrap(),
            [
                ("name", Value::String(self.name.into())),
                ("subtitle", self.subtitle.into_value()?),
                ("plays", Value::U32(self.plays)),
                ("minutes", Value::U32(self.minutes)),
                ("image-url", self.image_url.into_value()?),
            ],
        )?;
        Ok(Value::Record(record))
    }
}

impl UnaryComponentType for StatsItem {}

#[derive(Debug, Clone)]
pub struct ListenEvent {
    pub event_id: String,
    pub track_id: String,
    pub title: String,
    pub artists: Vec<String>,
    pub album: Option<String>,
    pub duration_ms: Option<u64>,
    pub listened_ms: u64,
    pub started_at: u64,
    pub source: ListenSource,
    pub completed: bool,
}

impl ComponentType for ListenEvent {
    fn ty() -> ValueType {
        ValueType::Record(
            RecordType::new(
                None,
                [
                    ("event-id", ValueType::String),
                    ("track-id", ValueType::String),
                    ("title", ValueType::String),
                    ("artists", ValueType::List(ListType::new(ValueType::String))),
                    ("album", ValueType::Option(OptionType::new(ValueType::String))),
                    ("duration-ms", ValueType::Option(OptionType::new(ValueType::U64))),
                    ("listened-ms", ValueType::U64),
                    ("started-at", ValueType::U64),
                    ("source", ListenSource::ty()),
                    ("completed", ValueType::Bool),
                ],
            ).unwrap(),
        )
    }

    fn from_value(value: &Value) -> Result<Self> {
        if let Value::Record(record) = value {
            let event_id = record
                .field("event-id")
                .ok_or_else(|| anyhow!("Missing 'event-id' field"))?;
            let track_id = record
                .field("track-id")
                .ok_or_else(|| anyhow!("Missing 'track-id' field"))?;
            let title = record
                .field("title")
                .ok_or_else(|| anyhow!("Missing 'title' field"))?;
            let artists = record
                .field("artists")
                .ok_or_else(|| anyhow!("Missing 'artists' field"))?;
            let album = record
                .field("album")
                .ok_or_else(|| anyhow!("Missing 'album' field"))?;
            let duration_ms = record
                .field("duration-ms")
                .ok_or_else(|| anyhow!("Missing 'duration-ms' field"))?;
            let listened_ms = record
                .field("listened-ms")
                .ok_or_else(|| anyhow!("Missing 'listened-ms' field"))?;
            let started_at = record
                .field("started-at")
                .ok_or_else(|| anyhow!("Missing 'started-at' field"))?;
            let source = record
                .field("source")
                .ok_or_else(|| anyhow!("Missing 'source' field"))?;
            let completed = record
                .field("completed")
                .ok_or_else(|| anyhow!("Missing 'completed' field"))?;

            let event_id = if let Value::String(x) = event_id { x.to_string() } else { bail!("Expected string") };
            let track_id = if let Value::String(x) = track_id { x.to_string() } else { bail!("Expected string") };
            let title = if let Value::String(x) = title { x.to_string() } else { bail!("Expected string") };
            let artists = Vec::<String>::from_value(&artists)?;
            let album = Option::<String>::from_value(&album)?;
            let duration_ms = Option::<u64>::from_value(&duration_ms)?;
            let listened_ms = if let Value::U64(x) = listened_ms { x } else { bail!("Expected u64") };
            let started_at = if let Value::U64(x) = started_at { x } else { bail!("Expected u64") };
            let source = ListenSource::from_value(&source)?;
            let completed = if let Value::Bool(x) = completed { x } else { bail!("Expected bool") };

            Ok(ListenEvent {
                event_id,
                track_id,
                title,
                artists,
                album,
                duration_ms,
                listened_ms,
                started_at,
                source,
                completed,
            })
        } else {
            bail!("Expected Record value")
        }
    }

    fn into_value(self) -> Result<Value> {
        let record = Record::new(
            RecordType::new(
                None,
                [
                    ("event-id", ValueType::String),
                    ("track-id", ValueType::String),
                    ("title", ValueType::String),
                    ("artists", ValueType::List(ListType::new(ValueType::String))),
                    ("album", ValueType::Option(OptionType::new(ValueType::String))),
                    ("duration-ms", ValueType::Option(OptionType::new(ValueType::U64))),
                    ("listened-ms", ValueType::U64),
                    ("started-at", ValueType::U64),
                    ("source", ListenSource::ty()),
                    ("completed", ValueType::Bool),
                ],
            ).unwrap(),
            [
                ("event-id", Value::String(self.event_id.into())),
                ("track-id", Value::String(self.track_id.into())),
                ("title", Value::String(self.title.into())),
                ("artists", self.artists.into_value()?),
                ("album", self.album.into_value()?),
                ("duration-ms", self.duration_ms.into_value()?),
                ("listened-ms", Value::U64(self.listened_ms)),
                ("started-at", Value::U64(self.started_at)),
                ("source", self.source.into_value()?),
                ("completed", Value::Bool(self.completed)),
            ],
        )?;
        Ok(Value::Record(record))
    }
}

impl UnaryComponentType for ListenEvent {}

#[derive(Debug, Clone)]
pub struct ListenStats {
    pub range: StatsRange,
    pub total_plays: u64,
    pub total_minutes: u64,
    pub streamed_plays: u64,
    pub offline_plays: u64,
    pub current_streak_days: u32,
    pub top_tracks: Vec<StatsItem>,
    pub top_artists: Vec<StatsItem>,
    pub top_albums: Vec<StatsItem>,
}

impl ComponentType for ListenStats {
    fn ty() -> ValueType {
        ValueType::Record(
            RecordType::new(
                None,
                [
                    ("range", StatsRange::ty()),
                    ("total-plays", ValueType::U64),
                    ("total-minutes", ValueType::U64),
                    ("streamed-plays", ValueType::U64),
                    ("offline-plays", ValueType::U64),
                    ("current-streak-days", ValueType::U32),
                    ("top-tracks", ValueType::List(ListType::new(StatsItem::ty()))),
                    ("top-artists", ValueType::List(ListType::new(StatsItem::ty()))),
                    ("top-albums", ValueType::List(ListType::new(StatsItem::ty()))),
                ],
            ).unwrap(),
        )
    }

    fn from_value(value: &Value) -> Result<Self> {
        if let Value::Record(record) = value {
            let range = record
                .field("range")
                .ok_or_else(|| anyhow!("Missing 'range' field"))?;
            let total_plays = record
                .field("total-plays")
                .ok_or_else(|| anyhow!("Missing 'total-plays' field"))?;
            let total_minutes = record
                .field("total-minutes")
                .ok_or_else(|| anyhow!("Missing 'total-minutes' field"))?;
            let streamed_plays = record
                .field("streamed-plays")
                .ok_or_else(|| anyhow!("Missing 'streamed-plays' field"))?;
            let offline_plays = record
                .field("offline-plays")
                .ok_or_else(|| anyhow!("Missing 'offline-plays' field"))?;
            let current_streak_days = record
                .field("current-streak-days")
                .ok_or_else(|| anyhow!("Missing 'current-streak-days' field"))?;
            let top_tracks = record
                .field("top-tracks")
                .ok_or_else(|| anyhow!("Missing 'top-tracks' field"))?;
            let top_artists = record
                .field("top-artists")
                .ok_or_else(|| anyhow!("Missing 'top-artists' field"))?;
            let top_albums = record
                .field("top-albums")
                .ok_or_else(|| anyhow!("Missing 'top-albums' field"))?;

            let range = StatsRange::from_value(&range)?;
            let total_plays = if let Value::U64(x) = total_plays { x } else { bail!("Expected u64") };
            let total_minutes = if let Value::U64(x) = total_minutes { x } else { bail!("Expected u64") };
            let streamed_plays = if let Value::U64(x) = streamed_plays { x } else { bail!("Expected u64") };
            let offline_plays = if let Value::U64(x) = offline_plays { x } else { bail!("Expected u64") };
            let current_streak_days = if let Value::U32(x) = current_streak_days { x } else { bail!("Expected u32") };
            let top_tracks = Vec::<StatsItem>::from_value(&top_tracks)?;
            let top_artists = Vec::<StatsItem>::from_value(&top_artists)?;
            let top_albums = Vec::<StatsItem>::from_value(&top_albums)?;

            Ok(ListenStats {
                range,
                total_plays,
                total_minutes,
                streamed_plays,
                offline_plays,
                current_streak_days,
                top_tracks,
                top_artists,
                top_albums,
            })
        } else {
            bail!("Expected Record value")
        }
    }

    fn into_value(self) -> Result<Value> {
        let record = Record::new(
            RecordType::new(
                None,
                [
                    ("range", StatsRange::ty()),
                    ("total-plays", ValueType::U64),
                    ("total-minutes", ValueType::U64),
                    ("streamed-plays", ValueType::U64),
                    ("offline-plays", ValueType::U64),
                    ("current-streak-days", ValueType::U32),
                    ("top-tracks", ValueType::List(ListType::new(StatsItem::ty()))),
                    ("top-artists", ValueType::List(ListType::new(StatsItem::ty()))),
                    ("top-albums", ValueType::List(ListType::new(StatsItem::ty()))),
                ],
            ).unwrap(),
            [
                ("range", self.range.into_value()?),
                ("total-plays", Value::U64(self.total_plays)),
                ("total-minutes", Value::U64(self.total_minutes)),
                ("streamed-plays", Value::U64(self.streamed_plays)),
                ("offline-plays", Value::U64(self.offline_plays)),
                ("current-streak-days", Value::U32(self.current_streak_days)),
                ("top-tracks", self.top_tracks.into_value()?),
                ("top-artists", self.top_artists.into_value()?),
                ("top-albums", self.top_albums.into_value()?),
            ],
        )?;
        Ok(Value::Record(record))
    }
}

impl UnaryComponentType for ListenStats {}

// ========== Host Imports ==========

/// Host trait for interface: component:listen-tracker/utils
pub trait UtilsHost {
    fn http_request(&mut self, url: String, options: RequestOptions) -> Result<HttpResponse, String>;
    fn random_number(&mut self) -> u64;
    fn current_unix_timestamp(&mut self) -> u64;
    fn storage_set(&mut self, key: String, value: String) -> bool;
    fn storage_get(&mut self, key: String) -> Option<String>;
    fn storage_delete(&mut self, key: String) -> bool;
}

pub mod imports {
    use super::*;

    pub fn register_utils_host<T: UtilsHost + 'static, E: backend::WasmEngine>(
        linker: &mut Linker,
        store: &mut Store<T, E>,
    ) -> Result<()> {
        let host_interface = linker
            .define_instance("component:listen-tracker/utils".try_into().unwrap())
            .context("Failed to define host interface")?;

        host_interface
            .define_func(
                "http-request",
                Func::new(
                    &mut *store,
                    FuncType::new(
                        [ValueType::String, RequestOptions::ty(), ],
                        [ValueType::Result(ResultType::new(Some(HttpResponse::ty()), Some(ValueType::String)))],
                    ),
                    |mut ctx, params, results| {
                        let url = if let Value::String(s) = &params[0] { s.to_string() } else { bail!("Expected string") };
                        let options = RequestOptions::from_value(&params[1])?;
                        let result = ctx.data_mut().http_request(url, options);
                        results[0] = result.into_value()?;
                        Ok(())
                    },
                ),
            )
            .context("Failed to define http-request function")?;

        host_interface
            .define_func(
                "random-number",
                Func::new(
                    &mut *store,
                    FuncType::new(
                        [],
                        [ValueType::U64],
                    ),
                    |mut ctx, params, results| {
                        let result = ctx.data_mut().random_number();
                        results[0] = Value::U64(result);
                        Ok(())
                    },
                ),
            )
            .context("Failed to define random-number function")?;

        host_interface
            .define_func(
                "current-unix-timestamp",
                Func::new(
                    &mut *store,
                    FuncType::new(
                        [],
                        [ValueType::U64],
                    ),
                    |mut ctx, params, results| {
                        let result = ctx.data_mut().current_unix_timestamp();
                        results[0] = Value::U64(result);
                        Ok(())
                    },
                ),
            )
            .context("Failed to define current-unix-timestamp function")?;

        host_interface
            .define_func(
                "storage-set",
                Func::new(
                    &mut *store,
                    FuncType::new(
                        [ValueType::String, ValueType::String, ],
                        [ValueType::Bool],
                    ),
                    |mut ctx, params, results| {
                        let key = if let Value::String(s) = &params[0] { s.to_string() } else { bail!("Expected string") };
                        let value = if let Value::String(s) = &params[1] { s.to_string() } else { bail!("Expected string") };
                        let result = ctx.data_mut().storage_set(key, value);
                        results[0] = Value::Bool(result);
                        Ok(())
                    },
                ),
            )
            .context("Failed to define storage-set function")?;

        host_interface
            .define_func(
                "storage-get",
                Func::new(
                    &mut *store,
                    FuncType::new(
                        [ValueType::String, ],
                        [ValueType::Option(OptionType::new(ValueType::String))],
                    ),
                    |mut ctx, params, results| {
                        let key = if let Value::String(s) = &params[0] { s.to_string() } else { bail!("Expected string") };
                        let result = ctx.data_mut().storage_get(key);
                        results[0] = result.into_value()?;
                        Ok(())
                    },
                ),
            )
            .context("Failed to define storage-get function")?;

        host_interface
            .define_func(
                "storage-delete",
                Func::new(
                    &mut *store,
                    FuncType::new(
                        [ValueType::String, ],
                        [ValueType::Bool],
                    ),
                    |mut ctx, params, results| {
                        let key = if let Value::String(s) = &params[0] { s.to_string() } else { bail!("Expected string") };
                        let result = ctx.data_mut().storage_delete(key);
                        results[0] = Value::Bool(result);
                        Ok(())
                    },
                ),
            )
            .context("Failed to define storage-delete function")?;

        Ok(())
    }

}

// ========== Guest Exports ==========

pub mod exports_types {
    use super::*;

    pub const INTERFACE_NAME: &str = "component:listen-tracker/types";

}

pub mod exports_tracker_api {
    use super::*;

    pub const INTERFACE_NAME: &str = "component:listen-tracker/tracker-api";

    #[allow(clippy::type_complexity)]
    pub fn get_submit_listens<T, E: backend::WasmEngine>(
        instance: &Instance,
        _store: &mut Store<T, E>,
    ) -> Result<TypedFunc<Vec<ListenEvent>, Result<SubmitOutcome, String>>> {
        let interface = instance
            .exports()
            .instance(&INTERFACE_NAME.try_into().unwrap())
            .ok_or_else(|| anyhow!("Interface not found"))?;

        interface
            .func("submit-listens")
            .ok_or_else(|| anyhow!("Function 'submit-listens' not found"))?
            .typed::<Vec<ListenEvent>, Result<SubmitOutcome, String>>()
    }

    #[allow(clippy::type_complexity)]
    pub fn get_get_stats<T, E: backend::WasmEngine>(
        instance: &Instance,
        _store: &mut Store<T, E>,
    ) -> Result<TypedFunc<StatsRange, Result<ListenStats, String>>> {
        let interface = instance
            .exports()
            .instance(&INTERFACE_NAME.try_into().unwrap())
            .ok_or_else(|| anyhow!("Interface not found"))?;

        interface
            .func("get-stats")
            .ok_or_else(|| anyhow!("Function 'get-stats' not found"))?
            .typed::<StatsRange, Result<ListenStats, String>>()
    }

}
