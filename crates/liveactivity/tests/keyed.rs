//! An activity by its key: a value that keeps the id and counts the revisions, and reads the backend's list where
//! what it keeps is not enough.
#![cfg(feature = "testkit")]

mod common;

use common::MemoryDriver;
use liveactivity::{
    Activity, ActivityRecord, ActivityState, BackendFuture, Capabilities, EndInput, Error,
    LayoutActivity, LayoutEndInput, LayoutReplaceInput, LayoutSnapshot, LayoutStartInput,
    LayoutUpdateInput, LiveActivity, LiveActivityBackend, Permissions, StartInput, UpdateInput,
    android::{AndroidFiles, LiveUpdateBackend},
    block_on,
    testkit::MemoryBackend,
};
use serde_json::json;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

/// A backend that keeps the templates in memory.
fn memory() -> LiveActivity {
    LiveActivity::builder()
        .backend(MemoryBackend::new())
        .build()
        .unwrap()
}

/// The Android default backend with the app's files, which runs layouts, on a device of the test's own.
fn android_on(driver: MemoryDriver, test: &str) -> (LiveActivity, MemoryDriver) {
    let folder = std::env::temp_dir().join(format!("liveactivity-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let backend =
        LiveUpdateBackend::new(driver.clone()).with_files(AndroidFiles::new("Mochi", folder));
    let live = LiveActivity::builder().backend(backend).build().unwrap();
    (live, driver)
}

fn android(test: &str) -> (LiveActivity, MemoryDriver) {
    android_on(MemoryDriver::default(), test)
}

fn order(key: &str) -> StartInput {
    StartInput::progress(key, "Order 42", "Preparing", 0.1)
}

fn step(id: &str, revision: u64, status: &str) -> UpdateInput {
    UpdateInput::progress(id, revision, "Order 42", status, 0.6)
}

/// A ride with a text and a progress, as a layout, and what else its start says.
fn ride(key: &str, more: serde_json::Value) -> LayoutStartInput {
    let mut request = json!({
        "activityKey": key,
        "schemaVersion": 2,
        "fallback": "notification",
        "layout": { "lockScreen": { "type": "vstack", "children": [
            { "type": "text", "bind": "eta" },
            { "type": "progress", "bind": "done" },
        ] } },
        "snapshot": { "revision": 0, "values": { "eta": "6 min", "done": 0.2 } },
    });
    let more = more.as_object().unwrap().clone();
    request.as_object_mut().unwrap().extend(more);
    liveactivity::parse_request("start_layout", request).unwrap()
}

fn riding(revision: u64, eta: &str, done: f64) -> LayoutSnapshot {
    serde_json::from_value(json!({ "revision": revision, "values": { "eta": eta, "done": done } }))
        .unwrap()
}

/// What the ride shows once it arrived: a text and a button of its own, bound to a value the ride never had.
fn arrived(id: &str, revision: u64, ask: &str) -> LayoutReplaceInput {
    liveactivity::parse_request(
        "replace_layout",
        json!({
            "id": id,
            "layout": { "lockScreen": { "type": "vstack", "children": [
                { "type": "text", "value": "At the door" },
                { "type": "text", "bind": "ask" },
            ] } },
            "snapshot": { "revision": revision, "values": { "ask": ask } },
        }),
    )
    .unwrap()
}

fn asking(revision: u64, ask: &str) -> LayoutSnapshot {
    serde_json::from_value(json!({ "revision": revision, "values": { "ask": ask } })).unwrap()
}

fn place(record: &ActivityRecord) -> (&str, u64) {
    (&record.id, record.snapshot.revision)
}

#[test]
fn req_c_013_a_value_keeps_the_id_and_counts_the_revisions() {
    // REQ-C-013
    let live = memory();
    let parcel = live.activity("order:42");
    assert_eq!(parcel.key(), "order:42");
    block_on(async {
        // The function gets the key, and the value keeps the record's id and revision.
        let started = parcel.start(order).await.unwrap();
        assert_eq!(started.activity_key, "order:42");
        assert_eq!(started.snapshot.revision, 0);

        // An update is built from the kept id and the next revision.
        let updated = parcel
            .update(|id, revision| {
                assert_eq!((id, revision), (started.id.as_str(), 1));
                step(id, revision, "On the way")
            })
            .await
            .unwrap();
        assert_eq!(place(&updated), (started.id.as_str(), 1));
        assert_eq!(updated.snapshot.status, "On the way");
        let again = parcel
            .update(|id, revision| step(id, revision, "At the door"))
            .await
            .unwrap();
        assert_eq!(place(&again), (started.id.as_str(), 2));
        assert_eq!(parcel.current().await.unwrap(), Some(again));

        // An end at once, after which the value keeps nothing and the key begins a new activity.
        let ended = parcel.end().await.unwrap();
        assert_eq!(
            (ended.id.as_str(), ended.state),
            (started.id.as_str(), ActivityState::Ended)
        );
        assert_eq!(parcel.current().await.unwrap(), None);
        let next = parcel.start(order).await.unwrap();
        assert_ne!(next.id, started.id);
        assert_eq!(next.snapshot.revision, 0);

        // An end whose input the caller builds, from the id.
        let ended = parcel
            .end_with(|id, revision| {
                assert_eq!((id, revision), (next.id.as_str(), 1));
                EndInput::new(id)
            })
            .await
            .unwrap();
        assert_eq!(
            (ended.id.as_str(), ended.state),
            (next.id.as_str(), ActivityState::Ended)
        );
        assert_eq!(parcel.current().await.unwrap(), None);
    });
}

#[test]
fn req_c_013_the_start_is_the_contracts() {
    // REQ-C-013
    let live = memory();
    let parcel = live.activity("order:42");
    block_on(async {
        let first = parcel.start(order).await.unwrap();
        // While the activity runs, the same request answers it.
        let same = parcel.start(order).await.unwrap();
        assert_eq!(same.id, first.id);
        // Another request under the key is the contract's CONFLICT, and the value goes on with what runs.
        let error = parcel
            .start(|key| StartInput::progress(key, "Order 42", "Lost", 0.9))
            .await
            .unwrap_err();
        assert_eq!(error.code, "CONFLICT");
        let updated = parcel
            .update(|id, revision| step(id, revision, "On the way"))
            .await
            .unwrap();
        assert_eq!(place(&updated), (first.id.as_str(), 1));

        // An input of another key than the value's reaches no backend.
        let other = live.activity("order:7");
        let error = other.start(|_| order("order:8")).await.unwrap_err();
        assert_eq!(error.code, "INVALID_INPUT");
        let keys: Vec<String> = live
            .list()
            .await
            .unwrap()
            .into_iter()
            .map(|record| record.activity_key)
            .collect();
        assert_eq!(keys, ["order:42"]);
        assert_eq!(other.current().await.unwrap(), None);

        // Nor does an update or an end that names another id or revision than the function was given.
        for wrong in [
            parcel
                .update(|_, revision| step("memory-9", revision, "Lost"))
                .await,
            parcel.update(|id, _| step(id, 7, "Lost")).await,
            parcel
                .end_with(|_, _| EndInput::immediate("memory-9"))
                .await,
        ] {
            assert_eq!(wrong.unwrap_err().code, "INVALID_INPUT");
        }
        let current = parcel.current().await.unwrap().unwrap();
        assert_eq!(place(&current), (first.id.as_str(), 1));
        assert_eq!(current.snapshot.status, "On the way");
    });

    let (live, _driver) = android("keyed-other-key");
    let card = live.layout_activity("ride:7");
    block_on(async {
        let error = card.start(|_| ride("ride:8", json!({}))).await.unwrap_err();
        assert_eq!(error.code, "INVALID_INPUT");
        assert_eq!(live.list_layout().await.unwrap(), []);
        let started = card.start(|key| ride(key, json!({}))).await.unwrap();
        let error = card
            .end_with(|id, revision| {
                let mut end = LayoutEndInput::immediate(id);
                end.snapshot = Some(riding(revision + 1, "Arrived", 1.0));
                end
            })
            .await
            .unwrap_err();
        assert_eq!(error.code, "INVALID_INPUT");
        let current = card.current().await.unwrap().unwrap();
        assert_eq!(
            (current.id, current.state),
            (started.id, ActivityState::Active)
        );
    });
}

#[test]
fn req_c_013_a_layout_by_its_key() {
    // REQ-C-013
    let (live, _driver) = android("keyed-layout");
    let card = live.layout_activity("ride:7");
    assert_eq!(card.key(), "ride:7");
    block_on(async {
        let started = card.start(|key| ride(key, json!({}))).await.unwrap();
        assert_eq!(
            (started.activity_key.as_str(), started.snapshot.revision),
            ("ride:7", 0)
        );
        let updated = card
            .update(|id, revision| {
                assert_eq!((id, revision), (started.id.as_str(), 1));
                LayoutUpdateInput::new(id, riding(revision, "2 min", 0.7))
            })
            .await
            .unwrap();
        assert_eq!(
            (updated.id.as_str(), updated.snapshot.revision),
            (started.id.as_str(), 1)
        );
        let current = card.current().await.unwrap().unwrap();
        assert_eq!(
            (current.id.as_str(), current.snapshot.revision),
            (started.id.as_str(), 1)
        );

        // A layout's end may carry a final content, under the next revision.
        let ended = card
            .end_with(|id, revision| {
                assert_eq!((id, revision), (started.id.as_str(), 2));
                let mut end = LayoutEndInput::immediate(id);
                end.snapshot = Some(riding(revision, "Arrived", 1.0));
                end
            })
            .await
            .unwrap();
        assert_eq!(
            (ended.state, ended.snapshot.revision),
            (ActivityState::Ended, 2)
        );
        assert_eq!(card.current().await.unwrap(), None);

        // The key begins a new activity, which `end` ends at once.
        let next = card.start(|key| ride(key, json!({}))).await.unwrap();
        assert_ne!(next.id, started.id);
        let ended = card.end().await.unwrap();
        assert_eq!(
            (ended.id.as_str(), ended.state),
            (next.id.as_str(), ActivityState::Ended)
        );
    });
}

#[test]
fn req_c_013_clones_share_and_calls_run_one_at_a_time() {
    // REQ-C-013
    fn shared<T: Clone + Send + Sync + 'static>() {}
    shared::<Activity>();
    shared::<LayoutActivity>();
    fn sent<T: Send>(value: T) -> T {
        value
    }

    let live = memory();
    let parcel = live.activity("order:42");
    let started = block_on(parcel.start(order)).unwrap();
    // A clone goes on where the value is, and a call's future may move to another thread.
    let clone = parcel.clone();
    let updated = block_on(sent(
        clone.update(|id, revision| step(id, revision, "Sorted")),
    ))
    .unwrap();
    assert_eq!(place(&updated), (started.id.as_str(), 1));

    // Eight threads with a clone each: every update takes a revision of its own, so none is refused.
    let workers: Vec<_> = (0..8)
        .map(|worker| {
            let parcel = parcel.clone();
            thread::spawn(move || {
                for turn in 0..25 {
                    let status = format!("{worker}:{turn}");
                    block_on(parcel.update(|id, revision| step(id, revision, &status))).unwrap();
                }
            })
        })
        .collect();
    for worker in workers {
        worker.join().unwrap();
    }
    let current = block_on(parcel.current()).unwrap().unwrap();
    assert_eq!(place(&current), (started.id.as_str(), 201));
}

#[test]
fn req_c_014_a_new_value_goes_on_with_the_running_activity() {
    // REQ-C-014
    let live = memory();
    block_on(async {
        let first = live.activity("order:42");
        let started = first.start(order).await.unwrap();
        first
            .update(|id, revision| step(id, revision, "Sorted"))
            .await
            .unwrap();
        drop(first);

        // A new value, as after the application started again: the list says what runs under the key.
        let parcel = live.activity("order:42");
        let current = parcel.current().await.unwrap().unwrap();
        assert_eq!(place(&current), (started.id.as_str(), 1));
        // Another one updates without asking first.
        let updated = live
            .activity("order:42")
            .update(|id, revision| {
                assert_eq!((id, revision), (started.id.as_str(), 2));
                step(id, revision, "On the way")
            })
            .await
            .unwrap();
        assert_eq!(place(&updated), (started.id.as_str(), 2));
        // And a third ends it.
        let ended = live.activity("order:42").end().await.unwrap();
        assert_eq!(
            (ended.id.as_str(), ended.state),
            (started.id.as_str(), ActivityState::Ended)
        );

        // Where none runs, an update and an end are NOT_FOUND, and no input is built.
        for key in ["order:42", "order:9"] {
            let nothing = live.activity(key);
            let error = nothing
                .update(|_, _| unreachable!("no activity runs under the key"))
                .await
                .unwrap_err();
            assert_eq!(error.code, "NOT_FOUND");
            let error = nothing
                .end_with(|_, _| unreachable!("no activity runs under the key"))
                .await
                .unwrap_err();
            assert_eq!(error.code, "NOT_FOUND");
            assert_eq!(nothing.end().await.unwrap_err().code, "NOT_FOUND");
            assert_eq!(nothing.current().await.unwrap(), None);
        }
    });
}

#[test]
fn req_c_014_a_revision_that_moved_is_read_again() {
    // REQ-C-014
    let live = memory();
    let parcel = live.activity("order:42");
    block_on(async {
        let started = parcel.start(order).await.unwrap();
        // A push, or a request with the id, moves the revision on without the value: STALE_REVISION for what
        // the value kept.
        live.update(step(&started.id, 5, "Sorted")).await.unwrap();
        let mut built = Vec::new();
        let updated = parcel
            .update(|id, revision| {
                built.push(revision);
                step(id, revision, "On the way")
            })
            .await
            .unwrap();
        // The input was built once, from what the value kept, and went once more at the list's next revision.
        assert_eq!(built, [1]);
        assert_eq!(place(&updated), (started.id.as_str(), 6));
        assert_eq!(updated.snapshot.status, "On the way");

        // Moved on by one: the value's next revision is taken, with other content, which is CONFLICT.
        live.update(step(&started.id, 7, "Sorted again"))
            .await
            .unwrap();
        let updated = parcel
            .update(|id, revision| step(id, revision, "At the door"))
            .await
            .unwrap();
        assert_eq!(place(&updated), (started.id.as_str(), 8));
        // From there the value counts on by itself.
        let updated = parcel
            .update(|id, revision| step(id, revision, "Handed over"))
            .await
            .unwrap();
        assert_eq!(place(&updated), (started.id.as_str(), 9));
    });

    // A layout's update and the final content of its end follow the list the same way.
    let (live, _driver) = android("keyed-moved");
    let card = live.layout_activity("ride:7");
    block_on(async {
        let started = card.start(|key| ride(key, json!({}))).await.unwrap();
        live.update_layout(LayoutUpdateInput::new(&started.id, riding(4, "5 min", 0.3)))
            .await
            .unwrap();
        let updated = card
            .update(|id, revision| LayoutUpdateInput::new(id, riding(revision, "2 min", 0.7)))
            .await
            .unwrap();
        assert_eq!(
            (updated.id.as_str(), updated.snapshot.revision),
            (started.id.as_str(), 5)
        );
        assert_eq!(updated.snapshot, riding(5, "2 min", 0.7));

        // Moved on while the value kept revision 5: a new value's end reads the list first, and this one's
        // final content takes the revision after the list's.
        live.update_layout(LayoutUpdateInput::new(&started.id, riding(9, "1 min", 0.9)))
            .await
            .unwrap();
        let mut built = Vec::new();
        let ended = card
            .end_with(|id, revision| {
                built.push(revision);
                let mut end = LayoutEndInput::immediate(id);
                end.snapshot = Some(riding(revision, "Arrived", 1.0));
                end
            })
            .await
            .unwrap();
        assert_eq!(built, [10]);
        assert_eq!(
            (ended.state, ended.snapshot.revision),
            (ActivityState::Ended, 10)
        );
        assert_eq!(ended.snapshot, riding(10, "Arrived", 1.0));
    });

    // Where the list agrees with what the value kept, the backend's answer stands: an activity that waits for its
    // time takes no update.
    let driver = MemoryDriver::offering(|offered| offered.scheduled_start = true);
    let (live, driver) = android_on(driver, "keyed-waiting");
    driver.lock().now = 1_000;
    let card = live.layout_activity("ride:7");
    block_on(async {
        let scheduled = json!({ "scheduled": { "at": 60_000,
            "alert": { "title": "Your ride", "body": "It starts now" } } });
        let waiting = card.start(|key| ride(key, scheduled)).await.unwrap();
        assert_eq!(waiting.state, ActivityState::Pending);
        let mut built = 0;
        let error = card
            .update(|id, revision| {
                built += 1;
                LayoutUpdateInput::new(id, riding(revision, "2 min", 0.7))
            })
            .await
            .unwrap_err();
        assert_eq!((error.code.as_str(), built), ("CONFLICT", 1));
        // The value still has the activity.
        let current = card.current().await.unwrap().unwrap();
        assert_eq!(
            (current.id, current.state),
            (waiting.id, ActivityState::Pending)
        );
    });
}

#[test]
fn req_c_014_an_activity_that_ended_elsewhere() {
    // REQ-C-014
    let live = memory();
    let parcel = live.activity("order:42");
    block_on(async {
        let first = parcel.start(order).await.unwrap();
        live.end(EndInput::immediate(&first.id)).await.unwrap();
        // Nothing runs under the key: the backend's NOT_FOUND stands, and the value keeps nothing.
        let error = parcel
            .update(|id, revision| step(id, revision, "On the way"))
            .await
            .unwrap_err();
        assert_eq!(error.code, "NOT_FOUND");
        assert_eq!(parcel.current().await.unwrap(), None);
        assert_eq!(parcel.end().await.unwrap_err().code, "NOT_FOUND");
        // So the next start begins anew.
        let second = parcel.start(order).await.unwrap();
        assert_ne!(second.id, first.id);

        // Ended, and begun again by another value: this one goes on with the activity that runs now.
        let other = live.activity("order:42");
        other.end().await.unwrap();
        let third = other.start(order).await.unwrap();
        other
            .update(|id, revision| step(id, revision, "Sorted"))
            .await
            .unwrap();
        let mut built = Vec::new();
        let updated = parcel
            .update(|id, revision| {
                built.push((id.to_owned(), revision));
                step(id, revision, "On the way")
            })
            .await
            .unwrap();
        assert_eq!(built, [(second.id.clone(), 1)]);
        assert_eq!(place(&updated), (third.id.as_str(), 2));

        // An end follows the key the same way.
        other.end().await.unwrap();
        let fourth = other.start(order).await.unwrap();
        let ended = parcel.end().await.unwrap();
        assert_eq!(
            (ended.id.as_str(), ended.state),
            (fourth.id.as_str(), ActivityState::Ended)
        );
        assert_eq!(other.current().await.unwrap(), None);
    });
}

#[test]
fn req_c_014_an_activity_that_the_person_removed() {
    // REQ-C-014
    let (live, driver) = android("keyed-removed");
    let card = live.layout_activity("ride:7");
    block_on(async {
        let started = card.start(|key| ride(key, json!({}))).await.unwrap();
        // The person swipes the notification away. The value still holds its id.
        driver.dismiss(&started.id, 1);
        let error = card
            .update(|id, revision| LayoutUpdateInput::new(id, riding(revision, "2 min", 0.7)))
            .await
            .unwrap_err();
        assert_eq!(error.code, "NOT_FOUND");
        assert_eq!(card.current().await.unwrap(), None);
        // No word of the dismissal is needed for the next start: the key begins a new activity.
        let next = card.start(|key| ride(key, json!({}))).await.unwrap();
        assert_ne!(next.id, started.id);
        assert_eq!(next.state, ActivityState::Active);
        let updated = card
            .update(|id, revision| LayoutUpdateInput::new(id, riding(revision, "2 min", 0.7)))
            .await
            .unwrap();
        assert_eq!(
            (updated.id.as_str(), updated.snapshot.revision),
            (next.id.as_str(), 1)
        );
    });
}

/// The memory backend with a list that fails while it is broken.
struct Unlisted {
    inner: MemoryBackend,
    broken: Arc<AtomicBool>,
}

impl LiveActivityBackend for Unlisted {
    fn capabilities(&self) -> BackendFuture<'_, Capabilities> {
        self.inner.capabilities()
    }

    fn permissions(&self) -> BackendFuture<'_, Permissions> {
        self.inner.permissions()
    }

    fn start(&self, input: StartInput) -> BackendFuture<'_, ActivityRecord> {
        self.inner.start(input)
    }

    fn update(&self, input: UpdateInput) -> BackendFuture<'_, ActivityRecord> {
        self.inner.update(input)
    }

    fn end(&self, input: EndInput) -> BackendFuture<'_, ActivityRecord> {
        self.inner.end(input)
    }

    fn list(&self) -> BackendFuture<'_, Vec<ActivityRecord>> {
        if self.broken.load(Ordering::SeqCst) {
            return Box::pin(async { Err(Error::new("NATIVE_ERROR", "The list cannot be read.")) });
        }
        self.inner.list()
    }
}

#[test]
fn req_c_014_a_list_that_cannot_be_read_leaves_the_backends_answer() {
    // REQ-C-014
    let broken = Arc::new(AtomicBool::new(false));
    let live = LiveActivity::builder()
        .backend(Unlisted {
            inner: MemoryBackend::new(),
            broken: broken.clone(),
        })
        .build()
        .unwrap();
    let parcel = live.activity("order:42");
    block_on(async {
        let started = parcel.start(order).await.unwrap();
        live.update(step(&started.id, 5, "Sorted")).await.unwrap();
        // The value's revision is behind, and the list that would say so fails: the update's own answer stands.
        broken.store(true, Ordering::SeqCst);
        let error = parcel
            .update(|id, revision| step(id, revision, "On the way"))
            .await
            .unwrap_err();
        assert_eq!(error.code, "STALE_REVISION");
        // A call that needs the list answers the list's error.
        assert_eq!(parcel.current().await.unwrap_err().code, "NATIVE_ERROR");
        assert_eq!(parcel.end().await.unwrap_err().code, "NATIVE_ERROR");

        // Once it can be read again the value goes on from it.
        broken.store(false, Ordering::SeqCst);
        let updated = parcel
            .update(|id, revision| step(id, revision, "On the way"))
            .await
            .unwrap();
        assert_eq!(place(&updated), (started.id.as_str(), 6));
    });
}

/// A device that changes the style of a notification: the ride's bar gives one style, what replaces it another.
fn restyling(test: &str) -> (LiveActivity, MemoryDriver) {
    android_on(
        MemoryDriver::offering(|offered| offered.style_change = true),
        test,
    )
}

#[test]
fn req_c_016_a_layouts_value_replaces() {
    // REQ-C-016
    let (live, driver) = restyling("keyed-replace");
    let card = live.layout_activity("ride:7");
    block_on(async {
        let started = card.start(|key| ride(key, json!({}))).await.unwrap();

        // A replace is built from the kept id and the next revision, and the value keeps the record's.
        let replaced = card
            .replace(|id, revision| {
                assert_eq!((id, revision), (started.id.as_str(), 1));
                arrived(id, revision, "Rate the ride")
            })
            .await
            .unwrap();
        assert_eq!(
            (replaced.id.as_str(), replaced.snapshot.revision),
            (started.id.as_str(), 1)
        );
        // An update goes on from there, with the values of the layout shown.
        let updated = card
            .update(|id, revision| {
                assert_eq!((id, revision), (started.id.as_str(), 2));
                LayoutUpdateInput::new(id, asking(revision, "How was it?"))
            })
            .await
            .unwrap();
        assert_eq!(updated.snapshot.revision, 2);
        assert_eq!(card.current().await.unwrap(), Some(updated));

        // An input of another id or revision than the function was given reaches no backend.
        let posts = driver.lock().posts;
        let other_id = card
            .replace(|_, revision| arrived("another", revision, "Rate the ride"))
            .await;
        assert_eq!(other_id.unwrap_err().code, "INVALID_INPUT");
        let other_revision = card
            .replace(|id, revision| arrived(id, revision + 1, "Rate the ride"))
            .await;
        assert_eq!(other_revision.unwrap_err().code, "INVALID_INPUT");
        assert_eq!(driver.lock().posts, posts);

        // A clone replaces in the value's turn, from where the value is.
        let clone = card.clone();
        let again = clone
            .replace(|id, revision| arrived(id, revision, "Tip the driver"))
            .await
            .unwrap();
        assert_eq!(again.snapshot.revision, 3);

        // Without an activity under the key there is nothing to replace.
        card.end().await.unwrap();
        let nothing = card
            .replace(|id, revision| arrived(id, revision, "Rate the ride"))
            .await;
        assert_eq!(nothing.unwrap_err().code, "NOT_FOUND");
    });
}

#[test]
fn req_c_016_a_replace_that_fell_behind_is_sent_once_more() {
    // REQ-C-016
    let (live, _driver) = restyling("keyed-replace-behind");
    let card = live.layout_activity("ride:7");
    // Another value of the same key shares nothing with the first: it moves the revision.
    let other = live.layout_activity("ride:7");
    block_on(async {
        let started = card.start(|key| ride(key, json!({}))).await.unwrap();
        other
            .update(|id, revision| LayoutUpdateInput::new(id, riding(revision, "2 min", 0.7)))
            .await
            .unwrap();

        // The replace is built once, for the revision the value kept. The backend refuses it, the value reads
        // the list, and the same input goes again at the list's next revision.
        let built = std::sync::atomic::AtomicUsize::new(0);
        let replaced = card
            .replace(|id, revision| {
                built.fetch_add(1, Ordering::SeqCst);
                assert_eq!((id, revision), (started.id.as_str(), 1));
                arrived(id, revision, "Rate the ride")
            })
            .await
            .unwrap();
        assert_eq!(built.load(Ordering::SeqCst), 1);
        assert_eq!(
            (replaced.id.as_str(), replaced.snapshot.revision),
            (started.id.as_str(), 2)
        );
        assert_eq!(
            replaced.snapshot.values["ask"],
            liveactivity::Value::from("Rate the ride")
        );
        // The value goes on from the revision it now keeps.
        let next = card
            .update(|id, revision| LayoutUpdateInput::new(id, asking(revision, "How was it?")))
            .await
            .unwrap();
        assert_eq!(next.snapshot.revision, 3);

        // The activity ended elsewhere and the key began a new one: the kept id is not found, and the same input
        // goes to the activity that runs now, at its next revision.
        other.end().await.unwrap();
        let anew = other.start(|key| ride(key, json!({}))).await.unwrap();
        assert_ne!(anew.id, started.id);
        let replaced = card
            .replace(|id, revision| {
                assert_eq!((id, revision), (started.id.as_str(), 4));
                arrived(id, revision, "Rate the ride")
            })
            .await
            .unwrap();
        assert_eq!(
            (replaced.id.as_str(), replaced.snapshot.revision),
            (anew.id.as_str(), 1)
        );
    });
}
