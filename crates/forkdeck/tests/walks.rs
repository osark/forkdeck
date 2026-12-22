//! Replays the walks against the expected ledgers. The Go app first recorded their layout.

mod support;

use std::fs;
use std::path::Path;

use support::{App, inputs, stem, testdata, walk};

#[test]
fn every_walk_gives_the_go_ledger() {
    let bin = Path::new(env!("CARGO_BIN_EXE_forkdeck"));
    for input in inputs(&testdata()) {
        let name = stem(&input);
        let app = App::start(bin, &input);
        for step in walk(&name) {
            app.send(&step);
        }
        let golden = testdata().join(format!("golden/walks/{name}.md"));
        let want = fs::read_to_string(&golden).unwrap();
        assert_eq!(app.ledger(), want, "{name}");
    }
}
