//! Live Activities for Rust applications, behind one interface.
//!
//! An application or a framework plugin talks to [`LiveActivity`]; a platform implements
//! [`LiveActivityBackend`]. The default backends are the `activitykit` crate on iOS and the
//! `liveupdate` crate on Android, used as they are. [`LiveActivity::builder`] connects the two
//! sides: an application names its event sink, a platform or a framework plugin its backend,
//! and whatever is not named is the default.
//!
//! ```no_run
//! use liveactivity::{EndInput, StartInput, UpdateInput};
//!
//! # async fn run() -> liveactivity::Result<()> {
//! let live = liveactivity::LiveActivity::builder()
//!     .event_sink(|event: liveactivity::Event| println!("{event:?}"))
//!     .build()?;
//!
//! let order = live
//!     .start(StartInput::progress("order:42", "Order 42", "Preparing", 0.1))
//!     .await?;
//! live.update(UpdateInput::progress(&order.id, 1, "Order 42", "On the way", 0.6))
//!     .await?;
//! live.end(EndInput::new(&order.id)).await?;
//! # Ok(())
//! # }
//! ```

// The one exception is the main-thread check of `wait`.
#![deny(unsafe_code)]
// docs.rs builds every feature and marks the items of `server`.
#![cfg_attr(docsrs, feature(doc_cfg))]
// REQ-N-002: a value that is not there is an error to answer, and no reason to end the host's process. Tests may
// unwrap: a test that panics has failed.
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

#[cfg(feature = "app")]
pub mod android;
#[cfg(feature = "app")]
mod backend;
#[cfg(feature = "app")]
mod blocking;

/// The contract alone: the requests, records, layout types, errors and checks, without the service. A framework
/// plugin re-exports this as its own types.
pub mod contract {
    pub use crate::error::{ERROR_CODES, Error, Result};
    pub use crate::event::{
        HandledEvent, OpenedEvent, PushCommand, PushedEvent, StartedEvent, StateEvent, UnknownEvent,
    };
    pub use crate::image::{
        ImageInput, MAX_IMAGE_BYTES, MAX_IMAGE_HEIGHT, MAX_IMAGE_WIDTH, check_image,
    };
    pub use crate::layout::*;
    pub use crate::models::*;
    pub use crate::tokens::{
        PushToStartTokenEvent, PushTokenEvent, PushTokens, TOKENS_KEPT, UpdatedEvent,
    };
    pub use crate::validation::{Validate, parse_request, validate_request};
}

mod error;
mod event;
mod image;
#[cfg(feature = "app")]
pub mod ios;
#[cfg(feature = "app")]
mod keyed;
mod layout;
mod models;
#[cfg(feature = "app")]
mod native;
pub mod push;
#[cfg(feature = "app")]
mod reader;
#[cfg(feature = "app")]
mod service;
#[cfg(feature = "testkit")]
pub mod testkit;
mod tokens;
mod validation;

/// The iOS engine crate, so a caller builds its kit with the same version.
#[doc(no_inline)]
pub use ::activitykit;
/// The Android engine crate, so a caller implements its bridge against the same version.
#[doc(no_inline)]
pub use ::liveupdate;
#[cfg(feature = "app")]
pub use backend::{BackendFuture, LiveActivityBackend};
#[cfg(feature = "app")]
pub use blocking::{block_on, wait};
pub use error::{ERROR_CODES, Error, Result};
pub use event::{
    BackendContext, Event, EventSink, HandledEvent, OpenedEvent, PushCommand, PushedEvent,
    StartedEvent, StateEvent, UnknownEvent,
};
pub use image::{
    ImageInput, MAX_IMAGE_BYTES, MAX_IMAGE_HEIGHT, MAX_IMAGE_WIDTH, check_image, write as write_png,
};
#[cfg(feature = "app")]
pub use keyed::{Activity, LayoutActivity};
pub use layout::*;
pub use models::*;
#[cfg(feature = "app")]
pub use native::{UnsupportedBackend, connect_native};
#[cfg(feature = "app")]
pub use service::{Builder, LiveActivity};
pub use tokens::{PushToStartTokenEvent, PushTokenEvent, PushTokens, TOKENS_KEPT, UpdatedEvent};
pub use validation::{Validate, parse_request, validate_request};
