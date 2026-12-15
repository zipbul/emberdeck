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

enum Frame {
    Unwrapped,
    Heading(&'static str),
    Template(&'static str),
}

struct Approved {
    frame: Frame,
    text: &'static str,
    from: &'static str,
    to: Option<&'static str>,
}

const FORMAT: &str = include_str!("instructions/norm/format.md");
const CONFIRMATION: &str = include_str!("instructions/norm/confirmation.md");
const CODE_REVIEW: &str = include_str!("instructions/norm/code-review.md");

// @ed(d5dc5170-0c10-444f-bfde-c75ae10943ea)
// @ed(8d83b0c1-abc1-4963-8977-b4f94610f137)
const WRITER_TEXTS: [Approved; 7] = [
    Approved {
        frame: Frame::Heading("# Format v17"),
        text: FORMAT,
        from: "",
        to: None,
    },
    Approved {
        frame: Frame::Unwrapped,
        text: include_str!("../templates/README.md"),
        from: "",
        to: None,
    },
    Approved {
        frame: Frame::Template("project.md"),
        text: include_str!("../templates/project.md"),
        from: "",
        to: None,
    },
    Approved {
        frame: Frame::Template("domain.md"),
        text: include_str!("../templates/domain.md"),
        from: "",
        to: None,
    },
    Approved {
        frame: Frame::Template("feature.md"),
        text: include_str!("../templates/feature.md"),
        from: "",
        to: None,
    },
    Approved {
        frame: Frame::Template("index.md"),
        text: include_str!("../templates/index.md"),
        from: "",
        to: None,
    },
    Approved {
        frame: Frame::Template("log.md"),
        text: include_str!("../templates/log.md"),
        from: "",
        to: None,
    },
];

// @ed(f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)
// @ed(8d83b0c1-abc1-4963-8977-b4f94610f137)
const CONFIRMER_TEXTS: [Approved; 2] = [
    Approved {
        frame: Frame::Unwrapped,
        text: CONFIRMATION,
        from: "",
        to: None,
    },
    Approved {
        frame: Frame::Heading("# Format v17"),
        text: FORMAT,
        from: "## Rules\n",
        to: None,
    },
];

// @ed(71df46f2-3d68-4167-a5cc-9e337558e32c)
// @ed(8d83b0c1-abc1-4963-8977-b4f94610f137)
const CODE_REVIEWER_TEXTS: [Approved; 1] = [Approved {
    frame: Frame::Unwrapped,
    text: CODE_REVIEW,
    from: "",
    to: None,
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
    // @ed(8d83b0c1-abc1-4963-8977-b4f94610f137)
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
// @ed(8d83b0c1-abc1-4963-8977-b4f94610f137)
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
        match approved.frame {
            Frame::Unwrapped => {
                out.push('\n');
                out.push_str(body);
            }
            Frame::Heading(heading) => {
                out.push('\n');
                out.push_str(heading);
                out.push_str("\n\n");
                out.push_str(body);
            }
            Frame::Template(file) => {
                out.push_str("\n## ");
                out.push_str(file);
                out.push_str("\n\n````markdown\n");
                out.push_str(body);
                out.push_str("````\n");
            }
        }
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
