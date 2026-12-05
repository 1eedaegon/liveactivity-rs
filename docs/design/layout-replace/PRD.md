# The layout of a running activity: product requirements

## Problem

The layout and the styles of a layout activity are fixed at start, and an update sends values only
([docs/contract.md](../../contract.md)). An activity whose shape changes has three ways today, and each stops
somewhere:

| Way | Where it stops |
| --- | --- |
| Every shape in the one tree, shown and hidden with `if` and `unless` | All shapes share the start's weight of 3584 and its 4096 bytes, each needs a value that says whether it shows, and a shape that was not known at the start cannot come |
| End the activity and start it again | The activity leaves the screen and comes back with a new id and a new push token, and iOS starts none while the application is in the background |
| A server's push | A push-to-start brings a layout once. An update brings values, so a server cannot change what a running activity looks like |

## How a layout is drawn today

- **iOS.** The start gives ActivityKit the layout and the styles as the activity's attributes and the values as its
  content state. ActivityKit keeps the attributes for the activity's life and has no call that changes them. Every
  update replaces the content state whole, and the widget extension draws the attributes' layout with the content's
  values. A push's `content-state` is that content state: iOS takes it and draws, and no code of the application
  runs.
- **Android.** This crate's backend keeps the start's request and the latest snapshot in its store and projects the
  layout with the values onto a notification, which liveupdate posts. An update projects the kept layout again with
  the new values. The notification's style (progress, timer, big text or standard) follows from the layout and
  stays; another style in an update needs a device that changes styles (`android_presentation.style_change`). A
  push runs the same path on the device, also in a process that the message started.
- **Every backend** checks an update against the start: the same keys with the same types of value, the layout's
  references, and the weight of the layout, the styles and the new values together.

## Goal

A caller replaces the layout of a running activity, with the values that go with it, in one command, on iOS and on
Android, from the application and from a server, and goes on updating values alone.

## Proposal

1. **A command, `replace_layout`.** `live.replace_layout(LayoutReplaceInput)` answers a `LayoutActivityRecord`. Its
   input is an update's (`id`, `snapshot`, optionally `alert`) with a `layout` and, optionally, `styles`, as a start
   has them:

   ```json
   { "id": "9B1D4C70-2E5A-4F0B-8C3D-7A6E5F4D3C2B",
     "layout": { "lockScreen": { "type": "vstack", "children": [
       { "type": "text", "value": "At the door" },
       { "type": "button", "actionId": "rate", "child": { "type": "text", "bind": "ask" } } ] } },
     "snapshot": { "revision": 4, "values": { "ask": "Rate the delivery" } } }
   ```

   It is checked as the content of a start: the rules of the layout and of the styles, every reference to a value,
   and the weight of the three together. The values need not keep the keys or the types of the content before. The
   revision follows the rules of an update. `update_layout` stays as it is and refuses a `layout`.
2. **What the activity shows.** After a replace, an update and the last content of an end are checked against the
   layout and the values of that replace, and drawn with its layout. The start's request stays the activity's own:
   its key, its fallback, its options and what it asked of pushes do not change, and the same start again answers
   the running activity whatever it shows.
3. **iOS**, in activitykit. The content state carries the layout and the styles of a replace, and the widget draws
   the content's layout where it has one and the attributes' where it has none. Every update replaces the content
   whole, so the engine sends the layout that the activity shows again with the values of each later update: a
   caller sends values.
4. **Android**, in this crate. The store keeps the layout that an activity shows beside the start's request, and
   the projection, a toggle's asked state and the declared actions read it. liveupdate is not changed.
5. **The value of a key.** `LayoutActivity::replace` beside `update`: a function from the id and the next revision
   to the command's input, under the rules that `update` has (REQ-C-013, REQ-C-014). An application calls `update`
   with values and `replace` with a layout and its values, and nothing below the value asks which it meant.
6. **A server.** `push::Message::replace(key, layout, snapshot)`, with `.styles(..)` and what an update's message
   takes. To an FCM target the device runs `replace_layout` by the key. To an APNs target the `content-state`
   carries the layout. The last content of an end comes with its layout the same way, by `.layout(..)` on the
   end's message.

## Requirements

The two tables come in one release (see the decision on the capabilities). In this crate, with nothing of an
engine's:

| Id | Requirement |
| --- | --- |
| REQ-C-015 | `replace_layout` is a command of the contract: `LiveActivity::replace_layout`, `LayoutReplaceInput::new(id, layout, snapshot)` with `styles` and `alert`, and `parse_request("replace_layout", json)`, which refuses a member it does not know. It is checked before the backend as the content of a start; `PAYLOAD_TOO_LARGE` over the weight. A backend without the command answers `UNSUPPORTED_FEATURE`, which is the interface's default. `update_layout` with a `layout` stays `INVALID_INPUT`. The lifecycle is an update's: a higher revision replaces the layout and the values; a lower one is `STALE_REVISION`; the same revision answers the record where the activity has that content already (a replace again, after the replace it took) and is `CONFLICT` with other content, a replace to an activity that never took one included; an unknown or ended id is `NOT_FOUND`, a template's too. After it an update and the last content of an end keep the keys and types of the replace's values. The start's request again still answers the running activity. |
| REQ-C-016 | `LayoutActivity::replace` takes a function from the id and the next revision to a `LayoutReplaceInput`, keeps the revision of the record, runs in the value's turn, and reads the list again when the backend answers `NOT_FOUND`, `STALE_REVISION` or `CONFLICT`, as `update` does. An input that names another id or revision is `INVALID_INPUT`. |
| REQ-A-041 | On Android the store keeps the layout an activity shows, also across a start of the process, and a replace and every later update project it with the device's projection. A replace whose projection takes another notification style than the activity shows is `UNSUPPORTED_FEATURE` on a device without `style_change`, and changes nothing. A tap on a control of a layout that was replaced still comes as an event, for the last 32 action ids, as a tap on an Android content that was replaced does. |
| REQ-P-010 | `Message::replace(key, layout, snapshot)` is checked as the device checks the command. Its request to an FCM target is the layer's member within 4096 bytes, and the device runs `replace_layout` by the key and reports it as a push of an update is reported (`Event::Pushed`, `Event::Updated`). An application built before the command passes over the message, as over any member it does not know. The last content of an end may come with its layout, `Message::end(key).snapshot(last).layout(layout)`: the device takes it as a replace and then ends, and where it cannot take the replace the activity runs on. |

With activitykit 1.1.0:

| Id | Requirement |
| --- | --- |
| REQ-I-020 | On iOS a replace draws the new layout on the Lock Screen, in the Dynamic Island and in the small family, with its url, keyline and background, and an update after it draws that layout with the new values, also after the application started again. The content state of a replace, of each update after it and of an end with content is checked with its layout against 3900 bytes (`PAYLOAD_TOO_LARGE`). |
| REQ-P-011 | A replace's request to an APNs target is an `update` whose `content-state` carries the layout and the styles, within 4096 bytes, and so does the `content-state` of an end whose last content comes with its layout. |

## Decisions

- **A command of its own, not a member of the update.** The interface has one method for each command. The check of
  a replace is a start's, where an update's is "the same keys and types". A backend that predates the command
  answers `UNSUPPORTED_FEATURE`, and the JSON of `update_layout` does not move. (A member would have been allowed
  in a minor version: REQ-C-012 has callers build on the constructor.)
- **The whole layout with its values, not a patch.** "An update is the whole content again" holds for a layout
  too: every region and the styles again, with a snapshot at a new revision, since the layout's references name
  values.
- **The caller says which.** No layer compares layouts to choose a command. The value of a key has `update` and
  `replace`; an adapter for a user interface that takes one call with an optional layout decides there, where the
  call is made.
- **No member of the capabilities.** This crate's backends replace wherever they draw layouts
  (`capabilities().layout`), so the command comes to both platforms in one release. A new public member of
  `Capabilities` would stop a backend's literal of it compiling.
- **Android refuses a style it cannot change to.** As for an Android content of another style today. The
  notification is not drawn in the old style with less.
- **On iOS a pushed content is whole.** iOS replaces the content state with a push's and runs no code of the
  application, so nothing on the device can add the layout back. After a replace, whoever made it, every push to
  that activity that brings content brings the layout it shows: a `Message::update` would draw the start's layout
  with the new values, so it is a `Message::replace`, and the last content of an end comes with its layout,
  `Message::end(key).snapshot(last).layout(layout)`, in one push. A server keeps the layout beside the
  revision, and an application that replaces a layout its server pushes to tells its server.
  On Android a `Message::update` keeps the layout: the device has it.
- **Every content after a replace weighs the layout, and the start's layout weighs nothing then.** On iOS the
  layout is in each later content state, the application's own updates included, where the engine adds it: the
  room that a replace has is the room of every update after it. ActivityKit counts the content state of an update
  alone, whatever the attributes hold, and drops one that is too large without a word (measured: from about 4000
  bytes). So the engine checks the content state of an update and of an end with content, the layout included,
  against 3900 bytes and answers `PAYLOAD_TOO_LARGE`, and a start as before, its attributes and content within
  4096 together. A push is held by APNs's 4096 bytes for its whole payload, which the request's builder checks.
- **The store follows liveupdate.** On Android the store is written after liveupdate took the content, as after
  any update. A store that cannot be written then leaves the notification ahead of it: the next content is
  checked against the layout before. A disk that fails is not made whole by an order of two writes.
- **A toggle that was replaced asks for no state.** Its tap comes, as a button's does; the state it would ask for
  was in a layout the activity no longer shows.
- **An application built before the command.** On iOS its widget passes over the content's layout and draws the
  start's with the replace's values: what only the new layout binds is not shown, and what the start's layout
  binds and the replace no longer sets shows nothing. On Android the message does nothing. A server sends a
  replace only to an application built with it.

## Agreed with activitykit's session

- The content state carries `layout` and `styles` as members of its own, beside `revision`, `values`, `staleAt`
  and `timestamp`, in the shapes a start has. A widget passes over a member it does not know.
- This crate's command is `replace_layout { id, layout, styles?, snapshot, alert? }`. The engine's own contract
  has no second command: there a replace is `update_layout` with a `layout` and `styles`, and this crate hands it
  such an update (`Update::layout`). `update_layout` of this crate goes on refusing a layout.
- The engine adds the layout that an activity shows to each of the application's own later updates and to an end
  with content. The equality of two contents includes the layout, or a replace would be dropped as a repeat.
- It comes as activitykit 1.1.0, measured first.

## Measured by activitykit's session

On 2026-12-05, with a content state that carries a layout. On simulators:

- **Drawing.** The Lock Screen card and the expanded island draw the replaced layout on iOS 16.1, 16.2, 18.0 and
  26.3. The card takes the new layout's height. An update with the layout keeps it, and one without brings the
  start's back. The change is animated as any update is: the card resizes over about half a second while the old
  content fades out and the new fades in. The small family was not seen.
- **Size.** In an update ActivityKit counts the content state alone: attributes of 287, 2187 and 3687 bytes gave
  the same result. It drops a larger state without an error, from 4007 bytes on iOS 18.0 and from about 4100 on
  iOS 16.2 and 26.3. A start takes about 4096 bytes each of attributes and of content.

By pushes through APNs's sandbox to an iPhone XS with iOS 18.7:

- **Drawing.** A replace's push drew the replaced layout and the card resized to it. An update's push without the
  layout brought the start's layout back with the pushed values. An end with its last content and a layout ended
  the activity showing that layout. The application got each as `Event::Updated` or `Event::State`.
- **Size.** With attributes of about 3000 bytes, replaces whose whole APNs payload was 3310, 3903, 4023 and 4063
  bytes all arrived, and those of 3310, 3903 and 4063 were seen on the Lock Screen: a pushed content state is not
  counted with the attributes either. What limits a push is APNs's 4096 bytes for the whole payload.
- **Not seen:** the small family, on a watch.

## Built by activitykit, as 1.1.0

- `Update::layout(layout)`: an application's replace. A `Layout` of the engine holds its styles.
- `Payload::update(values).layout(layout)` and `Payload::end_with(values).layout(layout)`: a server's pushes, the
  layout and its styles in the `content-state`. A start, and an end without values, refuse a layout.
- The content state carries `layout` and `styles` beside `revision`, `values`, `staleAt` and `timestamp`. The widget
  draws them before the attributes', and the engine carries the layout shown into each later update and into an
  end with content. Equality of two contents includes the layout.
- A replace is checked as a start, with the weight of its layout, styles and values. The Swift layer checks an
  update's or an end's encoded content alone against 3900 bytes, and a start's attributes and content together
  against 4096 as before.

## Not in this change

- **Layouts kept on the device under names** and chosen by a value, as images are: more shapes than 4096 bytes
  hold, at the price of a new command and files to look after. For when the limit is met in practice.
- **A node that draws one of several subtrees by a value.** `if` and `unless` do it with a value for each.
- **A server's value that remembers what an activity shows.** The module has no state and no storage; the layout
  is kept where the server keeps the revision.
- **An end with a layout in the application's own command.** `end_layout` takes none: its last content is
  checked against the layout the activity shows, which both platforms have. An application that ends with
  another layout replaces and then ends. A server's end is one push, since on iOS a second push may come late or
  not at all.
- **Template activities.** A template has no layout to replace.
