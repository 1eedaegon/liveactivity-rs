# Pushes from a server

A server starts, updates and ends an application's activities while the application does not run. The device
reports where pushes go; the application sends that to its server; the server makes one message of this crate's
own types and sends it, to APNs or FCM. On iOS the system draws the content without the application. On Android a
data message wakes the application's messaging service, which hands it to liveupdate, and liveupdate hands it to
this crate's backend, which draws it as the application's own call would (liveupdate 0.12, the feature
`android-push`: [docs/android-setup.md](android-setup.md#pushes-from-the-server)).

```toml
# The server: the sender, without the application's side.
liveactivity = { version = "0.13", default-features = false, features = ["server"] }
# A crate that shares the types with the application or a page: no I/O, no new dependency.
liveactivity = { version = "0.13", default-features = false }
```

## 1. What the server needs

| What | Where | A secret |
| --- | --- | --- |
| An APNs key (`AuthKey_<id>.p8`), its key id and the team id | the Apple Developer account, Keys | **the key is**: on the server only, from a file or a secret manager, never in the repository or a log |
| The application's bundle id | the app target | no |
| Sandbox or production | a development build gets sandbox tokens; App Store and TestFlight builds production ones | no |

| A service account's JSON key | the Firebase console, Project settings, Service accounts | **the key is**: as the APNs key |
| The Firebase project's id | the service account's `project_id` | no |

The application needs the Push Notifications capability ([docs/ios-setup.md](ios-setup.md#7-pushes)). A key may be
limited to some topics and to the sandbox in the developer account: APNs then refuses the others. On Android the
application has Firebase's messaging service and its `google-services.json`, and hands each message to
`LiveUpdatePush.handle` ([docs/android-setup.md](android-setup.md#pushes-from-the-server)).

## 2. The application sends its targets

The device reports a token as an event; the application sends it to its server, which keeps it beside the
activity's key. `push::Target` is that JSON, read with serde on the server.

| Event | Target | For |
| --- | --- | --- |
| `Event::PushToken` (`activity_key`, `token`), when a start asked for `LayoutPush::Token` | `{"type":"apnsActivity","token":"0a1b…"}` | the updates and the end of that activity |
| `Event::PushToStartToken` (`token`), with `push_to_start(true)`, at each launch and when it changes | `{"type":"apnsPushToStart","token":"…"}` | starts (iOS 17.2) |
| a channel the server made at APNs, given to the start as `LayoutPush::Channel` | `{"type":"apnsChannel","channel":"…"}` | the updates and ends of every activity on it (iOS 18) |
| the FCM registration token, `FirebaseMessaging.getToken()`, one for the installation | `{"type":"fcm","token":"…"}` | starts, updates and ends of every activity of the application, named by its key (Android) |

iOS asks for nothing first: Live Activities are on for an application until the person turns them off in Settings,
and neither they nor their pushes need the notification permission. For an activity that a push started, its
`Event::PushToken` may come only once the person has allowed the application's activities on the Lock Screen
(activitykit 1.0.2).

```json
POST /v1/push-targets
{ "activityKey": "delivery:7", "target": { "type": "apnsActivity", "token": "0a1b…" } }
```

The registration's endpoint, its authentication and the store are the service's: the crate has no web handler.

## 3. The server makes a message

```rust
use liveactivity::push::{Message, Priority};
use liveactivity::{Alert, EndPolicy, LayoutSnapshot, LayoutStartInput};

let update = Message::update("delivery:7", LayoutSnapshot::new(revision, values))
    .alert(Alert::new("Delivery", "2 minutes"));
let quiet = Message::update("delivery:7", LayoutSnapshot::new(revision, values)).priority(Priority::Low);
let end = Message::end("delivery:7")
    .snapshot(LayoutSnapshot::new(revision, last_values))
    .policy(EndPolicy::After { at: in_ten_minutes });
let start = Message::start(uuid, LayoutStartInput::new("delivery:7", layout, LayoutSnapshot::new(0, values)))
    .alert(Alert::new("Delivery", "On its way"));
// Another layout for the activity that runs, with the values of that layout.
let replace = Message::replace("delivery:7", arrived, LayoutSnapshot::new(revision, values));
// After a replace the last content of an end comes with the layout it is drawn with.
let end = Message::end("delivery:7")
    .snapshot(LayoutSnapshot::new(revision, last_values))
    .layout(arrived);
```

| Message | To | Rules |
| --- | --- | --- |
| `start(id, input)` | `apnsPushToStart`, `fcm` | on iOS an alert is required, and `id` is new for every start and is what the activity's handle says; Android makes its own id and shows no alert with a start; a scheduled or transient start is refused |
| `update(key, snapshot)` | `apnsActivity`, `apnsChannel`, `fcm` | the whole content at the next revision |
| `replace(key, layout, snapshot)` | `apnsActivity`, `apnsChannel`, `fcm` | another layout with every value of it, at the next revision; `.styles` where its nodes name some. Checked as [`replace_layout`](contract.md#replace_layout) |
| `end(key)` | `apnsActivity`, `apnsChannel`, `fcm` | `.snapshot` the last content, `.policy` when it leaves the screen, `.layout` (and `.styles`) the layout that last content is drawn with; on Android no alert |

- **The server owns the revisions** of an activity it pushes to. The device takes a revision above the one it
  shows and drops the rest; an application that also updates the activity takes its revisions from the server.
- **The message is checked as the device checks the call**: what the device would refuse is `INVALID_INPUT` on the
  server, more than 4096 bytes is `PAYLOAD_TOO_LARGE` (APNs's payload, FCM's data), and a message to a target that
  does not take it is `INVALID_INPUT`. A message to an FCM target carries the whole start, the layout with it, so a
  large layout may not fit: Android then starts the activity from the application.
- **On iOS a pushed content is whole.** iOS replaces the activity's content with a push's and runs no code of
  the application, so nothing on the phone can add a layout back. After a replace, whoever made it, every push to
  that activity that brings content brings the layout it shows: send `Message::replace` in place of
  `Message::update`, and give the last content of an end its `.layout`. An update's push without the layout draws
  the start's layout with the pushed values (seen on an iPhone XS with iOS 18.7). So the server keeps the layout
  beside the revision, and an application that replaces a layout its server pushes to tells its server. On Android
  a `Message::update` keeps the layout: the device has it, and takes an end's `.layout` as a replace before it
  ends. Where it cannot take that replace, on a device that keeps a notification's style for a layout of another
  style, the end is refused and the activity runs on; iOS has no such refusal. A replace by push comes to the
  application as a pushed `replace` where `androidPresentation.pushReplace` is true, which liveupdate 1.1.0's AAR
  reports, and as a pushed `update` on an AAR before it; either way with the content it brought, as an update's.
- **Two sizes on iOS.** A push is held by APNs's 4096 bytes for its whole payload, the alert and the layout of a
  replace included. The application's own update is held by 3900 bytes of content.
- **An application built before `replace_layout`** draws the start's layout with the replace's values on iOS, and
  does nothing with the message on Android: send a replace only to an application built with this version.
- **An end is the activity's state.** The application learns it as `Event::State` with `ended`. The last content
  of an end may also come as `Event::Updated` or may not: on one iPhone it came in one run and not in the next.
- **`Priority::Now`**, the default, shows the push at once and counts toward the application's budget of pushes;
  `Priority::Low` may wait.

## 4. The server sends it

```rust
use liveactivity::push::{Apns, ApnsKey, Fcm, FcmAccount, SendError, Sender};

let key = ApnsKey::from_pem(std::fs::read(key_path)?, key_id, team_id)?;
let account = FcmAccount::from_json(std::fs::read(service_account_path)?)?;
let sender = Sender::builder()
    .apns(Apns::new(key, "dev.example.app").sandbox()) // production without .sandbox()
    .fcm(Fcm::new(account))                              // either platform alone, or both
    .timeout(std::time::Duration::from_secs(10))
    .build()?;

match sender.send(&update, &target).await {
    Ok(delivery) => { /* delivery.id: APNs's apns-id */ }
    Err(SendError::Unregistered) => { /* forget the target */ }
    Err(SendError::BadTarget { reason }) => { /* check the host and the topic: see below */ }
    Err(SendError::TooManyRequests { retry_after }) => { /* wait, then send again */ }
    Err(SendError::Unavailable { .. }) => { /* send again later */ }
    Err(SendError::Invalid(error)) => { /* the message is wrong: nothing was sent */ }
    Err(error) => { /* SendError::Rejected { status, reason }: log it */ }
}
```

The sender signs a provider token (ES256) once and again after 50 minutes, and once more when APNs says that it
expired; its clones share the token and the HTTP client. It takes the service's own client with `.client(..)`,
of the version `liveactivity::push::reqwest` names. It runs on the runtime its client brings: tokio. `Debug` of a
key, of `Apns` and of the sender names the ids alone, and no error holds the key.

| `SendError` | APNs said | Do |
| --- | --- | --- |
| `Unregistered` | 410 | forget the target |
| `BadTarget { reason }` | 400 `BadDeviceToken`, `DeviceTokenNotForTopic`, `MissingDeviceToken` | check the host and the topic first: APNs refuses a development build's token in production the same way |
| `TooManyRequests { retry_after }` | 429 | wait |
| `Unavailable { status, reason }` | 5xx, or no answer | send again later |
| `Rejected { status, reason }` | anything else | log it: the reason is APNs's |
| `Invalid(error)` | nothing: not sent | fix the message or the target |

On FCM the sender exchanges an RS256 JWT of the service account at its `token_uri` for an access token, keeps it
until five minutes before it runs out, and takes a new one once when FCM answers `UNAUTHENTICATED`. A delivery's id
is the message's `name`.

| `SendError` | FCM said | Do |
| --- | --- | --- |
| `Unregistered` | `UNREGISTERED` | forget the target |
| `BadTarget { reason }` | `SENDER_ID_MISMATCH` | the token is of another project |
| `TooManyRequests { retry_after }` | `QUOTA_EXCEEDED`, 429 | wait |
| `Unavailable { status, reason }` | `UNAVAILABLE`, `INTERNAL`, 5xx, or no answer | send again later |
| `Rejected { status, reason }` | anything else, such as `INVALID_ARGUMENT`; or the grant refused, with OAuth's `error` | log it |

Seen with FCM itself on 2026-12-02: an Android 16 emulator (API 36, Google APIs image), an application built on
this crate 1.1.0 with the feature `android-push` and liveupdate 0.12.3, and a Firebase project. Sent with this
sender to the installation's token while the application ran, a start showed the activity, an update changed its
text and an immediate end removed it. With the application's process gone (`am kill`), a start began the process
and showed the activity.

Timed on 2026-12-05 with the same setup, at FCM's normal priority as this sender sends: five pushes of each kind
with the application in front, in the background, and with its process gone (`am kill`). All 45 arrived, as did
the three sent before them as a trial. From FCM's answer to the change on the screen the median was 0.3 to 0.5
seconds while the process lived (0.2 to 3.2), and 4.1 to 4.7 seconds with the process gone (3.8 to 12.6, the
slowest on a loaded host): FCM began a new process for each of those, for an update and an end as for a start, and
the end removed the notification. The send itself, the access token included, took about half a second. Not seen:
a phone, Doze and the standby buckets, high priority, an application that was force-stopped, and a token that
changes.

## 5. Without the sender

`message.request(&target, &application)` answers the request alone: `POST` to `request.path` on
`https://api.push.apple.com` (or `api.sandbox.push.apple.com`) with the provider token as `authorization: bearer
<jwt>`, or on `https://fcm.googleapis.com` with the access token as `authorization: Bearer <token>`, with
`request.headers` and `request.body`. A server that has its own HTTP client, a queue worker, or a
language other than Rust takes it from there.

```rust
use liveactivity::push::Application;

let application = Application::new().bundle_id("dev.example.app").fcm_project("demo-project");
let request = update.request(&target, &application)?;
// FCM: POST https://fcm.googleapis.com + request.path, with `authorization: Bearer <access token>`.
```

## 6. An example

The example `push_server` is a server with axum: it registers targets and starts, updates and ends activities
by their key, with the store in memory and the key from the environment.

```sh
APNS_KEY=/path/to/AuthKey_ABC123DEFG.p8 APNS_KEY_ID=ABC123DEFG APNS_TEAM_ID=TEAM456789 \
APNS_BUNDLE_ID=dev.example.app APNS_SANDBOX=1 \
  cargo run -p liveactivity --features server --example push_server
```
