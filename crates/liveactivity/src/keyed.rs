//! An activity by its key: a value that keeps the id and the revision of the activity that runs under one
//! `activityKey`, so that a caller names neither (REQ-C-013). What it keeps is a copy of the backend's list, which
//! it reads where the copy is not enough (REQ-C-014). A layout's value also replaces the layout (REQ-C-016).

use crate::{
    ActivityRecord, ActivityState, EndInput, Error, LayoutActivityRecord, LayoutEndInput,
    LayoutReplaceInput, LayoutStartInput, LayoutUpdateInput, LiveActivity, Result, StartInput,
    UpdateInput,
};
use std::{
    convert::Infallible,
    fmt,
    future::Future,
    marker::PhantomData,
    pin::Pin,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    task::{Context, Poll, Waker},
};

/// One call at a time, without an executor or a dependency (REQ-N-001): a call that finds the gate taken leaves
/// its waker, and is polled again when the gate opens.
#[derive(Default)]
struct Gate(Mutex<Turns>);

#[derive(Default)]
struct Turns {
    taken: bool,
    waiting: Vec<Waker>,
}

impl Gate {
    /// Waits for the gate. It is open again when the answer is dropped.
    fn enter(&self) -> Enter<'_> {
        Enter(self)
    }

    fn turns(&self) -> MutexGuard<'_, Turns> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

struct Enter<'a>(&'a Gate);

impl<'a> Future for Enter<'a> {
    type Output = Turn<'a>;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Turn<'a>> {
        let mut turns = self.0.turns();
        if turns.taken {
            turns.waiting.push(context.waker().clone());
            Poll::Pending
        } else {
            turns.taken = true;
            Poll::Ready(Turn(self.0))
        }
    }
}

/// The gate, taken: a call's turn.
struct Turn<'a>(&'a Gate);

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        let waiting = {
            let mut turns = self.0.turns();
            turns.taken = false;
            std::mem::take(&mut turns.waiting)
        };
        // Every waiting call is woken: one takes the gate and the others wait again. So a call that was dropped
        // while it waited holds nobody up.
        for waker in waiting {
            waker.wake();
        }
    }
}

/// What a value keeps of its activity: the id, and the last revision it knows.
#[derive(Clone, PartialEq, Eq)]
struct Kept {
    id: String,
    revision: u64,
}

/// An update, a replace or an end: what is built from the kept id and the next revision.
enum Request<V: Version> {
    Update(V::Update),
    Replace(V::Replace),
    End(V::End),
}

impl<V: Version> Clone for Request<V> {
    fn clone(&self) -> Self {
        match self {
            Self::Update(update) => Self::Update(update.clone()),
            Self::Replace(replace) => Self::Replace(replace.clone()),
            Self::End(end) => Self::End(end.clone()),
        }
    }
}

/// One version of the request contract: its inputs, its record and its commands.
trait Version: Sized + Send + Sync + 'static {
    type Start: Send;
    type Update: Clone + Send;
    /// A replace of what the activity shows, where the version has one.
    type Replace: Clone + Send;
    type End: Clone + Send;
    type Record: Send;

    fn key(start: &Self::Start) -> &str;
    fn key_of(record: &Self::Record) -> &str;
    /// Whether the activity of the record runs: it is neither ended nor dismissed.
    fn runs(record: &Self::Record) -> bool;
    fn kept(record: &Self::Record) -> Kept;
    /// The id that a request names, and the revision where it carries a content.
    fn address(request: &Request<Self>) -> (&str, Option<u64>);
    /// Sets the id and the revision of a request again, for its second send.
    fn readdress(request: &mut Request<Self>, id: &str, revision: u64);

    fn start(
        live: &LiveActivity,
        input: Self::Start,
    ) -> impl Future<Output = Result<Self::Record>> + Send;
    fn carry(
        live: &LiveActivity,
        request: Request<Self>,
    ) -> impl Future<Output = Result<Self::Record>> + Send;
    fn list(live: &LiveActivity) -> impl Future<Output = Result<Vec<Self::Record>>> + Send;
}

// A state that a later version adds counts as running until it is named here: the backend then answers what such
// an activity takes.
fn runs(state: &ActivityState) -> bool {
    !matches!(state, ActivityState::Ended | ActivityState::Dismissed)
}

/// The progress and timer templates, version 1 of the contract.
struct Templates;

impl Version for Templates {
    type Start = StartInput;
    type Update = UpdateInput;
    /// A template has no layout to replace.
    type Replace = Infallible;
    type End = EndInput;
    type Record = ActivityRecord;

    fn key(start: &StartInput) -> &str {
        &start.activity_key
    }

    fn key_of(record: &ActivityRecord) -> &str {
        &record.activity_key
    }

    fn runs(record: &ActivityRecord) -> bool {
        runs(&record.state)
    }

    fn kept(record: &ActivityRecord) -> Kept {
        Kept {
            id: record.id.clone(),
            revision: record.snapshot.revision,
        }
    }

    fn readdress(request: &mut Request<Self>, id: &str, revision: u64) {
        match request {
            Request::Update(update) => {
                id.clone_into(&mut update.id);
                update.snapshot.revision = revision;
            }
            Request::Replace(never) => match *never {},
            Request::End(end) => id.clone_into(&mut end.id),
        }
    }

    fn address(request: &Request<Self>) -> (&str, Option<u64>) {
        match request {
            Request::Update(update) => (&update.id, Some(update.snapshot.revision)),
            Request::Replace(never) => match *never {},
            Request::End(end) => (&end.id, None),
        }
    }

    fn start(
        live: &LiveActivity,
        input: StartInput,
    ) -> impl Future<Output = Result<ActivityRecord>> + Send {
        live.start(input)
    }

    async fn carry(live: &LiveActivity, request: Request<Self>) -> Result<ActivityRecord> {
        match request {
            Request::Update(update) => live.update(update).await,
            Request::Replace(never) => match never {},
            Request::End(end) => live.end(end).await,
        }
    }

    fn list(live: &LiveActivity) -> impl Future<Output = Result<Vec<ActivityRecord>>> + Send {
        live.list()
    }
}

/// Layouts, version 2 of the contract.
struct Layouts;

impl Version for Layouts {
    type Start = LayoutStartInput;
    type Update = LayoutUpdateInput;
    type Replace = Box<LayoutReplaceInput>;
    type End = LayoutEndInput;
    type Record = LayoutActivityRecord;

    fn key(start: &LayoutStartInput) -> &str {
        &start.activity_key
    }

    fn key_of(record: &LayoutActivityRecord) -> &str {
        &record.activity_key
    }

    fn runs(record: &LayoutActivityRecord) -> bool {
        runs(&record.state)
    }

    fn kept(record: &LayoutActivityRecord) -> Kept {
        Kept {
            id: record.id.clone(),
            revision: record.snapshot.revision,
        }
    }

    fn readdress(request: &mut Request<Self>, id: &str, revision: u64) {
        match request {
            Request::Update(update) => {
                id.clone_into(&mut update.id);
                update.snapshot.revision = revision;
            }
            Request::Replace(replace) => {
                id.clone_into(&mut replace.id);
                replace.snapshot.revision = revision;
            }
            Request::End(end) => {
                id.clone_into(&mut end.id);
                if let Some(last) = &mut end.snapshot {
                    last.revision = revision;
                }
            }
        }
    }

    fn address(request: &Request<Self>) -> (&str, Option<u64>) {
        match request {
            Request::Update(update) => (&update.id, Some(update.snapshot.revision)),
            Request::Replace(replace) => (&replace.id, Some(replace.snapshot.revision)),
            // The final content of an end is checked as an update: it has the next revision too.
            Request::End(end) => (&end.id, end.snapshot.as_ref().map(|last| last.revision)),
        }
    }

    fn start(
        live: &LiveActivity,
        input: LayoutStartInput,
    ) -> impl Future<Output = Result<LayoutActivityRecord>> + Send {
        live.start_layout(input)
    }

    async fn carry(live: &LiveActivity, request: Request<Self>) -> Result<LayoutActivityRecord> {
        match request {
            Request::Update(update) => live.update_layout(update).await,
            Request::Replace(replace) => Box::pin(live.replace_layout(*replace)).await,
            Request::End(end) => live.end_layout(end).await,
        }
    }

    fn list(live: &LiveActivity) -> impl Future<Output = Result<Vec<LayoutActivityRecord>>> + Send {
        live.list_layout()
    }
}

/// The answers of a backend to a request whose id or revision is behind what the backend has.
fn behind(error: &Error) -> bool {
    matches!(
        error.code.as_str(),
        "NOT_FOUND" | "STALE_REVISION" | "CONFLICT"
    )
}

/// The revision after `revision`.
fn next(revision: u64) -> Result<u64> {
    revision
        .checked_add(1)
        .ok_or_else(|| Error::new("INVALID_INPUT", "The revision cannot go higher."))
}

/// The activity of one key, in one version of the contract.
struct Keyed<V: Version> {
    live: LiveActivity,
    key: String,
    /// Taken for a whole call, so the calls of a value and its clones run one at a time.
    gate: Gate,
    /// Locked for a look or a change only, never while a call waits.
    kept: Mutex<Option<Kept>>,
    version: PhantomData<fn() -> V>,
}

impl<V: Version> Keyed<V> {
    fn new(live: &LiveActivity, key: String) -> Arc<Self> {
        Arc::new(Self {
            live: live.clone(),
            key,
            gate: Gate::default(),
            kept: Mutex::new(None),
            version: PhantomData,
        })
    }

    fn kept(&self) -> Option<Kept> {
        self.kept
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn keep(&self, kept: Option<Kept>) {
        *self.kept.lock().unwrap_or_else(PoisonError::into_inner) = kept;
    }

    async fn start(&self, input: impl FnOnce(&str) -> V::Start) -> Result<V::Record> {
        let _turn = self.gate.enter().await;
        let input = input(&self.key);
        if V::key(&input) != self.key {
            return Err(Error::new(
                "INVALID_INPUT",
                "The start names another key than the activity's.",
            ));
        }
        // The rule of the key is the contract's: the same request answers the running activity, another is
        // CONFLICT, and a key whose activity ended or was removed begins a new one.
        let record = V::start(&self.live, input).await?;
        self.keep(Some(V::kept(&record)));
        Ok(record)
    }

    /// The activity that runs under the key, as the backend's list has it now. The value keeps it, or nothing.
    async fn read(&self) -> Result<Option<V::Record>> {
        let running = V::list(&self.live)
            .await?
            .into_iter()
            .find(|record| V::key_of(record) == self.key && V::runs(record));
        self.keep(running.as_ref().map(V::kept));
        Ok(running)
    }

    async fn current(&self) -> Result<Option<V::Record>> {
        let _turn = self.gate.enter().await;
        self.read().await
    }

    /// Sends the update or the end that `build` makes from the id and the next revision. After an end the value
    /// keeps nothing.
    async fn change(
        &self,
        build: impl FnOnce(&str, u64) -> Request<V>,
        ends: bool,
    ) -> Result<V::Record> {
        let _turn = self.gate.enter().await;
        // A new value, as after the application started again, asks the list what runs under the key. So does
        // every end: ending an ended activity again is no error, which would tell a kept id that is behind.
        if ends || self.kept().is_none() {
            self.read().await?;
        }
        let from = self
            .kept()
            .ok_or_else(|| Error::new("NOT_FOUND", "No activity runs under this key."))?;
        let revision = next(from.revision)?;
        let request = build(&from.id, revision);
        let (id, content) = V::address(&request);
        if id != from.id || content.is_some_and(|content| content != revision) {
            return Err(Error::new(
                "INVALID_INPUT",
                "The input names another id or revision than the activity's.",
            ));
        }
        let again = request.clone();
        let answer = match V::carry(&self.live, request).await {
            // What the value kept may be behind the backend: a push or another caller moved the revision, or
            // the activity ended and the key began a new one. Where the list cannot be read, or has nothing
            // else than was kept, the backend's answer stands.
            Err(error) if behind(&error) => match self.read().await {
                Ok(Some(running)) if V::kept(&running) != from => {
                    let now = V::kept(&running);
                    // The input is the caller's, built once: only its id and revision are set again.
                    let mut again = again;
                    V::readdress(&mut again, &now.id, next(now.revision)?);
                    V::carry(&self.live, again).await
                }
                _ => Err(error),
            },
            answer => answer,
        };
        let record = answer?;
        self.keep((!ends).then(|| V::kept(&record)));
        Ok(record)
    }
}

/// A progress or timer activity by its key: it keeps the `id` and counts the revisions.
///
/// [`LiveActivity::activity`] makes one. Cheap to clone and safe to use from any thread; clones share what the
/// value keeps, and their calls run one at a time. What it keeps is a copy of the backend's list: a new value, as
/// after the application started again, goes on with the activity that runs under the key, and a value whose id
/// or revision fell behind reads the list and sends its input once more.
///
/// A call waits for the calls of the value that run. So neither a function given to a call nor an event sink
/// that a call reports to may wait for another call of the same value: hand that work to the application's own
/// loop. A call's future is `Send` where the function given to it is.
///
/// ```no_run
/// # use liveactivity::{LiveActivity, StartInput, UpdateInput};
/// # async fn run(live: LiveActivity) -> liveactivity::Result<()> {
/// let parcel = live.activity("delivery:9");
/// parcel.start(|key| StartInput::progress(key, "Parcel", "On the way", 0.2)).await?;
/// parcel.update(|id, revision| UpdateInput::progress(id, revision, "Parcel", "Delivered", 1.0)).await?;
/// parcel.end().await?;
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct Activity(Arc<Keyed<Templates>>);

impl Activity {
    /// The `activityKey` of the value.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.0.key
    }

    /// Starts the activity with the input that `input` builds from the key, and keeps the record's id and
    /// revision. While an activity of the key runs, the same request answers it and another is `CONFLICT`.
    ///
    /// # Errors
    ///
    /// `INVALID_INPUT` when the input names another key, before any backend, and whatever
    /// [`LiveActivity::start`] answers.
    pub async fn start(&self, input: impl FnOnce(&str) -> StartInput) -> Result<ActivityRecord> {
        self.0.start(input).await
    }

    /// Replaces the content with the input that `input` builds from the id and the next revision.
    ///
    /// # Errors
    ///
    /// `NOT_FOUND` when no activity runs under the key, `INVALID_INPUT` when the input names another id or
    /// revision than it was given, and whatever [`LiveActivity::update`] answers.
    pub async fn update(
        &self,
        input: impl FnOnce(&str, u64) -> UpdateInput,
    ) -> Result<ActivityRecord> {
        self.0
            .change(|id, revision| Request::Update(input(id, revision)), false)
            .await
    }

    /// Ends the activity and removes it from the screen at once. The value then keeps nothing.
    ///
    /// # Errors
    ///
    /// `NOT_FOUND` when no activity runs under the key, and whatever [`LiveActivity::end`] answers.
    pub async fn end(&self) -> Result<ActivityRecord> {
        self.end_with(|id, _| EndInput::immediate(id)).await
    }

    /// Ends the activity with the input that `input` builds from the id and the next revision, as a layout's
    /// end takes them; a template's end has no content to give the revision to. The value then keeps nothing,
    /// also where the policy keeps the last content on screen.
    ///
    /// # Errors
    ///
    /// `NOT_FOUND` when no activity runs under the key, `INVALID_INPUT` when the input names another id, and
    /// whatever [`LiveActivity::end`] answers.
    pub async fn end_with(
        &self,
        input: impl FnOnce(&str, u64) -> EndInput,
    ) -> Result<ActivityRecord> {
        self.0
            .change(|id, revision| Request::End(input(id, revision)), true)
            .await
    }

    /// The record of the activity that runs under the key, as the backend's list has it now.
    ///
    /// # Errors
    ///
    /// Whatever [`LiveActivity::list`] answers.
    pub async fn current(&self) -> Result<Option<ActivityRecord>> {
        self.0.current().await
    }
}

impl fmt::Debug for Activity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Activity")
            .field("key", &self.0.key)
            .finish_non_exhaustive()
    }
}

/// A layout activity by its key: it keeps the `id` and counts the revisions, as [`Activity`] does for a template.
///
/// [`LiveActivity::layout_activity`] makes one.
#[derive(Clone)]
pub struct LayoutActivity(Arc<Keyed<Layouts>>);

impl LayoutActivity {
    /// The `activityKey` of the value.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.0.key
    }

    /// Starts the activity with the input that `input` builds from the key, and keeps the record's id and
    /// revision. While an activity of the key runs, the same request answers it and another is `CONFLICT`.
    ///
    /// # Errors
    ///
    /// `INVALID_INPUT` when the input names another key, before any backend, and whatever
    /// [`LiveActivity::start_layout`] answers.
    pub async fn start(
        &self,
        input: impl FnOnce(&str) -> LayoutStartInput,
    ) -> Result<LayoutActivityRecord> {
        self.0.start(input).await
    }

    /// Replaces the values with the input that `input` builds from the id and the next revision.
    ///
    /// # Errors
    ///
    /// `NOT_FOUND` when no activity runs under the key, `INVALID_INPUT` when the input names another id or
    /// revision than it was given, and whatever [`LiveActivity::update_layout`] answers.
    pub async fn update(
        &self,
        input: impl FnOnce(&str, u64) -> LayoutUpdateInput,
    ) -> Result<LayoutActivityRecord> {
        self.0
            .change(|id, revision| Request::Update(input(id, revision)), false)
            .await
    }

    /// Replaces the layout that the activity shows with the input that `input` builds from the id and the next
    /// revision: a layout, its styles and every value of it. After it [`update`](Self::update) sends values of
    /// that layout. The value keeps no layout: which of the two a content is, is the caller's to say.
    ///
    /// # Errors
    ///
    /// `NOT_FOUND` when no activity runs under the key, `INVALID_INPUT` when the input names another id or
    /// revision than it was given, and whatever [`LiveActivity::replace_layout`] answers.
    pub async fn replace(
        &self,
        input: impl FnOnce(&str, u64) -> LayoutReplaceInput,
    ) -> Result<LayoutActivityRecord> {
        self.0
            .change(
                |id, revision| Request::Replace(Box::new(input(id, revision))),
                false,
            )
            .await
    }

    /// Ends the activity with its last values and removes it from the screen at once. The value then keeps
    /// nothing.
    ///
    /// # Errors
    ///
    /// `NOT_FOUND` when no activity runs under the key, and whatever [`LiveActivity::end_layout`] answers.
    pub async fn end(&self) -> Result<LayoutActivityRecord> {
        self.end_with(|id, _| LayoutEndInput::immediate(id)).await
    }

    /// Ends the activity with the input that `input` builds from the id and the next revision, which a final
    /// content takes. The value then keeps nothing, also where the policy keeps the last content on screen.
    ///
    /// # Errors
    ///
    /// `NOT_FOUND` when no activity runs under the key, `INVALID_INPUT` when the input names another id or
    /// revision than it was given, and whatever [`LiveActivity::end_layout`] answers.
    pub async fn end_with(
        &self,
        input: impl FnOnce(&str, u64) -> LayoutEndInput,
    ) -> Result<LayoutActivityRecord> {
        self.0
            .change(|id, revision| Request::End(input(id, revision)), true)
            .await
    }

    /// The record of the activity that runs under the key, as the backend's list has it now.
    ///
    /// # Errors
    ///
    /// Whatever [`LiveActivity::list_layout`] answers.
    pub async fn current(&self) -> Result<Option<LayoutActivityRecord>> {
        self.0.current().await
    }
}

impl fmt::Debug for LayoutActivity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("LayoutActivity")
            .field("key", &self.0.key)
            .finish_non_exhaustive()
    }
}

impl LiveActivity {
    /// The progress or timer activity of `key`: a value that keeps its id and counts its revisions.
    #[must_use]
    pub fn activity(&self, key: impl Into<String>) -> Activity {
        Activity(Keyed::new(self, key.into()))
    }

    /// The layout activity of `key`: a value that keeps its id and counts its revisions.
    #[must_use]
    pub fn layout_activity(&self, key: impl Into<String>) -> LayoutActivity {
        LayoutActivity(Keyed::new(self, key.into()))
    }
}

#[cfg(test)]
mod tests {
    use super::Gate;
    use std::{
        future::Future,
        pin::pin,
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        },
        task::{Context, Poll, Wake, Waker},
    };

    /// A waker that counts how often it was woken.
    #[derive(Default)]
    struct Woken(AtomicUsize);

    impl Wake for Woken {
        fn wake(self: Arc<Self>) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    #[test]
    fn req_c_013_a_call_that_was_dropped_while_it_waited_holds_nobody_up() {
        // REQ-C-013
        let gate = Gate::default();
        let (first, second) = (Arc::new(Woken::default()), Arc::new(Woken::default()));
        let (first_waker, second_waker) = (Waker::from(first.clone()), Waker::from(second.clone()));

        // One call has its turn, and two wait for it.
        let turn = {
            let mut enter = pin!(gate.enter());
            let Poll::Ready(turn) = enter.as_mut().poll(&mut Context::from_waker(&first_waker))
            else {
                panic!("an open gate is taken at once")
            };
            turn
        };
        let mut dropped = Box::pin(gate.enter());
        let mut waiting = pin!(gate.enter());
        assert!(
            dropped
                .as_mut()
                .poll(&mut Context::from_waker(&first_waker))
                .is_pending()
        );
        assert!(
            waiting
                .as_mut()
                .poll(&mut Context::from_waker(&second_waker))
                .is_pending()
        );

        // The first of them is dropped. The end of the turn still wakes the other, which takes the gate.
        drop(dropped);
        assert_eq!(second.0.load(Ordering::SeqCst), 0);
        drop(turn);
        assert_eq!(second.0.load(Ordering::SeqCst), 1);
        let Poll::Ready(next) = waiting
            .as_mut()
            .poll(&mut Context::from_waker(&second_waker))
        else {
            panic!("the gate is open after the turn")
        };
        // While that turn lasts the gate is taken again, and open after it.
        let mut later = pin!(gate.enter());
        assert!(
            later
                .as_mut()
                .poll(&mut Context::from_waker(&first_waker))
                .is_pending()
        );
        drop(next);
        assert!(
            later
                .as_mut()
                .poll(&mut Context::from_waker(&first_waker))
                .is_ready()
        );
    }
}
