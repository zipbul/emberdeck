#[cfg(test)]
mod tests;

use crate::linkage::OPEN;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Writer,
    Confirmer,
    Consumer,
    Implementer,
    CodeReviewer,
}

struct Approved {
    label: &'static str,
    text: &'static str,
    from: &'static str,
    to: Option<&'static str>,
}

const FORMAT: &str = include_str!("../research/2026-11-07-doc-format/review/proposal-v15.md");
const TRUST: &str = include_str!("../research/2026-11-08-trust-approval/proposal-v15.md");
const PHASE3: &str = include_str!("../research/2026-11-20-phase3-plan/plan.md");

const FORMAT_LABEL: &str = "emberdeck document format, proposal v15 (research/2026-11-07-doc-format/review/proposal-v15.md)";
const TRUST_LABEL: &str = "emberdeck trust and confirmation, proposal v15 (research/2026-11-08-trust-approval/proposal-v15.md)";

// @ed(d5dc5170-0c10-444f-bfde-c75ae10943ea)
const WRITER_TEXTS: [Approved; 7] = [
    Approved {
        label: FORMAT_LABEL,
        text: FORMAT,
        from: "## Bundle\n",
        to: Some("## Boundary examples"),
    },
    Approved {
        label: "templates/README.md",
        text: include_str!("../templates/README.md"),
        from: "",
        to: None,
    },
    Approved {
        label: "templates/project.md",
        text: include_str!("../templates/project.md"),
        from: "",
        to: None,
    },
    Approved {
        label: "templates/domain.md",
        text: include_str!("../templates/domain.md"),
        from: "",
        to: None,
    },
    Approved {
        label: "templates/feature.md",
        text: include_str!("../templates/feature.md"),
        from: "",
        to: None,
    },
    Approved {
        label: "templates/index.md",
        text: include_str!("../templates/index.md"),
        from: "",
        to: None,
    },
    Approved {
        label: "templates/log.md",
        text: include_str!("../templates/log.md"),
        from: "",
        to: None,
    },
];

// @ed(f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)
const CONFIRMER_TEXTS: [Approved; 4] = [
    Approved {
        label: TRUST_LABEL,
        text: TRUST,
        from: "## 2. What a confirmation attests",
        to: Some("## 3. "),
    },
    Approved {
        label: TRUST_LABEL,
        text: TRUST,
        from: "The agent's procedure:",
        to: Some("How `human:` consent"),
    },
    Approved {
        label: FORMAT_LABEL,
        text: FORMAT,
        from: "## Rules\n",
        to: Some("## Checks\n"),
    },
    Approved {
        label: FORMAT_LABEL,
        text: FORMAT,
        from: "## Checks\n",
        to: Some("## Boundary examples"),
    },
];

// @ed(71df46f2-3d68-4167-a5cc-9e337558e32c)
const CODE_REVIEWER_TEXTS: [Approved; 1] = [Approved {
    label: "emberdeck v2 phase 3 plan (research/2026-11-20-phase3-plan/plan.md)",
    text: PHASE3,
    from: "### 5.4 Code review",
    to: Some("### 5.5 "),
}];

impl Role {
    // @ed(0f04b7bf-e7fd-463e-96f5-1f0f1b09a15b)
    pub const ALL: [Self; 5] = [
        Self::Writer,
        Self::Confirmer,
        Self::Consumer,
        Self::Implementer,
        Self::CodeReviewer,
    ];

    // @ed(0f04b7bf-e7fd-463e-96f5-1f0f1b09a15b)
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Writer => "writer",
            Self::Confirmer => "confirmer",
            Self::Consumer => "consumer",
            Self::Implementer => "implementer",
            Self::CodeReviewer => "code-reviewer",
        }
    }

    // @ed(cfbbea59-c3a4-4e79-a8c8-29923124d526)
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|role| role.word() == word)
    }

    // @ed(d6bad2e4-4f4e-443c-ab4b-17c133d77fec)
    // @ed(f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)
    // @ed(88351d55-02aa-440e-b3dd-daa124a480a5)
    // @ed(ddbd979b-e218-4411-b740-4e5d86535cac)
    // @ed(71df46f2-3d68-4167-a5cc-9e337558e32c)
    // @ed(6bcb2f39-161a-4417-a5e8-2b713d9826bf)
    // @ed(d95aeb2f-72da-48de-934e-42516de16f1b)
    const fn procedure(self) -> &'static str {
        match self {
            Self::Writer => include_str!("instructions/writer.md"),
            Self::Confirmer => include_str!("instructions/confirmer.md"),
            Self::Consumer => include_str!("instructions/consumer.md"),
            Self::Implementer => include_str!("instructions/implementer.md"),
            Self::CodeReviewer => include_str!("instructions/code-reviewer.md"),
        }
    }

    const fn approved(self) -> &'static [Approved] {
        match self {
            Self::Writer => &WRITER_TEXTS,
            Self::Confirmer => &CONFIRMER_TEXTS,
            Self::Consumer | Self::Implementer => &[],
            Self::CodeReviewer => &CODE_REVIEWER_TEXTS,
        }
    }
}

// @ed(cfbbea59-c3a4-4e79-a8c8-29923124d526)
// @ed(975f9257-c8f3-4a62-8957-96eed67b1a56)
// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
// @ed(d5dc5170-0c10-444f-bfde-c75ae10943ea)
// @ed(cb1894b8-ae6f-4077-acdd-7f763b65873a)
#[must_use]
pub fn text(role: Role, bundle: &str) -> Option<String> {
    let mut out = format!("emberdeck {}\n\n", env!("CARGO_PKG_VERSION"));
    out.push_str(
        &role
            .procedure()
            .replace("{declaration}", &format!("{OPEN}<id>)"))
            .replace("{bundle}", bundle),
    );
    for approved in role.approved() {
        let body = excerpt(approved.text, approved.from, approved.to)?;
        out.push_str("\n<!-- Approved text, printed as approved: ");
        out.push_str(approved.label);
        out.push_str(" -->\n\n");
        out.push_str(body);
        out.push_str("<!-- End of the approved text -->\n");
    }
    Some(out)
}

fn excerpt(text: &'static str, from: &str, to: Option<&str>) -> Option<&'static str> {
    let rest = text.get(text.find(from)?..)?;
    match to {
        Some(to) => rest.get(..rest.find(to)?),
        None => Some(rest),
    }
}
