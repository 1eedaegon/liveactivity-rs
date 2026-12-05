//! Reading JSON into the crate's types on a stack of the reader's own (REQ-N-003).
//!
//! serde's derived readers hold each nested struct in their frames, and an unoptimized build holds it there many
//! times over: the request of one start takes more stack to read than a thread that an application calls from
//! may have left.

use serde::de::DeserializeOwned;

/// The stack of the thread that reads: what a thread of the standard library has by default.
const STACK: usize = 2 * 1024 * 1024;

/// `json` read as a `T`, or nothing where it is not one. The reading runs on a thread of its own, and on the
/// caller's where no thread is to be had. A panic of the reading is the caller's either way.
pub(crate) fn read<T: DeserializeOwned + Send>(json: &[u8]) -> Option<T> {
    let parse = || serde_json::from_slice::<T>(json).ok();
    std::thread::scope(|scope| {
        let reader = std::thread::Builder::new()
            .stack_size(STACK)
            .spawn_scoped(scope, parse);
        match reader {
            Ok(reader) => reader
                .join()
                .unwrap_or_else(|panic| std::panic::resume_unwind(panic)),
            Err(_) => parse(),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::read;
    use std::collections::BTreeMap;

    #[test]
    fn req_n_003_json_is_read_as_the_type_or_not_at_all() {
        // REQ-N-003
        let read_map = |json: &str| read::<BTreeMap<String, u64>>(json.as_bytes());
        assert_eq!(
            read_map(r#"{"a":1,"b":2}"#),
            Some([("a".to_owned(), 1), ("b".to_owned(), 2)].into())
        );
        assert_eq!(read_map(r#"{"a":"one"}"#), None);
        assert_eq!(read_map(""), None);
    }

    #[test]
    fn req_n_003_a_readers_panic_is_the_callers() {
        // REQ-N-003: as it was when the caller read on its own thread, and not an answer of nothing.
        struct Panics;
        impl<'de> serde::Deserialize<'de> for Panics {
            fn deserialize<D: serde::Deserializer<'de>>(_: D) -> Result<Self, D::Error> {
                panic!("the reader's own")
            }
        }
        let read = std::panic::catch_unwind(|| read::<Panics>(b"1").is_some());
        assert!(read.is_err());
    }

    #[test]
    fn req_n_003_the_reading_takes_none_of_the_callers_stack() {
        // REQ-N-003: a tree of arrays 100 deep, which serde_json reads with a frame for each, on a thread that
        // has 64 KB.
        type Nest = serde_json::Value;
        let json = format!("{}{}", "[".repeat(100), "]".repeat(100));
        let on_a_small_stack = std::thread::Builder::new()
            .stack_size(64 * 1024)
            .spawn(move || read::<Nest>(json.as_bytes()).is_some());
        assert!(on_a_small_stack.unwrap().join().unwrap());
    }
}
