//! Juggling lab siteswap serialization.

use std::{borrow::Cow, num::NonZero};

use anyhow::bail;

use crate::{vec3::SealedNoVec3, Serialize};

/// A juggling lab-specific throw modifier.
///
/// See <https://jugglinglab.org/html/ssnotation.html#modifiers> for details.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(missing_docs, reason = "docs are on juggling lab site")]
pub enum ThrowModifier {
    BounceLift(usize),
    BounceForce(usize),
    BounceHyperlift(usize),
    BounceHyperforce(usize),
    Hold,
    Throw,
}

impl Serialize for ThrowModifier {
    fn serialize(&self) -> anyhow::Result<String> {
        Ok(match self {
            Self::BounceLift(pow) => format!("{}L", "B".repeat(*pow)),
            Self::BounceForce(pow) => format!("{}F", "B".repeat(*pow)),
            Self::BounceHyperlift(pow) => format!("{}HL", "B".repeat(*pow)),
            Self::BounceHyperforce(pow) => format!("{}HF", "B".repeat(*pow)),
            Self::Hold => "H".to_string(),
            Self::Throw => "T".to_string(),
        })
    }
}

/// A hand specification.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Hand {
    /// The right hand.
    #[default]
    Right,
    /// The left hand.
    Left,
}

impl Serialize for Hand {
    fn serialize(&self) -> anyhow::Result<String> {
        Ok(match self {
            Self::Right => "R",
            Self::Left => "L",
        }
        .into())
    }
}

impl<'a, T: Serialize + Clone + 'a, H: Iterator<Item = &'a T> + Clone + SealedNoVec3> Serialize for H {
    fn serialize(&self) -> anyhow::Result<String> {
        Ok(self.clone()
            .map(Serialize::serialize)
            .collect::<Result<Vec<_>, _>>()?
            .join(""))
    }
}

/// A single siteswap item. The core of the serialization.
///
/// See <https://jugglinglab.org/html/ssnotation.html> for details.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SiteswapItem<'a> {
    /// Start on the left hand instead of right.
    StartLeft,
    /// Multiple items.
    Items(Cow<'a, [SiteswapItem<'a>]>),
    /// A spec for the hands for jugglers to use. All occurances of this and
    /// [`Jugglers`](SiteswapItem::Jugglers) must be the same length.
    HandSpec(Cow<'a, [Hand]>),
    /// A spec for multiple jugglers. All occurances of this and [`HandSpec`](SiteswapItem::HandSpec)
    /// must be the same length.
    Jugglers(Cow<'a, [SiteswapItem<'a>]>),
    /// Up to 24 (0-9 and a-o)
    Toss(u8),
    /// A multiplexed pattern.
    Multiplex(Cow<'a, [SiteswapItem<'a>]>),
    /// A synchronous pattern.
    Sync(Cow<'a, [SiteswapItem<'a>]>, Cow<'a, [SiteswapItem<'a>]>),
    /// Cross hands in a synchronous pattern.
    SyncCross,
    /// A pass.
    Pass {
        /// The juggler to toss it to. I've tested it up to 1000 jugglers, but the
        /// more you add the laggier it gets. Based on the code, it uses a java int
        /// which is equivalent to a u32. Jugglers are one-based, so a `NonZero<u32>`
        /// is used.
        to: NonZero<u32>,
    },
    /// Juggling lab repeat notation:
    /// ```siteswap
    /// (2p^5)
    /// ```
    /// which is equivalent to:
    /// ```siteswap
    /// 2p2p2p2p2p
    /// ```
    Repeat(Cow<'a, [SiteswapItem<'a>]>, usize),
    /// The `*` exchange hands suffix.
    ExchangeHands,
    /// A throw modifier.
    ThrowModifier(ThrowModifier),
    /// A "short-beat sync throw".
    ShortBeat,
}

impl SiteswapItem<'_> {
    /// Traverse a siteswap tree.
    pub fn traverse(&self, f: &mut impl FnMut(&SiteswapItem)) {
        f(self);
        match self {
            SiteswapItem::Items(i)
            | SiteswapItem::Jugglers(i)
            | SiteswapItem::Multiplex(i)
            | SiteswapItem::Repeat(i, _) => {
                for v in i.iter() {
                    v.traverse(f);
                }
            }
            SiteswapItem::Sync(v1, v2) => {
                for v in v1.iter() {
                    v.traverse(f);
                }
                for v in v2.iter() {
                    v.traverse(f);
                }
            }
            _ => {}
        }
    }
}

impl Serialize for SiteswapItem<'_> {
    fn serialize(&self) -> anyhow::Result<String> {
        fn serialize_handspec_or_jugglers(v: &[impl Serialize + Clone]) -> anyhow::Result<String> {
            Ok(format!(
                "<{}>",
                v.iter()
                    .map(super::Serialize::serialize)
                    .collect::<Result<Vec<_>, _>>()?
                    .join("|")
            ))
        }
        Ok(match self {
            Self::StartLeft => Hand::Left.serialize().unwrap(),
            Self::Items(v) => v
                .iter()
                .serialize()?,
            Self::HandSpec(v) => serialize_handspec_or_jugglers(v)?,
            Self::Jugglers(v) => serialize_handspec_or_jugglers(v)?,
            Self::Toss(v) => match v {
                0..=0xF => format!("{v:x}"),
                16 => "g".to_string(),
                17 => "h".to_string(),
                18 => "i".to_string(),
                19 => "j".to_string(),
                20 => "k".to_string(),
                21 => "l".to_string(),
                22 => "m".to_string(),
                23 => "n".to_string(),
                24 => "o".to_string(),
                v => bail!(
                    "too high value for SiteswapItem::Toss; expected between 0 and 24, got {}",
                    v
                ),
            },
            Self::Multiplex(v) => format!(
                "[{}]",
                v
                .iter()
                .serialize()?
            ),
            Self::Sync(v1, v2) => format!(
                "({},{})",
                v1
                    .iter()
                    .serialize()?,
                v2
                    .iter()
                    .serialize()?
            ),
            Self::SyncCross => "x".to_string(),
            Self::Pass { to } => format!("p{to} "),
            Self::Repeat(v, len) => format!(
                "({}^{})",
                v
                    .iter()
                    .serialize()?,
                len
            ),
            Self::ExchangeHands => "*".to_string(),
            Self::ThrowModifier(m) => m.serialize()?,
            Self::ShortBeat => "!".to_string(),
        })
    }
}
