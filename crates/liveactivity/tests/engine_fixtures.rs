//! The request fixtures of the activitykit crate that this crate builds with, run against this crate's reader.
//! activitykit keeps them beside its own validator and its Swift decoder; here they show that reading a request in
//! this crate's types first gives the verdict activitykit gives, and where this crate's contract takes more. The
//! layouts' fixtures and, since activitykit 0.6.3, those of the templates. Beside them, what this crate needs of
//! that version's Swift sources and cannot run itself.

use liveactivity::{
    Error, LayoutEndInput, LayoutReplaceInput, LayoutStartInput, LayoutUpdateInput, Validate,
    validate_request, weight,
};
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

/// The fixtures whose example of an unknown member is one this crate's contract defines: `relevance`, in a
/// snapshot. activitykit takes a relevance beside its request, this crate inside it.
const TAKEN_HERE: [&str; 1] = ["rejects an unknown member in the final content"];

/// The layout fixtures of the activitykit version in Cargo.lock.
fn fixtures() -> Value {
    fixtures_in("layout-requests.json")
}

/// The file `name` of the fixtures of the activitykit version in Cargo.lock, from that crate's own folder.
fn fixtures_in(name: &str) -> Value {
    let file = engine().join("tests/fixtures").join(name);
    serde_json::from_slice(&fs::read(file).expect("activitykit ships its fixtures")).unwrap()
}

/// The folder of the activitykit version in Cargo.lock.
fn engine() -> PathBuf {
    package("activitykit").0
}

/// The folder and the version of the crate `name` in Cargo.lock.
fn package(name: &str) -> (PathBuf, String) {
    let metadata = Command::new(env!("CARGO"))
        .args(["metadata", "--format-version", "1", "--locked"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("cargo answers its metadata");
    assert!(metadata.status.success(), "cargo metadata failed");
    let metadata: Value = serde_json::from_slice(&metadata.stdout).unwrap();
    let package = metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|package| package["name"] == name)
        .unwrap_or_else(|| panic!("{name} is a dependency"))
        .clone();
    let manifest = package["manifest_path"].as_str().unwrap();
    (
        Path::new(manifest).parent().unwrap().to_owned(),
        package["version"].as_str().unwrap().to_owned(),
    )
}

#[test]
fn req_a_025_the_engine_says_what_an_earlier_android_shows() {
    // REQ-A-025
    // The contract says it by liveupdate's account: the rows of its specification that this crate hands on.
    let spec = fs::read_to_string(package("liveupdate").0.join("docs/spec.md"))
        .expect("liveupdate ships its specification");
    let row = |id: &str| {
        let start = format!("| {id} |");
        spec.lines()
            .find(|line| line.starts_with(&start))
            .unwrap_or_else(|| panic!("liveupdate's specification has {id}"))
            .to_owned()
    };
    let metrics = row("LU-V2-METRIC-4");
    assert!(metrics.contains("Below API 37") && metrics.contains("header clock"));
    let action = row("LU-V2-ACTION-3");
    assert!(action.contains("from API 31") && action.contains("drops the tap"));
}

#[test]
fn req_a_027_the_setup_names_the_aar_of_the_engine_in_the_lock() {
    // REQ-A-027
    let version = package("liveupdate").1;
    let setup = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/android-setup.md");
    let setup = fs::read_to_string(setup).expect("the setup document is in the repository");
    let aar = format!("liveupdate-android-{version}.aar");
    assert!(setup.contains(&aar), "the setup names {aar}");
    // And no AAR of another version.
    let named: Vec<&str> = setup
        .match_indices("liveupdate-android-")
        .map(|(at, _)| &setup[at..setup[at..].find(".aar").map_or(at, |end| at + end + 4)])
        .collect();
    assert!(named.iter().all(|name| *name == aar), "{named:?}");
    // And the requirement names the engine and its AAR as the lock has them.
    let requirements = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/requirements.md");
    let requirements =
        fs::read_to_string(requirements).expect("the requirements are in the repository");
    let built_with = format!("built and tested with liveupdate {version}, whose AAR is `{aar}`");
    assert!(
        requirements.contains(&built_with),
        "REQ-A-027 says: {built_with}"
    );
}

#[test]
fn req_i_004_the_engines_intent_says_whether_a_tap_is_a_toggles() {
    // REQ-I-004
    // The system hands the application a value that an intent never set as false. With the state as one optional
    // value, as before activitykit 0.6.4, a button's tap reached the sink asking to switch off.
    let intent = engine().join("swift/Sources/ActivityKitIntent/ActionIntent.swift");
    let intent = fs::read_to_string(intent).expect("activitykit ships its intent");
    assert!(
        intent.contains("var isToggle: Bool"),
        "the intent says whether a tap is a toggle's"
    );
    assert!(
        !intent.contains("var isOn: Bool?"),
        "and carries no state that may be absent"
    );
    assert!(
        intent.contains("isOn: ActionPost.state(isToggle: isToggle, isOn: isOn)"),
        "and posts a state only as the two say"
    );
}

#[test]
fn req_i_010_the_engines_widget_draws_a_color_pair_itself() {
    // REQ-I-010
    // A light and dark pair that was the system's tint of the activity came as its light color behind content of
    // the dark appearance. Since activitykit 0.6.5 the widget draws a pair behind the content, and the system
    // tints with every other color.
    let sources = engine().join("swift/Sources");
    let rule = sources.join("ActivityKitShared/LayoutCardBackground.swift");
    let rule = fs::read_to_string(rule).expect("activitykit ships the rule of a card's background");
    // Since activitykit 0.6.6 the rule reads the background once, as what the widget draws and as the system's tint.
    assert!(
        rule.contains("func cardColors(values:"),
        "the rule names what the widget draws and what the system tints"
    );
    assert!(
        rule.contains("if case .adaptive = color { return (color, nil) }"),
        "a pair is drawn"
    );
    let widget = sources.join("ActivityKitWidget/LayoutWidget.swift");
    let widget = fs::read_to_string(widget).expect("activitykit ships its widget");
    assert!(
        widget.contains("let drawn = colors.drawn"),
        "the widget draws it"
    );
    assert!(
        widget.contains(".activityBackgroundTint(colors.tint.map"),
        "and the system tints with every other color"
    );
}

#[test]
fn req_i_011_the_engines_buttons_and_toggles_begin_with_ios_17_2() {
    // REQ-I-011
    // Xcode writes the intent as one that begins with iOS 17.2: below it a tap ran nothing. Since activitykit 0.6.6
    // the intent, the widget's controls and the authorization's `buttons` begin there.
    let sources = engine().join("swift/Sources");
    let intent = fs::read_to_string(sources.join("ActivityKitIntent/ActionIntent.swift"))
        .expect("activitykit ships its intent");
    assert!(
        intent.contains("@available(iOS 17.2, *)"),
        "the intent begins with iOS 17.2"
    );
    assert!(
        !intent.contains("@available(iOS 17.0, *)"),
        "and not with iOS 17.0"
    );
    let widget = fs::read_to_string(sources.join("ActivityKitWidget/LayoutWidget.swift"))
        .expect("activitykit ships its widget");
    assert_eq!(
        widget
            .matches("guard #available(iOS 17.2, *) else { return nil }")
            .count(),
        2,
        "the widget draws a button and a toggle from iOS 17.2"
    );
    assert!(
        !widget.contains("#available(iOS 17.0, *)"),
        "and below it a label"
    );
    // Since activitykit 0.7.0 the authorization's floors are one table of the platform's support.
    let support = fs::read_to_string(sources.join("ActivityKitCore/PlatformSupport.swift"))
        .expect("activitykit ships the platform's support");
    assert!(
        support.contains("buttons = from(17, 2)"),
        "and says buttons from iOS 17.2, which the capability `actions` follows"
    );
}

#[test]
fn req_i_012_the_engines_widget_gives_a_layout_the_cards_width() {
    // REQ-I-012
    // iOS 17 did not find a control of content narrower than the card under a tap. Since activitykit 0.6.6 the
    // widget takes the card's whole width on the Lock Screen, and a narrower layout stands in its middle.
    let widget = engine().join("swift/Sources/ActivityKitWidget/LayoutWidget.swift");
    let widget = fs::read_to_string(widget).expect("activitykit ships its widget");
    assert!(
        widget.contains(".frame(maxWidth: drawn != nil || !isSmallFamily ? .infinity : nil"),
        "the content takes the card's width outside the small family"
    );
}

#[test]
fn req_i_013_the_engines_build_names_swiftpms_own_build_system() {
    // REQ-I-013
    // From Xcode 27 `swift build` defaults to Swift Build, which does not build the bridge for iOS from these flags.
    let script =
        fs::read_to_string(engine().join("build.rs")).expect("activitykit ships its build script");
    assert!(
        script.contains(r#".args(["--build-system", "native"])"#),
        "the build names SwiftPM's own build system"
    );
}

#[test]
fn req_i_015_the_engines_widget_keeps_the_expanded_islands_corners_clear() {
    // REQ-I-015
    // The top outer corner of the expanded island cut the last letter of a short trailing value. Since activitykit
    // 0.7.0 the widget keeps the leading and trailing content 6 points from the top and from its outer side.
    let widget = engine().join("swift/Sources/ActivityKitWidget/LayoutWidget.swift");
    let widget = fs::read_to_string(widget).expect("activitykit ships its widget");
    assert!(
        widget.contains("private static let expandedCornerClearance: CGFloat = 6"),
        "the widget keeps 6 points clear"
    );
    for side in ["leading", "trailing"] {
        let region = if side == "leading" {
            "expandedLeading"
        } else {
            "expandedTrailing"
        };
        assert!(
            widget.contains(&format!(
                "Self.clear(LayoutRegionView(context: context, region: .{region}), of: .{side})"
            )),
            "of the {side} region"
        );
    }
}

#[test]
fn req_i_019_the_engine_reports_the_push_to_start_token_the_app_has() {
    // REQ-I-019
    // Since activitykit 0.9.1 the Swift layer reports the token the app has, then each change: before, it watched the
    // changes alone, and an app whose token did not change never learned it.
    let system = engine().join("swift/Sources/ActivityKitBridge/ActivityKitSystem.swift");
    let system = fs::read_to_string(system).expect("activitykit ships its system");
    // The members of `Activity`, not the event's case `.pushToStartToken(token:)`.
    let property = "Activity<LiveActivityLayoutAttributes>.pushToStartToken";
    let updates = system
        .find(&format!("{property}Updates"))
        .expect("the Swift layer watches the token's changes");
    let current = system
        .match_indices(property)
        .map(|(at, _)| at)
        .find(|at| !system[at + property.len()..].starts_with("Updates"))
        .expect("and reads the token the app has");
    assert!(
        updates < current,
        "it watches the changes before it reads the token, so that no change between the two is lost"
    );
    assert!(
        system.contains("token != reported"),
        "and reports no token twice"
    );
}

#[test]
fn req_i_016_the_engines_iphones_begin_with_ios_16_1() {
    // REQ-I-016
    // Since activitykit 0.8.0 an iPhone runs Live Activities from iOS 16.1, ActivityKit's first release, and the
    // documents name that floor.
    let support = engine().join("swift/Sources/ActivityKitCore/PlatformSupport.swift");
    let support = fs::read_to_string(support).expect("activitykit ships the platform's support");
    assert!(
        support.contains(
            "case .phone: return version.majorVersion > 16 || (version.majorVersion == 16 && version.minorVersion >= 1)"
        ),
        "an iPhone from iOS 16.1"
    );
    assert!(
        support.contains("case .pad: return version.majorVersion >= 17"),
        "an iPad from iPadOS 17"
    );
    let crate_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let read = |name: &str| fs::read_to_string(crate_root.join(name)).unwrap();
    let setup = read("docs/ios-setup.md");
    let readme = read("README.md");
    for said in [
        "- iOS 16.1 on an iPhone, iPadOS 17 on an iPad.",
        "a deployment target of iOS 16.1 or later",
        "The device is below iOS 16.1",
    ] {
        assert!(setup.contains(said), "the setup says {said:?}");
    }
    assert!(
        readme.contains("Activities need iOS 16.1"),
        "and so does the README"
    );
    for document in [&setup, &readme] {
        assert!(
            !document.contains("need iOS 16.2") && !document.contains("iOS 16.2 or later"),
            "no document names the floor of activitykit 0.7"
        );
    }
}

/// The Swift files under `folder`.
fn swift_sources(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).expect("activitykit ships its Swift sources") {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(swift_sources(&path));
        } else if path
            .extension()
            .is_some_and(|extension| extension == "swift")
        {
            found.push(path);
        }
    }
    found
}

#[test]
fn req_i_016_the_engine_links_activitykit_weakly() {
    // REQ-I-016
    // The SDK of Xcode 26 declares ActivityKit's `ActivityStyle` from iOS 16.1, and only iOS 18 has it. From
    // activitykit 0.5.0 to 1.0.4 the bridge, built for iOS 16.1 or later with Swift 6.2, referenced it strongly:
    // dyld stopped the application at launch on iOS 16 and 17. Since 1.0.5 every import of ActivityKit is weak.
    let sources = swift_sources(&engine().join("swift/Sources"));
    let imports: Vec<(String, String)> = sources
        .iter()
        .flat_map(|file| {
            let name = file.file_name().unwrap().to_string_lossy().into_owned();
            let text = fs::read_to_string(file).unwrap();
            text.lines()
                .map(str::trim)
                .filter(|line| line.split_whitespace().last() == Some("ActivityKit"))
                .filter(|line| line.contains("import"))
                .map(|line| (name.clone(), line.to_owned()))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(
        imports.len() >= 3,
        "the bridge, the requests and the widget import ActivityKit: {imports:?}"
    );
    for (file, line) in &imports {
        assert_eq!(line, "@_weakLinked import ActivityKit", "{file}");
    }

    // The version this crate asks for is one whose application launches on iOS 16 and 17.
    let (_, version) = package("activitykit");
    let parts: Vec<u64> = version
        .split('.')
        .map(|part| part.parse().unwrap())
        .collect();
    assert!(parts >= vec![1, 0, 5], "activitykit {version}");
    let crate_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let read = |name: &str| fs::read_to_string(crate_root.join(name)).unwrap();
    let manifest = read("Cargo.toml");
    let asked = manifest
        .lines()
        .find_map(|line| line.strip_prefix("activitykit = \""))
        .and_then(|rest| rest.split('"').next())
        .expect("the workspace names activitykit's version");
    let asked: Vec<u64> = asked.split('.').map(|part| part.parse().unwrap()).collect();
    assert!(
        asked >= vec![1, 0, 5],
        "an application cannot resolve to a version that does not launch on iOS 16 and 17"
    );

    // The setup says what an application built on the versions before sees, and the requirement names them.
    let setup = read("docs/ios-setup.md");
    assert!(setup.contains("**The application closes as it launches on iOS 16 or 17.**"));
    for document in [&setup, &read("docs/requirements.md")] {
        assert!(
            document.contains("activitykit 0.5.0 to 1.0.4") && document.contains("Xcode 26"),
            "the documents name the versions and the compiler"
        );
    }
}

#[test]
fn req_i_020_the_engine_carries_a_replaced_layout_in_the_content() {
    // REQ-I-020
    // Since activitykit 1.1.0 the content state may carry a layout, the widget draws it before the attributes',
    // and an update's content is checked alone against 3900 bytes.
    let swift = |file: &str| {
        fs::read_to_string(engine().join("swift/Sources").join(file))
            .unwrap_or_else(|_| panic!("activitykit ships {file}"))
    };
    let requests = swift("ActivityKitShared/LayoutRequests.swift");
    assert!(
        requests.contains("state.document ?? document"),
        "the content's layout is drawn before the attributes'"
    );
    assert!(
        swift("ActivityKitShared/Validation.swift").contains("stateBytes = 3900"),
        "the content state of an update is checked alone"
    );
    assert!(
        requests.contains("Activity state exceeds 3900 bytes"),
        "and a larger one is refused before ActivityKit drops it"
    );
    let (_, version) = package("activitykit");
    let parts: Vec<u64> = version
        .split('.')
        .map(|part| part.parse().unwrap())
        .collect();
    assert!(parts >= vec![1, 1, 0], "activitykit {version}");

    // The documents say where the layout travels, the size and what an older widget draws.
    let crate_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let contract = fs::read_to_string(crate_root.join("docs/contract.md")).unwrap();
    for said in [
        "3900 bytes",
        "in the content state",
        "activitykit before 1.1.0",
    ] {
        assert!(contract.contains(said), "the contract says {said:?}");
    }
}

#[test]
fn req_i_018_the_engines_widget_reads_standby_from_ios_18() {
    // REQ-I-018
    // From activitykit 0.9.0 to 1.0.3 the widget read StandBy's flag wherever it drew, and the WidgetKit of iOS 17
    // has no getter for it: the widget extension crashed there and drew no activity. Since 1.0.4 the flag is read
    // in the view that the widget only makes from iOS 18, and the documents name that floor.
    let view = engine().join("swift/Sources/ActivityKitUI/LayoutContentView.swift");
    let view = fs::read_to_string(view).expect("activitykit ships the view of a layout's content");
    let flag = r"@Environment(\.isActivityFullscreen)";
    let reads: Vec<usize> = view.match_indices(flag).map(|(at, _)| at).collect();
    assert_eq!(reads.len(), 1, "the flag is read in one place");
    let from_ios_18 = view
        .find("@available(iOS 18.0, *)\nprivate struct LayoutFamilyContent")
        .expect("the view that reads the family is made from iOS 18");
    assert!(
        reads[0] > from_ios_18,
        "the flag is read in the view of iOS 18, not in the one iOS 16.1 makes"
    );
    assert!(
        view.contains("region(.lockScreen, isFullscreen: false)"),
        "below iOS 18 a node is drawn as outside StandBy"
    );

    // The version this crate asks for is one that draws on iOS 17.
    let (_, version) = package("activitykit");
    let parts: Vec<u64> = version
        .split('.')
        .map(|part| part.parse().unwrap())
        .collect();
    assert!(parts >= vec![1, 0, 4], "activitykit {version}");
    let crate_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let read = |name: &str| fs::read_to_string(crate_root.join(name)).unwrap();
    let manifest = read("Cargo.toml");
    let asked = manifest
        .lines()
        .find_map(|line| line.strip_prefix("activitykit = \""))
        .and_then(|rest| rest.split('"').next())
        .expect("the workspace names activitykit's version");
    let asked: Vec<u64> = asked.split('.').map(|part| part.parse().unwrap()).collect();
    assert!(
        asked >= vec![1, 0, 4],
        "an application cannot resolve to a version whose widget crashes on iOS 17"
    );

    // The documents say iOS 18 for StandBy, and what a widget of an earlier version did on iOS 17.
    let readme = read("README.md");
    let contract = read("docs/contract.md");
    let requirements = read("docs/requirements.md");
    let setup = read("docs/ios-setup.md");
    assert!(readme.contains("| [StandBy](#standby) | `when_fullscreen()` and `unless_fullscreen()` on a node | ✓ iOS 18,"));
    assert!(
        readme.contains("(iOS 18)"),
        "the README's section on StandBy"
    );
    assert!(contract.contains("scaled up (iOS 18, activitykit 1.0.4)"));
    assert!(requirements.contains("in StandBy (iOS 18)"));
    for document in [&readme, &contract, &requirements] {
        assert!(
            !document.contains("StandBy (iOS 17)")
                && !document.contains("(iOS 17, activitykit 0.9.0)")
                && !document.contains("✓ iOS 17, while the Lock Screen fills"),
            "no document says that StandBy's nodes are drawn on iOS 17"
        );
    }
    for document in [&contract, &setup] {
        assert!(
            document.contains("activitykit 0.9.0 to 1.0.3"),
            "the documents name the versions whose widget crashed on iOS 17"
        );
    }
}

#[test]
fn req_a_034_the_setup_names_the_strings_of_the_aars_channels() {
    // REQ-A-034
    // Since liveupdate 0.9.0 the AAR names its two channels with string resources that an application overrides.
    let strings = package("liveupdate")
        .0
        .join("android/src/main/res/values/strings.xml");
    let strings =
        fs::read_to_string(strings).expect("liveupdate ships the strings of its channels");
    let names: Vec<&str> = strings
        .split("<string name=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect();
    assert_eq!(
        names,
        [
            "liveupdate_channel_name",
            "liveupdate_channel_description",
            "liveupdate_alert_channel_name",
            "liveupdate_alert_channel_description",
            "liveupdate_watch_channel_name",
            "liveupdate_watch_channel_description",
        ],
        "the AAR names its channels by these strings"
    );
    let setup = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/android-setup.md");
    let setup = fs::read_to_string(setup).unwrap();
    for name in names {
        assert!(
            setup.contains(&format!("<string name=\"{name}\">")),
            "the setup shows how to override {name}"
        );
    }
}

#[test]
fn req_a_031_the_aar_has_what_the_setup_names() {
    // REQ-A-031
    let kotlin = package("liveupdate")
        .0
        .join("android/src/main/java/io/github/eedaegon/liveupdate");
    let read =
        |file: &str| fs::read_to_string(kotlin.join(file)).expect("liveupdate ships its Kotlin");
    let actions = read("LiveUpdateActions.kt");
    assert!(
        actions.contains("fun take(context: Context, intent: Intent?)"),
        "take"
    );
    let events = read("LiveUpdateEvents.kt");
    assert!(
        events.contains("fun addNativeListener(") && events.contains("fun removeNativeListener("),
        "listeners"
    );
    let foreground = read("LiveUpdateForeground.kt");
    assert!(foreground.contains("fun attachOr("), "attachOr");
    let setup = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/android-setup.md");
    let setup = fs::read_to_string(setup).expect("the setup document is in the repository");
    for named in [
        "LiveUpdateActions.take",
        "addNativeListener",
        "attachOr",
        "res/raw/keep.xml",
        "android_from_raw",
    ] {
        assert!(setup.contains(named), "the setup names {named}");
    }
}

#[test]
fn req_a_042_the_setup_says_how_a_service_leaves_the_foreground() {
    // REQ-A-042
    // liveupdate 1.1.2 posts a service's notification again when Android dropped the post after a burst. It tells
    // a dropped post from a service that left by its own `stopForeground` only where Android says which it is.
    let foreground = package("liveupdate")
        .0
        .join("android/src/main/java/io/github/eedaegon/liveupdate/LiveUpdateForeground.kt");
    let foreground =
        fs::read_to_string(foreground).expect("liveupdate ships its foreground adapter");
    assert!(
        foreground.contains("fun detach(service: Service)"),
        "detach"
    );
    assert!(
        foreground.contains("SHED_CHECK_MS = 1_200L") && foreground.contains("SHED_CHECKS = 3"),
        "the AAR looks 1.2 s after a post through a service, up to three times"
    );
    let setup = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/android-setup.md");
    let setup = fs::read_to_string(setup).expect("the setup document is in the repository");
    for said in [
        "LiveUpdateForeground.detach(this)",
        "`stopForeground`",
        "liveupdate 1.1.2",
        "1.2 s",
        "within 4 s",
    ] {
        assert!(setup.contains(said), "the setup says {said}");
    }
}

#[test]
fn req_a_043_the_setup_says_what_the_application_compiles_against() {
    // REQ-A-043
    // The Android Gradle plugin 9 writes a library's own compileSdk into its AAR as what a host must compile
    // against, unless told otherwise. liveupdate's AARs of 1.0.1 to 1.1.2 so refused a host on API 36, at
    // `checkDebugAarMetadata`; 1.1.3 asks for 36.
    let android = package("liveupdate").0.join("android");
    let build = fs::read_to_string(android.join("build.gradle.kts"))
        .expect("liveupdate ships its build file");
    let asked = build
        .split("aarMetadata {")
        .nth(1)
        .and_then(|block| block.split('}').next())
        .expect("the AAR says what a host compiles against");
    assert!(asked.contains("minCompileSdk = 36"), "{asked}");
    let rules = fs::read_to_string(android.join("consumer-rules.pro"))
        .expect("liveupdate ships its consumer rules");
    assert!(
        rules.contains("-dontwarn android.app.Notification$Metric*"),
        "R8 in a host on API 36 leaves the API 37 classes as they are"
    );
    let setup = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/android-setup.md");
    let setup = fs::read_to_string(setup).expect("the setup document is in the repository");
    for said in [
        "compiles against API 36 or later (`compileSdk = 36`)",
        "liveupdate 1.0.1 to 1.1.2 asked for API 37",
        "checkDebugAarMetadata",
    ] {
        assert!(setup.contains(said), "the setup says: {said}");
    }
}

#[test]
fn req_a_035_the_setup_names_the_aars_push_entry() {
    // REQ-A-035
    // liveupdate 0.10.0 hands a data message to its lifecycle from the host's messaging service, through a native
    // entry that its feature `push` exports, in the library that the manifest's meta-data names.
    let kotlin = package("liveupdate")
        .0
        .join("android/src/main/java/io/github/eedaegon/liveupdate/LiveUpdatePush.kt");
    let push = fs::read_to_string(kotlin).expect("liveupdate ships its push entry");
    let library = "io.github.eedaegon.liveupdate.LIBRARY";
    assert!(
        push.contains(&format!("const val LIBRARY = \"{library}\"")),
        "the meta-data"
    );
    assert!(
        push.contains("fun handle(context: Context, data: Map<String, String>): Boolean"),
        "handle"
    );
    let (engine, _) = package("liveupdate");
    let engine_manifest = fs::read_to_string(engine.join("Cargo.toml")).unwrap();
    assert!(
        engine_manifest.contains("push = [\"android\"]"),
        "liveupdate's feature `push`"
    );
    // This crate turns it on with its own feature, with the application's side.
    let manifest = include_str!("../Cargo.toml");
    assert!(
        manifest.contains("android-push = [\"app\", \"liveupdate/push\", \"dep:jni\"]"),
        "the feature `android-push`"
    );
    let setup = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/android-setup.md");
    let setup = fs::read_to_string(setup).expect("the setup document is in the repository");
    for named in [
        library,
        "LiveUpdatePush.handle(this, message.data)",
        "android-push",
        "main process",
    ] {
        assert!(setup.contains(named), "the setup names {named}");
    }
}

fn cases<'a>(fixtures: &'a Value, group: &str) -> &'a Vec<Value> {
    fixtures[group].as_array().unwrap()
}

fn code(verdict: liveactivity::Result<()>) -> Option<String> {
    verdict.err().map(|error| error.code)
}

/// This crate's command for a request of the engine's. The engine has one command for an update: with a `layout` it
/// replaces the layout (activitykit 1.1.0). This crate has two, and such a request is its `replace_layout`.
fn command_here<'a>(command: &'a str, input: &Value) -> &'a str {
    if command == "update_layout" && input.get("layout").is_some() {
        "replace_layout"
    } else {
        command
    }
}

#[test]
fn req_c_005_the_engines_fixtures_get_the_same_verdict_here() {
    // REQ-C-005
    let fixtures = fixtures();
    let (valid, invalid) = (cases(&fixtures, "valid"), cases(&fixtures, "invalid"));
    assert!(valid.len() >= 100 && invalid.len() >= 100);
    let mut replaces = 0;
    for case in valid {
        let command = case["command"].as_str().unwrap();
        let here = command_here(command, &case["input"]);
        let verdict = validate_request(here, case["input"].clone());
        assert_eq!(code(verdict), None, "{}", case["name"]);
        // What the engine takes as an update with a layout, this crate's `update_layout` refuses: a replace is a
        // command of its own here (REQ-C-015).
        if here != command {
            let as_an_update = validate_request(command, case["input"].clone());
            assert_eq!(
                code(as_an_update).as_deref(),
                Some("INVALID_INPUT"),
                "{}",
                case["name"]
            );
            replaces += 1;
        }
    }
    assert!(replaces >= 1, "the engine's fixtures have a replace");
    let mut taken = Vec::new();
    for case in invalid {
        let (name, command) = (
            case["name"].as_str().unwrap(),
            case["command"].as_str().unwrap(),
        );
        let command = command_here(command, &case["input"]);
        let verdict = code(validate_request(command, case["input"].clone()));
        if TAKEN_HERE.contains(&name) {
            assert_eq!(verdict, None, "{name}");
            taken.push(name);
        } else {
            assert_eq!(verdict.as_deref(), case["code"].as_str(), "{name}");
        }
    }
    // Every exception names a fixture that exists: a change in activitykit's set shows here.
    assert_eq!(taken, TAKEN_HERE);
}

/// The weight that a fixture states for its request: the values of the snapshot, and with a start its layout and its
/// styles, which weigh as an empty object where the start has none. Nothing else of a request weighs.
fn stated_weight(input: &Value) -> usize {
    let part = |pointer| input.pointer(pointer).map(weight);
    let start = part("/layout").map(|layout| layout + part("/styles").unwrap_or(2));
    part("/snapshot/values").unwrap() + start.unwrap_or(0)
}

#[test]
fn req_c_005_the_valid_fixtures_read_into_the_typed_requests_and_weigh_the_same_written_back() {
    // REQ-C-005
    // By serde alone, as a caller reads a request that it does not hand to `parse_request`.
    let fixtures = fixtures();
    let mut weighed = 0;
    for case in cases(&fixtures, "valid") {
        let (name, input) = (&case["name"], case["input"].clone());
        let written = match case["command"].as_str().unwrap() {
            "start_layout" => {
                let typed: LayoutStartInput = serde_json::from_value(input).unwrap();
                assert_eq!(typed.validate(), Ok(()), "{name}");
                serde_json::to_value(&typed).unwrap()
            }
            "update_layout" if input.get("layout").is_some() => {
                let typed: LayoutReplaceInput = serde_json::from_value(input).unwrap();
                assert_eq!(typed.validate(), Ok(()), "{name}");
                serde_json::to_value(&typed).unwrap()
            }
            "update_layout" => {
                let typed: LayoutUpdateInput = serde_json::from_value(input).unwrap();
                assert_eq!(typed.validate(), Ok(()), "{name}");
                serde_json::to_value(&typed).unwrap()
            }
            command => {
                assert_eq!(command, "end_layout", "{name}");
                let typed: LayoutEndInput = serde_json::from_value(input.clone()).unwrap();
                assert_eq!(typed.validate(), Ok(()), "{name}");
                let written = serde_json::to_value(&typed).unwrap();
                // An end is written as it was read, with final content and without.
                assert_eq!(written, input, "{name}");
                written
            }
        };
        // An end without final content has no weight of its own.
        if written.get("snapshot").is_some() {
            assert_eq!(case["weight"], stated_weight(&written), "{name}");
            weighed += 1;
        } else {
            assert!(case.get("weight").is_none(), "{name}");
        }
    }
    assert!(weighed >= 100);
}

/// The verdict on the update or the end of a case that names its start: the request's own check, and then the
/// check against that start.
fn after_its_start(case: &Value, request: &str) -> liveactivity::Result<()> {
    let start = case["start"].clone();
    assert_eq!(code(validate_request("start_layout", start.clone())), None);
    let start: LayoutStartInput = serde_json::from_value(start).unwrap();
    let following = case[request].clone();
    if request == "update" && following.get("layout").is_some() {
        // The engine's update with a layout is this crate's replace, which stands on its own: its values follow
        // its layout and not the start's. What comes after it is checked against the start as it is replaced.
        validate_request("replace_layout", following.clone()).and_then(|()| {
            let replace: LayoutReplaceInput = serde_json::from_value(following).unwrap();
            let replaced = start.replaced_by(&replace);
            replaced.validate()?;
            let again = LayoutUpdateInput::new(&replace.id, replace.snapshot.clone());
            replaced.validate_update(&again)
        })
    } else if request == "update" {
        validate_request("update_layout", following.clone()).and_then(|()| {
            let update: LayoutUpdateInput = serde_json::from_value(following).unwrap();
            start.validate_update(&update)
        })
    } else {
        validate_request("end_layout", following.clone()).and_then(|()| {
            let end: LayoutEndInput = serde_json::from_value(following).unwrap();
            start.validate_end(&end)
        })
    }
}

#[test]
fn req_c_005_updates_and_ends_are_checked_against_their_start_as_the_engine_does() {
    // REQ-C-005
    let fixtures = fixtures();
    let (updates, ends) = (cases(&fixtures, "updates"), cases(&fixtures, "ends"));
    assert!(updates.len() >= 20 && !ends.is_empty());
    for (group, request) in [(updates, "update"), (ends, "end")] {
        for case in group {
            let verdict = after_its_start(case, request);
            let expected = case.get("code").and_then(Value::as_str);
            assert_eq!(code(verdict).as_deref(), expected, "{}", case["name"]);
        }
    }
}

#[test]
fn req_c_010_every_refused_fixture_gets_one_of_the_two_errors() {
    // REQ-C-010
    let fixtures = fixtures();
    let alone = cases(&fixtures, "invalid").iter().map(|case| {
        let command = case["command"].as_str().unwrap();
        (case, validate_request(command, case["input"].clone()))
    });
    let after = [("updates", "update"), ("ends", "end")]
        .into_iter()
        .flat_map(|(group, request)| {
            let group = cases(&fixtures, group).iter();
            group.map(move |case| (case, after_its_start(case, request)))
        });
    let refusals: Vec<Error> = alone
        .chain(after)
        .filter_map(|(case, verdict)| {
            let error = verdict.err()?;
            // The whole error, with its message: it says nothing of the request it refuses.
            let known = [Error::invalid(), Error::payload_too_large()].contains(&error);
            assert!(known, "{}", case["name"]);
            Some(error)
        })
        .collect();
    assert!(refusals.len() >= 100);
    assert!(refusals.contains(&Error::invalid()));
    assert!(refusals.contains(&Error::payload_too_large()));
}

#[test]
fn req_c_008_the_engines_template_fixtures_get_the_same_verdict_here() {
    // REQ-C-008
    // The requests of contract v1 that activitykit ships since 0.6.3: every valid one is taken, and every other
    // is refused as invalid input, an unknown command among them.
    let fixtures = fixtures_in("v1-requests.json");
    let (valid, invalid) = (cases(&fixtures, "valid"), cases(&fixtures, "invalid"));
    assert!(valid.len() >= 10 && invalid.len() >= 30);
    for (cases, verdict) in [(valid, None), (invalid, Some("INVALID_INPUT"))] {
        for case in cases {
            let command = case["command"].as_str().unwrap();
            let given = code(validate_request(command, case["input"].clone()));
            assert_eq!(given.as_deref(), verdict, "{}", case["name"]);
        }
    }
}
