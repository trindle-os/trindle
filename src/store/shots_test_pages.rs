//! Tests.

#[cfg(test)]
use super::*;

#[test]
#[ignore]
fn shoot_every_apps_page() {
    std::fs::create_dir_all(folder()).unwrap();
    every_apps_page();
}

#[test]
fn apps_in_the_dark_look_draws_only_pairs_the_table_holds() {
    use crate::toolkit::theme::drawn;
    drawn::none(drawn::in_look("Apps", false, 2000, every_apps_page));
}

#[test]
fn apps_in_the_light_look_draws_only_pairs_the_table_holds() {
    use crate::toolkit::theme::drawn;
    drawn::none(drawn::in_look("Apps", true, 2000, every_apps_page));
}

#[test]
fn the_plugin_sources_card_runs_across_the_page_below_every_plugin_card() {
    for across in [820, 1100, 1278] {
        let mut s = stocked();
        s.view = View::Plugins;
        s.plugins = plugin_page::made_up(true, vec![plugin(0, "1.0", &["network"]), plugin(1, "2.0", &[])],
                                         vec![offer(0, "1.2", &["network"]), offer(1, "2.0", &[]), offer(2, "1.0", &[])], &[], Some("Refused."), &[]);
        let all = places(&mut s, across);
        let cards = named(&all, &["plugin:"]);
        let come_from = named(&all, &[plugin_page::COME_FROM_KEY]);
        assert_eq!((cards.len(), come_from.len()), (3, 1), "{across}");
        let (left, right) = (cards.iter().map(|(_, r)| r.x).fold(f32::MAX, f32::min), cards.iter().map(|(_, r)| r.x + r.w).fold(0.0, f32::max));
        let card = come_from[0].1;
        assert!((card.x - left).abs() < 0.5 && (card.x + card.w - right).abs() < 0.5, "{across}: it spans the cards' width, {card:?} for {left}..{right}");
        assert!(cards.iter().all(|(_, r)| r.y + r.h <= card.y), "{across}: it is below every card, never among them");
    }
}

#[test]
fn a_cards_head_is_as_tall_as_the_spinner_so_checking_moves_nothing() {
    for across in [820, 1278] {
        let mut s = with_updates(stocked());
        s.view = View::Updates;
        s.plugins = plugin_page::made_up(true, vec![plugin(0, "1.0", &["network"])], vec![offer(0, "1.2", &["network"])], &[], None, &[]);
        s.upd = update_page::made_up(&[], 0, false, &SIZES_KNOWN, &[], &[]).with_flats(&FLATS);
        let rows = ["up:", "pl:", "hold:", "stop:"];
        let idle = named(&places(&mut s, across), &rows);
        assert!(!idle.is_empty(), "{across}");
        s.upd = update_page::made_up(&["apps", "system", "firmware"], 0, false, &SIZES_KNOWN, &[], &[]).with_flats(&FLATS);
        assert_eq!(named(&places(&mut s, across), &rows), idle, "{across}: a row moved while the cards checked");
    }
}
