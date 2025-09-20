use std::num::NonZero;

use crate::Serialize;

use super::siteswap::*;

#[test]
fn siteswap_sync_cross() {
    assert_eq!(
        SiteswapItem::Items(
            (&[
                SiteswapItem::Sync(
                    (&[SiteswapItem::Toss(4)]).into(),
                    (&[SiteswapItem::Items(
                        (&[SiteswapItem::Toss(2), SiteswapItem::SyncCross]).into()
                    )]).into()
                ),
                SiteswapItem::ExchangeHands
            ])
                .into()
        )
        .serialize()
        .unwrap(),
        "(4,2x)*"
    );
}

#[test]
fn siteswap_hands_and_multiple() {
    assert_eq!(
        SiteswapItem::Items(
            (&[
                SiteswapItem::HandSpec((&[Hand::Right, Hand::Left]).into()),
                SiteswapItem::Jugglers(
                    (&[
                        SiteswapItem::Items(
                            (&[
                                SiteswapItem::Toss(4),
                                SiteswapItem::SyncCross,
                                SiteswapItem::Pass {
                                    to: NonZero::new(2).unwrap()
                                }
                            ])
                                .into()
                        ),
                        SiteswapItem::Items((&[SiteswapItem::Toss(3)]).into())
                    ])
                        .into()
                ),
                SiteswapItem::Jugglers(
                    (&[
                        SiteswapItem::Items((&[SiteswapItem::Toss(3)]).into()),
                        SiteswapItem::Items(
                            (&[
                                SiteswapItem::Toss(4),
                                SiteswapItem::SyncCross,
                                SiteswapItem::Pass {
                                    to: NonZero::new(2).unwrap()
                                }
                            ])
                                .into()
                        )
                    ])
                        .into()
                )
            ])
                .into()
        )
        .serialize()
        .unwrap(),
        "<R|L><4xp2|3><3|4xp2>"
    );
}

#[test]
fn siteswap_throw_modifier_t() {
    assert_eq!(
        SiteswapItem::Items(
            (&[
                SiteswapItem::Toss(4),
                SiteswapItem::Toss(2),
                SiteswapItem::ThrowModifier(ThrowModifier::Throw),
                SiteswapItem::Toss(3),
            ])
                .into()
        )
        .serialize()
        .unwrap(),
        "42T3"
    );
}
