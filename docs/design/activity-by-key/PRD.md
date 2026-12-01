# An activity by its key: product requirements

## Problem

An update and an end take the `id` of a record, and an update names a revision above the last. So a caller keeps
both beside its own state and writes the same rules around every call: remember the id of the start, count the
revision, forget both at the end. An adapter for a user interface writes them once more in each language it
speaks. Such a copy belongs to its process and to its place in the code:

| A caller's own copy | What goes wrong |
| --- | --- |
| The id and the revision, in memory | After the application started again the activity still runs and the copy is empty: an update has no id to name |
| Two copies of one key | Each counts for itself: the second sends a revision that is taken, `STALE_REVISION` or `CONFLICT` |
| A push, or another request with the id | The revision moves without the copy, and every later update is `STALE_REVISION` |
| An activity that the person removed or that ended elsewhere | The copy still holds its id: an update is `NOT_FOUND` until the caller notices |

## Goal

`LiveActivity` gives a value for one key that keeps the id and counts the revisions, for the templates and for
layouts, and reads the backend's list where what it keeps is not enough.

## Requirements of this change

| Id | Requirement |
| --- | --- |
| REQ-C-013 | `LiveActivity::activity(key)` gives an `Activity` and `LiveActivity::layout_activity(key)` a `LayoutActivity`: a value of one `activityKey`, `Clone`, `Send` and `Sync`, whose clones share what it keeps. `start` takes a function from the key to the start's input and keeps the id and the revision of the record; an input of another key is `INVALID_INPUT` and reaches no backend. `update` takes a function from the id and the next revision to the update's input. `end` ends at once, and `end_with` takes a function from the id and the next revision to the end's input. An update or an end whose input names another id or revision than the function was given is `INVALID_INPUT`. After an end the value keeps nothing. `current` answers the record of the activity that runs under the key. The calls of a value and its clones run one at a time. |
| REQ-C-014 | The backend's list says which activity runs under a key: one that is neither ended nor dismissed. A value that keeps nothing reads it, so a new value goes on with the running activity at its revision, and an update or an end where none runs is `NOT_FOUND` and sends nothing. Every end reads it, and ends the activity that runs under the key now. A value whose request the backend answers `NOT_FOUND`, `STALE_REVISION` or `CONFLICT` reads it too: where the list has another id or revision than was kept, the same input goes once more with them; where it has none, the value keeps nothing. |

## Decisions

- **Functions build the inputs.** `update(|id, revision| ...)` answers the whole input of the command. Every
  member that an update or an end has, and each that a later version adds, is there without a second vocabulary
  beside the contract's.
- **The start is the contract's.** The value has no rule of its own for a second start. While an activity of the
  key runs, the same request answers it and another is `CONFLICT`, as `start` itself answers; once it ended or
  the person removed it, the key starts a new activity. So a value never waits for word of a dismissal.
- **The list is the truth, and what the value keeps is a copy.** It is read when nothing is kept, before an end,
  and when the backend refuses what was built from the copy. No event is needed for it: a host without a sink
  gets the same. An update does not read it first: that would be a second command for every update, and the
  backend's refusal says when the copy is behind. An end has no such refusal, since ending an ended activity
  again answers its record.
- **An input is built once.** For the second send the value sets the id and the revision of the input again and
  does not call the function twice: the content is what the caller made.
- **One at a time, with no dependency.** A value's calls wait for each other in a gate of the crate's own: a
  flag and the wakers of the calls that wait, all of them woken when a turn ends. The crate depends on its
  engines, serialization and errors only (REQ-N-001), and names no executor.
- **The same two arguments for every function.** A template's end has no content to give the revision to. Its
  `end_with` gets the revision all the same, as a layout's: an end that gains a content later then needs no new
  signature.
- **`Activity` and `LayoutActivity`.** The names of the records without "Record": the record is what the backend
  reports, and the value is the activity that the application holds. `layout_activity` reads as the type does.
- **No user interface's types.** The value is plain Rust. A hook or a context of a user interface holds it.

## Not in this change

- **The last content of an end that stays** (`EndPolicy::After`). The value has let go of the activity: taking
  the last content away early is `end` or `end_layout` with the record's id.
- **Commands of the JSON contract.** A host that carries the contract to another language as strings names ids
  and revisions there as before.
