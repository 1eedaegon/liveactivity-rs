//! The member `liveupdate.layer` of a data message: this crate's own message of an activity's key, which liveupdate's
//! push entry hands to this crate's on the device.

use super::{Event, Message};
use crate::{Alert, EndPolicy, Error, Layout, LayoutSnapshot, LayoutStartInput, Result, Style};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The member of a data map that liveupdate hands to the layer above it.
pub(crate) const LAYER_KEY: &str = "liveupdate.layer";

const VERSION: u64 = 1;

/// The member as JSON: the command, the key, and what the command carries.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Wire {
    pub(crate) v: u64,
    pub(crate) command: String,
    pub(crate) activity_key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) start: Option<LayoutStartInput>,
    /// The layout and the styles of a replace, under the names a start has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) layout: Option<Layout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) styles: Option<BTreeMap<String, Style>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) snapshot: Option<LayoutSnapshot>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) alert: Option<Alert>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) policy: Option<EndPolicy>,
}

/// What a member asks of the device, read back.
#[cfg(feature = "app")]
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Layer {
    Start(Box<LayoutStartInput>),
    Update {
        snapshot: LayoutSnapshot,
        alert: Option<Alert>,
    },
    /// The replace, named by the activity's key where the application's call has the id.
    Replace(Box<crate::LayoutReplaceInput>),
    End {
        snapshot: Option<LayoutSnapshot>,
        policy: EndPolicy,
        /// The layout that the last content comes with, and its styles.
        layout: Option<Laid>,
    },
}

/// A layout with its styles.
#[cfg(feature = "app")]
pub(crate) type Laid = (Box<Layout>, Option<BTreeMap<String, Style>>);

impl Wire {
    /// The member of `message`, as the server sends it.
    pub(crate) fn of(message: &Message) -> Self {
        let wire = |command: &str| Self {
            v: VERSION,
            command: command.into(),
            activity_key: message.key.clone(),
            start: None,
            layout: None,
            styles: None,
            snapshot: None,
            alert: message.alert.clone(),
            policy: None,
        };
        match &message.event {
            Event::Start { input, .. } => Self {
                start: Some((**input).clone()),
                ..wire("start")
            },
            Event::Update(snapshot) => Self {
                snapshot: Some((**snapshot).clone()),
                ..wire("update")
            },
            Event::Replace { layout, snapshot } => Self {
                layout: Some((**layout).clone()),
                styles: message.styles.clone(),
                snapshot: Some((**snapshot).clone()),
                ..wire("replace")
            },
            Event::End => Self {
                layout: message.final_layout.as_deref().cloned(),
                styles: message.styles.clone(),
                snapshot: message.final_content.clone(),
                policy: message.policy.clone(),
                ..wire("end")
            },
        }
    }

    /// The JSON text of the member.
    pub(crate) fn text(&self) -> Result<String> {
        serde_json::to_string(self).map_err(|_| Error::invalid())
    }
}

/// The device's side: the member read back.
#[cfg(feature = "app")]
impl Wire {
    /// The member's text read as this version's, or nothing: a later version or another shape is no message of
    /// this crate's.
    pub(crate) fn read(member: &str) -> Option<Self> {
        // On a stack of the reader's own: the member may hold a whole request (REQ-N-003).
        let wire: Self = crate::reader::read(member.as_bytes())?;
        let known = matches!(
            wire.command.as_str(),
            "start" | "update" | "replace" | "end"
        );
        (wire.v == VERSION && known).then_some(wire)
    }

    /// The snapshot's revision, as liveupdate's outcome names it; none for an end without content.
    pub(crate) fn revision(&self) -> Option<u64> {
        match self.command.as_str() {
            "start" => self.start.as_ref().map(|start| start.snapshot.revision),
            "update" | "replace" => self.snapshot.as_ref().map(|snapshot| snapshot.revision),
            _ => None,
        }
    }

    /// What the member asks for, or `INVALID_INPUT` when its members do not belong to its command.
    pub(crate) fn layer(self) -> Result<Layer> {
        let refused = || Error::new("INVALID_INPUT", "The members do not belong to the command.");
        // A layout belongs to a replace, which needs one, and to an end that has a last content. Styles belong to
        // a layout.
        let last = self.snapshot.is_some();
        let layout: Option<Laid> = match (self.command.as_str(), self.layout, self.styles) {
            ("replace", Some(layout), styles) => Some((Box::new(layout), styles)),
            ("end", Some(layout), styles) if last => Some((Box::new(layout), styles)),
            ("start" | "update" | "end", None, None) => None,
            _ => return Err(refused()),
        };
        match (
            self.command.as_str(),
            self.start,
            self.snapshot,
            self.policy,
        ) {
            ("replace", None, Some(snapshot), None) => {
                let (layout, styles) = layout.ok_or_else(refused)?;
                let replace = crate::LayoutReplaceInput {
                    styles,
                    alert: self.alert,
                    ..crate::LayoutReplaceInput::new(self.activity_key, *layout, snapshot)
                };
                Ok(Layer::Replace(Box::new(replace)))
            }
            ("start", Some(start), None, None) if start.activity_key == self.activity_key => {
                Ok(Layer::Start(Box::new(start)))
            }
            ("update", None, Some(snapshot), None) => Ok(Layer::Update {
                snapshot,
                alert: self.alert,
            }),
            ("end", None, snapshot, policy) if self.alert.is_none() => Ok(Layer::End {
                snapshot,
                policy: policy.unwrap_or(EndPolicy::Default {}),
                layout,
            }),
            _ => Err(refused()),
        }
    }
}
