---
id: TC-6
title: The save screens' own buttons
verifies: [C16, C17, C18]
---

`the_lists_buttons_are_reached_with_right_and_act_on_the_current_row`, `delete_asks_first_and_only_yes_deletes`,
`with_nothing_chosen_the_buttons_do_nothing` and `the_last_save_is_the_newest_once_it_is_deleted` in
`src/arena/viewer/menus.rs`; `the_screens_button_picks_the_current_row_once` and `a_save_is_deleted_only_once_agreed_to` in
`src/arena/rows.rs`; `deleting_a_save_takes_all_of_it_and_nothing_else`, `a_saves_name_leads_nowhere_else`,
`a_link_among_the_saves_goes_without_what_it_leads_to` and `a_save_that_cant_be_deleted_whole_stays` in
`src/arena/script/savestate.rs`.
