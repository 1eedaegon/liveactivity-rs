use crate::{
    ActivityRecord, BackendContext, Capabilities, EndInput, Error, LayoutActivityRecord,
    LayoutEndInput, LayoutReplaceInput, LayoutStartInput, LayoutUpdateInput, PermissionKind,
    Permissions, PushTokens, Result, StartInput, UpdateInput,
};
use std::{future::Future, pin::Pin, sync::Arc};

/// Boxed future of the object-safe backend interface.
pub type BackendFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T>> + Send + 'a>>;

fn unsupported<'a, T: 'a>(message: &'static str) -> BackendFuture<'a, T> {
    Box::pin(async move { Err(Error::unsupported_feature(message)) })
}

/// What a platform implements to show Live Activities: one method per command of the contract.
///
/// The five template commands and the two queries are required. Layouts, permission requests,
/// images, queued events and the settings of promotion have defaults, so a backend that draws
/// templates only is complete.
/// The requests are validated before they reach a backend.
pub trait LiveActivityBackend: Send + Sync + 'static {
    /// Takes where to send taps. The builder calls this once, before any command. The default has no taps to send.
    fn attach(&self, events: BackendContext) -> Result<()> {
        let _ = events;
        Ok(())
    }

    /// What the backend can do on this device.
    fn capabilities(&self) -> BackendFuture<'_, Capabilities>;

    /// The operating system's permissions.
    fn permissions(&self) -> BackendFuture<'_, Permissions>;

    /// Starts a progress or timer activity.
    fn start(&self, input: StartInput) -> BackendFuture<'_, ActivityRecord>;

    /// Replaces the content of a progress or timer activity.
    fn update(&self, input: UpdateInput) -> BackendFuture<'_, ActivityRecord>;

    /// Ends a progress or timer activity.
    fn end(&self, input: EndInput) -> BackendFuture<'_, ActivityRecord>;

    /// The progress and timer activities the backend knows.
    fn list(&self) -> BackendFuture<'_, Vec<ActivityRecord>>;

    /// Asks the operating system for a permission. The default cannot ask.
    fn request_permissions(&self, kind: PermissionKind) -> BackendFuture<'_, Permissions> {
        let _ = kind;
        unsupported("This backend cannot request permissions.")
    }

    /// Starts a layout activity. The default draws no layouts.
    fn start_layout(&self, input: LayoutStartInput) -> BackendFuture<'_, LayoutActivityRecord> {
        let _ = input;
        unsupported("This backend draws no layouts.")
    }

    /// Replaces the values of a layout activity. The default draws no layouts.
    fn update_layout(&self, input: LayoutUpdateInput) -> BackendFuture<'_, LayoutActivityRecord> {
        let _ = input;
        unsupported("This backend draws no layouts.")
    }

    /// Replaces the layout of a layout activity, with its values. The default replaces none: a backend that has
    /// no such command says so.
    fn replace_layout(&self, input: LayoutReplaceInput) -> BackendFuture<'_, LayoutActivityRecord> {
        let _ = input;
        unsupported("This backend replaces no layout.")
    }

    /// Ends a layout activity. The default draws no layouts.
    fn end_layout(&self, input: LayoutEndInput) -> BackendFuture<'_, LayoutActivityRecord> {
        let _ = input;
        unsupported("This backend draws no layouts.")
    }

    /// The layout activities the backend knows. The default has none.
    fn list_layout(&self) -> BackendFuture<'_, Vec<LayoutActivityRecord>> {
        Box::pin(async { Ok(Vec::new()) })
    }

    /// Stores a checked PNG under `name` for `image` nodes that name it. The default stores none.
    fn write_image(&self, name: String, png: Vec<u8>) -> BackendFuture<'_, ()> {
        let _ = (name, png);
        unsupported("This backend stores no images.")
    }

    /// The push tokens the backend holds since launch. The default has no pushes and holds none.
    fn push_tokens(&self) -> BackendFuture<'_, PushTokens> {
        Box::pin(async { Ok(PushTokens::default()) })
    }

    /// Sends the taps the platform queued to the event sink. A platform that calls back needs
    /// nothing here, which is the default.
    fn sync_events(&self) -> BackendFuture<'_, ()> {
        Box::pin(async { Ok(()) })
    }

    /// Asks the system for the screen where a person allows or stops the application's Live
    /// Updates. The default has none; a backend that wraps another forwards it.
    fn open_promotion_settings(&self) -> BackendFuture<'_, ()> {
        unsupported("This backend has no settings of promotion.")
    }
}

impl<T: LiveActivityBackend + ?Sized> LiveActivityBackend for Arc<T> {
    fn attach(&self, events: BackendContext) -> Result<()> {
        (**self).attach(events)
    }

    fn capabilities(&self) -> BackendFuture<'_, Capabilities> {
        (**self).capabilities()
    }

    fn permissions(&self) -> BackendFuture<'_, Permissions> {
        (**self).permissions()
    }

    fn start(&self, input: StartInput) -> BackendFuture<'_, ActivityRecord> {
        (**self).start(input)
    }

    fn update(&self, input: UpdateInput) -> BackendFuture<'_, ActivityRecord> {
        (**self).update(input)
    }

    fn end(&self, input: EndInput) -> BackendFuture<'_, ActivityRecord> {
        (**self).end(input)
    }

    fn list(&self) -> BackendFuture<'_, Vec<ActivityRecord>> {
        (**self).list()
    }

    fn request_permissions(&self, kind: PermissionKind) -> BackendFuture<'_, Permissions> {
        (**self).request_permissions(kind)
    }

    fn start_layout(&self, input: LayoutStartInput) -> BackendFuture<'_, LayoutActivityRecord> {
        (**self).start_layout(input)
    }

    fn update_layout(&self, input: LayoutUpdateInput) -> BackendFuture<'_, LayoutActivityRecord> {
        (**self).update_layout(input)
    }

    fn replace_layout(&self, input: LayoutReplaceInput) -> BackendFuture<'_, LayoutActivityRecord> {
        (**self).replace_layout(input)
    }

    fn end_layout(&self, input: LayoutEndInput) -> BackendFuture<'_, LayoutActivityRecord> {
        (**self).end_layout(input)
    }

    fn list_layout(&self) -> BackendFuture<'_, Vec<LayoutActivityRecord>> {
        (**self).list_layout()
    }

    fn write_image(&self, name: String, png: Vec<u8>) -> BackendFuture<'_, ()> {
        (**self).write_image(name, png)
    }

    fn push_tokens(&self) -> BackendFuture<'_, PushTokens> {
        (**self).push_tokens()
    }

    fn sync_events(&self) -> BackendFuture<'_, ()> {
        (**self).sync_events()
    }

    fn open_promotion_settings(&self) -> BackendFuture<'_, ()> {
        (**self).open_promotion_settings()
    }
}
