# Changelog

Releases are prepared by `tools/release.sh` from the subjects of the commits since the last tag.

## Unreleased

## 1.3.2 - 2026-12-24

- ci: bump taiki-e/install-action from 2.90.19 to 2.91.3 in the actions group (#77) (`0e60cd3`)
- chore(deps): bump the cargo group with 3 updates (#78) (`2c7ecc5`)
- docs: a widget built before activitykit 1.1.0, seen after a replace (`81bd30a`)

## 1.3.1 - 2026-12-20

- fix: liveupdate 1.1.3, whose AAR an application on API 36 builds with again (#76) (`31db0e6`)

## 1.3.0 - 2026-12-19

- chore: lock activitykit 1.1.1 (#72) (`1895986`)
- ci: bump taiki-e/install-action from 2.90.13 to 2.90.19 in the actions group (#73) (`a9d331c`)
- chore: the design notes state what was agreed and measured, not by whom (#74) (`95b4b79`)
- feat: liveupdate 1.1.2, and a replace by push reported as one (#75) (`7f92e19`)

## 1.2.2 - 2026-12-10

- ci: bump taiki-e/install-action from 2.90.11 to 2.90.13 in the actions group (#69) (`c1f16f2`)
- fix: serde_json 1.0.157, past three advisories (#70) (`f06f004`)

## 1.2.1 - 2026-12-05

- fix: a layout activity's calls run on a small stack again (#68) (`078d055`)

## 1.2.0 - 2026-12-05

- feat: replace_layout, another layout for a running activity (#65) (`eb8479e`)

## 1.1.2 - 2026-12-05

- fix: an application built with Xcode 26 launches on iOS 16 and 17, on activitykit 1.0.5 (#67) (`4dc487b`)

## 1.1.1 - 2026-12-05

- chore: the server-push guide says what an FCM push was seen to do on an emulator (#60) (`86687b0`)
- chore: activitykit 1.0.2, and when the token of a push-started activity comes (#61) (`dc1b9fb`)
- chore: activitykit 1.0.3 (#62) (`d030e44`)
- chore: the server-push guide says how long an FCM push took, a gone process included (#63) (`e5b3467`)
- chore: a PRD for replacing the layout of a running activity (#64) (`6df54fe`)
- fix: activities are drawn on iOS 17 again, on activitykit 1.0.4 (#66) (`a06eeb6`)

## 1.1.0 - 2026-12-01

- feat: an activity by its key, a value that keeps the id and counts the revisions (#59) (`0716888`)

## 1.0.1 - 2026-11-30

- chore: activitykit 1.0.1 (#56) (`accadf5`)
- chore: liveupdate 1.0.0, whose structs are built with constructors and setters (#57) (`be2dfac`)
- revert: back to 1.0.x, without liveupdate 1.0.0 and the yanked 2.0.0 (#58) (`a4d10ac`)

## 1.0.0 - 2026-11-30

- chore: open the repository to contributions (#52) (`dd82da9`)
- ci: bump taiki-e/install-action from 2.90.3 to 2.90.11 in the actions group (#53) (`85b2c2e`)
- ci: pre-push checks the format of the pushed commit, not of the working tree (#54) (`afb2dd2`)
- chore: activitykit 1.0.0 and liveupdate 0.12.3, and what 1.0 promises (#55) (`6a97085`)

## 0.16.3 - 2026-11-30

- docs: activitykit 0.9.4, whose iPhone 16 showed a sensitive node on the locked Lock Screen (#51) (`16cec8a`)

## 0.16.2 - 2026-11-29

- chore: the Android push docs say what serializes a push and a call, and what the push capability needs (#47) (`cde12d3`)
- chore: activitykit 0.9.3 (#48) (`6403d9f`)
- chore: liveupdate 0.12.1 (#49) (`98514fc`)
- docs: liveupdate 0.12.2, whose watch mirror alerts a watch once, and what Galaxy Wearable does with a mirror and a local-only activity (#50) (`546cc15`)

## 0.16.1 - 2026-11-27

- docs: the platforms, the engines and server pushes at the top of the README, and the crate's search terms (#46) (`0a92547`)

## 0.16.0 - 2026-11-26

- feat: a layout activity pushed on Android through liveupdate 0.12.0's layer, and a sender for FCM (#45) (`41ce53a`)

Built on liveupdate 0.12.0, with its AAR `liveupdate-android-0.12.0.aar`.

- **A layout activity pushed on Android.** A server sends the same `push::Message` to an FCM target as to APNs.
  `Message::request` makes FCM HTTP v1's request, with this crate's message in the data member `liveupdate.layer`,
  and `Application::fcm_project` names the project. On the device, liveupdate 0.12 hands that member to this crate's
  native entry (the feature `android-push`), which runs it as the application's `start_layout`, `update_layout` or
  `end_layout` of the key, with the device's projection and the layout store. `LiveUpdateBackend::push_layer(member)`
  does the same from Rust. A start or an update that was taken comes as `Event::Started` or `Event::Updated` beside
  its `Event::Pushed`. The contract's `push` is `supported` on Android where the AAR says `pushLayer`.
- **The sender sends to FCM** (feature `server`): `Sender::builder().fcm(Fcm::new(FcmAccount::from_json(..)?))`, a
  service account's access token by an RS256 grant, kept until five minutes before it runs out, and FCM's answers in
  `SendError`.

When updating: take `liveupdate-android-0.12.0.aar`. With `android-push`, the backend's `AndroidFiles` folder is
`Context.getFilesDir()`, as the setup says, and the backend remembers its files there for a push.

## 0.15.0 - 2026-11-26

- feat: an activity mirrored to a paired watch, with liveupdate 0.11.0 (#44) (`e239cce`)

Built on liveupdate 0.11.0, with its AAR `liveupdate-android-0.11.0.aar`.

- **An activity mirrored to a paired watch** (Android): `AndroidOptions::with_watch_mirror(true)`, JSON
  `android.watchMirror`, mirrors every snapshot of a layout's activity to a paired watch, and an Android content's
  `watchMirror` its own snapshot: the activity's own notification stays on the phone, and a second one, not ongoing,
  passes the watch's bridge. `capabilities().android_presentation.watch_mirror` says whether the device can; where
  it cannot such a start or update is `UNSUPPORTED_FEATURE`. Beside `localOnly` it is `INVALID_INPUT`.
- **The mirror's channel in the application's words**: `liveupdate_watch_channel_name` and
  `liveupdate_watch_channel_description`.

When updating: take `liveupdate-android-0.11.0.aar`.

## 0.14.0 - 2026-11-26

- feat: liveupdate 0.10.0's push path reachable with the feature android-push, and what a push did as Event::Pushed (#43) (`855cdcf`)

Built on liveupdate 0.10.0, with its AAR `liveupdate-android-0.10.0.aar`.

- **liveupdate's push path** (Android): the feature `android-push` turns on liveupdate's `push`, whose native
  entry takes a data message from the server in a process that the message started; the messaging service hands it
  over with `LiveUpdatePush.handle(this, message.data)`, and the manifest's meta-data
  `io.github.eedaegon.liveupdate.LIBRARY` names the library. `capabilities().android_presentation.push` says
  whether the AAR has it. A layout activity is not pushed this way yet: the contract's `push` stays `unsupported`
  on Android ([docs/design/android-push](docs/design/android-push/PRD.md)).
- **`Event::Pushed(PushedEvent)`** (Android): what a push did, taken or refused, with the activity's key, the
  command, the revision and the contract's code of a refusal. Before liveupdate 0.10.0 such an event was
  `Event::Unknown`.

When updating: take `liveupdate-android-0.10.0.aar`.

## 0.13.0 - 2026-11-26

- feat: pushes from the application's server, one message for every target, and a sender for APNs behind the feature server (#41) (`2760756`)
- chore: build on liveupdate 0.9.1, an end taken from its state, and the README's one dependency line (#42) (`29f5d87`)

- **Pushes from a server** (`liveactivity::push`): one `Message` (`start`, `update`, `end`) of the contract's own
  types, named by the activity's key, for every `Target` that an application sends its server
  (`{"type":"apnsActivity","token":…}`, `apnsPushToStart`, `apnsChannel`, `fcm`). `message.request(&target,
  &application)` makes APNs's request, checked as the device checks the call; with the feature `server`,
  `push::Sender` signs in with the team's key and sends it, and `SendError` says what came back. Android's waits
  for liveupdate's push path. The example `push_server` is a server with axum; [docs/server-push.md](docs/server-push.md)
  has the steps.
- **The feature `app`**, on by default, holds the application's side: `LiveActivity`, the backends and the events.
  A server turns it off with `default-features = false`.

When updating: a caller that set `default-features = false` turns on `app` to keep `LiveActivity`.

## 0.12.1 - 2026-11-26

- fix: the app learns its push-to-start token, with activitykit 0.9.1 (#40) (`25c1497`)

Built on activitykit 0.9.1.

- **The app learns its push-to-start token** (iOS): with `push_to_start(true)`, `Event::PushToStartToken` brings the
  token the app has at each launch, then each new one, never the same one twice. Before, only a change came, and on
  an iPhone XS with iOS 18.7 an app whose token did not change got no event in five minutes, so its server never
  learned it.

When updating: the fix is in the Swift layer that activitykit's `build.rs` builds into the Rust library. Point the
widget extension's package reference at activitykit 0.9.1 as well, so both come from one version.

## 0.12.0 - 2026-11-26

- chore: build on liveupdate 0.8.3 (#38) (`1071361`)
- feat: an activity off a paired watch, the settings of promotion, channels in the application's words and a node of StandBy, with liveupdate 0.9.0 and activitykit 0.9.0 (#39) (`b5801f7`)

Built on liveupdate 0.9.0, with its AAR `liveupdate-android-0.9.0.aar` (by way of 0.8.3, documents only), and on
activitykit 0.9.0.

- **A node drawn only in StandBy** (iOS 17): `Node::when_fullscreen()` and `unless_fullscreen()`, the member
  `ifFullscreen`, draw a node only while the Lock Screen presentation fills the screen of an iPhone that charges on
  its side, or only while it does not. A notification is never full screen: Android leaves a node of StandBy out and
  shows its counterpart.

- **An activity off a paired watch** (Android): `AndroidOptions::with_local_only(true)`, JSON `android.localOnly`,
  keeps every snapshot of a layout's activity on the phone, and an Android content's `localOnly` its own snapshot;
  `capabilities().android_presentation.local_only` says whether the device can, and where it cannot such a start
  or update is `UNSUPPORTED_FEATURE` and posts nothing.
- **`LiveActivity::open_promotion_settings()`** (Android): the system's screen where a person allows or stops the
  application's Live Updates, or its notification settings before Android 16, for an application that reads
  `promotion: denied`. Call it from a person's tap: `Ok` says that Android was asked. iOS and a backend without it
  answer `UNSUPPORTED_FEATURE`; a backend's default method answers so, and a backend that wraps another forwards
  it.
- **Channels in the application's words** (Android): the AAR names its two channels by the strings
  `liveupdate_channel_name`, `liveupdate_channel_description`, `liveupdate_alert_channel_name` and
  `liveupdate_alert_channel_description`, which the application overrides in its `res/values*/strings.xml`.

When updating: take `liveupdate-android-0.9.0.aar`, and point the widget extension's package reference at
activitykit 0.9.0 for `ifFullscreen` (a widget up to 0.8.1 draws such a node always). A backend of the host's own that wraps the default one forwards
`open_promotion_settings`.

## 0.11.0 - 2026-11-20

- feat: Live Activities from iOS 16.1 and layouts on activitykit's constructors, with activitykit 0.8.1 (#37) (`1c66f8b`)

Built on activitykit 0.8.1.

- Live Activities from iOS 16.1, ActivityKit's first release, where every command answered `UNSUPPORTED_PLATFORM`
  below iOS 16.2. iOS 16.1 takes the content alone: a snapshot's `staleAt` and `relevance` do not reach the system,
  a record has no relevance, no `stale` state comes, and `permissions().frequentPushes` is `denied`. The widget
  extension can be built for iOS 16.1.
- activitykit's widget draws an activity that a later crate or a push of a later server wrote, without the members
  it does not know, and a node of a type it does not know as nothing, where it drew the activity empty. A request of
  the application with such a member stays `INVALID_INPUT`.
- A receipt of the Swift layer that cannot be read costs that receipt: `list()` no longer answers `NATIVE_ERROR`
  for it. The Swift layer keeps the newest 256 receipts.
- Breaking: activitykit's types, which this crate re-exports, are `#[non_exhaustive]`, so a later member or variant
  breaks no code. A literal of them does not compile, nor a `match` on `Element`, `Value` or `Bindable` without a
  `_` arm.

When updating: build a layout with `Layout::new(lock_screen)` and `.island(..)`, `.background(..)`, `.keyline(..)`,
`.url(..)` and `.small(..)`, an island with `Island::new()` and `IslandExpanded::new()`, a style with `Style::new()`
and a pair of colors with `Color::adaptive(light, dark)`; give a `match` on activitykit's enums a `_` arm, and a
pattern of a variant with named members `..`. Point the widget extension's package reference at activitykit 0.8.1,
and lower its deployment target to iOS 16.1 to reach those devices.

## 0.10.2 - 2026-11-20

- fix: every call's read costs less, with liveupdate 0.8.2 (#36) (`3bf1b53`)

Built on liveupdate 0.8.2, with its AAR `liveupdate-android-0.8.2.aar`: the AAR passes the stored receipts on as they
are, counted without parsing them, so every call's read costs less (160 records: 114 ms to 7 ms on the JVM, by
liveupdate's measure). Nothing of liveupdate's API or JSON changes, nor of this crate's.

When updating: take `liveupdate-android-0.8.2.aar`.

## 0.10.1 - 2026-11-20

- fix: a target's tap reads the stored receipts once, with liveupdate 0.8.1 (#35) (`a17be64`)

Built on liveupdate 0.8.1, with its AAR `liveupdate-android-0.8.1.aar`: a target's tap reads the stored receipts once
below Android 12, where 0.8.0 read them twice. Nothing of this crate's API changes.

- The setup and the contract say what liveupdate saw on a device: an update of the application that removes a
  target's component makes every update of an activity that names it fail with `INVALID_INPUT`; name another
  target, or none.

When updating: take `liveupdate-android-0.8.1.aar`.

## 0.10.0 - 2026-11-20

- feat: a tap that runs the application's own component, on liveupdate 0.8.0 (#34) (`94f8a10`)

Built on liveupdate 0.8.0, with its AAR `liveupdate-android-0.8.0.aar`: an action can run the application's own
service or receiver at once, with no screen.

- **A layout's target**: `android.targets` of a layout's start (`AndroidOptions::with_target(action_id, target)`),
  an object of action ids to liveupdate's `ActionTarget { kind, component, action }`. The projection puts each on
  its button's or toggle's action. A key that names no control of the lock screen tree, or a target liveupdate does
  not take, is `INVALID_INPUT` on every platform; iOS ignores it.
- **An Android content's action** takes `target` as liveupdate does. `ActionTarget` and `TargetKind` are
  re-exported, and `capabilities().android_presentation.action_targets` says whether the device delivers targets;
  where it does not, a start or an update with one is `UNSUPPORTED_FEATURE`.
- **`Event::Handled(HandledEvent)`**: a tap that the target's component took with `LiveUpdateActions.take`, with
  the activity's id and key, the action id and `tap`. It is no `Event::Action`.
- **`LiveUpdateBackend::android_from_raw(vm, context)`**: the backend for a service's own Rust, without
  `ndk-context`.
- The setup documents `LiveUpdateActions.take`, `LiveUpdateEvents.addNativeListener`,
  `LiveUpdateForeground.attachOr` and `res/raw/keep.xml`.

When updating: take `liveupdate-android-0.8.0.aar`. A struct literal of `AndroidOptions` names `targets` or builds
on `AndroidOptions::new`; a `match` on `Event` has its `_` arm already.

## 0.9.0 - 2026-11-20

- feat: a tap says which tap it is, and the capabilities what an iPhone runs, on activitykit 0.7.0 (#33) (`6a42577`)

Built on activitykit 0.7.0. Its taps say which tap they are, and its authorization what the device runs.

- **`ActionEvent.tap`**: `id`, `at` (epoch milliseconds), `revision` and `late`, each left out when unknown. On
  iOS a tap that the application did not take at once (it launched the application, or the process ended first)
  is kept, at most 32 and 12 hours, and comes to a later connection with `late`; its activity may have ended,
  and its key is the one the button was drawn with. On Android `id` is the adapter's sequence and `at` the time
  the tap was stored. `ActionEvent::new(action_id, activity_id)` builds one.
- **`capabilities().ios`**: `push_to_start`, `push_channels`, `transient`, `scheduled_start` and `small_family`,
  as activitykit's authorization says. Absent off iOS.
- activitykit's widget keeps the expanded Dynamic Island's leading and trailing content 6 points from the top and
  the outer side, so a short trailing value is no longer cut; its updates and renders cost less.

When updating: a struct literal of `ActionEvent` names `tap` or builds on `ActionEvent::new`, and one of
`Capabilities` names `ios`.

## 0.8.4 - 2026-11-19

- chore: what activitykit saw and did not run, in the documents of 0.6.6 (#31) (`e07c2ce`)
- docs: the README shows what 0.8 added, and the setup's stale lines are corrected (#32) (`8963d6c`)

## 0.8.3 - 2026-11-19

- chore: add funding yaml (`9f64f12`)
- fix: buttons and toggles from iOS 17.2, and a build with Xcode 27, with activitykit 0.6.6 (#30) (`a56c817`)

Built on activitykit 0.6.6, with its three corrections; nothing of this crate's Rust API changes.

- **Buttons and toggles begin with iOS 17.2**, not 17.0. Below it the widget draws them as their labels and
  `capabilities().actions` is `unsupported`. On iOS 17.0 a button was drawn and its tap ran nothing (seen by
  activitykit on the simulator; 17.1 was not run, and the metadata says the same of it): Xcode writes activitykit's
  intent into the application's App Intents metadata as one that begins with iOS 17.2.
- **A button or a toggle of a narrow layout is tapped on iOS 17.** On the Lock Screen the widget gives the layout
  the card's whole width, and a narrower layout stands in its middle as before. iOS 17.2 and 17.4 did not find a
  control of a narrower layout under a tap, and opened the application instead. The contract says how a layout is
  placed in the card.
- **activitykit's build script names SwiftPM's own build system** (`--build-system native`), for Xcode 27, whose
  `swift build` defaults to Swift Build. That the bridge then failed to build for iOS was reported by an
  application built with Xcode 27.2; neither activitykit nor this crate has run Xcode 27.

## 0.8.2 - 2026-11-19

- chore: two limits that liveupdate 0.7.1 names, in the contract and the setup (#28) (`84137b8`)
- docs: a watch and a car, each on iOS and on Android (#29) (`702f53f`)

## 0.8.1 - 2026-11-19

- fix: a progress style built on its constructor shows its progress, with liveupdate 0.7.1 (#27) (`d037617`)

Built on liveupdate 0.7.1, with its AAR `liveupdate-android-0.7.1.aar`. Three corrections of liveupdate's, two
of them in the AAR; nothing changes in this crate's own Rust or in the contract's JSON.

- `ProgressStyle::new`, which this crate re-exports, builds a style that is styled by its progress: what is
  ahead of the progress is shown fainter, as Android's own default is. With 0.7.0 it built one that Android 16
  shows with every segment in full, the same at 0 and at 100 unless it has a tracker icon. A style read from
  JSON is as it was: not styled when the member is left out.
- On a watch the icon of an Ongoing Activity goes with the update that turns it off, and with the end. A watch
  shows it until the notification is cancelled, so the AAR now cancels before it posts a snapshot that carries
  none. A notification that a foreground service holds keeps its icon until the activity ends.
- Below Android 17 a metric's decimal has at most two fraction digits, as Android 17's own style writes it; the
  AAR of 0.7.0 wrote every digit.
- The contract says what liveupdate saw of One UI 9 on a Galaxy S23: with `samsungNowBar` the Now Bar and its
  card show the two lines alone, a point at the full length of a track is not drawn, the status chip shows the
  first metric, and a long metric value is cut.

When updating: take `liveupdate-android-0.7.1.aar`. Code that built a progress style on `ProgressStyle::new`
and wants every segment in full says `styled_by_progress: false`.

## 0.8.0 - 2026-11-19

- feat: build on liveupdate 0.7: a watch's Ongoing Activity, an unknown event, enums and structs that may grow (#26) (`47d5667`)

Built on liveupdate 0.7.0, from 0.4.1, with its AAR `liveupdate-android-0.7.0.aar`. Breaking for a Rust caller:
the vocabulary of a notification that this crate re-exports is liveupdate's, whose enums are all
`#[non_exhaustive]` now and whose `AndroidPresentation` and `PresentationCapabilities` have a new member; this
crate's `Template` and `EndPolicy` are `#[non_exhaustive]` too, and `Event` has a new variant. JSON written for
0.7 reads unchanged.

- **A watch's Ongoing Activity.** In a watch application whose Gradle file has `androidx.wear:wear-ongoing`,
  liveupdate's library puts the activity on the watch face of a watch below Wear OS 7, as an icon that opens
  the application, and among the recent applications. The capabilities say `wearOngoingActivity` where the
  device does it. One activity can do without it: a layout with the Android option `wearOngoingActivity: false`
  of its start (`AndroidOptions::with_wear_ongoing_activity`), for all of its snapshots, and an Android content
  with the same member in its presentation, for its snapshot. A template has no such choice and always
  carries it. A phone carries none whatever a request says.
  This crate ran on no watch: liveupdate ran its library on a Galaxy Watch4 with Wear OS 5.
- **An event of a kind that is not known** reaches the sink as `Event::Unknown` with the activity's id and key.
  liveupdate reads such an event of a later AAR for what it knows since 0.7.0; before, the events taken with
  it were lost, and this crate dropped a kind it had no event for.
- **Code that compiles against the next version.** Every public enum is `#[non_exhaustive]`: match with a `_`
  arm, also liveupdate's `NextCheck`, which the backend's `next_check` answers. Every struct that a caller
  builds has a constructor that takes what is required: new are `Timer::new`, `Snapshot::progress` and
  `Snapshot::timer`, `StartInput::new`, `UpdateInput::new`, `EndInput::after`, `AndroidContent::new` and
  `ImageInput::new`, and liveupdate brings `BigTextStyle::new`, `ProgressStyle::new`, `ProgressSegment::new`,
  `ProgressPoint::new`, `TimerStyle::new`, `Metric::new`, `MetricStyle::new`, `PublicVersion::new` and
  `SamsungNowBar::default()`, and for a caller of liveupdate itself, through `liveactivity::liveupdate`, its
  `Snapshot::new`, `StartRequest::new`, `Timer::new`, `Observation::new`, `StartReport::new` and
  `ActivityEvent::new`.
- **The room of liveupdate's store.** A start and an update store liveupdate's receipts in at most 1,000,000
  bytes. Ended activities go for the room, the oldest first, where the store used to fill and fail every later
  start with `NATIVE_ERROR`. A start or an update for which the live activities alone leave no room is
  `SYSTEM_LIMIT`: some thirty live activities with the longest texts an Android content has.
- **What an earlier Android shows**, by liveupdate's account, in the contract: below Android 17 a metric style
  shows its numbers and texts as lines and its first stopwatch or countdown as the header clock, where it
  showed the title and the status alone; and below Android 12, which has no unlock before a tap, the tap of an
  action with `authenticationRequired` is dropped while the device is locked, where it was taken at once.
- An Android content may write `wearOngoingActivity: true`, the default, as it may write any other member at
  its default.
- The setup document has the AAR of 0.7.0, what a watch application adds, what a crate and an AAR of two
  versions do together, and that Android 12 needs `SCHEDULE_EXACT_ALARM` up to API 32 beside `USE_EXACT_ALARM`.

When updating:

- Take `liveupdate-android-0.7.0.aar`. An AAR up to 0.6.0 refuses a request with a member it does not know,
  and one before 0.6.0 refuses `wearOngoingActivity`.
- A `match` on `Template`, `EndPolicy` or one of liveupdate's enums needs a `_` arm, and so does one on
  `NextCheck`.
- A struct literal of `AndroidOptions` cannot be written outside the crate, as before: build on
  `AndroidOptions::new`.

## 0.7.6 - 2026-11-18

- fix: on iOS a color pair behind a card is of the appearance of its content, with activitykit 0.6.5 (#25) (`4e80fdd`)

Built on activitykit 0.6.5. The correction is in activitykit's widget, which an application's widget extension
is built from, and nothing changes in Rust or in the contract's shape.

- On iOS a layout's `background` that is a light and dark pair is of the appearance its content is drawn in. A
  pair was the system's tint of the activity, and a card came with the pair's light color behind content of the
  dark appearance, white text on a light card. It was seen on simulators and on no phone or watch: on the Lock
  Screen of iOS 26.3 at some starts, until the next update, and in the Smart Stack of a paired Apple Watch.
  activitykit's widget now draws a pair itself, behind the content, on the Lock Screen and in the small family.
  A color name and a hex color are the system's tint as before.
- What changes with a pair: the system's own parts of a card, such as its question whether the application may
  go on showing Live Activities, have the system's colors and no longer the pair's.
- An application whose own widget draws layouts, in place of `ActivityKitLayoutWidget`, does with
  `LayoutDocument.drawnBackground(values:)` and `backgroundTint(values:)` what that widget does.

## 0.7.5 - 2026-11-18

- fix: on iOS a button's tap reaches the sink without `on`, with activitykit 0.6.4 (#24) (`225db98`)

Built on activitykit 0.6.4. The correction is in activitykit's Swift sources, which an application builds with
this crate, and nothing changes in Rust.

- On iOS a button's tap reaches the sink without `on` again: `Event::Action` with `on: None`. Since 0.5.0 it
  came with `on: Some(false)`, on a phone and on the simulator, as a toggle's tap that asks to switch off, so
  an application had to tell the two apart by the action id. The system hands the application a value that an
  intent never set as `false`, and activitykit's intent carried the state as one optional value; it now says
  beside the state whether the tap is a toggle's. A toggle's tap is as before, and so is Android.
- An application that builds `ActivityKitActionIntent` itself changes nothing: its initializer is the same.
  Its property `isOn` is a `Bool` now, no longer optional, beside the new `isToggle`.

## 0.7.4 - 2026-11-18

- chore: build on activitykit 0.6.3, whose template fixtures get the same verdict here (#22) (`9804b0b`)
- fix: a layout's bar shows its value on Android 16 (#23) (`7170d14`)

- On Android 16 and later the bar of a layout shows its value. It was drawn full whatever the progress was: the
  projection is one segment, and Android's progress style fills every segment unless it is asked to style them
  by the progress, which the projection now does (`styledByProgress`). Nothing changes below Android 16, for
  the progress template, or for a content that the application gives: such a content says `styledByProgress`
  for itself, and one that leaves it out is drawn full as before.
- One case to know when an application is updated while such an activity runs. An activity of a layout with a
  progress that an earlier version started and that Android has not shown yet answers `CONFLICT` to a repeat of
  its start: liveupdate keeps the projection of that start and compares it, and the projection of the same
  request now has the flag. End the activity and start it again. An activity that Android shows answers the
  repeat as before, and updates are not affected.

## 0.7.3 - 2026-11-16

- docs: what becomes of events a drain took before a native call panicked (#21) (`960f2c0`)

## 0.7.2 - 2026-11-16

- chore: clippy denies unwrap and expect outside tests (#19) (`600209d`)
- fix: a native call that panics on Android fails no later call (#20) (`9352340`)

- On Android a native call that panics, as a framework's call may, no longer leaves every later layout call
  and every drain of the events as `NATIVE_ERROR`: the backend takes the layouts' lock again after a thread
  panicked under it, as it does its other locks. The panic still reaches the caller, and what the call had
  begun is left as by a native call that failed at that point. Catch a panic in `Bridge::invoke` where the
  framework's call can panic, so that a thread kept for the drain lives on
  ([Android setup](docs/android-setup.md#over_bridgebridge)).

## 0.7.1 - 2026-11-15

- fix: a scheduled start keeps an alarm when exact alarms are taken back, with liveupdate 0.4.1 (#18) (`fc27c36`)

Built on liveupdate 0.4.1: an application takes `liveupdate-android-0.4.1.aar`. The correction is in the AAR,
and nothing changes in Rust.

- A scheduled start still begins when the person takes the permission for exact alarms back while it waits:
  the AAR sets an inexact alarm beside the exact one, which Android keeps. With 0.4.0 Android removed the one
  alarm there was and stopped the application, and the activity began at the application's next call.
- The documents say how late a start without exact alarms can be, by liveupdate's measurements: up to three
  quarters of the wait, ten minutes at most while the device is awake and an hour while it dozes.

## 0.7.0 - 2026-11-15

- test: requests as JSON at the limits of the contract (#16) (`0faded1`)
- test: the typed read of the fixtures, the names of the commands and a timer style (#17) (`a9be684`)
- feat: build on activitykit 0.6: the small region for a paired Apple Watch and CarPlay (#14) (`c6843dd`)

Built on activitykit 0.6.1, whose vocabulary this crate re-exports. Breaking for a Rust caller: `Layout`, which
is activitykit's `LayoutRegions`, has the new public member `small`. JSON written for 0.6 reads unchanged.

- A layout takes `small`: what the activity shows in the Smart Stack of a paired Apple Watch (iOS 18) and in
  CarPlay (iOS 26), a tree of at most 12 nodes without buttons, toggles or links. iOS draws it when the widget
  extension's Info.plist sets `ActivityKitSmallFamily` to true, and names `layout.small` otherwise.
- Android draws nothing of the region, which a notification has no place for, and names `layout.small`.

## 0.6.0 - 2026-11-14

- feat: a scheduled start on Android, with liveupdate 0.4 (#15) (`899c088`)

Built on liveupdate 0.4.0: an application takes `liveupdate-android-0.4.0.aar`. Breaking for a host that writes
liveupdate's `StartRequest` as a struct literal, through the re-export: it has the new member `start_at`.

- A scheduled start is taken on Android. liveupdate's Android library sets an alarm and posts the notification at
  the time, also while the application does not run. Until then the record is `pending`, with the rules the
  contract has for it: the same start again answers it, whatever its time; an update is `CONFLICT`; an end ends it,
  with any policy, and nothing is shown. A start with the foreground placement, and one on a device whose library
  is older than 0.4, is `UNSUPPORTED_FEATURE`, as every scheduled start on Android was.
- The notification alerts when it begins, where the device offers an alert; elsewhere the record names `alert`. A
  sound of the alert is named `alert.sound`.
- The sink is told `pending` once and `active` once when the activity has begun, also when it began while the
  application did not run. One that the person removed meanwhile, or that Android could not post, is told
  `dismissed` with no `active`. One whose alarm was lost begins at the application's next call. `next_check` names
  the start time.
- The capabilities of the Android presentation have `scheduledStart` and `exactStart`: whether a start can be
  scheduled, and whether it begins at its time or when Android chooses. The time is exact with the permission for
  exact alarms, which the application declares and the person grants; the Android setup says how, and how a
  start survives a restart of the device.
- On a Galaxy S23 with Android 17, with the application's process ended: a start 30 s ahead was shown 25 s after
  its time without the permission for exact alarms and at its time with it, one that was ended before its time
  showed nothing, and one whose notifications were turned off was `dismissed` at the next launch.
- liveupdate 0.3.3 and 0.4.0 also bring: from Android 15 a post whose header clock is more than 14 days old is
  refused with `INVALID_INPUT` in place of being dropped by Android without a word, and `LiveUpdateForeground.attach`
  works again for an activity that Rust started.

## 0.5.2 - 2026-11-14

- fix: an end answers ended on iOS, also when the system has reported dismissed (#13) (`46570ab`)

- On iOS an end answers the record as `ended`, as the contract says, also when ActivityKit has already reported
  the activity as `dismissed`. That report follows an end that removes the activity at once, and the answer was
  read from the handle after it. On an iPhone 16 with iOS 27.2 such an end did not answer `ended` in half of
  twelve runs: five times a template's, which answered `dismissed` where the state was looked at, and once that
  of a layout that waited for its scheduled start. The list and the state events are unchanged: they say what
  ActivityKit says.

## 0.5.1 - 2026-11-13

- fix: a progress of a layout is posted on Android 16, with liveupdate 0.3.2 (#12) (`554421a`)

Built on liveupdate 0.3.2.

- A layout with a `progress` and an Android content of the progress style are posted on Android 16. liveupdate's
  AAR before 0.3.2 called a method there that only Android 17 has, and the call answered `NATIVE_ERROR`. The
  correction is in the AAR: take `liveupdate-android-0.3.2.aar`.

## 0.5.0 - 2026-11-13

- feat: build on activitykit 0.5: toggles, staleness, scheduled and transient starts, alert sounds (#11) (`a2c8977`)

Built on activitykit 0.5, whose vocabulary this crate re-exports, and on liveupdate 0.3.1. Breaking for a Rust
caller: `ActionEvent`, `Alert` and `LayoutStartInput` have new public members, the re-exported `Element` has the
variant `Toggle` and `Node` the member `if_stale`. JSON written for 0.4 reads unchanged.

- A layout takes the `toggle` node: a switch that shows a boolean value. Its tap reaches the sink as `Action`
  with `on`, the state the person asked for; `ActionEvent.on` is absent for a button. On Android a toggle is an
  action of the notification, titled by its label with `✓` before it while the value is on, and its tap has `on`
  as well, read from the activity's latest snapshot.
- A node takes `ifStale` (`when_stale()`, `unless_stale()`): iOS draws it only while the content is stale, or only
  while it is not, without the application running. Android draws a layout as it is while fresh and names
  `layout.ifStale`; the sink is told `stale` there since 0.4.
- A start takes `scheduled`, a time and the alert the system shows then (`ScheduledStart`, iOS 26). Its record is
  `pending` until the activity begins, and an update before that is `CONFLICT`. An older iOS and Android answer
  `UNSUPPORTED_FEATURE`.
- A start takes `ios`, the options that only iOS reads (`IosOptions`): `transient` asks for a transient activity
  (iOS 18). Android keeps nothing of them.
- An alert takes `sound`, the file name of a sound of the application (`Alert::with_sound`), with an update and
  with a scheduled start. Android alerts with the sound of its channel and names `alert.sound`.
- liveupdate 0.3.1 writes the stopwatch and the countdown of a metric as its Android side reads them
  (`startedAt`, `endsAt`): an Android content with one could not be posted before. Take its AAR of 0.3.1.
- Known: on Android 16, liveupdate's AAR up to 0.3.1 cannot post a progress of a layout or of an Android content
  (`NATIVE_ERROR`); the templates and other Android versions are not touched. The correction is liveupdate's.

## 0.4.0 - 2026-11-13

- feat: build on liveupdate 0.3, and tell the sink each state of an activity once on Android (#10) (`e3bf99f`)

Built on liveupdate 0.3.

- On Android the sink is told where an activity stands, as on iOS: `active` once Android shows it, `stale` after
  its stale time, `active` again after an update that makes it fresh, `ended` and `dismissed`, each once. The
  states come from the account liveupdate keeps with its receipts, with a start, an update, an end and a list
  and on `sync_events`. A state that came and went between two asks is not reported, and a state is handed over
  at most once. A state event now names the key also for a template and on a backend without the app's files.
  Until now Android reported `ended` and `dismissed` only; a sink that expected nothing after a start reads
  `active` there.
- On Android the sink is called for one event at a time, in the order the events were taken, also when several
  threads ask at once, and with no lock held: a sink may call the service, `sync_events` included. A call can
  return before its state arrived, when another thread is handing events over.
- `LiveUpdateBackend::next_check` says when it is worth asking again: now, soon, at the earliest stale time
  ahead, or not until a call or an event. The crate runs no timer.
- `LiveUpdateBackend::pump_events` answers how many events it took for the sink, and fails when the states
  cannot be read after the stored events were taken; those reach the sink all the same.
- A stored dismissal of an activity that liveupdate does not know is no longer reported. An end of an activity
  whose `dismissed` was reported reports `ended` as well.
- `testkit::MemoryBackend` reports `active` at a start.
- liveupdate 0.3 took its Android package back to `io.github.eedaegon.liveupdate`: take its AAR of 0.3, and name
  that package where Kotlin or a manifest names one of its classes. It reads what 0.1 stored and not what 0.2
  stored.

## 0.3.0 - 2026-11-13

- ci: tag the release commit in the run that prepared it (#8) (`febb247`)
- feat: build on activitykit 0.4 and liveupdate 0.2, and show more of a layout on Android (#9) (`f7d186a`)

Built on activitykit 0.4 and liveupdate 0.2 (0.2.1 or later), whose vocabularies this crate re-exports. Breaking
for Rust callers, as before 1.0; JSON written for 0.2 reads unchanged.

- A layout takes what activitykit 0.4 added: `accessibility`, `transition` and `privacy` on a node, the `link`
  node, `Layout.url`, a style's `content_transition` and the Dynamic Island's `priority`, `below_if_too_wide` and
  `margins`. `Node`, `Layout`, `Style`, `Island` and `IslandExpanded` have new public members and `Element` the
  variant `Link`: a struct literal names them and a match over `Element` has an arm for it. On Android the
  projection names `layout.link`, `layout.url`, `layout.transition` and, for a public notification,
  `layout.privacy`.
- An Android content takes what liveupdate 0.2 added: `open_url` of the presentation and of an action, a
  `chronometer`, `alert`, `public_version`, `small_icon`, `accent_color` and `sub_text`. Build a presentation with
  `AndroidPresentation::new(style)` and an action with `NotificationAction::new(id, title)`. A member that the
  device does not offer is `UNSUPPORTED_FEATURE`.
- Android follows the device where it used to refuse or stay silent: a snapshot of another notification style
  (`styleChange`), `EndPolicy::After` (`delayedEnd`) and the alert of an update (`alert`).
  `Capabilities.android_presentation` reports each. A layout is now projected in its own style with every
  snapshot, also after a content of another style.
- An end sent again for an activity that is over answers its record on Android as on iOS, also with a final
  content, which is not applied.
- On Android the sink receives `Event::State` with `ended` when an end of the application ends a running
  activity, as it does on iOS; until now Android reported only a dismissal. A sink that took every state event
  on Android for a dismissal reads `state` now. `testkit::MemoryBackend` reports its ends the same way.
- A layout shows more on Android, where the device offers it: `Layout.url` and `link` nodes open their URLs from
  the notification and its actions, a timer beside a progress is the clock in the header, and a node that a
  notification cannot draw is shown as the text of its accessibility label and value. A button or a link without
  a text is titled by a label. A URL that nothing in the application opens does not fail a layout: its links
  are left out and named. A node hidden from assistive technologies is no longer named in `degradedFeatures`.
- `AndroidOptions` has `public_version`, what a secure lock screen shows of a private activity, and `placement`,
  with `AndroidPlacement::Foreground` for a notification that a foreground service of the application holds.
  The capabilities report `foregroundPlacement` as the device offers it.
- `Event::Opened`: the person opened the application from a notification (Android), when the host reports the
  opening intent to liveupdate.
- liveupdate 0.2 renamed its Android package to `io.github.gon.liveupdate`: take its AAR of 0.2, and rename the
  package where Kotlin or a manifest names one of its classes. It keeps its receipts under the new name and does
  not read those of 0.1, so an activity that runs while the application is updated to this release is no longer
  listed afterwards; Android removes its notification with the update.

## 0.2.0 - 2026-11-12

- ci: release from conventional commits and publish to crates.io (#6) (`93bbe7a`)
- feat: relevance, alerts, Android content and lifecycle events through the contract (#7) (`7025315`)

## 0.1.0 - 2026-11-13

- The first release: the typed contract, `LiveActivityBackend` and `EventSink` behind one builder, the default
  backends on activitykit 0.3 and liveupdate 0.1.3, push events, Android layouts, and the `testkit` feature.
