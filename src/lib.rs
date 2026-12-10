#![forbid(unsafe_code)]
//! EU classified information in communication and information systems:
//! Council Decision (EU) 2026/569 of 2026-11-19 on the security rules for
//! protecting EU classified information, with the Commission's own rules,
//! Commission Decision (EU, Euratom) 2015/444, Chapter 5 (ADR-0072,
//! amendment 2026-12-09).
//!
//! The Council Decision enters into force on 2026-12-22 (Article 82) and
//! repeals Council Decision 2013/488/EU from that day (Article 81), its
//! Articles 6(9) and 29(6) and (7) applying from 2027-06-23; until
//! 2026-12-21, 2013/488/EU and its Annex IV say the same of a system. A
//! communication and information system handling EU classified information
//! keeps its confidentiality, integrity, availability, authenticity and
//! non-repudiation (Article 41(2); Commission Decision 2015/444, Article
//! 34(2)), is accredited before it handles it (Article 42), is protected
//! against compromising emanations from CONFIDENTIEL UE/EU CONFIDENTIAL up
//! (Article 43), protects it with cryptographic products the Council, as
//! Crypto Approval Authority, approved (Article 44), is kept secure through
//! its life cycle (Article 52) and is interconnected only securely
//! (Article 56).
//!
//! What a node's configuration shows is probed: the wire and the keys,
//! what is audited, nothing sent unasked. Accreditation, emanations and the
//! approved products are closed outside Xmip.

use report::encryption_in_transit::EncryptionInTransit;
use report::{Regulation, Requirement};
use report_exposure::{Exposure, Reach};
use report_safeguard::{ApprovedCryptography, Audited, Backup, Duty};

/// EU classified information.
#[derive(Clone, Copy, Debug)]
pub struct Euci;

const REQUIREMENTS: &[&dyn Requirement] = &[
    &Duty {
        name: "The system accredited",
        citation: "Article 42; Commission Decision (EU, Euratom) 2015/444, Article 37",
        says: "A system handles EU classified information only once its security accreditation \
               authority has accredited it, for at most five years at a time. Accreditation is \
               the authority's, over the system as a whole, Xmip a part of it, outside Xmip.",
        action: "Have the security accreditation authority accredit the system, Xmip's nodes \
                 and Locations within it, before it handles EU classified information.",
    },
    &EncryptionInTransit {
        citation: "Article 41(2)(a); Commission Decision (EU, Euratom) 2015/444, Article 34(2)",
    },
    &Exposure {
        reach: Reach::Keys,
        citation: "Article 41(2)(a)",
    },
    &ApprovedCryptography {
        citation: "Article 44; Commission Decision (EU, Euratom) 2015/444, Article 36(4) and (5)",
        approves: "the Council, as Crypto Approval Authority,",
    },
    &Audited {
        name: "Non-repudiation",
        citation: "Article 41(2)(e); Commission Decision (EU, Euratom) 2015/444, Article 34(2)",
    },
    &Backup {
        citation: "Article 41(2)(c)",
    },
    &Duty {
        name: "Compromising emanations",
        citation: "Article 43; Commission Decision (EU, Euratom) 2015/444, Article 36(6)",
        says: "Where the system handles information classified CONFIDENTIEL UE/EU CONFIDENTIAL \
               or higher, protecting it against compromising emanations is done by the \
               machines, the rooms and the cabling, outside Xmip.",
        action: "Protect the machines the nodes run on, and their rooms and cabling, against \
                 compromising emanations as the information's classification asks.",
    },
    &Exposure {
        reach: Reach::Unasked,
        citation: "Article 56(1) and (2)",
    },
    &Duty {
        name: "Security incidents reported",
        citation: "Article 8; Commission Decision (EU, Euratom) 2015/444, Article 36(3)",
        says: "Xmip audits every failure and every refused caller (ADR-0062), which finding a \
               breach of security reads. Reporting a breach or a compromise of EU classified \
               information to the security authority is the organization's, outside Xmip.",
        action: "Report each breach of security and each compromise of EU classified \
                 information as Article 8 asks, reading what Xmip audited.",
    },
    &Duty {
        name: "Security through the life cycle",
        citation: "Article 52",
        says: "Keeping the system secure from its planning to its withdrawal, and testing its \
               security, is the organization's, Xmip a part of the system, outside Xmip.",
        action: "Plan, test and withdraw the system, Xmip's nodes within it, by the life cycle \
                 Article 52 asks.",
    },
];

impl Regulation for Euci {
    fn name(&self) -> &'static str {
        "EUCI"
    }

    fn title(&self) -> &'static str {
        "Council Decision (EU) 2026/569 on the security rules for protecting EU classified \
         information, with Commission Decision (EU, Euratom) 2015/444, Chapter 5"
    }

    fn requirements(&self) -> &[&dyn Requirement] {
        REQUIREMENTS
    }
}

#[cfg(test)]
mod tests;
