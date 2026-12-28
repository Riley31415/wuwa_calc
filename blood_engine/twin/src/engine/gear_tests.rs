use super::gear::*;
use super::stats::{Stat::*, *};
use super::stats_tests::{FUSED, paid};

pub static BUILDUP: Convert =
    Convert { from: OfftuneBuildup, over: 100.0, step: 10.0, per: 8.0, most: 40.0, to: (TBB, ANY), ..CONVERT };
pub static HP_FLAT_ATK: Convert =
    Convert { from: BaseHp, step: 1000.0, per: 14.0, most: 700.0, to: (FlatAtk, ANY), ..CONVERT };

#[test]
fn a_convert_gives_by_whole_steps_past_its_threshold_up_to_its_most() {
    assert_eq!(BUILDUP.given(99.0), 0.0);
    assert_eq!(BUILDUP.given(137.0), 24.0);
    assert_eq!(BUILDUP.given(1000.0), 40.0);
}
#[test]
fn a_convert_reads_a_base_stat_with_its_bonus_and_flat() {
    let mut row = Row::paid(FUSED, &paid());
    HP_FLAT_ATK.pay(1.5, &mut row);
    assert_eq!(row.get(FlatAtk), 560.0);
}
