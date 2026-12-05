//! The calls of a layout activity on a small stack (REQ-N-003). A stack that is too small ends the test's process
//! where it overflows, and that is the failure: the tests are in a file of their own for it. The requests are
//! made before the calls, on the test's own stack, and handed over on the heap: what is measured is the calls.
#![cfg(feature = "testkit")]

mod common;

use common::MemoryDriver;
use liveactivity::{
    LayoutReplaceInput, LayoutSnapshot, LayoutStartInput, LayoutUpdateInput, LiveActivity,
    android::{AndroidFiles, LiveUpdateBackend},
    block_on,
    push::{Application, Message, Target},
};
use serde_json::{Value as Json, json};

/// The stack the calls are given: less than the 512 KB of a secondary thread on Apple's platforms, whose rest
/// is the application's. Measured on a host with an unoptimized build, the calls by the key need about 220 KB
/// and the pushed layer about 185 KB. At 1.2.0 the calls by the key took 700 KB and more, and the pushed layer
/// takes about 470 KB where its member is read on the caller's stack.
const SMALL_STACK: usize = 320 * 1024;

/// Runs `calls` on a thread of its own with the small stack. A panic of theirs fails the test that waits.
fn on_a_small_stack(calls: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(SMALL_STACK)
        .spawn(calls)
        .unwrap()
        .join()
        .unwrap();
}

/// A tree as deep as the contract takes: a stack at each depth, down to a text at depth `levels`.
fn deep(levels: usize, bind: &str) -> Json {
    if levels == 1 {
        return json!({ "type": "text", "bind": bind, "style": "small" });
    }
    json!({ "type": "vstack", "children": [
        { "type": "text", "value": "Ride", "style": "small" },
        deep(levels - 1, bind),
    ] })
}

/// A layout whose Lock Screen tree is 8 deep and whose expanded region is as deep as its 12 nodes let it be,
/// with every region of the island and a style.
fn deepest(bind: &str) -> Json {
    json!({
        "lockScreen": { "type": "vstack", "children": [deep(7, bind), { "type": "progress", "bind": "done" }] },
        "island": {
            "expanded": { "leading": { "type": "text", "bind": bind }, "bottom": deep(6, bind) },
            "compactLeading": { "type": "text", "bind": bind },
            "compactTrailing": { "type": "progress", "bind": "done" },
            "minimal": { "type": "progress", "bind": "done" },
        },
    })
}

fn styles() -> Json {
    json!({ "small": { "font": "caption", "color": "#D8D8D8" } })
}

fn ride(key: &str) -> LayoutStartInput {
    liveactivity::parse_request(
        "start_layout",
        json!({
            "activityKey": key, "schemaVersion": 2, "fallback": "notification",
            "layout": deepest("eta"), "styles": styles(),
            "snapshot": { "revision": 0, "values": { "eta": "6 min", "done": 0.2 } },
        }),
    )
    .unwrap()
}

fn riding(revision: u64, eta: &str) -> LayoutSnapshot {
    serde_json::from_value(json!({ "revision": revision, "values": { "eta": eta, "done": 0.6 } }))
        .unwrap()
}

/// Another layout as deep, bound to a value that the ride never had.
fn arrived(id: &str, revision: u64, gate: &str) -> LayoutReplaceInput {
    liveactivity::parse_request(
        "replace_layout",
        json!({
            "id": id, "layout": deepest("gate"), "styles": styles(),
            "snapshot": { "revision": revision, "values": { "gate": gate, "done": 1.0 } },
        }),
    )
    .unwrap()
}

fn at_the_gate(revision: u64, gate: &str) -> LayoutSnapshot {
    serde_json::from_value(json!({ "revision": revision, "values": { "gate": gate, "done": 1.0 } }))
        .unwrap()
}

/// The Android default backend with the app's files, on a device that changes a notification's style.
fn device(test: &str) -> LiveUpdateBackend<MemoryDriver> {
    let folder = std::env::temp_dir().join(format!("liveactivity-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let driver = MemoryDriver::offering(|offered| {
        offered.push = true;
        offered.push_layer = true;
        offered.style_change = true;
    });
    LiveUpdateBackend::new(driver).with_files(AndroidFiles::new("Mochi", folder))
}

#[test]
fn req_n_003_a_layout_activity_runs_on_a_small_stack() {
    // REQ-N-003
    let live = LiveActivity::builder()
        .backend(device("small-stack"))
        .build()
        .unwrap();
    let (start, replace) = (
        Box::new(ride("ride:7")),
        Box::new(arrived("unused", 2, "Gate 12")),
    );
    let (riding, gate) = (
        Box::new(riding(1, "2 min")),
        Box::new(at_the_gate(3, "Gate 14")),
    );
    on_a_small_stack(move || {
        let card = live.layout_activity("ride:7");
        let started = block_on(card.start(|_| *start)).unwrap();
        let updated = block_on(card.update(|id, _| LayoutUpdateInput::new(id, *riding)));
        assert_eq!(updated.unwrap().snapshot.revision, 1);
        let replaced = block_on(card.replace(|id, _| LayoutReplaceInput {
            id: id.to_owned(),
            ..*replace
        }));
        assert_eq!(replaced.unwrap().snapshot.revision, 2);
        // The store has the replace's layout beside the start's from here on.
        let updated = block_on(card.update(|id, _| LayoutUpdateInput::new(id, *gate)));
        assert_eq!(updated.unwrap().snapshot.revision, 3);
        let listed = block_on(live.list_layout()).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(block_on(card.end()).unwrap().id, started.id);
    });
}

/// The member `liveupdate.layer` of the FCM request that a server makes of `message`.
fn layer_member(message: &Message) -> String {
    let target = Target::Fcm {
        token: "dK3x:APA91b".into(),
    };
    let application = Application::new().fcm_project("demo-project");
    let request = message.request(&target, &application).unwrap();
    let body: Json = serde_json::from_str(&request.body).unwrap();
    body["message"]["data"]["liveupdate.layer"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn req_n_003_a_pushed_layer_runs_on_a_small_stack() {
    // REQ-N-003
    let backend = device("small-stack-push");
    let replace = arrived("unused", 1, "Gate 12");
    let members = [
        layer_member(&Message::start("ignored", ride("ride:7"))),
        layer_member(&Message::update("ride:7", riding(1, "2 min"))),
        layer_member(
            &Message::replace("ride:7", replace.layout.clone(), at_the_gate(2, "Gate 12"))
                .styles(replace.styles.clone().unwrap()),
        ),
        layer_member(&Message::update("ride:7", at_the_gate(3, "Gate 14"))),
        layer_member(
            &Message::end("ride:7")
                .snapshot(at_the_gate(4, "Gate 14"))
                .layout(replace.layout.clone())
                .styles(replace.styles.clone().unwrap()),
        ),
    ];
    // The service of the push hands each member over on a thread of its own: so does the test.
    on_a_small_stack(move || {
        for (place, member) in members.iter().enumerate() {
            let outcome: Json = serde_json::from_str(&backend.push_layer(member)).unwrap();
            assert!(outcome.get("code").is_none(), "{place}: {outcome}");
        }
    });
}
