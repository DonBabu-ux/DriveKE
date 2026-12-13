//! The frozen TideScript keyword registry.
//!
//! `specification/SYNTAX.md` §2 is normative. The registry is frozen at M1:
//! 42 active keywords and 5 reserved keywords. Concurrency keywords are
//! deliberately **not** reserved (D74), so the freeze is meaningful.
//!
//! Reserved keywords are lexed as keywords (not identifiers) so that tools
//! can report their use precisely; rejecting them is the parser's job (M2).

/// A TideScript keyword.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Keyword {
    // ---- active: core structure -------------------------------------
    Unit,
    Bring,
    Const,
    Var,
    Fn,
    Do,
    End,
    Give,
    // ---- active: control flow ----------------------------------------
    When,
    Otherwise,
    Loop,
    While,
    For,
    Each,
    In,
    Stop,
    Next,
    // ---- active: logic and literals -----------------------------------
    And,
    Or,
    Not,
    True,
    False,
    None,
    As,
    // ---- active: declarations ----------------------------------------
    Record,
    Enum,
    Case,
    Type,
    Open,
    // ---- active: security ---------------------------------------------
    Security,
    Default,
    Allow,
    Deny,
    Unsafe,
    // ---- active: memory -----------------------------------------------
    Managed,
    Shared,
    Defer,
    Arena,
    Mut,
    // ---- active: security model --------------------------------------
    Effect,
    Foreign,
    From,
    // ---- reserved ------------------------------------------------------
    Match,
    Trait,
    Impl,
    SelfKw,
    Capability,
}

impl Keyword {
    /// The keyword as it appears in source.
    pub fn as_str(self) -> &'static str {
        match self {
            Keyword::Unit => "unit",
            Keyword::Bring => "bring",
            Keyword::Const => "const",
            Keyword::Var => "var",
            Keyword::Fn => "fn",
            Keyword::Do => "do",
            Keyword::End => "end",
            Keyword::Give => "give",
            Keyword::When => "when",
            Keyword::Otherwise => "otherwise",
            Keyword::Loop => "loop",
            Keyword::While => "while",
            Keyword::For => "for",
            Keyword::Each => "each",
            Keyword::In => "in",
            Keyword::Stop => "stop",
            Keyword::Next => "next",
            Keyword::And => "and",
            Keyword::Or => "or",
            Keyword::Not => "not",
            Keyword::True => "true",
            Keyword::False => "false",
            Keyword::None => "none",
            Keyword::As => "as",
            Keyword::Record => "record",
            Keyword::Enum => "enum",
            Keyword::Case => "case",
            Keyword::Type => "type",
            Keyword::Open => "open",
            Keyword::Security => "security",
            Keyword::Default => "default",
            Keyword::Allow => "allow",
            Keyword::Deny => "deny",
            Keyword::Unsafe => "unsafe",
            Keyword::Managed => "managed",
            Keyword::Shared => "shared",
            Keyword::Defer => "defer",
            Keyword::Arena => "arena",
            Keyword::Mut => "mut",
            Keyword::Effect => "effect",
            Keyword::Foreign => "foreign",
            Keyword::From => "from",
            Keyword::Match => "match",
            Keyword::Trait => "trait",
            Keyword::Impl => "impl",
            Keyword::SelfKw => "self",
            Keyword::Capability => "capability",
        }
    }

    /// Reserved keywords have no production in the grammar yet.
    pub fn is_reserved(self) -> bool {
        matches!(
            self,
            Keyword::Match | Keyword::Trait | Keyword::Impl | Keyword::SelfKw | Keyword::Capability
        )
    }

    /// Look up a keyword by its source spelling.
    pub fn from_str(text: &str) -> Option<Keyword> {
        KEYWORDS.iter().copied().find(|k| k.as_str() == text)
    }
}

/// Every keyword, active and reserved.
pub const KEYWORDS: [Keyword; 47] = [
    Keyword::Unit,
    Keyword::Bring,
    Keyword::Const,
    Keyword::Var,
    Keyword::Fn,
    Keyword::Do,
    Keyword::End,
    Keyword::Give,
    Keyword::When,
    Keyword::Otherwise,
    Keyword::Loop,
    Keyword::While,
    Keyword::For,
    Keyword::Each,
    Keyword::In,
    Keyword::Stop,
    Keyword::Next,
    Keyword::And,
    Keyword::Or,
    Keyword::Not,
    Keyword::True,
    Keyword::False,
    Keyword::None,
    Keyword::As,
    Keyword::Record,
    Keyword::Enum,
    Keyword::Case,
    Keyword::Type,
    Keyword::Open,
    Keyword::Security,
    Keyword::Default,
    Keyword::Allow,
    Keyword::Deny,
    Keyword::Unsafe,
    Keyword::Managed,
    Keyword::Shared,
    Keyword::Defer,
    Keyword::Arena,
    Keyword::Mut,
    Keyword::Effect,
    Keyword::Foreign,
    Keyword::From,
    Keyword::Match,
    Keyword::Trait,
    Keyword::Impl,
    Keyword::SelfKw,
    Keyword::Capability,
];

/// The 42 active keywords (`specification/SYNTAX.md` §2).
pub const ACTIVE_KEYWORDS: [Keyword; 42] = [
    Keyword::Unit,
    Keyword::Bring,
    Keyword::Const,
    Keyword::Var,
    Keyword::Fn,
    Keyword::Do,
    Keyword::End,
    Keyword::Give,
    Keyword::When,
    Keyword::Otherwise,
    Keyword::Loop,
    Keyword::While,
    Keyword::For,
    Keyword::Each,
    Keyword::In,
    Keyword::Stop,
    Keyword::Next,
    Keyword::And,
    Keyword::Or,
    Keyword::Not,
    Keyword::True,
    Keyword::False,
    Keyword::None,
    Keyword::As,
    Keyword::Record,
    Keyword::Enum,
    Keyword::Case,
    Keyword::Type,
    Keyword::Open,
    Keyword::Security,
    Keyword::Default,
    Keyword::Allow,
    Keyword::Deny,
    Keyword::Unsafe,
    Keyword::Managed,
    Keyword::Shared,
    Keyword::Defer,
    Keyword::Arena,
    Keyword::Mut,
    Keyword::Effect,
    Keyword::Foreign,
    Keyword::From,
];

/// The 5 reserved keywords (`specification/SYNTAX.md` §2).
pub const RESERVED_KEYWORDS: [Keyword; 5] = [
    Keyword::Match,
    Keyword::Trait,
    Keyword::Impl,
    Keyword::SelfKw,
    Keyword::Capability,
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn registry_sizes_match_the_specification() {
        assert_eq!(ACTIVE_KEYWORDS.len(), 42);
        assert_eq!(RESERVED_KEYWORDS.len(), 5);
        assert_eq!(KEYWORDS.len(), 47);
    }

    #[test]
    fn active_and_reserved_are_disjoint_and_complete() {
        let active: HashSet<_> = ACTIVE_KEYWORDS.iter().copied().collect();
        let reserved: HashSet<_> = RESERVED_KEYWORDS.iter().copied().collect();
        assert!(active.is_disjoint(&reserved));
        let all: HashSet<_> = KEYWORDS.iter().copied().collect();
        assert_eq!(active.union(&reserved).copied().collect::<HashSet<_>>(), all);
    }

    #[test]
    fn keyword_spellings_are_unique() {
        let mut seen = HashSet::new();
        for keyword in KEYWORDS {
            assert!(seen.insert(keyword.as_str()), "duplicate spelling");
        }
    }

    #[test]
    fn lookup_round_trips() {
        for keyword in KEYWORDS {
            assert_eq!(Keyword::from_str(keyword.as_str()), Some(keyword));
        }
        assert_eq!(Keyword::from_str("not_a_keyword"), None);
    }

    #[test]
    fn reserved_flag_is_exact() {
        for keyword in KEYWORDS {
            assert_eq!(
                keyword.is_reserved(),
                RESERVED_KEYWORDS.contains(&keyword),
                "{}",
                keyword.as_str()
            );
        }
    }
}
