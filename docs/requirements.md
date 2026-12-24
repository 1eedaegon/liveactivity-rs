# Requirements

Each requirement names the test that is its evidence. `tools/check-requirements.sh`
fails when an identifier has no test.

## REQ-C-001 Typed contract with fixed JSON

Requests, records, capabilities, permissions and errors are serde types with
camelCase JSON and codes out of `ERROR_CODES`.

Evidence: `contract::req_c_001_the_contract_has_stable_json`.

## REQ-C-002 Validation before the backend

A request outside the contract is `INVALID_INPUT` and reaches no backend.

Evidence: `contract::req_c_002_invalid_requests_reach_no_backend`.

## REQ-C-003 One builder for both sides

`LiveActivity::builder()` takes an event sink from the using side and a backend
from the supporting side. Without a backend it connects the default one of the
platform; without a sink taps are dropped.

Evidence: `contract::req_c_003_whatever_the_builder_is_not_told_is_the_default`.

## REQ-X-001 Conformance of every backend

The default Android backend, over a driver and over a string bridge, and a
backend that is no default engine keep the same lifecycle rules.

Evidence: `exchange::req_x_001_every_backend_keeps_the_rules_of_the_interface`.

## REQ-X-002 One caller, exchanged backends

Caller code that names no backend gets the same answers from each.

Evidence: `exchange::req_x_002_one_caller_gets_the_same_answers_from_exchanged_backends`.

## REQ-X-003 Reported gaps

What a backend lacks shows in its capabilities and is refused with
`UNSUPPORTED_FEATURE`.

Evidence: `exchange::req_x_003_what_a_backend_lacks_is_reported_and_refused`.

## REQ-X-004 Taps

Taps of a backend that queues them and of one that calls back reach the same
sink, with the key of their activity when the backend knows it.

Evidence: `exchange::req_x_004_taps_of_any_backend_reach_the_same_sink`.

## REQ-X-005 Composed host backend

A host backend that hands templates to a default backend and answers the rest
itself stays conformant.

Evidence: `exchange::req_x_005_a_host_backend_composes_a_default_one_and_stays_exchangeable`.

## REQ-X-006 Foreign activities in the engine's store

An activity that an application started on the Android engine itself, outside
the template contract, is left out of `list` and does not fail it.

Evidence: `exchange::req_x_006_activities_outside_the_template_contract_do_not_break_the_list`.

## REQ-X-007 Layouts on the Android default

Given the folder of the app's files, the default Android backend runs layouts,
stores images and reports taps on declared buttons with the key of their
activity, and says so in its capabilities.

Evidence: `exchange::req_x_007_with_the_apps_files_the_android_default_runs_layouts_images_and_keyed_taps`.

## REQ-E-001 Events of taps and pushes

A tap keeps its intent until the sink has returned. A push token is in the
backend's record before its event goes out, and `push_tokens` answers the
newest of each activity.

Evidence: `ios::backend::tests::a_tap_keeps_its_intent_until_the_sink_returns_and_pushes_wait_for_nothing`
and `pushes::tests::the_book_keeps_the_newest_token_of_each_of_the_last_activities`.

## REQ-C-004 A platform without Live Activities

Elsewhere than on iOS and Android the default backend answers the two queries
and refuses every other call with `UNSUPPORTED_PLATFORM`. A blocking call on
the main thread of an Apple platform answers at once instead of hanging.

Evidence: `contract::req_c_003_whatever_the_builder_is_not_told_is_the_default`
and `blocking::tests::a_blocking_call_on_the_main_thread_answers_at_once`.

## REQ-C-005 Requests are read in this crate's types

A layout request is read strictly in this crate's types, and activitykit checks the part it knows. Members
activitykit does not know are taken; an unknown member, a `null`, a request that does not encode back to itself
and a request under another command's name are refused.

The request fixtures of the activitykit version this crate builds with get the same verdict here, except where
this crate's contract takes a member that activitykit's does not. A replace is one command of its own here
(REQ-C-015): what the engine writes as an `update_layout` with a `layout` gets its verdict as this crate's
`replace_layout`, and is `INVALID_INPUT` under `update_layout`. Each valid one also reads by serde alone into
this crate's typed requests, passes their check, and weighs written back what the fixture states; an end is
written as it was read.

A name that is none of the seven commands takes no request, not that of the command it resembles, and a start of
contract v1 is no start of a layout, nor the other way round.

Evidence: `layout::tests::req_c_005_a_request_is_read_strictly_in_this_crates_types`,
`engine_fixtures::req_c_005_the_engines_fixtures_get_the_same_verdict_here`,
`engine_fixtures::req_c_005_the_valid_fixtures_read_into_the_typed_requests_and_weigh_the_same_written_back` and
`requests::req_c_005_a_request_is_read_under_its_own_command_and_under_no_other_name`.

## REQ-C-006 The same check on every platform

A relevance is finite, an alert has a title and a body within their lengths, and an Android content is one
liveupdate takes: a timer style, for one, ends after its start and has its members, of their types, and no
other. The check runs before any backend, whatever the platform.

Evidence: `layout::tests::req_c_006_what_a_request_says_beside_the_layout_is_checked`,
`contract::req_c_006_a_wrong_member_of_another_platform_reaches_no_backend` and
`requests::req_c_006_a_timer_style_of_an_android_content_reads_from_json_and_is_checked_in_full`.

## REQ-C-007 Platform members stay with their platform

The Android options and the Android content of a request never reach the iOS engine: two starts that differ only
in them are the same activity on iOS. The relevance and the push request are no part of what Android keeps and
compares.

Evidence: `ios::tests::req_c_007_android_members_never_reach_the_ios_engine` and
`exchange::req_a_001_an_android_content_is_shown_as_given_in_place_of_the_projection`.

## REQ-C-008 The limits of a template's request

A `start`, an `update` and an `end` of contract v1 that arrive as JSON are checked at each limit: the last value
within it is taken, and the first one past it is `INVALID_INPUT`.

- A key has up to 128 bytes of ASCII letters, digits, `.`, `_`, `:` and `-`, and begins with a letter or a digit.
- A title has up to 120 code points and a status up to 240, whatever their bytes. Neither is blank as
  ECMAScript's `\S` reads it: a byte order mark alone is blank, and a next-line character is not.
- A progress is a number from 0 to 1, a revision a whole number up to 2^53 - 1, and a stale time a whole number
  up to 8,640,000,000,000,000.
- A snapshot has one presentation, a progress or a timer, and a start the one of its template. A timer ends
  after its start, by the largest time.
- An id has up to 256 code points. An end names a time with `after`, up to the largest one, and with no other
  policy.
- No member is `null`, and none is one that the contract does not name.

The requests of contract v1 that activitykit ships as fixtures, since its 0.6.3, get the same verdict here: each
valid one is taken, and each other is `INVALID_INPUT`.

Evidence: `requests::req_c_008_the_fixtures_of_the_templates_get_their_verdict`, with the requests in
`crates/liveactivity/tests/fixtures/requests.json`,
`requests::req_c_008_a_template_request_is_taken_at_each_limit_and_refused_past_it`,
`requests::req_c_008_a_template_request_of_a_wrong_shape_is_refused`,
`requests::req_c_008_a_snapshot_has_the_one_presentation_of_its_template`,
`requests::req_c_008_a_timer_ends_after_its_start_and_an_end_says_when_only_with_after` and
`engine_fixtures::req_c_008_the_engines_template_fixtures_get_the_same_verdict_here`.

## REQ-C-009 A number keeps its value

A request arrives as JSON text, and each number in it reaches the check as the double that was written. A number
just off what its member takes, past the end of a range or beside a whole number, is refused: no rounding on the
way brings it back.

Evidence: `requests::req_c_009_a_number_keeps_its_value_when_read_from_json_text`.

## REQ-C-010 A refusal is one of two errors

Whatever is wrong with a request, the error is `Error::invalid()` or `Error::payload_too_large()`, the whole
error with its message: it names no member and repeats no value of the request.

Evidence: `requests::req_c_010_a_refusal_repeats_nothing_of_the_request` and
`engine_fixtures::req_c_010_every_refused_fixture_gets_one_of_the_two_errors`.

## REQ-C-011 What a layout request says beside its layout, as JSON

The options of a start (`ios`, `scheduled` and `android`) and the alert of an update belong to their command, and
are an unknown member of any other. Each has its members and no other, each member has its JSON type, and none is
`null`.

- A scheduled time is a whole number up to the largest time, and comes with its alert.
- The sound of an alert is the name of a file: up to 64 ASCII letters, digits, `.`, `_` and `-`, of which the
  first is a letter or a digit.
- A placement is `tagged` or `foreground`.
- A public version has a title and a status within their lengths, and is of a private start only: in the options
  of the start and in the Android content of its snapshot alike. An update does not say how its activity started.
- A typed start writes these members as it read them: none that the request left out, and one that says its
  default.

Evidence: `requests::req_c_011_the_sound_of_an_alert_is_the_name_of_a_file`,
`requests::req_c_011_the_options_of_a_start_have_their_members_and_their_json_types`,
`requests::req_c_011_a_public_version_in_a_content_is_of_a_private_start`,
`requests::req_c_011_each_member_belongs_to_its_command` and
`requests::req_c_011_a_typed_start_writes_its_members_as_it_read_them`.

## REQ-C-012 Code written against this version compiles against the next

Every public enum of the crate is `#[non_exhaustive]`: a `match` outside the crate has a `_` arm, and compiles
when a variant is added. `Template` and `EndPolicy` join the others. Every struct of the contract that a caller
builds has a constructor that takes what is required and sets nothing else, to build on with the struct update
syntax where the struct allows it or with the constructor alone where it is `#[non_exhaustive]`. New beside
those the layout's types have: `Timer::new`, `Snapshot::progress` and `Snapshot::timer`, `StartInput::new`,
which takes its template from its snapshot, `UpdateInput::new`, `EndInput::after`, `AndroidContent::new`,
`ImageInput::new`, and `AndroidOptions::with_wear_ongoing_activity` for the member that struct gained. What a
constructor builds is written as the JSON that the literal was.

The vocabulary that the crate re-exports follows the same rule in its own crates: liveupdate since 0.7.0, whose
enums are all `#[non_exhaustive]` and whose structs have constructors (`BigTextStyle::new`, `ProgressStyle::new`,
`ProgressSegment::new`, `ProgressPoint::new`, `TimerStyle::new`, `Metric::new`, `MetricStyle::new`,
`PublicVersion::new`, beside `AndroidPresentation::new` and `NotificationAction::new`; `SamsungNowBar::default()`).
The backend's `next_check` answers liveupdate's `NextCheck`, which may gain an answer: in a `_` arm, ask again
shortly.

activitykit follows it since 0.8.0: each of its public enums, each variant with named members and each struct whose
members are all public is `#[non_exhaustive]`, and since 0.8.1 the contract's types have constructors again. A
layout is built with `Layout::new(lock_screen)` and `.island`, `.background`, `.keyline`, `.url` and `.small`, with
`Island::new`, `IslandExpanded::new`, `Style::new`, `Color::adaptive(light, dark)` and the node functions; a
literal of them, or a `match` on `Element`, `Value` or `Bindable` without a `_` arm, does not compile. What the
constructors build is written as the JSON that the literal was.

Evidence: `api::req_c_012_every_public_enum_may_gain_a_variant`,
`api::req_c_012_a_constructor_builds_what_the_literal_was`,
`api::req_c_012_the_reexported_vocabulary_is_built_on_its_constructors` and
`api::req_c_012_a_layout_is_built_on_activitykits_constructors`.


## REQ-C-013 An activity by its key

`LiveActivity::activity(key)` gives an `Activity`, for the progress and timer templates, and
`LiveActivity::layout_activity(key)` a `LayoutActivity`, for layouts: a value of one `activityKey` that keeps the
`id` and the revision of the activity that runs under it, so that a caller names neither. It is `Clone`, `Send`
and `Sync`, and its clones share what it keeps.

- `start` takes a function from the key to the start's input, and keeps the id and the revision of the record
  that comes back. An input of another key is `INVALID_INPUT` and reaches no backend. The rule of the key is the
  contract's: the same request again answers the running activity, and another is `CONFLICT`.
- `update` takes a function from the id and the next revision, one above the kept one, to the update's input, and
  keeps the revision of the record.
- `end` ends the activity at once. `end_with` takes a function from the id and the next revision to the end's
  input: a layout's end may carry a final content, which takes the revision. After an end the value keeps
  nothing, whatever its policy, and a start under the key begins a new activity.
- An update or an end whose input names another id or revision than the function was given is `INVALID_INPUT`
  and reaches no backend.
- `current` answers the record of the activity that runs under the key, or none.
- The calls of a value and of its clones run one at a time: a call waits for the one that runs, in a gate of
  the crate's own that needs no executor and no dependency (REQ-N-001), and a call that was dropped while it
  waited holds nobody up. Two values made for one key share nothing: each follows the backend (REQ-C-014).

Evidence: `keyed::req_c_013_a_value_keeps_the_id_and_counts_the_revisions`,
`keyed::req_c_013_the_start_is_the_contracts`, `keyed::req_c_013_a_layout_by_its_key`,
`keyed::req_c_013_clones_share_and_calls_run_one_at_a_time` and, in the crate,
`keyed::tests::req_c_013_a_call_that_was_dropped_while_it_waited_holds_nobody_up`.

## REQ-C-014 What a value keeps follows the backend

The backend's list says which activity runs under a key: one whose state is neither `ended` nor `dismissed`. A
value reads it in four cases.

- **`current`.** It answers what the list has now, and the value keeps that.
- **It keeps nothing.** An update and an end of a new value, as after the application started again, go on with
  the running activity at its revision. Where none runs, an update and an end are `NOT_FOUND` and reach no
  backend command but the list.
- **It ends.** An end ends the activity that runs under the key now. Ending an ended activity again is no error
  that would tell a kept id that is behind, so every end reads the list first.
- **The backend answers `NOT_FOUND`, `STALE_REVISION` or `CONFLICT` to what was built from the kept id and
  revision.** Where the list has another id or revision than was kept (a push or another caller moved the
  revision, or the activity ended and the key began a new one), the same input goes once more with the list's id
  and its next revision: the function is not called again. Where the list has no running activity, the value
  keeps nothing and answers the error, so the next start begins anew. Where the list agrees with what was kept,
  or cannot be read, the value answers the backend's error.

Evidence: `keyed::req_c_014_a_new_value_goes_on_with_the_running_activity`,
`keyed::req_c_014_a_revision_that_moved_is_read_again`,
`keyed::req_c_014_an_activity_that_ended_elsewhere`,
`keyed::req_c_014_an_activity_that_the_person_removed` and
`keyed::req_c_014_a_list_that_cannot_be_read_leaves_the_backends_answer`.

## REQ-C-015 The layout of a running activity

`replace_layout` replaces the layout and the styles that a layout activity shows, with the values of the new
layout: `LiveActivity::replace_layout(LayoutReplaceInput)` answers the `LayoutActivityRecord`. The input is an
update's `id`, `snapshot` and optional `alert` with a `layout` and optional `styles`, under those names as JSON, and
`LayoutReplaceInput::new(id, layout, snapshot)` builds it. `parse_request("replace_layout", json)` and
`validate_request` read it strictly, as the other layout requests.

- **Checked before the backend.** The id, the snapshot and the alert as an update's, and the layout, the styles and
  the values together as the content of a start: the rules of the layout and of the styles, each reference to a
  value, and the weight of the three, over which the request is `PAYLOAD_TOO_LARGE`. The values need not have the
  keys or the types of the content before.
- **`update_layout` takes no layout.** A request with one is `INVALID_INPUT`, as before.
- **The lifecycle is an update's.** A higher revision replaces the layout, the styles and the values. A lower one is
  `STALE_REVISION`. The same revision answers the record where the activity has that content already, and is
  `CONFLICT` with other content. The layout of a replace is part of the content, and the content of a start has
  none: a replace again, with the layout, styles and values of the replace the activity took, answers the record,
  and a replace at the revision of an activity that never took one is `CONFLICT`, whatever layout it brings. An
  update names no layout: at that revision with those values it answers the record. An unknown or ended id is
  `NOT_FOUND`, and so is the id of a template activity.
- **What the activity shows.** After a replace, an update and the last content of an end keep the keys and the
  types of the replace's values and are checked against its layout and styles. `LayoutStartInput::replaced_by`
  gives the start as the activity is after a replace, for `validate_update` and `validate_end` of the requests
  after it, as activitykit's `replaced_by` does for its own contract.
- **The start stays the activity's own.** The same start again answers the running activity whatever it shows, and
  the key, the fallback and the options of the start do not change.
- **A backend without the command** answers `UNSUPPORTED_FEATURE`, which is the default of
  `LiveActivityBackend::replace_layout`. The capabilities gain no member.

Evidence: `contract::req_c_015_replace_layout_is_a_command_of_the_contract`,
`contract::req_c_015_a_replace_is_checked_as_the_content_of_a_start`,
`contract::req_c_015_the_requests_after_a_replace_are_checked_against_it` and
`exchange::req_c_015_a_backend_without_the_command_answers_unsupported_feature`; the lifecycle on a backend is
REQ-A-041's and REQ-I-020's. The engine's own fixtures of a replace, which it writes as an `update_layout` with a
`layout`, get the engine's verdict here as `replace_layout` (REQ-C-005).

## REQ-C-016 A layout's value replaces

`LayoutActivity::replace` takes a function from the id and the next revision to a `LayoutReplaceInput`, as `update`
takes one to an update's input, and keeps the revision of the record. It runs in the value's turn. An input that
names another id or revision than the function was given is `INVALID_INPUT` and reaches no backend. Where the
backend answers `NOT_FOUND`, `STALE_REVISION` or `CONFLICT`, the value reads the list and sends the same input once
more with the list's id and its next revision (REQ-C-014). The value keeps no layout: an application calls `update`
with values and `replace` with a layout and its values.

Evidence: `keyed::req_c_016_a_layouts_value_replaces` and
`keyed::req_c_016_a_replace_that_fell_behind_is_sent_once_more`.

## REQ-I-001 Relevance

The relevance of a snapshot reaches ActivityKit with a start, an update and an end, and the record reports it.

Evidence: `ios::tests::req_i_001_a_relevance_reaches_the_kit_and_the_record_reports_it` and
`ios::kit::tests::specs_reach_activitykit_with_their_revision_times_and_push`.

## REQ-I-002 Alert of an update

The alert of an update reaches ActivityKit. Android alerts again with that revision where the device offers
`alert`; elsewhere it updates silently and names `alert` in the record's `degradedFeatures`.

Evidence: `ios::tests::req_i_002_an_alert_reaches_the_kit_with_its_update` and
`exchange::req_i_002_an_alert_alerts_on_android_where_the_device_offers_it`.

## REQ-I-003 The iOS surface of a layout

What activitykit 0.4 added to a layout reaches ActivityKit as written: a node's `accessibility`, `transition` and
`privacy`, the `link` node, the layout's `url`, a style's `contentTransition`, and the island's `priority`,
`belowIfTooWide` and `margins`. A request that breaks one of activitykit's rules for them is `INVALID_INPUT` on
every platform.

Evidence: `ios::tests::req_i_003_the_ios_surface_of_a_layout_reaches_the_kit` and
`contract::req_i_003_a_wrong_member_of_the_ios_surface_reaches_no_backend`.

## REQ-I-004 A toggle

A layout takes the `toggle` node as activitykit takes it: it stands where a button may, shows a boolean value
under an action id, and counts with buttons and links toward the four of a region. A tap on it reaches the sink
as `Action` with `on`, the state the person asked for; a button's tap has none. A request that breaks a rule of
the node is `INVALID_INPUT` on every platform.

On iOS a button's tap has none since activitykit 0.6.4, and this crate builds on no earlier one. The system hands
the application a value that an intent never set as `false`, and activitykit's intent carried the state as one
optional value: a button's tap reached the sink with `on: false`, as a toggle's that asks to switch off. The
intent now says beside the state whether the tap is a toggle's. This crate hands on what activitykit reports
and cannot tell the two apart itself.

Evidence: `ios::tests::req_i_004_a_toggle_reaches_the_kit_and_its_tap_says_what_was_asked`,
`contract::req_i_004_a_wrong_toggle_reaches_no_backend` and
`engine_fixtures::req_i_004_the_engines_intent_says_whether_a_tap_is_a_toggles`. The tap itself is run by
activitykit's tests on the simulator.

## REQ-I-005 Nodes that follow staleness

A node's `ifStale` reaches ActivityKit as written, on any node: the system draws the node only while the content
is stale, or only while it is not.

Evidence: `ios::tests::req_i_005_a_node_that_follows_staleness_reaches_the_kit`.

## REQ-I-006 A scheduled and a transient start

A start takes `scheduled`, a time and the alert the system shows then, and the iOS option `transient`. Both reach
ActivityKit, and a scheduled start answers a record that is `pending`. A time or an alert that is none of the
contract is `INVALID_INPUT` on every platform.

Evidence: `ios::tests::req_i_006_a_scheduled_and_a_transient_start_reach_the_kit` and
`contract::req_i_006_a_wrong_schedule_reaches_no_backend`.

## REQ-I-007 The sound of an alert

An alert takes `sound`, the file name of a sound of the application, with an update and with a scheduled start,
and it reaches ActivityKit. A name that is no file name of the contract is `INVALID_INPUT` on every platform.

Evidence: `ios::tests::req_i_007_the_sound_of_an_alert_reaches_the_kit` and
`contract::req_i_007_a_wrong_sound_reaches_no_backend`.

## REQ-I-008 The answer of an end

An end answers the record as `ended`, a template's and a layout's, also when ActivityKit has already reported the
activity as `dismissed`. After an end that removes the activity at once, that report can reach the handle before
the answer is read: an iPhone 16 with iOS 27.2 did not answer `ended` for such an end in half of twelve runs. The
list and the state events go on saying what ActivityKit says.

Evidence: `ios::tests::req_i_008_an_end_answers_ended_also_once_the_system_dismissed_the_activity`.

## REQ-I-009 The small region

A layout's `small` reaches ActivityKit as written: what the activity shows where the system asks for the small
family, in the Smart Stack of a paired Apple Watch and in CarPlay. It is a tree of at most 12 nodes without buttons,
toggles or links; a request that breaks that is `INVALID_INPUT` on every platform. A layout without it asks for none,
and a template has none.

Evidence: `ios::tests::req_i_009_the_small_region_reaches_the_kit`.

## REQ-I-010 A color pair behind a card

A layout's `background` that is a light and dark pair is of the appearance its content is drawn in, on the Lock
Screen and where the system asks for the small family. activitykit's widget draws a pair itself, behind the
content, since 0.6.5, which this crate builds on. Before, a pair was the system's tint of the activity, and a card
came with the pair's light color behind content of the dark appearance: seen on simulators, on the Lock Screen of
iOS 26.3 at some starts and in the Smart Stack of a paired Apple Watch, and on no phone or watch. A color name
and a hex color are the system's tint. With a pair the system's own parts of a card, such as its question whether
the application may go on showing Live Activities, have the system's colors and not the pair's. This crate hands
the layout on as written and draws nothing.

Evidence: `engine_fixtures::req_i_010_the_engines_widget_draws_a_color_pair_itself`. The drawing is run by
activitykit's tests on the simulator.

## REQ-I-011 Buttons and toggles from iOS 17.2

A `button` and a `toggle` run their tap from iOS 17.2, as activitykit has them since 0.6.6, which this crate builds
on. Below it activitykit's widget draws them as their labels, and `capabilities().actions` is `unsupported`, since
it follows activitykit's `buttons`. A request with buttons and toggles is taken on every iOS as before. With an
earlier activitykit a button was drawn on iOS 17.0 and its tap ran nothing (17.1 was not run): Xcode writes activitykit's
intent, newer than the iOS its module is built for, into the application's App Intents metadata as one that begins
with iOS 17.2 (seen by activitykit on the iOS 17.0 simulator).

Evidence: `engine_fixtures::req_i_011_the_engines_buttons_and_toggles_begin_with_ios_17_2` and
`ios::tests::capabilities_and_permissions_follow_activitykits_authorization`. The taps are run by activitykit's tests
on the simulator.

## REQ-I-012 A layout's place on the Lock Screen

On the Lock Screen activitykit's widget gives a layout the card's whole width since 0.6.6, and a layout that is
narrower stands in its middle as before. With an earlier activitykit iOS 17.2 and 17.4 did not find a button or a
toggle of a layout narrower than the card under a tap, and opened the application as for a tap on the activity
(activitykit's simulators). The contract says how a layout is placed in the card, by activitykit's measurements on
simulators of iOS 16.2 to 26.3: the card has no margin, a layout is as wide as its widest node and stands in the
middle, a style is applied in one order, and the card is as high as the layout, at most 160 points. This crate hands
the layout on as written.

Evidence: `engine_fixtures::req_i_012_the_engines_widget_gives_a_layout_the_cards_width`. The taps are run by
activitykit's tests on the simulator.

## REQ-I-013 A build with Xcode 27

The crate builds for iOS with Xcode 27. activitykit's build script names SwiftPM's own build system since 0.6.6
(`--build-system native`): Swift Build, the default of `swift build` from Xcode 27, does not build for iOS from the
flags the script passes, and the build of the bridge failed. That was reported to activitykit by an application
built with Xcode 27.2; activitykit runs no Xcode 27, and no test of this crate builds for iOS.

Evidence: `engine_fixtures::req_i_013_the_engines_build_names_swiftpms_own_build_system`.

## REQ-I-014 What the device runs

`capabilities().ios` says what an iPhone runs of the features after the first Live Activities, as activitykit's
authorization says since 0.7.0: `push_to_start` (iOS 17.2), `push_channels` and `transient` (iOS 18),
`scheduled_start` (iOS 26, in an application built with the iOS 26 SDK) and `small_family` (iOS 18, and the widget
extension draws the small family). An application need not try a request to learn it. It is absent off iOS. In JSON
it is `ios: { pushToStart, pushChannels, transient, scheduledStart, smallFamily }`.

Evidence: `ios::tests::req_i_014_the_capabilities_say_what_the_device_runs`.

## REQ-I-015 The expanded island's corners

activitykit's widget keeps the expanded Dynamic Island's leading and trailing content 6 points from the top and from
its outer side since 0.7.0, on top of the margins and the padding a layout states: before, the top outer corner cut
the last letter of a short trailing value (activitykit's iOS 26.3 simulator). This crate hands the layout on as
written.

Evidence: `engine_fixtures::req_i_015_the_engines_widget_keeps_the_expanded_islands_corners_clear`.

## REQ-I-016 Live Activities from iOS 16.1

An iPhone runs Live Activities from iOS 16.1, ActivityKit's first release, as activitykit does since 0.8.0, which
this crate builds on; an iPad from iPadOS 17. Below that every command answers `UNSUPPORTED_PLATFORM`, whose message
says the two floors. On iOS 16.1 ActivityKit takes the content alone: a snapshot's `staleAt` and `relevance` do not
reach the system, so the stale nodes are never drawn, no `stale` state comes, and a record has no relevance (it keeps
the `staleAt` it was given). The person's frequent-pushes setting begins with iOS 16.2: on 16.1
`permissions().frequentPushes` is `denied`. An alert comes with an update as on later versions. The widget
extension can be built for iOS 16.1, and the setup and the README name the floor that activitykit has.

An application built with the current Xcode runs there too. With activitykit 0.5.0 to 1.0.4, an application
whose Rust library was built for iOS 16.1 or later with Swift 6.2 (Xcode 26) did not launch on iOS 16 and 17: the
bridge referenced ActivityKit's `ActivityStyle`, which the SDK declares from iOS 16.1 and only iOS 18 has, and
dyld stopped the application. This crate asks for activitykit 1.0.5, whose every import of ActivityKit is weak.

Evidence: `engine_fixtures::req_i_016_the_engines_iphones_begin_with_ios_16_1`,
`engine_fixtures::req_i_016_the_engine_links_activitykit_weakly` and
`ios::tests::req_i_016_a_record_without_the_systems_score_has_no_relevance`. activitykit runs iOS 16.1 on no
simulator of its CI; its tests of the floors are its own, and it saw its host launch on the simulators of iOS 16.2
and 17.2 with 1.0.5.

## REQ-I-017 Activities of a later version

A request with a member, a node type or a value that this version does not know is `INVALID_INPUT`, on every
platform, as before. activitykit's widget reads leniently since 0.8.0 what it did not get from this application's
requests: a content state or a layout that a later crate or a push of a later server wrote is drawn without the
members the widget does not know, and a node of a type it does not know is drawn as nothing, where the activity was
drawn empty. A value it does not know of a member it knows still refuses the layout. A receipt of the Swift layer
that cannot be read costs that receipt, not the list: `list()` answers `NATIVE_ERROR` only for a file that cannot be
opened or written, and a load keeps the newest 256.

Evidence: `contract::req_i_017_a_request_that_this_version_cannot_read_in_full_is_refused`. The widget's reading
and the receipts are run by activitykit's tests.

## REQ-I-018 A node drawn only in StandBy

Any node of a layout may carry `ifFullscreen`, a Boolean (`Node::when_fullscreen()`, `unless_fullscreen()`), as
activitykit has it since 0.9.0: with `true` iOS draws the node only while the Lock Screen presentation fills the
screen, in StandBy (iOS 18), with `false` only while it does not, beside the other conditions. Anything but a
Boolean is `INVALID_INPUT` on every platform. A notification is never full screen: the Android projection never
shows a node with `true`, always one with `false`, does not count the first for its style, and names nothing in
`degraded_features`, since nothing that Android has is left out.

The widget reads whether the screen is filled from iOS 18 only, since activitykit 1.0.4, which this crate asks
for: on iOS 17 a node is drawn as outside StandBy. From activitykit 0.9.0 to 1.0.3 the widget read it wherever it
drew, and the WidgetKit of iOS 17 has no getter for it: the widget extension crashed on iOS 17.0 and 17.2, and
likely on every iOS 17, and drew no activity there.

Evidence: `contract::req_i_018_a_node_says_whether_it_is_drawn_in_standby`,
`android::layout::tests::req_i_018_a_notification_never_fills_the_screen_as_standby_does` and
`engine_fixtures::req_i_018_the_engines_widget_reads_standby_from_ios_18`. The drawing in StandBy and on iOS 17
is run by activitykit's tests.

## REQ-I-019 The push-to-start token the app has

With `push_to_start(true)`, `Event::PushToStartToken` brings the push-to-start token that the app has when the
Swift layer begins to watch it, at each launch, and then each new one, never the same one twice; `push_tokens()`
holds it from then on. activitykit does so since 0.9.1, which this crate builds on. Before, only a change of the
token came: on an iPhone XS with iOS 18.7 the app's token did not change and no event came in five minutes, so a
server never learned it. This crate hands each token on as it comes.

Evidence: `engine_fixtures::req_i_019_the_engine_reports_the_push_to_start_token_the_app_has`, and
`ios::backend::tests::a_tap_keeps_its_intent_until_the_sink_returns_and_pushes_wait_for_nothing` for a token handed
on and held. The token on a phone is run by activitykit's tests; a simulator has no APNs.

## REQ-I-020 A replaced layout on iOS

On iOS `replace_layout` hands activitykit an update with the layout and its styles (`Update::layout`, activitykit
1.1.0, which this crate asks for). ActivityKit never changes the attributes, where the start's layout is, so the
layout travels in the content state: the widget draws the content's layout where it has one, and the engine carries
the layout shown into each later update and into an end with content. `update_layout` and `end_layout` therefore send
values as before, and hand the kit no layout. The lifecycle of REQ-C-015 is the engine's on iOS: the rule of the
revision, the check of later content against the replaced layout, and a record's `degradedFeatures` of the layout
shown.

- **Size.** The content state of a replace, of each update after it and of an end with content is checked with its
  layout against 3900 bytes (`PAYLOAD_TOO_LARGE`), whatever the start's attributes weigh: ActivityKit counts the
  content alone in an update, and drops one of about 4000 bytes or more without an error.
- **A widget extension built before.** One built from activitykit before 1.1.0 passes over the content's layout
  and draws the start's with the new values: the extension is built again with the crate.

Evidence: `ios::tests::req_i_020_a_replace_hands_the_kit_the_layout_with_its_values`,
`ios::kit::tests::req_i_020_the_kits_update_takes_the_layout` and
`engine_fixtures::req_i_020_the_engine_carries_a_replaced_layout_in_the_content`, which reads the 3900 bytes and
the widget's choice of layout in the engine's Swift source: the check itself runs in Swift, and the engine's own
tests drive it. activitykit measured the drawing
and the sizes on simulators of iOS 16.1 to 26.3 and by pushes to an iPhone XS with iOS 18.7
([docs/design/layout-replace](design/layout-replace/PRD.md)); its tests of the lifecycle are its own. A widget
extension built from activitykit 1.0.5, inside a host built from its `main`, was seen on an iOS 26.3 simulator on
2026-12-23: after a replace it drew the start's layout, where text bound to a key the replace no longer sets was
empty, with no crash of the app or the extension. The same host with its own widget drew the replaced layout.

## REQ-E-002 Started, state and permission events

The sink receives a layout activity that began, a new lifecycle state of any activity, and the permissions after
the person changed them. On Android a dismissal is a state event.

Evidence: `ios::backend::tests::req_e_002_starts_states_and_permissions_reach_the_sink` and
`exchange::req_a_002_taps_of_a_content_and_dismissals_reach_the_sink`.

## REQ-E-003 An end is reported on Android

On Android the sink receives `State` with `ended`, the activity's id and its key, when an end of the application
ends an activity: a template or a layout, at once or with a last content that stays. An end sent again and an end
that fails report nothing. The test kit's backend without a platform does the same. The report comes from
liveupdate's account of states (REQ-E-005), at the call: so an end of an activity whose `dismissed` was
reported, which makes its record `ended`, is reported as that state too.

Evidence: `exchange::req_e_003_an_end_of_the_application_is_reported_on_android` and
`testkit::memory::tests::req_e_003_the_backend_without_a_platform_reports_its_ends`.

## REQ-E-005 Each state once on Android

On Android the sink receives `State` with the state an activity has when the backend asks liveupdate, if it is
another than the one the sink was told last, once: `active` when Android shows it, `stale` when its stale time
has passed, `active` again after an update that makes it fresh, `ended`, `dismissed`. A state that came and went
between two asks is not reported. It names the id and the key, of a template and of a layout, with or without
the app's files. The backend asks after each of its own calls that looks at what Android shows (a start, an
update, an end and a list, of templates and of layouts), when a state is due and a sink is connected, and on
`sync_events`; the stored event of a dismissal is no second report. A call without a state due asks Android
nothing more for it. A drain whose question for the states fails hands over the stored events it took and
fails; the states stay due.

Evidence: `exchange::req_e_005_each_state_of_an_activity_reaches_the_sink_once`.

## REQ-E-006 When to ask again

The default Android backend says when it is worth asking again: now, soon, at the earliest stale time ahead, or
not until an operation or an event.

Evidence: `exchange::req_e_006_the_backend_says_when_to_ask_again`.

## REQ-E-007 One event at a time, in order, on Android

On Android the sink is called for one event at a time, in the order the backend took the events from liveupdate,
also when several threads ask at once: a state never arrives before the one that preceded it. No lock is held
while the sink runs, so a sink may call the backend, `sync_events` included. A sink that panics loses the event
it was handed and no other: what was queued behind it reaches the sink with the next ask.

Evidence: `exchange::req_e_007_events_reach_the_sink_one_at_a_time_in_the_order_they_were_taken`.

## REQ-E-008 An event of a kind that is not known

An event that liveupdate reads as of a kind it does not know, which a later AAR stored, reaches the sink as
`Event::Unknown` with the activity's id, and with its key when the backend knows the activity. Nothing else of
it is known: liveupdate reads its sequence, its activity and its time. A drain removes an event from the
adapter, so one that is not passed on is gone. A dismissal is no such event: it stays a state event
(REQ-E-005).

Evidence: `exchange::req_e_008_an_event_of_an_unknown_kind_reaches_the_sink`.

## REQ-E-009 A tap says which tap it is

`ActionEvent.tap` says which tap it is and when it was made: `id`, the same however often the tap is handed on;
`at`, the time of the tap in epoch milliseconds; `revision`, the revision of the content the activity showed; and
`late`. Each is left out when it is not known, and so is `tap` when nothing is. On iOS they are activitykit's, since
0.7.0: a tap that the application did not take within the intent's first two posts (200 ms) is kept in the
application's container, at most 32 and 12 hours, and comes to the sink of a later kit, in this launch or the next,
with `late`; the activity may have ended since, and its key is then the one the button was drawn with. On Android
`id` is the adapter's sequence of the stored tap and `at` the time it was stored; there is no revision, and a tap is
never late.

Evidence: `ios::kit::tests::req_e_009_a_tap_of_activitykit_says_which_tap_it_is`,
`android::layouts::tests::req_e_009_a_stored_tap_says_its_sequence_and_time` and
`contract::req_e_009_a_tap_is_written_with_what_is_known_of_it`.

## REQ-E-010 A tap that the application's component took

A tap whose target took it with `LiveUpdateActions.take` is stored by liveupdate as handled since 0.8.0, and
reaches the sink as `Event::Handled`: the activity's id, its key when the backend knows it, the action id and what
is known of the tap (`tap`, with the adapter's sequence and the time it was stored). It is no `Event::Action`: the
component acted on it already. In JSON it is `HandledEvent { activityId, activityKey?, actionId, tap? }`.

Evidence: `exchange::req_e_010_a_handled_tap_is_reported_and_is_no_action`.

## REQ-A-001 Android content of a snapshot

A snapshot's Android content is shown as given, in place of the projection of the layout. A snapshot without one
is projected as before.

Evidence: `exchange::req_a_001_an_android_content_is_shown_as_given_in_place_of_the_projection`.

## REQ-A-002 Actions of an Android content

A tap on an action of an Android content reaches the sink with the key of its activity; a tap on an action that
neither the layout nor a content declared is dropped.

Evidence: `exchange::req_a_002_taps_of_a_content_and_dismissals_reach_the_sink`.

## REQ-A-003 Style support in the capabilities

Capabilities report which notification styles the device draws and which extensions it offers, when the Android
backend runs layouts.

Evidence: `exchange::req_a_003_capabilities_report_the_styles_the_device_draws`.

## REQ-A-004 What Android leaves out of the iOS surface

The projection names what it does not show: `layout.link` for a shown link and `layout.url` for the layout's URL
where the device offers no links (REQ-A-008 has the rest), `layout.transition` for a shown node with a
transition, and `layout.privacy` for a shown node marked sensitive when a locked screen shows the notification's
content. Accessibility members are named nowhere.

Evidence: `android::layout::tests::req_a_004_the_projection_names_what_android_leaves_out_of_the_ios_surface`
and `exchange::req_a_004_a_public_activity_names_the_privacy_a_notification_cannot_keep`.

## REQ-A-005 A style that changes between snapshots

A layout projects to its own style with every snapshot. A snapshot of another style than the one the activity
shows is shown where the device offers `styleChange`, and is `UNSUPPORTED_FEATURE` elsewhere.

Evidence: `exchange::req_a_005_a_snapshot_of_another_style_is_shown_where_the_device_changes_styles`.

## REQ-A-006 An end that keeps the last content

`EndPolicy::After` keeps the last content of a template or a layout activity on Android until its time, where the
device offers `delayedEnd`. Elsewhere it is `UNSUPPORTED_FEATURE` and the activity stays. An end sent again
answers the record, with or without a final content, which an activity that is over does not take; without a
time it removes a last content that is still shown.

Evidence: `exchange::req_a_006_a_delayed_end_keeps_the_last_content_where_the_device_offers_it`.

## REQ-A-007 Extensions of an Android content

An Android content takes what liveupdate 0.2 added to a presentation: the URL a tap opens, an action that opens a
URL, a clock in the header, a revision that alerts, a public version, a small icon, an accent color and a sub
text. A start that gives a public version to an activity that is not private is `INVALID_INPUT` on every
platform. A content that uses a member the device does not offer is `UNSUPPORTED_FEATURE` on Android, except the
alert, which is left out and named in `degradedFeatures`. A content that Android refuses when it posts it, such
as one whose URL nothing in the application opens, is `INVALID_INPUT`: a start that is refused leaves no activity
and its key free, and an update that is refused leaves the activity and its record as they were, so that the
corrected content can use the same revision.

Evidence: `layout::tests::req_a_007_a_content_takes_the_extensions_of_a_presentation`,
`exchange::req_a_007_the_extensions_of_a_content_reach_android` and
`exchange::req_a_007_a_content_that_android_refuses_at_the_post_leaves_nothing_behind`.

## REQ-A-008 Links of a layout on Android

Where the device offers `links`, the projection gives the notification the layout's `url` and makes each shown
`link` an action that opens its URL, titled by the link's label and named `link:<n>` after its place among the
links of the tree. A URL that liveupdate does not take, and a link beyond the three actions, is named as before.
When the device refuses the links at the post, because nothing in the application opens a URL, the snapshot is
shown without them and the record names `layout.url` and `layout.link`.

Evidence: `android::layout::tests::req_a_008_links_of_a_layout_become_what_the_notification_opens` and
`exchange::req_a_008_a_url_nothing_opens_is_left_out_and_named`.

## REQ-E-004 An opening is reported

The sink receives `Opened`, with the activity's id and key and the id of an opening action, when the host reported
that the person opened the application from a notification (Android).

Evidence: `exchange::req_e_004_an_opening_from_a_notification_is_reported`.

## REQ-A-009 A timer beside a progress

Where the device offers `chronometer`, a layout with a progress and a timer shows the timer as the clock in the
header, and `layout.timerText` is not named.

Evidence: `android::layout::tests::req_a_009_a_timer_beside_a_progress_is_the_header_clock`.

## REQ-A-010 Labels on Android

A shown node that Android cannot draw and that has an accessibility label, a value or both is projected as that
text. A button or a link without a text is titled by a label inside it or its own. A node hidden from assistive
technologies is decoration: it is left out without being named.

Evidence: `android::layout::tests::req_a_010_labels_are_the_text_of_what_android_cannot_draw`.

## REQ-A-011 A public version of the start

A start may give a public version among its Android options, for a private activity only. Where the device
offers `publicVersion`, every snapshot that has none of its own shows it on a secure lock screen; elsewhere the
record names `publicVersion`.

Evidence: `layout::tests::req_a_011_a_public_version_is_an_option_of_a_private_start` and
`exchange::req_a_011_the_public_version_of_a_start_goes_with_every_snapshot`.

## REQ-A-012 A foreground placement

A start may ask for the foreground placement among its Android options. The capabilities report whether the
device offers it; where it does not, the start is `UNSUPPORTED_FEATURE`, and a second activity with the placement
is `SYSTEM_LIMIT`.

Evidence: `exchange::req_a_012_a_start_may_ask_for_the_foreground_placement`.

## REQ-A-013 A toggle on Android

On Android a toggle is an action of the notification. Its title is the toggle's label, found as a button's is,
with a check mark before it while the value is on. Its tap reaches the sink with `on`, the other state than the
value in the activity's latest snapshot; a tap on a button or on an action of an Android content has none. An
action id is a toggle's when a toggle is the control the notification shows under it: the first shown one with
that id that has a title. A toggle without a title or without a place among the actions is left out and named
`layout.toggle`.

Evidence: `exchange::req_a_013_a_toggle_is_an_action_on_android_and_its_tap_says_what_was_asked` and
`android::layout::tests::req_a_013_a_toggle_is_titled_by_its_label_and_its_value`.

## REQ-A-014 Staleness, start options and sounds on Android

Android draws a layout as it is while fresh: a node for stale content is left out, one for fresh content is
drawn, and the record names `layout.ifStale`. The sink is told `stale` (REQ-E-005), so the application can
update. A scheduled start is `UNSUPPORTED_FEATURE` and leaves nothing where the device offers none (REQ-A-015).
The iOS options are no part of what Android keeps and compares. The sound of an alert is named `alert.sound` where
the update alerts.

Evidence: `exchange::req_a_014_android_names_what_it_leaves_of_staleness_and_sounds_and_refuses_a_schedule` and
`android::layout::tests::req_a_014_a_layout_is_drawn_as_while_fresh_and_its_staleness_is_named`.

## REQ-A-015 A scheduled start on Android

A start with `scheduled` is taken on Android where liveupdate offers it: the time reaches liveupdate, whose
Android library begins the activity then, also while the application does not run, and the record is `pending`.
Where it is not offered, as with an older Android library in the application, the start is
`UNSUPPORTED_FEATURE` and nothing is kept. A time that has passed begins the activity at once: its record is
never `pending`.

Evidence: `exchange::req_a_015_a_scheduled_start_waits_on_android_and_begins_at_its_time`.

## REQ-A-016 The rules of a pending activity on Android

A pending activity follows the rules of the contract. The same start again answers it, whatever its time and
also without one, and a scheduling that failed is made again by it: until then that activity has no alarm, and
nothing begins it. Another request under its key is `CONFLICT`. An update is `CONFLICT`. An end ends it, with any
policy, and nothing is ever shown: a final content that comes with the end is checked and not applied. Its key is
free then.

Evidence: `exchange::req_a_016_a_pending_activity_keeps_its_key_takes_no_update_and_can_be_ended`.

## REQ-A-017 The alert of a scheduled start on Android

The activity alerts when it begins, where the device offers an alert: the contract's scheduled start always
carries one. A device that offers none begins it silently, and the record names `alert`. A sound the alert names
is named `alert.sound` where it alerts. The alert's title and body are iOS's: a notification alerts with its own
content.

Evidence: `exchange::req_a_017_a_scheduled_start_alerts_when_it_begins_where_the_device_alerts`.

## REQ-A-018 The states of a scheduled start on Android

The sink is told `pending` once, and `active` once when the activity has begun, also when it began while the
application did not run. An activity that the person removed before the application ran again, or that Android
could not post at its time, is told `dismissed` without an `active`. One whose alarm was lost begins at the
application's next call. The time the backend should next be asked at is the earliest start time, with the stale
times.

Evidence: `exchange::req_a_018_the_sink_hears_pending_and_what_became_of_the_start`.

## REQ-A-019 Capabilities of a scheduled start

The capabilities of the Android presentation say whether a scheduled start is offered (`scheduledStart`) and
whether its alarm is exact (`exactStart`), as liveupdate reports both.

Evidence: `exchange::req_a_019_the_capabilities_say_whether_a_start_can_be_scheduled_and_how_exactly`.

## REQ-A-020 A scheduled start and the foreground placement

A scheduled start with the foreground placement is `UNSUPPORTED_FEATURE`, and nothing is kept: a service holds a
notification that is there.

Evidence: `exchange::req_a_020_a_scheduled_start_takes_no_foreground_placement`.

## REQ-A-021 The small region on Android

A notification has no place for the small region, which is iOS's, for a paired Apple Watch and CarPlay. Nothing
of the region is drawn, it does not choose the notification's style, and the record names `layout.small`. What an
Android watch and car show is not the region's: an application on a watch shows its activity as its Ongoing
Activity (REQ-A-024); a phone's ongoing notification is not bridged to a paired watch, and a Live Update only to
some, by Android's documentation; Android Auto shows the notifications of messaging applications built for it.

Evidence: `android::layout::tests::req_a_021_the_small_region_is_named_and_never_drawn`.

## REQ-A-022 A native call that panics

A call of the Android side that panics, as a framework's native call may, ends the one call of the application
that made it: the panic reaches the caller, and the Android backend catches none. No later call fails for it:
each lock of the Android backend is taken again after a thread panicked under it, the layouts' among them. What
the call had begun is left as by a native call that failed at that point, which the next layout call reconciles.
One thing differs: the events that a drain had taken before the panic are not handed over by that call, as they
are when the read of the states fails. They wait in the queue and reach the sink with the next ask.

Evidence: `exchange::req_a_022_a_native_call_that_panics_fails_no_later_call`.

## REQ-A-023 A layout's bar shows its value

The projection asks Android to fill a layout's bar up to the layout's progress and no further. It is one segment
of the whole scale with the progress in it, and it asks Android to draw what is ahead of the progress differently
from what is behind it (`styledByProgress`). Android 16's progress style gives every segment the filled look when
that is off, and leaves showing the progress to a tracker icon or to the segments' colors, of which the
projection has none: the bar was full whatever its value. A content that the application gives says for itself
how its bar is styled, and the projection changes nothing of it.

On an emulator of Android 16 the bar of a layout at 0.15, 0.65 and 1 was thick up to its value and a thin line
ahead of it, and at 0 the thin line alone; before, it was one thick bar at 0.65. No test here draws a bar: the
tests read what the projection asks for.

liveupdate keeps the projection of a start and compares a repeated start with it. An activity that an earlier
version started, without the flag, and that Android has not shown yet therefore answers `CONFLICT` to a repeat
of its start. One that Android shows answers the repeat as that activity, and an update replaces its projection.

Evidence: `android::layout::tests::req_a_023_a_layouts_bar_is_filled_up_to_its_value`, and
`exchange::req_a_001_an_android_content_is_shown_as_given_in_place_of_the_projection`, which reads the flag in
what the driver was handed, for a projection and for a content that leaves it out;
`exchange::req_a_023_a_start_projected_before_the_flag_is_compared_as_liveupdate_keeps_it` for a start of an
earlier version.

## REQ-A-024 A watch's Ongoing Activity

On a watch below Wear OS 7 whose application has `androidx.wear:wear-ongoing`, liveupdate's library puts an
Ongoing Activity into the notification of an activity: its icon on the watch face, and an entry among the recent
applications. The capabilities say whether the device does: `androidPresentation.wearOngoingActivity`.

One activity can do without it. An Android content says `wearOngoingActivity: false` in its presentation, as
liveupdate takes it. A layout says it with the Android option `wearOngoingActivity` of its start, which goes
with every snapshot of the activity: the Ongoing Activity is carried where neither the start nor the content of
the snapshot turns it off. Absent means carried, and a start that says `true` is the same activity as one that
says nothing. A template has no such option and always carries it where the device offers it: liveupdate has
the choice in a presentation, which a template's snapshot does not have. iOS ignores the member.
Anything but a boolean is `INVALID_INPUT` on every platform.

A watch shows the icon of an Ongoing Activity until its notification is cancelled. So from liveupdate 0.7.1 its
library takes the notification away before it posts a snapshot that carries none, where one that carried it is
shown: after an update that turns it off, and with the last content of an end. Before, the icon stayed. A
notification that a foreground service holds cannot be cancelled and keeps its icon until the activity ends.

No test here runs on a watch: the tests read what liveupdate is handed.

Evidence: `exchange::req_a_024_a_start_says_whether_its_activity_carries_a_watchs_ongoing_activity`,
`exchange::req_a_024_the_capabilities_say_whether_a_watch_shows_an_ongoing_activity` and
`contract::req_a_024_a_wrong_ongoing_activity_member_reaches_no_backend`.

## REQ-A-025 What an earlier Android shows

By liveupdate's account, which this crate hands on and does not test:

- Below Android 17 a metric style shows its numbers and texts as lines under the status, and its first
  stopwatch or countdown as the clock in the header. A decimal has at most two fraction digits there, as Android
  17's own style writes it (liveupdate 0.7.1; 0.7.0 wrote every digit). The capability `metricStyle` is false
  there as before, and an Android content of that style is taken.
- On One UI 9, as liveupdate saw it on a Galaxy S23: with `samsungNowBar` the Now Bar and its card show the two
  lines alone, with the application's icon and no progress bar; without it a promoted activity is in the Now Bar
  with its progress bar once it is opened. A point at the full length of a progress track is not drawn. The
  status chip shows the first metric, whatever `criticalMetric` names, and of three metrics a value longer than
  about seven characters is cut, a number too. A right-to-left layout is the system's: nothing of a content
  gives a direction.
- An action that requires authentication (`authenticationRequired`) asks for the unlock from Android 12. Below
  it Android has no such setting and would send the tap from a locked device at once: there liveupdate's library
  drops a tap while the device is locked, and the person taps again after unlocking.

Evidence: `engine_fixtures::req_a_025_the_engine_says_what_an_earlier_android_shows`.

## REQ-A-026 The room of liveupdate's store

liveupdate stores its receipts in at most 1,000,000 bytes at a start and at an update: ended activities go, the
oldest first, for the room that a new one needs, and a live one never does. A start or an update for which the
live activities alone leave no room answers `SYSTEM_LIMIT`, and the backend keeps nothing of what was asked: a
start leaves no activity, and an update leaves the content that was shown.

Evidence: `exchange::req_a_026_a_start_without_room_in_the_store_is_a_system_limit`.

## REQ-A-027 The AAR this crate is built with

The crate is built and tested with liveupdate 1.1.3, whose AAR is `liveupdate-android-1.1.3.aar`. The setup
document names it, what a watch application adds, and what a crate and an AAR of two versions do together: an
AAR from 0.7.0 posts a record with a member it does not know without it, and an earlier one refuses such a
request with `INVALID_INPUT`.

Evidence: `engine_fixtures::req_a_027_the_setup_names_the_aar_of_the_engine_in_the_lock`.

## REQ-A-028 A progress style built on its constructor shows its progress

`ProgressStyle::new`, liveupdate's, which this crate re-exports, builds a style that is styled by its progress,
as Android's own default is: what is ahead of the progress is shown fainter. Since liveupdate 0.7.1; 0.7.0 built
it with `styled_by_progress` false, and Android 16 then shows every segment in full, so that a bar without a
tracker icon looks the same at 0 and at 100. The JSON is what it was: `styledByProgress` is written when true and
reads as false when it is left out, so a request written for an earlier version reads as before. The projection
of a layout asks for it by itself (REQ-A-023).

Evidence: `api::req_a_028_a_progress_style_from_its_constructor_is_styled_by_its_progress`.

## REQ-A-029 A tap that runs the application's own component

An action can run a service, a foreground service or a receiver of the application at once, with no screen and no
process running, as liveupdate offers it since 0.8.0: its tap goes by an explicit, immutable PendingIntent to that
component of the application's own package. An Android content's action takes `target` as liveupdate takes it
(`{ kind: "service" | "foregroundService" | "broadcast", component, action? }`). A layout's start takes
`android.targets`, an object of action ids to targets, and the projection puts each target on the action of its
button or toggle. Each key is the `actionId` of a button or a toggle of the lock screen tree, and each target one
that liveupdate takes (a component of two or more Java identifiers, an intent action of printable ASCII), else the
start is `INVALID_INPUT` on every platform; a target beside a link is liveupdate's refusal too. iOS ignores the
option. `capabilities().android_presentation.action_targets` says whether the device's adapter delivers targets; a
start or an update that would post one where it does not answers `UNSUPPORTED_FEATURE` and posts nothing. A target
whose component Android does not resolve in the application is `INVALID_INPUT` from the adapter, also in an update
after an update of the application removed it (liveupdate 0.8.1): an update then names another target, or none.

Evidence: `contract::req_a_029_a_target_is_checked_on_every_platform` and
`exchange::req_a_029_a_layouts_button_and_a_contents_action_carry_their_targets`.

## REQ-A-030 A backend from the raw pointers of a service

`LiveUpdateBackend::android_from_raw(vm, context)` builds the backend on liveupdate's AAR from the process's
`JavaVM` and a context, raw JNI pointers valid on the calling thread, as liveupdate's `android_from_raw` does since
0.8.0: for a service of the application that runs its own Rust, where no activity initialized `ndk-context`. It is
unsafe for those pointers. The backend then runs as the one of `android()` does.

Evidence: CI's `cargo check --locked -p liveactivity --target aarch64-linux-android`.

## REQ-A-031 What the application's own code does

The setup documents what an application writes beside the crate for liveupdate 0.8.0: a target's component in its
manifest, not exported and in the application's process; `LiveUpdateActions.take(context, intent)` first in that
component, which answers the tap (or that a locked device below Android 12 withheld it) and records it as handled;
`LiveUpdateEvents.addNativeListener`, which is told of every stored event and takes nothing from the queue;
`LiveUpdateForeground.attachOr(service, type, fallbackId, fallback)`, which keeps a service in the foreground with
its own notification until an activity holds the placement; and `res/raw/keep.xml` for an icon that only a
request names. The AAR of the lock has each of those methods.

Evidence: `engine_fixtures::req_a_031_the_aar_has_what_the_setup_names`.

## REQ-A-032 An activity off a paired watch

A layout's start takes `android.localOnly` (`AndroidOptions::local_only`, `with_local_only`), false when absent, as
liveupdate offers it since 0.9.0: every snapshot of the activity, the projected ones and an Android content, stays on
the device it is posted on, so a paired watch does not get the phone's notification. An Android content's
`presentation.localOnly` keeps its own snapshot off; nothing turns the start's word off. Set by an update, it does not
take back a copy that a watch has. `capabilities().android_presentation.local_only` says whether the device's adapter
keeps a notification local; a start or an update that asks for it where it does not answers `UNSUPPORTED_FEATURE`
and posts nothing, since an earlier adapter would send the activity to the watch. iOS ignores the option, and a
template's start has none.

Evidence: `exchange::req_a_032_a_start_keeps_every_snapshot_of_its_activity_off_a_paired_watch`,
`exchange::req_a_032_an_activity_kept_off_the_watch_needs_the_devices_capability` and
`api::req_a_032_the_options_of_a_start_kept_off_the_watch`.

## REQ-A-033 The settings of promotion

`LiveActivity::open_promotion_settings()` asks the system for the screen where a person allows or stops the
application's Live Updates (Android 16 and later), or its notification settings before that, as liveupdate offers it
since 0.9.0: for an application whose `permissions().promotion` is `denied`. Android starts it only while the
application is in the foreground and drops it otherwise without a word: `Ok` says that it was asked, not that it
shows. A backend has a method of its own for it, whose default answers `UNSUPPORTED_FEATURE`, so that a backend of an
application's own compiles as before and a backend that wraps another forwards it; iOS answers
`UNSUPPORTED_FEATURE`, the default backend of a platform without Live Activities `UNSUPPORTED_PLATFORM`, and so do an
adapter of an earlier version and a device with no such screen.

Evidence: `exchange::req_a_033_the_settings_of_promotion_open_through_the_android_backend`,
`exchange::req_x_005_a_host_backend_composes_a_default_one_and_stays_exchangeable` and
`ios::backend::tests::req_a_033_ios_has_no_settings_of_promotion`.

## REQ-A-034 Channels in the application's words

The setup says that the AAR posts on channels named by its string resources `liveupdate_channel_name`,
`liveupdate_channel_description`, `liveupdate_alert_channel_name` and `liveupdate_alert_channel_description`, as
liveupdate has them since 0.9.0, and `liveupdate_watch_channel_name` and `liveupdate_watch_channel_description` for
the mirror's channel since 0.11.0, and that an application overrides them in its own `res/values*/strings.xml`, in
each language it has, also for a channel that exists. The AAR of the lock has those six strings.

Evidence: `engine_fixtures::req_a_034_the_setup_names_the_strings_of_the_aars_channels`.

## REQ-A-040 An activity mirrored to a paired watch

`AndroidOptions::watch_mirror` (JSON `android.watchMirror`, false when absent) mirrors every snapshot of the
activity to a paired watch, the projected ones and an Android content, as liveupdate offers since 0.11.0: the
activity's own notification stays on the phone, and a second one, which is not ongoing and so passes a watch's
bridge, carries the same content to the watch. An Android content's `watchMirror` mirrors its own snapshot. Nothing
turns the start's word off. `capabilities().android_presentation.watch_mirror` says whether the device can; where it
cannot, a phone with an earlier AAR or a watch, such a start or update is `UNSUPPORTED_FEATURE` and posts nothing.
A start with both `localOnly` and `watchMirror` true is `INVALID_INPUT` on every platform, and so is a snapshot that
asks for one where its start asks for the other. Anything but a Boolean is `INVALID_INPUT`. iOS ignores it.

Evidence: `api::req_a_040_the_options_of_a_mirrored_start`,
`exchange::req_a_040_a_start_mirrors_every_snapshot_of_its_activity` and
`exchange::req_a_040_a_mirror_needs_the_devices_capability`.

## REQ-A-035 liveupdate's push path is reachable

liveupdate 0.10.0 runs a data message from the application's server through its lifecycle, also in a process that
the message started. This crate's feature `android-push` turns on liveupdate's feature `push`, which exports its
native entry from the host's library; the host names the library in the manifest's meta-data
`io.github.eedaegon.liveupdate.LIBRARY` and hands a data message over with
`LiveUpdatePush.handle(this, message.data)` in its messaging service, which runs in the application's main process.
`liveactivity::liveupdate::push::Payload` is liveupdate's own, for an activity of liveupdate's types.
`capabilities().android_presentation.push` says whether the AAR has the entry. A layout activity of this crate is
not pushed by liveupdate's payload, which neither projects its layout nor keeps its store, but by the layer's member
(REQ-A-037, [docs/design/android-push](design/android-push/PRD.md)).

Evidence: `engine_fixtures::req_a_035_the_setup_names_the_aars_push_entry` and
`exchange::req_a_035_the_capabilities_say_whether_the_aar_takes_a_push`.

## REQ-A-041 A replaced layout on Android

The Android backend's store keeps the layout and the styles that an activity shows beside the start's request, also
across a start of the process. A replace projects the new layout with its values by the device's projection, and
every later update projects that layout; the record names the `degradedFeatures` of the layout it shows, and a
toggle's tap asks for the other state than the layout shown has. The rules of REQ-C-015 hold.

- **Another style.** A replace whose projection takes another notification style than the activity shows needs a
  device that changes styles (`android_presentation.style_change`). Elsewhere it is `UNSUPPORTED_FEATURE`, and
  the activity and the store stay as they were.
- **A tap on what was replaced.** A tap on a button or a toggle of a layout that was replaced still comes as an
  event, as a tap on an Android content that was replaced does: the store keeps the last 32 such action ids. Such
  a toggle asks for no state, since the layout shown has none of it.
- **A store of the version before** has no replace in its entries and reads as it was: its activities show their
  start's layout.

Evidence: `exchange::req_a_041_a_replace_projects_the_new_layout_and_updates_keep_it`,
`exchange::req_a_041_a_replace_keeps_the_rules_of_a_revision`,
`exchange::req_a_041_another_style_needs_a_device_that_changes_styles`,
`exchange::req_a_041_a_tap_on_a_replaced_control_still_comes` and, in the crate,
`android::layouts::tests::req_a_041_a_store_of_the_version_before_reads_as_it_was` and
`android::layouts::tests::req_a_041_the_last_32_action_ids_are_kept`.

## REQ-A-042 A service's post that Android drops, and how a service leaves the foreground

The setup says, for liveupdate 1.1.2, what holds of a service that holds an activity's notification. Android drops
a package's update of a notification after a burst of its posts, a service's `startForeground` too. The AAR looks
1.2 s after each post through a service at what Android shows and posts the same notification through the service
again where it is not the service's or carries older content, up to three times. A service that leaves the
foreground while its activity runs on calls `LiveUpdateForeground.detach(service)` and not its own
`stopForeground`: after that the AAR may put it back in the foreground within 4 s where Android does not say that
it left, before API 29 or for a service without a type. The AAR of the lock has that look and that method.

Evidence: `engine_fixtures::req_a_042_the_setup_says_how_a_service_leaves_the_foreground`.

## REQ-A-043 What the application compiles against

The setup says that the application compiles against API 36 or later (`compileSdk = 36`), for liveupdate 1.1.3:
its AAR's metadata asks that of a host (`minCompileSdk` 36), and its consumer rules let R8 in such a host leave
the API 37 classes that the AAR names behind version checks. The AARs of liveupdate 1.0.1 to 1.1.2 asked for
API 37, with which a host on API 36 did not build; the setup says that too, and what the failed build shows. The
build file and the rules of the locked package have both.

Evidence: `engine_fixtures::req_a_043_the_setup_says_what_the_application_compiles_against`.

## REQ-A-036 A message to an Android target

`Message::request(&Target::Fcm { token }, &application)` is FCM HTTP v1's request: `POST
/v1/projects/<project>/messages:send`, the project named by `Application::fcm_project`, with
`{"message":{"token":…,"android":{"priority":"high"|"normal"},"data":{"liveupdate.layer":"<json>"}}}`. The member is
this crate's own message of the activity's key, version 1: the command, the key, and the start's request, the
snapshot, the alert or the policy. It is checked as the backend checks the call it stands for, and the data, its key
and value together, against FCM's 4096 bytes (`PAYLOAD_TOO_LARGE`). A start that the application schedules, or a
transient one, is the application's own and is refused. A token is 1 to 4096 characters without a space or a
control character.

Evidence: `push::req_a_036_the_fcm_request`.

## REQ-A-037 A layout activity's push on the device

liveupdate 0.12.0 hands the data member `liveupdate.layer` to `LiveUpdatePush.nativeLayer`, which the feature
`android-push` exports from the host's library. In a process that the message started it builds the Android
backend from the process's VM and the context, with the files of the application's last run, and runs the message
as the application would: `start_layout`, or `update_layout` or `end_layout` of the live activity of the key, with
the device's projection; the store holds what it did. A key without a live activity is `NOT_FOUND`, a stale revision
`STALE_REVISION`, a repeat changes nothing, and the same start delivered again after its end answers the ended
activity and begins nothing. The request is checked before its activity is looked for. It answers liveupdate's
outcome, which the AAR stores as a `pushed` event with liveupdate's id; a member that is no message of this version,
or whose key or revision the AAR's event store does not take, answers one without a command, which stores nothing. `LiveUpdateBackend::push_layer(member)` runs a member the same way from Rust. The backend
remembers its files (`liveactivity/push.json` under them) when the feature is on, and its store's lock is the
process's.

Evidence: `exchange::req_a_037_a_layer_member_runs_the_layout_path`,
`exchange::req_a_037_a_layer_member_that_cannot_run_is_refused`,
`exchange::req_a_037_a_start_delivered_again_after_its_end_begins_nothing`,
`exchange::req_a_037_an_outcome_that_the_aar_cannot_store_names_nothing`,
`exchange::req_a_037_a_backend_with_files_remembers_them_for_a_push` and the unit test of the remembered files.

## REQ-A-038 What a push did reaches the sink

An event that liveupdate stored of a push, taken or refused, reaches the sink as
`Event::Pushed(PushedEvent { activity_id, activity_key, command, revision, code })`: the activity's id, none when
the push named no live activity; the key the push named; `start`, `update` or `end`, and `replace` where the
device stores one (liveupdate 1.1.0); the snapshot's revision, none for an end; and the contract's code of a
refusal, none when it did what it asked. In JSON `{ activityId?, activityKey, command, revision?, code? }`. It was
`Event::Unknown` before liveupdate 0.10.0. `PushCommand` may gain a command: match it with a `_` arm.

Evidence: `exchange::req_a_038_what_a_push_did_reaches_the_sink` and
`exchange::req_a_038_a_pushed_replace_reaches_the_sink_as_one`.

## REQ-A-039 A layout activity's push, as on iOS

A push of a layout activity that the backend's store holds reaches the sink beside its `Event::Pushed` as on iOS:
an update, a replace or a start that was taken as `Event::Updated` or `Event::Started`, with the record the store
holds: a replace's `Event::Updated` has the values of the layout it brought. The
contract's feature `push` is `supported` on Android where the backend has the application's files, the AAR hands
the layer's member over (`android_presentation.push_layer`, liveupdate 0.12.0), and the crate is built with
`android-push`. A list of the activities that fails after the drain costs those two events, not the drained ones.

Evidence: `exchange::req_a_039_a_layout_activitys_push_comes_as_on_ios`,
`exchange::req_a_039_a_pushed_replace_comes_with_the_content_as_on_ios` and
`exchange::req_a_039_a_list_that_fails_after_the_drain_costs_no_drained_event`.

## REQ-P-001 An application without the server

The feature `app` is the default and holds the API that the crate had before it: `LiveActivity`, the backends and
the events. `liveactivity::push` is there with any features. The feature `server` adds the sender and its two
dependencies, `reqwest` and `jsonwebtoken`, which a build without it does not resolve. The crate does not depend
on a runtime: the sender runs on the one its HTTP client brings.

Evidence: `push::req_p_001_no_build_without_server_resolves_its_dependencies`, and CI's builds of each feature.

## REQ-P-002 One message for both platforms

`push::Message` is a start, an update or an end built from the contract's types (`LayoutStartInput`,
`LayoutSnapshot`, `EndPolicy`), named by the activity's key, with an alert and a priority. A start takes a new id,
which the activity's handle says on iOS; a scheduled or transient start is the application's own and is refused.
`Message::request(target, application)` checks it as the backend checks the call it stands for, so that what a device would refuse is `INVALID_INPUT` on
the server, and refuses a request of more than 4096 bytes before it is sent.

Evidence: `push::req_p_002_a_message_is_checked_as_its_call`.

## REQ-P-003 The targets of an activity

`push::Target` is the JSON that an application sends to its server, read and written by serde, and
`#[non_exhaustive]`: `{"type":"apnsActivity","token":…}`, `apnsPushToStart`, `apnsChannel` with `channel`, and
`fcm`; another member is refused. A token is hex of 1 to 100 bytes, a channel base64. A
message that a target cannot take, a start to an activity's token or an update to the push-to-start token, is
`INVALID_INPUT`.

Evidence: `push::req_p_003_a_target_is_the_json_an_application_sends`.

## REQ-P-004 The APNs request

A message to an APNs target is `POST /3/device/<token>` with `apns-topic: <bundle>.push-type.liveactivity`, or a
channel's broadcast, `POST /4/broadcasts/apps/<bundle>` with `apns-channel-id` and no topic; each with
`apns-push-type: liveactivity` and `apns-priority` 10 or 5, and the body that activitykit's `Payload` writes for
it. An end leaves the screen at once with the time of sending as its `dismissal-date`, at a time with that time,
and at the system's time without one. The bundle id is `push::Application`'s.

Evidence: `push::req_p_004_the_apns_request`.

## REQ-P-005 The FCM request

A message to an FCM target is the request of REQ-A-036, which the application's backend runs on the device with
liveupdate 0.12.0 or later.

Evidence: `push::req_a_036_the_fcm_request`.

## REQ-P-006 A sender for the platforms it is given

With `server`, `Sender::builder()` takes APNs (a `.p8` key, its id, the team, the bundle; the sandbox on request)
and FCM (a service account) each optionally, and does not build with neither. A target of a platform that it was not
given is `UNSUPPORTED_FEATURE`. It signs in once and again before the sign-in runs out (APNs after 50 minutes, as
APNs takes a token for an hour and refuses a new one more often than every 20), shared by its clones, and once
more when APNs says `ExpiredProviderToken`. It takes the service's own HTTP client, a timeout and hosts for tests.
The provider token is jsonwebtoken's ES256, with aws-lc-rs where the process has no provider.

Evidence: `push_send::req_p_006_a_sender_signs_in_for_what_it_is_given` and
`push_send::req_p_006_an_expired_sign_in_is_made_again_once`, against a test server in APNs's place.

## REQ-P-007 What came back, in one vocabulary

`Sender::send` answers a delivery with the platform's id, or `Unregistered` (APNs 410, FCM `UNREGISTERED`),
`BadTarget`, `TooManyRequests { retry_after }`, `Rejected { status, reason }`, `Unavailable`, or `Invalid` with the
message's own error. A key never appears in `Debug`, `Display` or an error.

Evidence: `push_send::req_p_007_each_answer_of_each_platform`.

## REQ-P-009 A sender for FCM

With `server`, `Sender::builder().fcm(Fcm::new(FcmAccount::from_json(service_account)?))` sends to FCM. The account
is a service account's JSON key (`client_email`, `private_key`, `token_uri`, `project_id`), signed with once to know
that it signs; `Debug` names the email and the project alone. The sender exchanges an RS256 JWT at the account's
`token_uri` for an access token, keeps it until five minutes before it runs out, and makes a new one once when FCM
answers `UNAUTHENTICATED`. FCM's answers come in `SendError`: `UNREGISTERED` as `Unregistered`, `SENDER_ID_MISMATCH`
as `BadTarget`, `QUOTA_EXCEEDED` as `TooManyRequests`, `UNAVAILABLE` and `INTERNAL` as `Unavailable`, the rest as
`Rejected` with FCM's code; a delivery's id is the message's name. A target of FCM to a sender without it is
`UNSUPPORTED_FEATURE`.

Evidence: `push_send::req_p_009_a_sender_for_fcm` and `push_send::req_p_009_each_answer_of_fcm`.

## REQ-P-010 A replace by push, to an Android target

`Message::replace(key, layout, snapshot)`, with `.styles(..)` and what an update's message takes, replaces the
layout of the activity of a key. It is checked as `replace_layout` is; styles on another message are
`INVALID_INPUT`. Its request to an FCM target carries the layer's member with the layout, within FCM's 4096 bytes.
On the device the layer runs `replace_layout` on the live activity of the key. It answers the outcome of a
`replace` where the AAR's event store takes one (`androidPresentation.pushReplace`, liveupdate 1.1.0), and the
outcome of an update elsewhere, which is what an AAR before it stores: that one drops any other answer. A member
whose layout or styles do not belong to its command is `INVALID_INPUT`. The application learns of a replace as a
pushed `replace` or a pushed `update` accordingly, and either way with the content it brought
(REQ-A-038, REQ-A-039). An application built before the command reads no message of its version in the member and
does nothing.

The last content of an end may come with its layout, `Message::end(key).snapshot(last).layout(layout)`, with
`.styles(..)`: one push in place of a replace and an end. It is checked as a replace with that content. A layout
on a message that is no end with a last content is `INVALID_INPUT`, and so are styles without a layout to belong
to. The layer's member of the end carries the layout, and the device takes the last content as a replace and then
ends the activity; where it cannot take the replace, it answers the replace's refusal and the activity runs on.
That is Android's alone: the one refusal a valid replace meets there, another notification style on a device that
keeps its style, has no like on iOS.

Evidence: `push::req_p_010_a_replace_to_an_fcm_target`,
`push::req_p_010_an_end_carries_the_layout_of_its_last_content`,
`exchange::req_p_010_a_replace_by_push_runs_on_the_device`,
`exchange::req_p_010_a_device_that_stores_a_replace_is_answered_one` and
`exchange::req_p_010_an_end_by_push_with_the_layout_of_its_last_content`.

## REQ-P-011 A replace by push, to an iOS target

A replace's request to an activity's APNs token, or to a channel, is an `update` whose `content-state` carries the
layout and the styles beside the values (`Payload::layout`, activitykit 1.1.0), within APNs's 4096 bytes for the
whole payload; to the push-to-start token it is `INVALID_INPUT`, as an update is. An end whose last content comes
with its layout carries it the same way. On iOS a pushed content is whole: after a replace, an update's push
without the layout draws the start's layout, so every later push that brings content brings the layout, a
`Message::replace` or an end with `.layout(..)`.

Evidence: `push::req_p_011_a_replace_to_an_apns_target` and
`push::req_p_011_an_end_carries_its_layout_to_apns`. activitykit saw each of these pushes drawn on an iPhone XS
with iOS 18.7, and the start's layout come back after an update's push without the layout.

## REQ-P-008 No web handler, no environment

The crate has no web handler and reads no environment variable: keys come in as text or bytes, and the
registration of targets, authentication and storage are the service's. The example `push_server` registers targets
and sends with axum, its keys from the environment.

Evidence: `push::req_p_008_the_crate_reads_no_environment`, and the example's build in CI.

## REQ-N-001 No framework in the crate

The crate depends on its two engines, serialization and errors only. The feature `server` adds the two of its
sender, `reqwest` and `jsonwebtoken`, both optional.

Evidence: `contract::req_n_001_the_crate_declares_only_its_engines_and_serde`.

## REQ-N-002 No unwrap outside tests

The crate's own code and its examples never call `unwrap` or `expect`: a value that is not there is an error to
answer, and no reason to end the host's process. Clippy denies both at the root of the library, everywhere but in
its tests, and in each example, which is an application's code. A test may use them: a test that panics has failed.

Evidence: `contract::req_n_002_clippy_denies_unwrap_and_expect_outside_tests`, and the clippy step of CI, which
takes a warning for an error and runs over every target.

## REQ-N-003 A layout activity on a small stack

The calls of a layout activity leave the stack of their thread to the application. A start, an update, a replace,
an end and the list of an activity with the deepest layout the contract takes run on a thread with 320 KB of stack
in an unoptimized build: through the Android default backend, where a layer that a push hands the device does so
as well, and through the iOS backend as far as the engine's kit, in whose place the test has a fake. A secondary
thread has 512 KB on Apple's platforms and about 1 MB on Android, and the application's own frames lie under the
call; the thread of a web view that hands an event to the application is one such thread.

What takes stack in an unoptimized build is a large value in a frame, which the compiler then keeps there many
times over. So:

- The Android backend reads its store, and a pushed layer, from JSON on a thread of the reader's own with a stack
  of 2 MB, and on the caller's thread where no thread is to be had.
- What the Android backend keeps of an activity has the start's request and the layout of a replace on the heap,
  and so has the replace that an activity by its key builds, whose call is on the heap as well.

The requests are the application's: made from JSON with `parse_request`, the request of a start with such a layout
takes a stack of its own to read, about 250 KB in an unoptimized build, on the thread that reads it.

Evidence: `stack::req_n_003_a_layout_activity_runs_on_a_small_stack`,
`stack::req_n_003_a_pushed_layer_runs_on_a_small_stack`,
`ios::tests::req_n_003_a_layout_activity_runs_on_a_small_stack`, and for the reader
`reader::tests::req_n_003_the_reading_takes_none_of_the_callers_stack` and
`reader::tests::req_n_003_a_readers_panic_is_the_callers`. No test makes a thread fail to start: that the reading
then runs on the caller's is read in the code.

## REQ-N-004 A JSON reader past its advisories

The crate asks for serde_json 1.0.157 or later, so that no application resolves it to an earlier one. Up to
1.0.156 a `Value` read from JSON that an application does not trust could overflow the stack (RUSTSEC-2026-0650)
and a `RawValue` read from a map was not validated (RUSTSEC-2026-0649), and up to 1.0.155 the message of an error
could hold bytes that are no UTF-8 (RUSTSEC-2026-0659). This crate reads requests, and the member of a pushed
layer, as JSON.

Evidence: `contract::req_n_004_serde_json_is_past_its_advisories`.
