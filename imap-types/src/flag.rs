//! Flag-related types.

use core::fmt::{Display, Formatter};

#[cfg(feature = "arbitrary")]
use arbitrary::Arbitrary;
use bounded_static_derive::ToStatic;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::{core::Atom, error::ValidationError};

/// There are two types of flags in IMAP4rev1: System and keyword flags.
///
/// A system flag is a flag name that is pre-defined in RFC3501.
/// All system flags begin with "\\" and certain system flags (`\Deleted` and `\Seen`) have special semantics.
/// Flags that begin with "\\" but are not pre-defined system flags, are extension flags.
/// Clients MUST accept them and servers MUST NOT send them except when defined by future standard or standards-track revisions.
///
/// A keyword is defined by the server implementation.
/// Keywords do not begin with "\\" and servers may permit the client to define new ones
/// in the mailbox by sending the `\*` flag ([`FlagPerm::Asterisk`]) in the PERMANENTFLAGS response..
///
/// Note that a flag of either type can be permanent or session-only.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "type", content = "content"))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, ToStatic)]
pub enum Flag<'a> {
    /// Message has been answered (`\Answered`).
    Answered,
    /// Message is "deleted" for removal by later EXPUNGE (`\Deleted`).
    Deleted,
    /// Message has not completed composition (marked as a draft) (`\Draft`).
    Draft,
    /// Message is "flagged" for urgent/special attention (`\Flagged`).
    Flagged,
    /// Message has been read (`\Seen`).
    Seen,
    /// A future expansion of a system flag.
    Extension(FlagExtension<'a>),
    /// A keyword.
    Keyword(Atom<'a>),
}

/// An (extension) flag.
///
/// It's guaranteed that this type can't represent any flag from [`Flag`].
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, ToStatic)]
pub struct FlagExtension<'a>(Atom<'a>);

impl FlagExtension<'_> {
    pub const fn inner(&self) -> &Atom<'_> {
        &self.0
    }
}

impl<'a> Flag<'a> {
    pub fn system(atom: Atom<'a>) -> Self {
        match atom.as_ref().to_ascii_lowercase().as_ref() {
            "answered" => Self::Answered,
            "deleted" => Self::Deleted,
            "draft" => Self::Draft,
            "flagged" => Self::Flagged,
            "seen" => Self::Seen,
            _ => Self::Extension(FlagExtension(atom)),
        }
    }

    pub fn keyword(atom: Atom<'a>) -> Self {
        Self::Keyword(atom)
    }
}

impl<'a> TryFrom<&'a str> for Flag<'a> {
    type Error = ValidationError;

    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        Ok(if let Some(value) = value.strip_prefix('\\') {
            Self::system(Atom::try_from(value)?)
        } else {
            Self::keyword(Atom::try_from(value)?)
        })
    }
}

impl Display for Flag<'_> {
    fn fmt(&self, f: &mut Formatter) -> core::fmt::Result {
        match self {
            Flag::Answered => f.write_str("\\Answered"),
            Flag::Deleted => f.write_str("\\Deleted"),
            Flag::Draft => f.write_str("\\Draft"),
            Flag::Flagged => f.write_str("\\Flagged"),
            Flag::Seen => f.write_str("\\Seen"),
            Flag::Extension(other) => write!(f, "\\{}", other.0),
            Flag::Keyword(atom) => write!(f, "{atom}"),
        }
    }
}

#[cfg_attr(feature = "arbitrary", derive(Arbitrary))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "type", content = "content"))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, ToStatic)]
pub enum FlagFetch<'a> {
    Flag(Flag<'a>),

    /// Message is "recently" arrived in this mailbox. (`\Recent`)
    ///
    /// This session is the first session to have been notified about this message; if the session
    /// is read-write, subsequent sessions will not see \Recent set for this message.
    ///
    /// Note: This flag can not be altered by the client.
    Recent,
}

impl<'a> From<Flag<'a>> for FlagFetch<'a> {
    fn from(flag: Flag<'a>) -> Self {
        Self::Flag(flag)
    }
}

#[cfg_attr(feature = "arbitrary", derive(Arbitrary))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "type", content = "content"))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, ToStatic)]
pub enum FlagPerm<'a> {
    Flag(Flag<'a>),

    /// Indicates that it is possible to create new keywords by
    /// attempting to store those flags in the mailbox (`\*`).
    Asterisk,
}

impl<'a> From<Flag<'a>> for FlagPerm<'a> {
    fn from(flag: Flag<'a>) -> Self {
        Self::Flag(flag)
    }
}

/// Four name attributes are defined.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "type", content = "content"))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, ToStatic)]
pub enum FlagNameAttribute<'a> {
    /// It is not possible for any child levels of hierarchy to exist
    /// under this name; no child levels exist now and none can be
    /// created in the future. (`\Noinferiors`)
    Noinferiors,

    /// It is not possible to use this name as a selectable mailbox. (`\Noselect`)
    Noselect,

    /// The mailbox has been marked "interesting" by the server; the
    /// mailbox probably contains messages that have been added since
    /// the last time the mailbox was selected. (`\Marked`)
    Marked,

    /// The mailbox does not contain any additional messages since the
    /// last time the mailbox was selected. (`\Unmarked`)
    Unmarked,

    /// The mailbox name was subscribed to using the SUBSCRIBE command.
    /// (`\Subscribed`)
    ///
    /// See [RFC 5258](https://www.rfc-editor.org/rfc/rfc5258).
    #[cfg(feature = "ext_list_extended")]
    Subscribed,

    /// The mailbox is a remote mailbox. (`\Remote`)
    ///
    /// See [RFC 5258](https://www.rfc-editor.org/rfc/rfc5258).
    #[cfg(feature = "ext_list_extended")]
    Remote,

    /// The mailbox has child mailboxes. (`\HasChildren`)
    ///
    /// See [RFC 5258](https://www.rfc-editor.org/rfc/rfc5258).
    #[cfg(feature = "ext_list_extended")]
    HasChildren,

    /// The mailbox has no child mailboxes. (`\HasNoChildren`)
    ///
    /// See [RFC 5258](https://www.rfc-editor.org/rfc/rfc5258).
    #[cfg(feature = "ext_list_extended")]
    HasNoChildren,

    /// The mailbox name does not refer to an existing mailbox. (`\NonExistent`)
    ///
    /// Note: `\NonExistent` implies `\Noselect`.
    ///
    /// See [RFC 5258](https://www.rfc-editor.org/rfc/rfc5258).
    #[cfg(feature = "ext_list_extended")]
    NonExistent,

    /// An extension flags.
    Extension(FlagNameAttributeExtension<'a>),
}

impl<'a> From<FlagNameAttributeExtension<'a>> for FlagNameAttribute<'a> {
    fn from(extension: FlagNameAttributeExtension<'a>) -> Self {
        Self::Extension(extension)
    }
}

/// An extension flag.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, ToStatic)]
pub struct FlagNameAttributeExtension<'a>(Atom<'a>);

impl FlagNameAttribute<'_> {
    pub fn is_selectability(&self) -> bool {
        match self {
            FlagNameAttribute::Noselect
            | FlagNameAttribute::Marked
            | FlagNameAttribute::Unmarked => true,
            #[cfg(feature = "ext_list_extended")]
            FlagNameAttribute::NonExistent => true,
            _ => false,
        }
    }
}

impl<'a> From<Atom<'a>> for FlagNameAttribute<'a> {
    fn from(atom: Atom<'a>) -> Self {
        match atom.as_ref().to_ascii_lowercase().as_ref() {
            "noinferiors" => Self::Noinferiors,
            "noselect" => Self::Noselect,
            "marked" => Self::Marked,
            "unmarked" => Self::Unmarked,
            #[cfg(feature = "ext_list_extended")]
            "subscribed" => Self::Subscribed,
            #[cfg(feature = "ext_list_extended")]
            "remote" => Self::Remote,
            #[cfg(feature = "ext_list_extended")]
            "haschildren" => Self::HasChildren,
            #[cfg(feature = "ext_list_extended")]
            "hasnochildren" => Self::HasNoChildren,
            #[cfg(feature = "ext_list_extended")]
            "nonexistent" => Self::NonExistent,
            _ => Self::Extension(FlagNameAttributeExtension(atom)),
        }
    }
}

impl Display for FlagNameAttribute<'_> {
    fn fmt(&self, f: &mut Formatter) -> core::fmt::Result {
        match self {
            Self::Noinferiors => f.write_str("\\Noinferiors"),
            Self::Noselect => f.write_str("\\Noselect"),
            Self::Marked => f.write_str("\\Marked"),
            Self::Unmarked => f.write_str("\\Unmarked"),
            #[cfg(feature = "ext_list_extended")]
            Self::Subscribed => f.write_str("\\Subscribed"),
            #[cfg(feature = "ext_list_extended")]
            Self::Remote => f.write_str("\\Remote"),
            #[cfg(feature = "ext_list_extended")]
            Self::HasChildren => f.write_str("\\HasChildren"),
            #[cfg(feature = "ext_list_extended")]
            Self::HasNoChildren => f.write_str("\\HasNoChildren"),
            #[cfg(feature = "ext_list_extended")]
            Self::NonExistent => f.write_str("\\NonExistent"),
            Self::Extension(extension) => write!(f, "\\{}", extension.0),
        }
    }
}

impl FlagNameAttributeExtension<'_> {
    pub const fn inner(&self) -> &Atom<'_> {
        &self.0
    }
}

#[cfg_attr(feature = "arbitrary", derive(Arbitrary))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, ToStatic)]
pub enum StoreType {
    Replace,
    Add,
    Remove,
}

#[cfg_attr(feature = "arbitrary", derive(Arbitrary))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, ToStatic)]
pub enum StoreResponse {
    Answer,
    Silent,
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "ext_list_extended")]
    use alloc::string::ToString;

    use super::*;

    #[test]
    fn test_flagfetch() {
        let flag: Flag<'static> = Flag::Seen;
        let flag_fetch: FlagFetch<'static> = flag.into();
        assert_eq!(flag_fetch, FlagFetch::Flag(Flag::Seen));
        let flag = FlagExtension(Atom::try_from("Custom").unwrap());
        assert_eq!(flag.inner().as_ref(), "Custom");
    }

    #[test]
    fn test_flagperm() {
        let flag: Flag<'static> = Flag::Seen;
        let flag_perm: FlagPerm<'static> = flag.into();
        assert_eq!(flag_perm, FlagPerm::Flag(Flag::Seen));
    }

    #[test]
    fn test_flagnameattribute() {
        let atom = FlagNameAttributeExtension(Atom::try_from("Custom").unwrap());
        assert_eq!(atom.inner().as_ref(), "Custom");
        let flag_name_attribute = FlagNameAttribute::from(atom.clone());
        assert_eq!(flag_name_attribute, FlagNameAttribute::Extension(atom));
    }

    #[cfg(feature = "ext_list_extended")]
    #[test]
    fn test_flagnameattribute_list_extended() {
        // Case-insensitive parsing and canonical rendering of the RFC 5258
        // mailbox attributes.
        for (input, expected, rendered) in [
            ("subscribed", FlagNameAttribute::Subscribed, "\\Subscribed"),
            ("REMOTE", FlagNameAttribute::Remote, "\\Remote"),
            (
                "HasChildren",
                FlagNameAttribute::HasChildren,
                "\\HasChildren",
            ),
            (
                "hasnochildren",
                FlagNameAttribute::HasNoChildren,
                "\\HasNoChildren",
            ),
            (
                "NonExistent",
                FlagNameAttribute::NonExistent,
                "\\NonExistent",
            ),
        ] {
            let got = FlagNameAttribute::from(Atom::try_from(input).unwrap());
            assert_eq!(got, expected);
            assert_eq!(got.to_string(), rendered);
        }

        // `\NonExistent` implies `\Noselect`, so it counts as a selectability
        // attribute; the others don't.
        assert!(FlagNameAttribute::NonExistent.is_selectability());
        assert!(!FlagNameAttribute::Subscribed.is_selectability());
        assert!(!FlagNameAttribute::HasChildren.is_selectability());
    }
}
