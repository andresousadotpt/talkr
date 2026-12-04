//! What is, and isn't, a Platform interface (see GLOSSARY.md).
//!
//! Run: rustc docs/examples/platform_interface.rs -o /tmp/platform_interface && /tmp/platform_interface

// ---------- A platform interface ----------

trait TextInserter {
    fn insert(&self, text: &str);
}

struct MacInserter;
impl TextInserter for MacInserter {
    fn insert(&self, text: &str) {
        println!("[macOS] typing: {text}");
    }
}

struct FakeInserter; // for tests
impl TextInserter for FakeInserter {
    fn insert(&self, text: &str) {
        println!("[fake] would type: {text}");
    }
}

// The core. `TextInserter` is the platform interface: this function never
// changes, yet what happens there depends on which inserter it was handed.
// Adding Windows = a new `impl TextInserter`, not an edit here.
fn finish_dictation(inserter: &dyn TextInserter, transcript: &str) {
    inserter.insert(transcript);
}

// ---------- Not a platform interface: hardwired ----------

// The behavior lives inside the function. To use another OS, or a fake in
// tests, you must edit this function.
fn finish_dictation_hardwired(transcript: &str) {
    println!("[macOS] typing: {transcript}");
}

// ---------- Not a platform interface: branching on a value ----------

enum Os {
    Mac,
    Windows,
}

// Behavior does change with the value passed in, but every variant is
// written *inside* the core. Adding Linux means editing this function, so
// the place itself has to change. That's the opposite of a platform interface.
fn finish_dictation_match(os: Os, transcript: &str) {
    match os {
        Os::Mac => println!("[macOS] typing: {transcript}"),
        Os::Windows => println!("[windows] typing: {transcript}"),
    }
}

fn main() {
    // The enabling point: the one place that picks the implementation.
    // In talkr this is the Tauri app at startup.
    finish_dictation(&MacInserter, "hello");
    finish_dictation(&FakeInserter, "hello");

    finish_dictation_hardwired("hello");

    finish_dictation_match(Os::Mac, "hello");
    finish_dictation_match(Os::Windows, "hello");
}
