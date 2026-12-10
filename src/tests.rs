use report::fixture::{Composed, LOCATIONS, held_to_its_words};
use report::{Action, Regulations, State};

use crate::Euci;

#[test]
fn it_names_each_requirement_once_cites_it_and_judges_nothing() {
    held_to_its_words(&Regulations::default().with(Box::new(Euci)).expect("held"));
}

#[test]
fn the_approved_products_are_the_councils_and_closed_outside_xmip() {
    let composed = Composed::of(LOCATIONS);
    let probed = composed.probed_with(&Euci);
    let approved = &probed
        .requirement("Approved cryptography")
        .expect("asked")
        .finding;
    assert_eq!(approved.state(), State::Gap);
    assert!(
        approved
            .says()
            .contains("the Council, as Crypto Approval Authority, has approved"),
        "{}",
        approved.says()
    );
    assert!(matches!(approved.actions(), [Action::Outside { .. }]));
}

#[test]
fn what_xmip_records_and_sends_is_evidence() {
    let composed = Composed::of(LOCATIONS);
    let probed = composed.probed_with(&Euci);
    let evidence: Vec<&str> = probed
        .rows()
        .filter(|row| row.state == State::Evidence)
        .map(|row| row.name)
        .collect();
    assert_eq!(
        evidence,
        [
            "Who holds the keys",
            "Non-repudiation",
            "Nothing sent unasked"
        ]
    );
    assert!(
        probed
            .rows()
            .all(|row| row.citation.starts_with("Article ")),
        "each cites the Council Decision first"
    );
}
