//! Scenarios on the layout of the window; they need no server.

use crate::support::Uat;

// a folded panel that leaves no visible strip cannot be brought back: the strip and its button
// must be on screen, and the panel must return from them.
#[test]
#[ignore]
fn folded_panels_leave_a_strip_that_brings_them_back() {
    let mut uat = Uat::start("folded_panels_leave_a_strip_that_brings_them_back", &[]);
    uat.shot("both-panels");

    uat.click("Hide connections");
    uat.click("Hide history and AI");
    assert!(
        uat.sees_exactly("Show connections") && uat.sees_exactly("Show history and AI"),
        "both strips offer their button"
    );
    uat.shot("both-folded");

    uat.click("Show connections");
    uat.click("Show history and AI");
    assert!(
        uat.sees_exactly("Hide connections") && uat.sees_exactly("Hide history and AI"),
        "both panels are back"
    );
    uat.shot("both-back");
}
